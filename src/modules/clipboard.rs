use arboard::Clipboard;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, save_json};

const MAX_UNPINNED: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardItem {
    pub id: String,
    pub text: String,
    pub kind: String, // "url" | "code" | "text"
    pub pinned: bool,
    pub label: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub filter: Option<String>, // "all" | "pinned" | "url" | "code" | "text"
}

#[derive(Debug, Deserialize)]
pub struct QrReq {
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct AddClipReq {
    pub text: String,
    pub label: Option<String>,
    pub pinned: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CopyClipReq {
    pub text: String,
}

fn store_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("clipboard.json")
}

fn classify_text(text: &str) -> String {
    let t = text.trim();
    if t.starts_with("http://") || t.starts_with("https://") {
        return "url".to_string();
    }
    if t.contains('\n')
        && (t.contains('{')
            || t.contains("fn ")
            || t.contains("def ")
            || t.contains("function ")
            || t.contains("SELECT ")
            || t.contains("import "))
    {
        return "code".to_string();
    }
    "text".to_string()
}

fn trim_history(items: &mut Vec<ClipboardItem>) {
    let mut unpinned_seen = 0usize;
    items.retain(|it| {
        if it.pinned {
            true
        } else {
            unpinned_seen += 1;
            unpinned_seen <= MAX_UNPINNED
        }
    });
}

fn persist(state: &AppState) {
    let snapshot = state.clipboard_items.lock().unwrap().clone();
    let _ = save_json(&store_path(state), &snapshot);
}

pub fn spawn_clipboard_watcher(state: AppState) {
    // Load existing history
    let loaded: Vec<ClipboardItem> = load_json(&store_path(&state));
    *state.clipboard_items.lock().unwrap() = loaded;

    std::thread::spawn(move || {
        let mut last_seen = String::new();
        let mut cb = Clipboard::new().ok();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(850));
            if *state.clipboard_paused.lock().unwrap() {
                continue;
            }
            if cb.is_none() {
                cb = Clipboard::new().ok();
            }
            let Some(ref mut clipboard) = cb else {
                continue;
            };
            if let Ok(text) = clipboard.get_text() {
                let trimmed = text.trim();
                if trimmed.is_empty() || trimmed == last_seen {
                    continue;
                }
                last_seen = trimmed.to_string();
                let mut items = state.clipboard_items.lock().unwrap();
                // Avoid duplicate entry right next to existing identical text
                if let Some(pos) = items.iter().position(|i| i.text == text) {
                    let mut existing = items.remove(pos);
                    existing.created_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                    items.insert(0, existing);
                } else {
                    items.insert(
                        0,
                        ClipboardItem {
                            id: Uuid::new_v4().to_string(),
                            kind: classify_text(&text),
                            text,
                            pinned: false,
                            label: String::new(),
                            created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                        },
                    );
                }
                trim_history(&mut items);
                let snapshot = items.clone();
                drop(items);
                let _ = save_json(&store_path(&state), &snapshot);
            }
        }
    });
}

pub async fn list_items(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Json<serde_json::Value> {
    let q = query.q.unwrap_or_default().trim().to_lowercase();
    let filter = query.filter.unwrap_or_else(|| "all".to_string()).to_lowercase();
    let paused = *state.clipboard_paused.lock().unwrap();
    let mut items: Vec<ClipboardItem> = state
        .clipboard_items
        .lock()
        .unwrap()
        .iter()
        .filter(|i| {
            let match_filter = match filter.as_str() {
                "pinned" => i.pinned,
                "url" => i.kind == "url",
                "code" => i.kind == "code",
                "text" => i.kind == "text",
                _ => true,
            };
            match_filter
                && (q.is_empty()
                    || i.text.to_lowercase().contains(&q)
                    || i.label.to_lowercase().contains(&q)
                    || i.kind.contains(&q))
        })
        .cloned()
        .collect();
    // Pinned items always on top
    items.sort_by(|a, b| b.pinned.cmp(&a.pinned));
    Json(serde_json::json!({
        "paused": paused,
        "count": items.len(),
        "items": items
    }))
}

pub async fn make_qr(Json(req): Json<QrReq>) -> Json<serde_json::Value> {
    use qrcode::{render::svg, QrCode};
    let text = req.text.trim();
    if text.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "النص فارغ" }));
    }
    match QrCode::new(text.as_bytes()) {
        Ok(code) => {
            let svg_str = code
                .render::<svg::Color>()
                .min_dimensions(220, 220)
                .dark_color(svg::Color("#0b1120"))
                .light_color(svg::Color("#f8fafc"))
                .build();
            Json(serde_json::json!({ "ok": true, "svg": svg_str }))
        }
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    }
}

pub async fn add_item(
    State(state): State<AppState>,
    Json(req): Json<AddClipReq>,
) -> Json<serde_json::Value> {
    if req.text.trim().is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "النص فارغ" }));
    }
    let item = ClipboardItem {
        id: Uuid::new_v4().to_string(),
        kind: classify_text(&req.text),
        text: req.text,
        pinned: req.pinned.unwrap_or(true),
        label: req.label.unwrap_or_default(),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };
    {
        let mut items = state.clipboard_items.lock().unwrap();
        items.insert(0, item.clone());
        trim_history(&mut items);
    }
    persist(&state);
    Json(serde_json::json!({ "ok": true, "item": item }))
}

pub async fn toggle_pin(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    {
        let mut items = state.clipboard_items.lock().unwrap();
        if let Some(it) = items.iter_mut().find(|i| i.id == id) {
            it.pinned = !it.pinned;
        }
    }
    persist(&state);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn copy_to_system(Json(req): Json<CopyClipReq>) -> Json<serde_json::Value> {
    let text = req.text;
    let res = tokio::task::spawn_blocking(move || {
        Clipboard::new()
            .and_then(|mut cb| cb.set_text(text))
            .map_err(|e| e.to_string())
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    match res {
        Ok(_) => Json(serde_json::json!({ "ok": true })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn toggle_pause(State(state): State<AppState>) -> Json<serde_json::Value> {
    let mut p = state.clipboard_paused.lock().unwrap();
    *p = !*p;
    Json(serde_json::json!({ "ok": true, "paused": *p }))
}

pub async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    state.clipboard_items.lock().unwrap().retain(|i| i.id != id);
    persist(&state);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn clear_unpinned(State(state): State<AppState>) -> Json<serde_json::Value> {
    state.clipboard_items.lock().unwrap().retain(|i| i.pinned);
    persist(&state);
    Json(serde_json::json!({ "ok": true }))
}

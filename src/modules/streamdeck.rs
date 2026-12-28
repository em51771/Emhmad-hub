use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, open_path_or_url, save_json, send_windows_notification};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckButton {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub color: String,
    pub kind: String,   // "url" | "app" | "media" | "notify"
    pub target: String, // url / exe path / media action / text
}

#[derive(Debug, Deserialize)]
pub struct AddDeckReq {
    pub label: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub kind: String,
    pub target: String,
}

fn store_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("streamdeck.json")
}

fn default_buttons() -> Vec<DeckButton> {
    vec![
        DeckButton {
            id: "d-play".into(),
            label: "تشغيل / إيقاف".into(),
            icon: "⏯️".into(),
            color: "#0284c7".into(),
            kind: "media".into(),
            target: "media_play_pause".into(),
        },
        DeckButton {
            id: "d-mute".into(),
            label: "كتم الصوت".into(),
            icon: "🔇".into(),
            color: "#ef4444".into(),
            kind: "media".into(),
            target: "vol_mute".into(),
        },
        DeckButton {
            id: "d-volup".into(),
            label: "رفع الصوت".into(),
            icon: "🔊".into(),
            color: "#10b981".into(),
            kind: "media".into(),
            target: "vol_up".into(),
        },
        DeckButton {
            id: "d-voldn".into(),
            label: "خفض الصوت".into(),
            icon: "🔉".into(),
            color: "#0ea5e9".into(),
            kind: "media".into(),
            target: "vol_down".into(),
        },
        DeckButton {
            id: "d-lock".into(),
            label: "قفل الشاشة".into(),
            icon: "🔒".into(),
            color: "#f59e0b".into(),
            kind: "media".into(),
            target: "lock".into(),
        },
        DeckButton {
            id: "d-yt".into(),
            label: "YouTube".into(),
            icon: "▶️".into(),
            color: "#dc2626".into(),
            kind: "url".into(),
            target: "https://youtube.com".into(),
        },
        DeckButton {
            id: "d-google".into(),
            label: "Google".into(),
            icon: "🌐".into(),
            color: "#6366f1".into(),
            kind: "url".into(),
            target: "https://google.com".into(),
        },
        DeckButton {
            id: "d-calc".into(),
            label: "الآلة الحاسبة".into(),
            icon: "🧮".into(),
            color: "#8b5cf6".into(),
            kind: "app".into(),
            target: "calc.exe".into(),
        },
    ]
}

fn load_buttons(state: &AppState) -> Vec<DeckButton> {
    let path = store_path(state);
    let mut list: Vec<DeckButton> = load_json(&path);
    if list.is_empty() {
        list = default_buttons();
        let _ = save_json(&path, &list);
    }
    list
}

pub async fn list_buttons(State(state): State<AppState>) -> Json<Vec<DeckButton>> {
    Json(load_buttons(&state))
}

pub async fn add_button(
    State(state): State<AppState>,
    Json(req): Json<AddDeckReq>,
) -> Json<serde_json::Value> {
    if req.label.trim().is_empty() || req.target.trim().is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "أدخل اسم الزر والهدف" }));
    }
    let mut list = load_buttons(&state);
    let btn = DeckButton {
        id: Uuid::new_v4().to_string(),
        label: req.label.trim().to_string(),
        icon: req
            .icon
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "⚡".to_string()),
        color: req
            .color
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "#0284c7".to_string()),
        kind: req.kind,
        target: req.target.trim().to_string(),
    };
    list.push(btn.clone());
    let _ = save_json(&store_path(&state), &list);
    Json(serde_json::json!({ "ok": true, "button": btn }))
}

pub async fn delete_button(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let mut list = load_buttons(&state);
    list.retain(|b| b.id != id);
    let _ = save_json(&store_path(&state), &list);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn trigger_button(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let list = load_buttons(&state);
    let Some(btn) = list.into_iter().find(|b| b.id == id) else {
        return Json(serde_json::json!({ "ok": false, "error": "الزر غير موجود" }));
    };

    match btn.kind.as_str() {
        "media" => {
            crate::modules::remote::execute_action(Json(crate::modules::remote::ActionReq {
                action: btn.target,
                minutes: None,
            }))
            .await
        }
        "url" | "app" => match open_path_or_url(&btn.target) {
            Ok(_) => Json(serde_json::json!({ "ok": true })),
            Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
        },
        "notify" => {
            send_windows_notification(&btn.label, &btn.target);
            Json(serde_json::json!({ "ok": true }))
        }
        _ => Json(serde_json::json!({ "ok": false, "error": "نوع زر غير معروف" })),
    }
}

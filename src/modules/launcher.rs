use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::state::AppState;
use crate::utils::open_path_or_url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub name: String,
    pub path: String,
    pub kind: String, // "app" | "tool"
}

#[derive(Debug, Deserialize)]
pub struct SearchReq {
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LaunchReq {
    pub path: String,
}

fn scan_windows_apps() -> Vec<AppEntry> {
    let mut apps = Vec::new();
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(ad).join(r"Microsoft\Windows\Start Menu\Programs"));
    }

    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(&root).max_depth(4).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            if p.extension()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("lnk"))
                .unwrap_or(false)
            {
                let name = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let lower = name.to_lowercase();
                if lower.contains("uninstall") || lower.contains("readme") || lower.contains("help") {
                    continue;
                }
                if !name.is_empty() && !apps.iter().any(|a: &AppEntry| a.name.eq_ignore_ascii_case(&name)) {
                    apps.push(AppEntry {
                        name,
                        path: p.to_string_lossy().to_string(),
                        kind: "app".to_string(),
                    });
                }
            }
        }
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

pub async fn search_apps(
    State(state): State<AppState>,
    Query(query): Query<SearchReq>,
) -> Json<Vec<AppEntry>> {
    let is_empty = state.launcher_cache.lock().unwrap().is_empty();
    if is_empty {
        let scanned = tokio::task::spawn_blocking(scan_windows_apps)
            .await
            .unwrap_or_default();
        *state.launcher_cache.lock().unwrap() = scanned;
    }

    let q = query.q.unwrap_or_default().trim().to_lowercase();
    let cache = state.launcher_cache.lock().unwrap();
    let mut results: Vec<AppEntry> = if q.is_empty() {
        cache.iter().take(40).cloned().collect()
    } else {
        cache
            .iter()
            .filter(|a| a.name.to_lowercase().contains(&q))
            .take(40)
            .cloned()
            .collect()
    };
    results.truncate(40);
    Json(results)
}

pub async fn refresh_apps(State(state): State<AppState>) -> Json<serde_json::Value> {
    let scanned = tokio::task::spawn_blocking(scan_windows_apps)
        .await
        .unwrap_or_default();
    let count = scanned.len();
    *state.launcher_cache.lock().unwrap() = scanned;
    Json(serde_json::json!({ "ok": true, "count": count }))
}

pub async fn launch(Json(req): Json<LaunchReq>) -> Json<serde_json::Value> {
    match open_path_or_url(&req.path) {
        Ok(_) => Json(serde_json::json!({ "ok": true })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

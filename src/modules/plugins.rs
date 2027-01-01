use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, open_path_or_url, save_json, send_windows_notification};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginAction {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub kind: String,   // "url" | "app" | "cmd" | "notify"
    pub target: String, // URL, exe path, shell command, or notification text
}

#[derive(Debug, Deserialize)]
pub struct AddPluginReq {
    pub name: String,
    pub icon: Option<String>,
    pub kind: String,
    pub target: String,
}

fn store_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("plugins.json")
}

fn load_plugins(state: &AppState) -> Vec<PluginAction> {
    let p = store_path(state);
    let mut list: Vec<PluginAction> = load_json(&p);
    if list.is_empty() {
        list = vec![
            PluginAction {
                id: "pl-work-temp".to_string(),
                name: "تنظيف سريع للملفات المؤقتة".to_string(),
                icon: "🧹".to_string(),
                kind: "cmd".to_string(),
                target: "del /q /f /s \"%TEMP%\\*\" 2>nul".to_string(),
            },
            PluginAction {
                id: "pl-explorer".to_string(),
                name: "فتح مجلد التنزيلات".to_string(),
                icon: "📥".to_string(),
                kind: "url".to_string(),
                target: std::env::var("USERPROFILE")
                    .map(|u| format!("{u}\\Downloads"))
                    .unwrap_or_else(|_| "explorer.exe".to_string()),
            },
        ];
        let _ = save_json(&p, &list);
    }
    list
}

pub async fn list_plugins(State(state): State<AppState>) -> Json<Vec<PluginAction>> {
    Json(load_plugins(&state))
}

pub async fn add_plugin(
    State(state): State<AppState>,
    Json(req): Json<AddPluginReq>,
) -> Json<serde_json::Value> {
    if req.name.trim().is_empty() || req.target.trim().is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "أدخل اسم الإضافة والأمر/الرابط" }));
    }
    let mut list = load_plugins(&state);
    let plugin = PluginAction {
        id: Uuid::new_v4().to_string(),
        name: req.name.trim().to_string(),
        icon: req
            .icon
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "🧩".to_string()),
        kind: req.kind,
        target: req.target.trim().to_string(),
    };
    list.push(plugin.clone());
    let _ = save_json(&store_path(&state), &list);
    Json(serde_json::json!({ "ok": true, "plugin": plugin }))
}

pub async fn delete_plugin(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let mut list = load_plugins(&state);
    list.retain(|p| p.id != id);
    let _ = save_json(&store_path(&state), &list);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn run_plugin(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let list = load_plugins(&state);
    let Some(pl) = list.into_iter().find(|p| p.id == id) else {
        return Json(serde_json::json!({ "ok": false, "error": "الإضافة غير موجودة" }));
    };

    match pl.kind.as_str() {
        "url" | "app" => match open_path_or_url(&pl.target) {
            Ok(_) => Json(serde_json::json!({ "ok": true })),
            Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
        },
        "cmd" => {
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                let res = std::process::Command::new("cmd")
                    .args(["/C", &pl.target])
                    .creation_flags(0x0800_0000)
                    .spawn();
                match res {
                    Ok(_) => Json(serde_json::json!({ "ok": true })),
                    Err(e) => Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
                }
            }
            #[cfg(not(target_os = "windows"))]
            Json(serde_json::json!({ "ok": false, "error": "Windows only" }))
        }
        "notify" => {
            send_windows_notification(&pl.name, &pl.target);
            Json(serde_json::json!({ "ok": true }))
        }
        _ => Json(serde_json::json!({ "ok": false, "error": "نوع إضافة غير معروف" })),
    }
}

pub async fn open_plugins_file(State(state): State<AppState>) -> Json<serde_json::Value> {
    let p = store_path(&state);
    let _ = load_plugins(&state);
    let _ = open_path_or_url(&p.to_string_lossy());
    Json(serde_json::json!({ "ok": true, "path": p.to_string_lossy() }))
}

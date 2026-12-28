use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::{Html, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::oneshot;

use crate::state::{AppState, FileServerHandle};
use crate::utils::{format_bytes, get_local_ip};

#[derive(Debug, Deserialize)]
pub struct StartServerReq {
    pub folder: String,
    pub port: Option<u16>,
}

pub async fn status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let guard = state.file_server.lock().unwrap();
    if let Some(handle) = guard.as_ref() {
        Json(serde_json::json!({
            "running": true,
            "folder": handle.folder,
            "port": handle.port,
            "url": handle.url
        }))
    } else {
        Json(serde_json::json!({ "running": false }))
    }
}

pub async fn start_server(
    State(state): State<AppState>,
    Json(req): Json<StartServerReq>,
) -> Json<serde_json::Value> {
    let folder = PathBuf::from(req.folder.trim().trim_matches('"'));
    if !folder.exists() || !folder.is_dir() {
        return Json(serde_json::json!({ "ok": false, "error": "المجلد غير موجود" }));
    }
    let port = req.port.unwrap_or(8090);

    // Stop previous server if running
    if let Some(mut prev) = state.file_server.lock().unwrap().take() {
        if let Some(tx) = prev.shutdown.take() {
            let _ = tx.send(());
        }
    }

    let addr = format!("0.0.0.0:{port}");
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": format!("فشل فتح المنفذ {port}: {e}") })),
    };

    let shared_root = Arc::new(folder.clone());
    let router = Router::new()
        .route("/", get(move || serve_index(shared_root.clone())))
        .route(
            "/dl/*file",
            get({
                let root = Arc::new(folder.clone());
                move |Path(file): Path<String>| serve_file(root.clone(), file)
            }),
        );

    let (tx, rx) = oneshot::channel::<()>();
    tokio::spawn(async move {
        let _ = axum::serve(listener, router)
            .with_graceful_shutdown(async {
                let _ = rx.await;
            })
            .await;
    });

    let url = format!("http://{}:{port}", get_local_ip());
    *state.file_server.lock().unwrap() = Some(FileServerHandle {
        folder: folder.to_string_lossy().to_string(),
        port,
        url: url.clone(),
        shutdown: Some(tx),
    });

    Json(serde_json::json!({ "ok": true, "url": url, "port": port }))
}

pub async fn stop_server(State(state): State<AppState>) -> Json<serde_json::Value> {
    if let Some(mut prev) = state.file_server.lock().unwrap().take() {
        if let Some(tx) = prev.shutdown.take() {
            let _ = tx.send(());
        }
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn serve_index(root: Arc<PathBuf>) -> Html<String> {
    let mut rows = String::new();
    if let Ok(rd) = fs::read_dir(&*root) {
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file() {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                let size = fs::metadata(&p).map(|m| format_bytes(m.len())).unwrap_or_default();
                rows.push_str(&format!(
                    "<li><a href=\"/dl/{name}\">{name}</a><span>{size}</span></li>"
                ));
            }
        }
    }
    Html(format!(
        r#"<!DOCTYPE html><html lang="ar" dir="rtl"><head><meta charset="utf-8"><title>مشاركة الملفات</title>
        <style>body{{font-family:system-ui;background:#0f172a;color:#f8fafc;max-width:760px;margin:40px auto;padding:20px}}
        h1{{color:#38bdf8}}ul{{list-style:none;padding:0}}li{{display:flex;justify-content:space-between;background:#1e293b;margin:8px 0;padding:12px 16px;border-radius:10px}}
        a{{color:#7dd3fc;text-decoration:none;font-weight:600}}span{{color:#94a3b8;font-size:13px}}</style></head>
        <body><h1>📁 مشاركة الملفات عبر الشبكة المحلية</h1><ul>{rows}</ul></body></html>"#
    ))
}

async fn serve_file(root: Arc<PathBuf>, file: String) -> Response {
    let clean = file.replace("..", "").trim_start_matches('/').to_string();
    let full = root.join(&clean);
    if !full.exists() || !full.is_file() {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("Not found"))
            .unwrap();
    }
    match fs::read(&full) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&full).first_or_octet_stream();
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .header(
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{clean}\""),
                )
                .body(Body::from(bytes))
                .unwrap()
        }
        Err(_) => Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::from("Read error"))
            .unwrap(),
    }
}

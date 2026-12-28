use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{format_bytes, load_json, open_path_or_url, sanitize_filename, save_json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfDoc {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub category: String,
    pub size: u64,
    pub size_human: String,
    pub added_at: String,
}

#[derive(Debug, Deserialize)]
pub struct AddLocalPdfReq {
    pub path: String,
    pub title: Option<String>,
    pub category: Option<String>,
}

fn pdfs_dir(state: &AppState) -> PathBuf {
    state.data_dir.join("pdfs")
}

fn meta_path(state: &AppState) -> PathBuf {
    state.data_dir.join("pdfs.json")
}

pub async fn list_pdfs(State(state): State<AppState>) -> Json<Vec<PdfDoc>> {
    let mut list: Vec<PdfDoc> = load_json(&meta_path(&state));
    // Also auto-discover any PDF dropped straight into data/pdfs/
    let dir = pdfs_dir(&state);
    let _ = fs::create_dir_all(&dir);
    let mut changed = false;
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("pdf"))
                    .unwrap_or(false)
            {
                let fname = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                if !list.iter().any(|d| d.filename == fname) {
                    let size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    list.push(PdfDoc {
                        id: Uuid::new_v4().to_string(),
                        title: fname.trim_end_matches(".pdf").to_string(),
                        filename: fname,
                        category: "عام".to_string(),
                        size,
                        size_human: format_bytes(size),
                        added_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
                    });
                    changed = true;
                }
            }
        }
    }
    if changed {
        let _ = save_json(&meta_path(&state), &list);
    }
    list.sort_by(|a, b| b.added_at.cmp(&a.added_at));
    Json(list)
}

pub async fn upload_pdf(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<serde_json::Value> {
    let dir = pdfs_dir(&state);
    let _ = fs::create_dir_all(&dir);
    let mut category = "عام".to_string();
    let mut custom_title = String::new();
    let mut saved: Option<PdfDoc> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "category" {
            if let Ok(text) = field.text().await {
                if !text.trim().is_empty() {
                    category = text.trim().to_string();
                }
            }
        } else if name == "title" {
            if let Ok(text) = field.text().await {
                custom_title = text.trim().to_string();
            }
        } else if name == "file" {
            let orig_name = field.file_name().unwrap_or("document.pdf").to_string();
            let mut safe = sanitize_filename(&orig_name);
            if !safe.to_lowercase().ends_with(".pdf") {
                safe.push_str(".pdf");
            }
            let unique_name = format!("{}_{}", &Uuid::new_v4().to_string()[..6], safe);
            let data = match field.bytes().await {
                Ok(b) => b,
                Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
            };
            let dest = dir.join(&unique_name);
            if let Err(e) = fs::write(&dest, &data) {
                return Json(serde_json::json!({ "ok": false, "error": e.to_string() }));
            }
            let size = data.len() as u64;
            let title = if custom_title.is_empty() {
                orig_name.trim_end_matches(".pdf").trim_end_matches(".PDF").to_string()
            } else {
                custom_title.clone()
            };
            saved = Some(PdfDoc {
                id: Uuid::new_v4().to_string(),
                title,
                filename: unique_name,
                category: category.clone(),
                size,
                size_human: format_bytes(size),
                added_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
            });
        }
    }

    if let Some(doc) = saved {
        let mut list: Vec<PdfDoc> = load_json(&meta_path(&state));
        list.push(doc.clone());
        let _ = save_json(&meta_path(&state), &list);
        Json(serde_json::json!({ "ok": true, "doc": doc }))
    } else {
        Json(serde_json::json!({ "ok": false, "error": "لم يتم رفع أي ملف PDF" }))
    }
}

pub async fn add_local_pdf(
    State(state): State<AppState>,
    Json(req): Json<AddLocalPdfReq>,
) -> Json<serde_json::Value> {
    let src = PathBuf::from(req.path.trim().trim_matches('"'));
    if !src.exists() || !src.is_file() {
        return Json(serde_json::json!({ "ok": false, "error": "الملف غير موجود" }));
    }
    let orig_name = src
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("doc.pdf")
        .to_string();
    let mut safe = sanitize_filename(&orig_name);
    if !safe.to_lowercase().ends_with(".pdf") {
        safe.push_str(".pdf");
    }
    let unique_name = format!("{}_{}", &Uuid::new_v4().to_string()[..6], safe);
    let dest = pdfs_dir(&state).join(&unique_name);
    if let Err(e) = fs::copy(&src, &dest) {
        return Json(serde_json::json!({ "ok": false, "error": e.to_string() }));
    }
    let size = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    let doc = PdfDoc {
        id: Uuid::new_v4().to_string(),
        title: req
            .title
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| orig_name.trim_end_matches(".pdf").to_string()),
        filename: unique_name,
        category: req
            .category
            .filter(|c| !c.trim().is_empty())
            .unwrap_or_else(|| "عام".to_string()),
        size,
        size_human: format_bytes(size),
        added_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };
    let mut list: Vec<PdfDoc> = load_json(&meta_path(&state));
    list.push(doc.clone());
    let _ = save_json(&meta_path(&state), &list);
    Json(serde_json::json!({ "ok": true, "doc": doc }))
}

pub async fn view_pdf(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let list: Vec<PdfDoc> = load_json(&meta_path(&state));
    let Some(doc) = list.into_iter().find(|d| d.id == id) else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("PDF not found"))
            .unwrap();
    };
    let path = pdfs_dir(&state).join(&doc.filename);
    match fs::read(&path) {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/pdf")
            .header(header::CONTENT_DISPOSITION, "inline")
            .body(Body::from(bytes))
            .unwrap(),
        Err(_) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("File missing"))
            .unwrap(),
    }
}

pub async fn open_pdf_external(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let list: Vec<PdfDoc> = load_json(&meta_path(&state));
    if let Some(doc) = list.into_iter().find(|d| d.id == id) {
        let path = pdfs_dir(&state).join(&doc.filename);
        if let Err(e) = open_path_or_url(&path.to_string_lossy()) {
            return Json(serde_json::json!({ "ok": false, "error": e }));
        }
        return Json(serde_json::json!({ "ok": true }));
    }
    Json(serde_json::json!({ "ok": false, "error": "غير موجود" }))
}

pub async fn delete_pdf(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let mut list: Vec<PdfDoc> = load_json(&meta_path(&state));
    if let Some(pos) = list.iter().position(|d| d.id == id) {
        let doc = list.remove(pos);
        let _ = fs::remove_file(pdfs_dir(&state).join(&doc.filename));
        let _ = save_json(&meta_path(&state), &list);
    }
    Json(serde_json::json!({ "ok": true }))
}

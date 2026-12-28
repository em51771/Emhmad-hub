use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::state::AppState;
use crate::utils::sanitize_filename;

#[derive(Debug, Serialize)]
pub struct NoteMeta {
    pub name: String,
    pub title: String,
    pub snippet: String,
    pub size: u64,
    pub modified: String,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveNoteReq {
    pub name: String,
    pub content: String,
}

fn notes_dir(state: &AppState) -> PathBuf {
    state.data_dir.join("notes")
}

fn safe_note_path(state: &AppState, raw_name: &str) -> PathBuf {
    let mut name = sanitize_filename(raw_name);
    if !name.ends_with(".md") && !name.ends_with(".txt") {
        name.push_str(".md");
    }
    notes_dir(state).join(name)
}

fn extract_title(name: &str, content: &str) -> String {
    for line in content.lines().take(5) {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("# ") {
            if !rest.trim().is_empty() {
                return rest.trim().to_string();
            }
        }
    }
    name.trim_end_matches(".md").trim_end_matches(".txt").to_string()
}

fn make_snippet(content: &str, needle: &str) -> String {
    if !needle.is_empty() {
        let lower = content.to_lowercase();
        if let Some(idx) = lower.find(needle) {
            let start = content[..idx].char_indices().rev().nth(40).map(|(i, _)| i).unwrap_or(0);
            let end = content[idx..].char_indices().nth(120).map(|(i, _)| idx + i).unwrap_or(content.len());
            return content[start..end].replace('\n', " ").trim().to_string();
        }
    }
    let s: String = content.chars().take(120).collect();
    s.replace('\n', " ").trim().to_string()
}

pub async fn list_or_search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Json<Vec<NoteMeta>> {
    let dir = notes_dir(&state);
    let _ = fs::create_dir_all(&dir);
    let q = query.q.unwrap_or_default().trim().to_lowercase();

    let mut results = Vec::new();
    for entry in WalkDir::new(&dir).max_depth(3).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if ext != "md" && ext != "txt" {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let content = fs::read_to_string(path).unwrap_or_default();
        if !q.is_empty()
            && !name.to_lowercase().contains(&q)
            && !content.to_lowercase().contains(&q)
        {
            continue;
        }
        let meta = fs::metadata(path).ok();
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = meta
            .and_then(|m| m.modified().ok())
            .map(|t| {
                let dt: chrono::DateTime<Local> = t.into();
                dt.format("%Y-%m-%d %H:%M").to_string()
            })
            .unwrap_or_default();
        results.push(NoteMeta {
            title: extract_title(&name, &content),
            snippet: make_snippet(&content, &q),
            name,
            size,
            modified,
        });
    }
    results.sort_by(|a, b| b.modified.cmp(&a.modified));
    Json(results)
}

pub async fn get_note(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Json<serde_json::Value> {
    let path = safe_note_path(&state, &name);
    match fs::read_to_string(&path) {
        Ok(content) => Json(serde_json::json!({
            "ok": true,
            "name": path.file_name().and_then(|s| s.to_str()).unwrap_or(&name),
            "content": content
        })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    }
}

pub async fn save_note(
    State(state): State<AppState>,
    Json(req): Json<SaveNoteReq>,
) -> Json<serde_json::Value> {
    let path = safe_note_path(&state, &req.name);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match fs::write(&path, &req.content) {
        Ok(_) => Json(serde_json::json!({
            "ok": true,
            "name": path.file_name().and_then(|s| s.to_str()).unwrap_or(&req.name)
        })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    }
}

pub async fn delete_note(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Json<serde_json::Value> {
    let path = safe_note_path(&state, &name);
    match fs::remove_file(&path) {
        Ok(_) => Json(serde_json::json!({ "ok": true })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    }
}

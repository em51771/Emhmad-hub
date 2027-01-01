use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, save_json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    pub category: String,
    pub tags: Vec<String>,
    pub notes: String,
    pub favorite: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct AddBookmarkReq {
    pub title: String,
    pub url: String,
    pub category: Option<String>,
    pub tags: Option<String>,
    pub notes: Option<String>,
    pub favorite: Option<bool>,
}

fn store_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("bookmarks.json")
}

pub async fn list_bookmarks(State(state): State<AppState>) -> Json<Vec<Bookmark>> {
    let mut list: Vec<Bookmark> = load_json(&store_path(&state));
    list.sort_by(|a, b| b.favorite.cmp(&a.favorite).then(b.created_at.cmp(&a.created_at)));
    Json(list)
}

pub async fn add_bookmark(
    State(state): State<AppState>,
    Json(req): Json<AddBookmarkReq>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut list: Vec<Bookmark> = load_json(&path);
    let mut url = req.url.trim().to_string();
    if !url.is_empty() && !url.starts_with("http://") && !url.starts_with("https://") {
        url = format!("https://{url}");
    }
    let tags: Vec<String> = req
        .tags
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let bm = Bookmark {
        id: Uuid::new_v4().to_string(),
        title: if req.title.trim().is_empty() {
            url.clone()
        } else {
            req.title.trim().to_string()
        },
        url,
        category: req
            .category
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| "عام".to_string()),
        tags,
        notes: req.notes.unwrap_or_default(),
        favorite: req.favorite.unwrap_or(false),
        created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };
    list.push(bm.clone());
    match save_json(&path, &list) {
        Ok(_) => Json(serde_json::json!({ "ok": true, "bookmark": bm })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn toggle_favorite(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut list: Vec<Bookmark> = load_json(&path);
    for b in &mut list {
        if b.id == id {
            b.favorite = !b.favorite;
        }
    }
    let _ = save_json(&path, &list);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn delete_bookmark(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut list: Vec<Bookmark> = load_json(&path);
    list.retain(|b| b.id != id);
    let _ = save_json(&path, &list);
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
pub struct ImportBookmarksReq {
    pub items: Vec<Bookmark>,
}

pub async fn import_bookmarks(
    State(state): State<AppState>,
    Json(req): Json<ImportBookmarksReq>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut list: Vec<Bookmark> = load_json(&path);
    let mut added = 0usize;
    for mut b in req.items {
        if b.url.trim().is_empty() {
            continue;
        }
        if !list.iter().any(|x| x.url == b.url) {
            if b.id.trim().is_empty() {
                b.id = Uuid::new_v4().to_string();
            }
            list.push(b);
            added += 1;
        }
    }
    match save_json(&path, &list) {
        Ok(_) => Json(serde_json::json!({ "ok": true, "added": added, "total": list.len() })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

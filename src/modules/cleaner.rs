use axum::Json;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::utils::format_bytes;

#[derive(Debug, Serialize, Clone)]
pub struct CleanCandidate {
    pub path: String,
    pub category: String,
    pub size: u64,
    pub size_human: String,
}

#[derive(Debug, Serialize)]
pub struct ScanReport {
    pub total_files: usize,
    pub total_bytes: u64,
    pub total_human: String,
    pub categories: Vec<CategorySummary>,
    pub items: Vec<CleanCandidate>,
}

#[derive(Debug, Serialize)]
pub struct CategorySummary {
    pub name: String,
    pub count: usize,
    pub bytes: u64,
    pub human: String,
}

#[derive(Debug, Deserialize)]
pub struct CleanReq {
    pub categories: Option<Vec<String>>,
}

fn target_dirs() -> Vec<(&'static str, PathBuf)> {
    let mut dirs = Vec::new();
    if let Ok(temp) = std::env::var("TEMP") {
        dirs.push(("ملفات المستخدم المؤقتة (%TEMP%)", PathBuf::from(temp)));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push((
            "كاش مصغرات الصور (Thumbnails)",
            PathBuf::from(&local).join("Microsoft\\Windows\\Explorer"),
        ));
        dirs.push((
            "كاش Windows Temp المحلي",
            PathBuf::from(&local).join("CrashDumps"),
        ));
    }
    dirs.push(("ملفات النظام المؤقتة", PathBuf::from(r"C:\Windows\Temp")));
    dirs
}

fn scan_internal(selected: Option<&[String]>) -> (Vec<CleanCandidate>, Vec<CategorySummary>, u64) {
    let mut items = Vec::new();
    let mut summaries = Vec::new();
    let mut total_bytes = 0u64;

    for (cat, dir) in target_dirs() {
        if let Some(sel) = selected {
            if !sel.iter().any(|s| s == cat) {
                continue;
            }
        }
        if !dir.exists() {
            continue;
        }
        let mut cat_bytes = 0u64;
        let mut cat_count = 0usize;

        for entry in WalkDir::new(&dir).max_depth(3).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            if cat.contains("Thumbnails") {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if !name.starts_with("thumbcache") {
                    continue;
                }
            }
            if let Ok(meta) = fs::metadata(p) {
                let sz = meta.len();
                cat_bytes += sz;
                cat_count += 1;
                total_bytes += sz;
                items.push(CleanCandidate {
                    path: p.to_string_lossy().to_string(),
                    category: cat.to_string(),
                    size: sz,
                    size_human: format_bytes(sz),
                });
            }
        }
        summaries.push(CategorySummary {
            name: cat.to_string(),
            count: cat_count,
            bytes: cat_bytes,
            human: format_bytes(cat_bytes),
        });
    }

    items.sort_by(|a, b| b.size.cmp(&a.size));
    (items, summaries, total_bytes)
}

pub async fn scan() -> Json<ScanReport> {
    let report = tokio::task::spawn_blocking(|| {
        let (mut items, categories, total_bytes) = scan_internal(None);
        let total_files = items.len();
        items.truncate(200);
        ScanReport {
            total_files,
            total_bytes,
            total_human: format_bytes(total_bytes),
            categories,
            items,
        }
    })
    .await
    .unwrap();
    Json(report)
}

pub async fn clean(Json(req): Json<CleanReq>) -> Json<serde_json::Value> {
    let res = tokio::task::spawn_blocking(move || {
        let (items, _, _) = scan_internal(req.categories.as_deref());
        let mut deleted_count = 0usize;
        let mut freed_bytes = 0u64;
        let mut skipped = 0usize;

        for item in items {
            match fs::remove_file(&item.path) {
                Ok(_) => {
                    deleted_count += 1;
                    freed_bytes += item.size;
                }
                Err(_) => {
                    skipped += 1;
                }
            }
        }
        serde_json::json!({
            "ok": true,
            "deleted_count": deleted_count,
            "skipped_locked": skipped,
            "freed_bytes": freed_bytes,
            "freed_human": format_bytes(freed_bytes)
        })
    })
    .await
    .unwrap();
    Json(res)
}

use axum::Json;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::utils::format_bytes;

#[derive(Debug, Deserialize)]
pub struct FolderReq {
    pub folder: String,
    pub max_depth: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct PathReq {
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct DeleteFilesReq {
    pub paths: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct DuplicateGroup {
    pub hash: String,
    pub size: u64,
    pub size_human: String,
    pub wasted_bytes: u64,
    pub wasted_human: String,
    pub files: Vec<String>,
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

pub async fn find_duplicates(Json(req): Json<FolderReq>) -> Json<serde_json::Value> {
    let raw = req.folder.trim().trim_matches('"').to_string();
    let folder = PathBuf::from(&raw);
    if !folder.exists() || !folder.is_dir() {
        return Json(serde_json::json!({ "ok": false, "error": "المجلد غير موجود" }));
    }
    let depth = req.max_depth.unwrap_or(5).clamp(1, 12);

    let res = tokio::task::spawn_blocking(move || {
        // Step 1: Group files by exact byte size (super fast pre-filter)
        let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
        let mut scanned_files = 0usize;
        for entry in WalkDir::new(&folder)
            .max_depth(depth)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                let sz = meta.len();
                if sz == 0 {
                    continue;
                }
                scanned_files += 1;
                by_size.entry(sz).or_default().push(entry.into_path());
            }
        }

        // Step 2: Only SHA-256 hash size-collisions
        let mut by_hash: HashMap<(u64, String), Vec<String>> = HashMap::new();
        for (sz, paths) in by_size {
            if paths.len() < 2 {
                continue;
            }
            for p in paths {
                if let Ok(h) = sha256_file(&p) {
                    by_hash
                        .entry((sz, h))
                        .or_default()
                        .push(p.to_string_lossy().to_string());
                }
            }
        }

        let mut groups: Vec<DuplicateGroup> = Vec::new();
        let mut total_wasted = 0u64;
        for ((sz, hash), files) in by_hash {
            if files.len() < 2 {
                continue;
            }
            let wasted = sz * (files.len() as u64 - 1);
            total_wasted += wasted;
            groups.push(DuplicateGroup {
                hash: hash[..16].to_string(),
                size: sz,
                size_human: format_bytes(sz),
                wasted_bytes: wasted,
                wasted_human: format_bytes(wasted),
                files,
            });
        }
        groups.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes));
        groups.truncate(100);

        serde_json::json!({
            "ok": true,
            "scanned_files": scanned_files,
            "group_count": groups.len(),
            "total_wasted_bytes": total_wasted,
            "total_wasted_human": format_bytes(total_wasted),
            "groups": groups
        })
    })
    .await
    .unwrap_or_else(|e| serde_json::json!({ "ok": false, "error": e.to_string() }));

    Json(res)
}

pub async fn delete_duplicates(Json(req): Json<DeleteFilesReq>) -> Json<serde_json::Value> {
    let mut deleted = 0usize;
    let mut freed = 0u64;
    let mut errors = 0usize;
    for p in req.paths {
        let path = PathBuf::from(p.trim());
        if path.exists() && path.is_file() {
            let sz = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            match fs::remove_file(&path) {
                Ok(_) => {
                    deleted += 1;
                    freed += sz;
                }
                Err(_) => errors += 1,
            }
        }
    }
    Json(serde_json::json!({
        "ok": true,
        "deleted": deleted,
        "errors": errors,
        "freed_human": format_bytes(freed)
    }))
}

pub async fn hash_file(Json(req): Json<PathReq>) -> Json<serde_json::Value> {
    let path = PathBuf::from(req.path.trim().trim_matches('"'));
    if !path.exists() || !path.is_file() {
        return Json(serde_json::json!({ "ok": false, "error": "الملف غير موجود" }));
    }
    let res = tokio::task::spawn_blocking(move || {
        let sz = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        match sha256_file(&path) {
            Ok(h) => serde_json::json!({
                "ok": true,
                "sha256": h,
                "size": sz,
                "size_human": format_bytes(sz),
                "filename": path.file_name().and_then(|s| s.to_str()).unwrap_or("")
            }),
            Err(e) => serde_json::json!({ "ok": false, "error": e }),
        }
    })
    .await
    .unwrap_or_else(|e| serde_json::json!({ "ok": false, "error": e.to_string() }));
    Json(res)
}

pub async fn shred_file(Json(req): Json<PathReq>) -> Json<serde_json::Value> {
    let path = PathBuf::from(req.path.trim().trim_matches('"'));
    if !path.exists() || !path.is_file() {
        return Json(serde_json::json!({ "ok": false, "error": "الملف غير موجود" }));
    }

    let res = tokio::task::spawn_blocking(move || -> Result<u64, String> {
        let size = fs::metadata(&path).map_err(|e| e.to_string())?.len();
        let mut f = OpenOptions::new()
            .write(true)
            .open(&path)
            .map_err(|e| format!("تعذر فتح الملف للكتابة: {e}"))?;

        let chunk_sz = 64 * 1024usize;
        let zeros = vec![0u8; chunk_sz];
        let mut rand_buf = vec![0u8; chunk_sz];
        let mut rng = rand::thread_rng();

        // Pass 1: Overwrite with zeros
        f.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        let mut rem = size;
        while rem > 0 {
            let n = (rem as usize).min(chunk_sz);
            f.write_all(&zeros[..n]).map_err(|e| e.to_string())?;
            rem -= n as u64;
        }
        let _ = f.sync_all();

        // Pass 2: Overwrite with cryptographically random bytes
        f.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        rem = size;
        while rem > 0 {
            let n = (rem as usize).min(chunk_sz);
            rng.fill_bytes(&mut rand_buf[..n]);
            f.write_all(&rand_buf[..n]).map_err(|e| e.to_string())?;
            rem -= n as u64;
        }
        let _ = f.sync_all();
        drop(f);

        // Rename before unlinking to obscure original filename
        if let Some(parent) = path.parent() {
            let scrambled = parent.join(format!("_shred_{}", uuid::Uuid::new_v4().simple()));
            let _ = fs::rename(&path, &scrambled);
            fs::remove_file(&scrambled).map_err(|e| e.to_string())?;
        } else {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(size)
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));

    match res {
        Ok(sz) => Json(serde_json::json!({
            "ok": true,
            "shredded_human": format_bytes(sz)
        })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use axum::{extract::State, Json};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Local;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

use crate::state::AppState;
use crate::utils::{format_bytes, open_path_or_url};

const MAGIC: &str = "BAYTAK_BACKUP_V1";

#[derive(Debug, Serialize, Deserialize)]
struct BackupEnvelope {
    magic: String,
    created_at: String,
    salt_b64: String,
    nonce_b64: String,
    cipher_b64: String,
    file_count: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateBackupReq {
    pub password: String,
    pub output_dir: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RestoreBackupReq {
    pub password: String,
    pub backup_path: String,
}

#[derive(Debug, Deserialize)]
pub struct CleanupReq {
    pub days: u64,
    pub target: Option<String>, // "all" | "airdrop" | "intercom"
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| format!("فشل اشتقاق المفتاح: {e}"))?;
    Ok(key)
}

fn backups_dir(state: &AppState) -> PathBuf {
    let d = state
        .data_dir
        .parent()
        .unwrap_or(&state.data_dir)
        .join("backups");
    let _ = fs::create_dir_all(&d);
    d
}

pub async fn list_backups(State(state): State<AppState>) -> Json<serde_json::Value> {
    let dir = backups_dir(&state);
    let mut files = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("bhbak"))
                    .unwrap_or(false)
            {
                let meta = fs::metadata(&p).ok();
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let modified = meta
                    .and_then(|m| m.modified().ok())
                    .map(|t| {
                        let dt: chrono::DateTime<Local> = t.into();
                        dt.format("%Y-%m-%d %H:%M").to_string()
                    })
                    .unwrap_or_default();
                files.push(serde_json::json!({
                    "name": p.file_name().and_then(|s| s.to_str()).unwrap_or(""),
                    "path": p.to_string_lossy(),
                    "size_human": format_bytes(size),
                    "modified": modified
                }));
            }
        }
    }
    files.sort_by(|a, b| {
        b["modified"]
            .as_str()
            .unwrap_or("")
            .cmp(a["modified"].as_str().unwrap_or(""))
    });
    Json(serde_json::json!({
        "ok": true,
        "backups_dir": dir.to_string_lossy(),
        "files": files
    }))
}

pub async fn create_backup(
    State(state): State<AppState>,
    Json(req): Json<CreateBackupReq>,
) -> Json<serde_json::Value> {
    if req.password.len() < 4 {
        return Json(serde_json::json!({
            "ok": false,
            "error": "كلمة السر يجب أن تكون 4 أحرف على الأقل"
        }));
    }

    let data_dir = state.data_dir.clone();
    let out_dir = req
        .output_dir
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| backups_dir(&state));
    let _ = fs::create_dir_all(&out_dir);
    let password = req.password;

    let res = tokio::task::spawn_blocking(move || -> Result<serde_json::Value, String> {
        let mut bundle: BTreeMap<String, String> = BTreeMap::new();
        for entry in WalkDir::new(&data_dir).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            if let Ok(rel) = p.strip_prefix(&data_dir) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                if rel_str.starts_with(".migrated") {
                    continue;
                }
                if let Ok(bytes) = fs::read(p) {
                    // Cap single file in backup bundle at 50 MB to keep backup fast
                    if bytes.len() <= 50 * 1024 * 1024 {
                        bundle.insert(rel_str, B64.encode(bytes));
                    }
                }
            }
        }
        let file_count = bundle.len();
        let raw_json = serde_json::to_vec(&bundle).map_err(|e| e.to_string())?;

        let mut salt = [0u8; 16];
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut salt);
        rand::thread_rng().fill_bytes(&mut nonce_bytes);

        let key = derive_key(&password, &salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
        let ct = cipher
            .encrypt(Nonce::from_slice(&nonce_bytes), raw_json.as_ref())
            .map_err(|e| format!("فشل التشفير: {e}"))?;

        let now = Local::now();
        let env = BackupEnvelope {
            magic: MAGIC.to_string(),
            created_at: now.format("%Y-%m-%d %H:%M:%S").to_string(),
            salt_b64: B64.encode(salt),
            nonce_b64: B64.encode(nonce_bytes),
            cipher_b64: B64.encode(ct),
            file_count,
        };
        let fname = format!("BaytakHub-Backup-{}.bhbak", now.format("%Y%m%d-%H%M%S"));
        let dest = out_dir.join(&fname);
        let env_json = serde_json::to_vec(&env).map_err(|e| e.to_string())?;
        let total_sz = env_json.len() as u64;
        fs::write(&dest, env_json).map_err(|e| e.to_string())?;

        Ok(serde_json::json!({
            "ok": true,
            "name": fname,
            "path": dest.to_string_lossy(),
            "file_count": file_count,
            "size_human": format_bytes(total_sz)
        }))
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));

    match res {
        Ok(v) => Json(v),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn restore_backup(
    State(state): State<AppState>,
    Json(req): Json<RestoreBackupReq>,
) -> Json<serde_json::Value> {
    let bp = PathBuf::from(req.backup_path.trim().trim_matches('"'));
    if !bp.exists() || !bp.is_file() {
        return Json(serde_json::json!({ "ok": false, "error": "ملف النسخة الاحتياطية غير موجود" }));
    }
    let data_dir = state.data_dir.clone();
    let password = req.password;

    let res = tokio::task::spawn_blocking(move || -> Result<usize, String> {
        let content = fs::read(&bp).map_err(|e| e.to_string())?;
        let env: BackupEnvelope =
            serde_json::from_slice(&content).map_err(|_| "ملف النسخة الاحتياطية غير صالح".to_string())?;
        if env.magic != MAGIC {
            return Err("تنسيق النسخة الاحتياطية غير معروف".to_string());
        }
        let salt = B64.decode(&env.salt_b64).map_err(|e| e.to_string())?;
        let nonce_bytes = B64.decode(&env.nonce_b64).map_err(|e| e.to_string())?;
        let ct = B64.decode(&env.cipher_b64).map_err(|e| e.to_string())?;
        let key = derive_key(&password, &salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
        let pt = cipher
            .decrypt(Nonce::from_slice(&nonce_bytes), ct.as_ref())
            .map_err(|_| "كلمة السر غير صحيحة أو الملف تالف".to_string())?;
        let bundle: BTreeMap<String, String> =
            serde_json::from_slice(&pt).map_err(|e| e.to_string())?;

        let mut restored = 0usize;
        for (rel, b64) in bundle {
            if rel.contains("..") || rel.starts_with('/') {
                continue;
            }
            let target = data_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(bytes) = B64.decode(&b64) {
                if fs::write(&target, bytes).is_ok() {
                    restored += 1;
                }
            }
        }
        Ok(restored)
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));

    match res {
        Ok(n) => Json(serde_json::json!({ "ok": true, "restored_files": n })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn open_backups_folder(State(state): State<AppState>) -> Json<serde_json::Value> {
    let dir = backups_dir(&state);
    let _ = open_path_or_url(&dir.to_string_lossy());
    Json(serde_json::json!({ "ok": true }))
}

fn clean_older_in(dir: &Path, max_age: Duration) -> (usize, u64) {
    let now = SystemTime::now();
    let mut removed = 0usize;
    let mut freed = 0u64;
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0);
    };
    for entry in rd.filter_map(|e| e.ok()) {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        if let Ok(meta) = fs::metadata(&p) {
            if let Ok(mod_t) = meta.modified() {
                if let Ok(age) = now.duration_since(mod_t) {
                    if age >= max_age {
                        let sz = meta.len();
                        if fs::remove_file(&p).is_ok() {
                            removed += 1;
                            freed += sz;
                        }
                    }
                }
            }
        }
    }
    (removed, freed)
}

pub async fn cleanup_old_media(
    State(state): State<AppState>,
    Json(req): Json<CleanupReq>,
) -> Json<serde_json::Value> {
    let days = req.days.max(0);
    let max_age = Duration::from_secs(days * 86_400);
    let target = req.target.unwrap_or_else(|| "all".to_string());
    let mut total_removed = 0usize;
    let mut total_freed = 0u64;

    if target == "all" || target == "airdrop" {
        let (r, f) = clean_older_in(&state.data_dir.join("airdrop"), max_age);
        total_removed += r;
        total_freed += f;
    }
    if target == "all" || target == "intercom" {
        let (r, f) = clean_older_in(&state.data_dir.join("intercom"), max_age);
        total_removed += r;
        total_freed += f;
    }

    Json(serde_json::json!({
        "ok": true,
        "removed": total_removed,
        "freed_human": format_bytes(total_freed)
    }))
}

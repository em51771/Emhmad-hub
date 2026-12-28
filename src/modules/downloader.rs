use axum::{extract::State, Json};
use chrono::Local;
use futures_util::StreamExt;
use reqwest::header::RANGE;
use serde::{Deserialize, Serialize};
use std::io::SeekFrom;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{format_bytes, sanitize_filename};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadTask {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub save_path: String,
    pub threads: usize,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub progress: f64,
    pub status: String,
    pub total_human: String,
    pub downloaded_human: String,
    pub started_at: String,
}

#[derive(Debug, Deserialize)]
pub struct StartDownloadReq {
    pub url: String,
    pub filename: Option<String>,
    pub threads: Option<usize>,
}

pub async fn list_downloads(State(state): State<AppState>) -> Json<Vec<DownloadTask>> {
    let mut list: Vec<DownloadTask> = state.downloads.lock().unwrap().values().cloned().collect();
    list.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    Json(list)
}

pub async fn start_download(
    State(state): State<AppState>,
    Json(req): Json<StartDownloadReq>,
) -> Json<serde_json::Value> {
    let url = req.url.trim().to_string();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Json(serde_json::json!({ "ok": false, "error": "أدخل رابط HTTP/HTTPS صحيح" }));
    }
    let threads = req.threads.unwrap_or(4).clamp(1, 16);
    let inferred = url
        .split('?')
        .next()
        .unwrap_or("download.bin")
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("download.bin")
        .to_string();
    let filename = sanitize_filename(
        req.filename
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&inferred),
    );
    let save_dir = state.data_dir.join("downloads");
    let _ = std::fs::create_dir_all(&save_dir);
    let save_path = save_dir.join(&filename);

    let id = Uuid::new_v4().to_string();
    let task = DownloadTask {
        id: id.clone(),
        url: url.clone(),
        filename: filename.clone(),
        save_path: save_path.to_string_lossy().to_string(),
        threads,
        total_bytes: 0,
        downloaded_bytes: 0,
        progress: 0.0,
        status: "جاري الفحص...".to_string(),
        total_human: "...".to_string(),
        downloaded_human: "0 B".to_string(),
        started_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };
    state.downloads.lock().unwrap().insert(id.clone(), task.clone());

    let st = state.clone();
    let tid = id.clone();
    tokio::spawn(async move {
        let client = reqwest::Client::new();
        let head = client.head(&url).send().await;
        let (total_len, accepts_range) = if let Ok(resp) = head {
            let len = resp.content_length().unwrap_or(0);
            let ar = resp
                .headers()
                .get("accept-ranges")
                .and_then(|v| v.to_str().ok())
                .map(|v| v.contains("bytes"))
                .unwrap_or(false);
            (len, ar)
        } else {
            (0, false)
        };

        {
            if let Some(t) = st.downloads.lock().unwrap().get_mut(&tid) {
                t.total_bytes = total_len;
                t.total_human = if total_len > 0 {
                    format_bytes(total_len)
                } else {
                    "غير معروف".to_string()
                };
                t.status = if accepts_range && total_len > 256 * 1024 && threads > 1 {
                    format!("تحميل متعدد ({threads} خيوط)...")
                } else {
                    "جاري التحميل...".to_string()
                };
            }
        }

        let downloaded = Arc::new(AtomicU64::new(0));
        let ok = if accepts_range && total_len > 256 * 1024 && threads > 1 {
            // Pre-allocate file
            if let Ok(f) = File::create(&save_path).await {
                let _ = f.set_len(total_len).await;
            }
            let chunk_size = (total_len + threads as u64 - 1) / threads as u64;
            let mut handles = Vec::new();
            for i in 0..threads {
                let start = i as u64 * chunk_size;
                if start >= total_len {
                    break;
                }
                let end = (start + chunk_size - 1).min(total_len - 1);
                let c = client.clone();
                let u = url.clone();
                let p = save_path.clone();
                let dl = downloaded.clone();
                let st2 = st.clone();
                let tid2 = tid.clone();
                handles.push(tokio::spawn(async move {
                    let resp = c
                        .get(&u)
                        .header(RANGE, format!("bytes={start}-{end}"))
                        .send()
                        .await
                        .ok()?;
                    let mut f = OpenOptions::new().write(true).open(&p).await.ok()?;
                    f.seek(SeekFrom::Start(start)).await.ok()?;
                    let mut stream = resp.bytes_stream();
                    while let Some(chunk) = stream.next().await {
                        let bytes = chunk.ok()?;
                        f.write_all(&bytes).await.ok()?;
                        let cur = dl.fetch_add(bytes.len() as u64, Ordering::Relaxed) + bytes.len() as u64;
                        if let Some(t) = st2.downloads.lock().unwrap().get_mut(&tid2) {
                            t.downloaded_bytes = cur;
                            t.downloaded_human = format_bytes(cur);
                            if t.total_bytes > 0 {
                                t.progress = (cur as f64 / t.total_bytes as f64 * 100.0).min(100.0);
                            }
                        }
                    }
                    let _ = f.flush().await;
                    Some(())
                }));
            }
            let mut all_ok = true;
            for h in handles {
                if h.await.ok().flatten().is_none() {
                    all_ok = false;
                }
            }
            all_ok
        } else {
            // Single stream fallback
            let mut success = false;
            if let Ok(resp) = client.get(&url).send().await {
                if let Ok(mut f) = File::create(&save_path).await {
                    let mut stream = resp.bytes_stream();
                    success = true;
                    while let Some(chunk) = stream.next().await {
                        if let Ok(bytes) = chunk {
                            if f.write_all(&bytes).await.is_err() {
                                success = false;
                                break;
                            }
                            let cur = downloaded.fetch_add(bytes.len() as u64, Ordering::Relaxed) + bytes.len() as u64;
                            if let Some(t) = st.downloads.lock().unwrap().get_mut(&tid) {
                                t.downloaded_bytes = cur;
                                t.downloaded_human = format_bytes(cur);
                                if t.total_bytes > 0 {
                                    t.progress = (cur as f64 / t.total_bytes as f64 * 100.0).min(100.0);
                                }
                            }
                        } else {
                            success = false;
                            break;
                        }
                    }
                    let _ = f.flush().await;
                }
            }
            success
        };

        if let Some(t) = st.downloads.lock().unwrap().get_mut(&tid) {
            if ok {
                t.progress = 100.0;
                t.status = "مكتمل ✅".to_string();
            } else {
                t.status = "فشل التحميل ❌".to_string();
            }
        }
    });

    Json(serde_json::json!({ "ok": true, "task": task }))
}

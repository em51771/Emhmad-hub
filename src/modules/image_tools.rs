use axum::{
    extract::{Multipart, State},
    Json,
};
use image::ImageFormat;
use serde::Serialize;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

use crate::state::AppState;
use crate::utils::{format_bytes, open_path_or_url, sanitize_filename};

#[derive(Debug, Serialize)]
pub struct ImageResult {
    pub original_name: String,
    pub output_name: String,
    pub original_bytes: u64,
    pub output_bytes: u64,
    pub original_human: String,
    pub output_human: String,
    pub saved_percent: f64,
}

fn out_dir(state: &AppState) -> PathBuf {
    let d = state.data_dir.join("images_out");
    let _ = fs::create_dir_all(&d);
    d
}

pub async fn process_batch(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<serde_json::Value> {
    let mut format = "jpg".to_string(); // "jpg" | "png" | "webp"
    let mut quality: u8 = 75;
    let mut max_width: u32 = 0; // 0 = keep original width
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "format" => {
                if let Ok(t) = field.text().await {
                    let v = t.trim().to_lowercase();
                    if ["jpg", "jpeg", "png", "webp"].contains(&v.as_str()) {
                        format = if v == "jpeg" { "jpg".to_string() } else { v };
                    }
                }
            }
            "quality" => {
                if let Ok(t) = field.text().await {
                    if let Ok(q) = t.trim().parse::<u8>() {
                        quality = q.clamp(10, 100);
                    }
                }
            }
            "max_width" => {
                if let Ok(t) = field.text().await {
                    if let Ok(w) = t.trim().parse::<u32>() {
                        max_width = w;
                    }
                }
            }
            "files" | "file" => {
                let fname = field.file_name().unwrap_or("image.png").to_string();
                if let Ok(bytes) = field.bytes().await {
                    inputs.push((fname, bytes.to_vec()));
                }
            }
            _ => {}
        }
    }

    if inputs.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "لم يتم رفع أي صور" }));
    }

    let dir = out_dir(&state);
    let dir_str = dir.to_string_lossy().to_string();

    let results = tokio::task::spawn_blocking(move || {
        let mut out_list: Vec<ImageResult> = Vec::new();
        let mut total_in = 0u64;
        let mut total_out = 0u64;

        for (orig_name, bytes) in inputs {
            let orig_sz = bytes.len() as u64;
            let Ok(mut img) = image::load_from_memory(&bytes) else {
                continue;
            };
            if max_width > 0 && img.width() > max_width {
                let new_h = ((img.height() as f64) * (max_width as f64 / img.width() as f64)) as u32;
                img = img.resize(max_width, new_h.max(1), image::imageops::FilterType::Lanczos3);
            }

            let stem = std::path::Path::new(&orig_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("image");
            let out_name = sanitize_filename(&format!("{stem}.{format}"));
            let dest = dir.join(&out_name);

            // Re-encoding strips all EXIF / GPS metadata for privacy!
            let mut buf = Vec::new();
            let encoded_ok = match format.as_str() {
                "jpg" => {
                    let rgb = img.to_rgb8();
                    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
                    enc.encode_image(&rgb).is_ok()
                }
                "png" => {
                    let mut cur = Cursor::new(&mut buf);
                    img.write_to(&mut cur, ImageFormat::Png).is_ok()
                }
                "webp" => {
                    let mut cur = Cursor::new(&mut buf);
                    img.write_to(&mut cur, ImageFormat::WebP).is_ok()
                }
                _ => false,
            };

            if encoded_ok && fs::write(&dest, &buf).is_ok() {
                let out_sz = buf.len() as u64;
                total_in += orig_sz;
                total_out += out_sz;
                let saved_pct = if orig_sz > 0 {
                    ((orig_sz as f64 - out_sz as f64) / orig_sz as f64 * 100.0).max(-999.0)
                } else {
                    0.0
                };
                out_list.push(ImageResult {
                    original_name: orig_name,
                    output_name: out_name,
                    original_bytes: orig_sz,
                    output_bytes: out_sz,
                    original_human: format_bytes(orig_sz),
                    output_human: format_bytes(out_sz),
                    saved_percent: saved_pct,
                });
            }
        }
        (out_list, total_in, total_out)
    })
    .await
    .unwrap_or_default();

    let (items, total_in, total_out) = results;
    let total_saved_pct = if total_in > 0 {
        ((total_in as f64 - total_out as f64) / total_in as f64 * 100.0).max(0.0)
    } else {
        0.0
    };

    Json(serde_json::json!({
        "ok": true,
        "count": items.len(),
        "output_dir": dir_str,
        "total_in_human": format_bytes(total_in),
        "total_out_human": format_bytes(total_out),
        "total_saved_percent": total_saved_pct,
        "exif_stripped": true,
        "items": items
    }))
}

pub async fn open_output_folder(State(state): State<AppState>) -> Json<serde_json::Value> {
    let dir = out_dir(&state);
    let _ = open_path_or_url(&dir.to_string_lossy());
    Json(serde_json::json!({ "ok": true }))
}

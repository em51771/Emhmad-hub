use axum::{
    body::Body,
    extract::Query,
    http::{header, StatusCode},
    response::Response,
    Json,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct StreamQuery {
    pub q: Option<String>, // "fast" | "balanced" | "high"
}
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Deserialize)]
pub struct ActionReq {
    pub action: String,
    pub minutes: Option<u32>,
}

// ===== Pure Native Win32 FFI (Zero PowerShell, Zero CMD flashing, Blazing Fast) =====
#[cfg(target_os = "windows")]
#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct WinPoint {
    x: i32,
    y: i32,
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn GetDC(hwnd: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn ReleaseDC(hwnd: *mut core::ffi::c_void, hdc: *mut core::ffi::c_void) -> i32;
    fn keybd_event(b_vk: u8, b_scan: u8, dw_flags: u32, dw_extra_info: usize);
    fn mouse_event(dw_flags: u32, dx: u32, dy: u32, dw_data: i32, dw_extra_info: usize);
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn GetCursorPos(lp_point: *mut WinPoint) -> i32;
    fn LockWorkStation() -> i32;
    fn SendInput(c_inputs: u32, p_inputs: *const WinInput, cb_size: i32) -> u32;
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Copy, Clone)]
struct KeyboardInput {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Copy, Clone)]
union InputUnion {
    ki: KeyboardInput,
    _pad: [u64; 4], // Ensures exact Win32 INPUT union size on x86_64
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Copy, Clone)]
struct WinInput {
    r#type: u32,
    u: InputUnion,
}

#[derive(Debug, Deserialize)]
pub struct MouseReq {
    pub kind: String, // "click" | "double_click" | "right_click" | "move" | "scroll"
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub delta: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct KeyboardReq {
    pub text: Option<String>,
    pub key: Option<String>,
}

#[cfg(target_os = "windows")]
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn DeleteDC(hdc: *mut core::ffi::c_void) -> i32;
    fn CreateCompatibleBitmap(
        hdc: *mut core::ffi::c_void,
        cx: i32,
        cy: i32,
    ) -> *mut core::ffi::c_void;
    fn SelectObject(
        hdc: *mut core::ffi::c_void,
        h: *mut core::ffi::c_void,
    ) -> *mut core::ffi::c_void;
    fn DeleteObject(ho: *mut core::ffi::c_void) -> i32;
    fn BitBlt(
        hdc: *mut core::ffi::c_void,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: *mut core::ffi::c_void,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
    fn GetDIBits(
        hdc: *mut core::ffi::c_void,
        hbm: *mut core::ffi::c_void,
        start: u32,
        c_lines: u32,
        lpv_bits: *mut u8,
        lpbmi: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
}

#[cfg(target_os = "windows")]
fn press_vk(vk: u8) {
    unsafe {
        keybd_event(vk, 0, 0, 0);
        keybd_event(vk, 0, 2, 0);
    }
}

#[cfg(target_os = "windows")]
fn capture_rgb_image() -> Option<image::RgbImage> {
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const SRCCOPY: u32 = 0x00CC_0020;
    const BI_RGB: u32 = 0;
    const DIB_RGB_COLORS: u32 = 0;

    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return None;
        }
        let hdc_screen = GetDC(core::ptr::null_mut());
        if hdc_screen.is_null() {
            return None;
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let hbm = CreateCompatibleBitmap(hdc_screen, w, h);
        let old = SelectObject(hdc_mem, hbm);

        BitBlt(hdc_mem, 0, 0, w, h, hdc_screen, 0, 0, SRCCOPY);

        let mut bi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: core::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: w,
                bi_height: -h, // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };

        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let lines = GetDIBits(
            hdc_mem,
            hbm,
            0,
            h as u32,
            bgra.as_mut_ptr(),
            &mut bi,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, old);
        DeleteObject(hbm);
        DeleteDC(hdc_mem);
        ReleaseDC(core::ptr::null_mut(), hdc_screen);

        if lines == 0 {
            return None;
        }

        // Convert BGRA -> RGB
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for px in bgra.chunks_exact(4) {
            rgb.push(px[2]); // R
            rgb.push(px[1]); // G
            rgb.push(px[0]); // B
        }
        let mut img = image::RgbImage::from_raw(w as u32, h as u32, rgb)?;

        // Draw crisp glowing mouse cursor overlay at real Win32 cursor position
        let mut pt = WinPoint { x: -1, y: -1 };
        if GetCursorPos(&mut pt) != 0 && pt.x >= 0 && pt.y >= 0 && pt.x < w && pt.y < h {
            let cx = pt.x;
            let cy = pt.y;
            for dy in -10i32..=10i32 {
                for dx in -10i32..=10i32 {
                    let px = cx + dx;
                    let py = cy + dy;
                    if px < 0 || py < 0 || px >= w || py >= h {
                        continue;
                    }
                    let d2 = dx * dx + dy * dy;
                    if d2 <= 25 {
                        img.put_pixel(px as u32, py as u32, image::Rgb([56, 189, 248]));
                    } else if d2 <= 64 {
                        img.put_pixel(px as u32, py as u32, image::Rgb([255, 255, 255]));
                    }
                }
            }
        }
        Some(img)
    }
}

#[cfg(target_os = "windows")]
fn capture_jpeg_bytes(max_width: u32, quality: u8) -> Option<Vec<u8>> {
    let img = capture_rgb_image()?;
    let target = if img.width() > max_width {
        let new_h = ((img.height() as f64) * (max_width as f64 / img.width() as f64)) as u32;
        image::imageops::resize(&img, max_width, new_h, image::imageops::FilterType::Nearest)
    } else {
        img
    };
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    enc.encode_image(&target).ok()?;
    Some(out)
}

#[cfg(target_os = "windows")]
fn capture_png_bytes() -> Option<Vec<u8>> {
    let img = capture_rgb_image()?;
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

pub async fn execute_action(Json(req): Json<ActionReq>) -> Json<serde_json::Value> {
    #[cfg(target_os = "windows")]
    {
        let res: Result<(), String> = match req.action.as_str() {
            "vol_up" => {
                press_vk(0xAF);
                Ok(())
            }
            "vol_down" => {
                press_vk(0xAE);
                Ok(())
            }
            "vol_mute" => {
                press_vk(0xAD);
                Ok(())
            }
            "media_play_pause" => {
                press_vk(0xB3);
                Ok(())
            }
            "media_next" => {
                press_vk(0xB0);
                Ok(())
            }
            "media_prev" => {
                press_vk(0xB1);
                Ok(())
            }
            "lock" => {
                unsafe {
                    LockWorkStation();
                }
                Ok(())
            }
            "shutdown_timer" => {
                let mins = req.minutes.unwrap_or(30).clamp(1, 720);
                let secs = mins * 60;
                Command::new("shutdown")
                    .args(["/s", "/t", &secs.to_string()])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            }
            "shutdown_cancel" => Command::new("shutdown")
                .args(["/a"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string()),
            _ => Err("أمر غير معروف".to_string()),
        };
        match res {
            Ok(_) => Json(serde_json::json!({ "ok": true, "action": req.action })),
            Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = req;
        Json(serde_json::json!({ "ok": false, "error": "مدعوم على ويندوز فقط" }))
    }
}

pub async fn screenshot_png() -> Response {
    #[cfg(target_os = "windows")]
    let out = tokio::task::spawn_blocking(capture_png_bytes)
        .await
        .ok()
        .flatten();
    #[cfg(not(target_os = "windows"))]
    let out: Option<Vec<u8>> = None;

    if let Some(bytes) = out {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/png")
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from(bytes))
            .unwrap();
    }
    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(Body::from("Screenshot failed"))
        .unwrap()
}

/// Pure native Rust MJPEG live screen stream (zero PowerShell, zero cmd flashing).
pub async fn live_stream(Query(query): Query<StreamQuery>) -> Response {
    let (max_w, quality, sleep_ms) = match query.q.as_deref().unwrap_or("balanced") {
        "fast" => (640u32, 42u8, 65u64),
        "high" => (1280u32, 78u8, 120u64),
        _ => (960u32, 60u8, 90u64),
    };
    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Vec<u8>, std::io::Error>>(2);

    #[cfg(target_os = "windows")]
    std::thread::spawn(move || {
        loop {
            if tx.is_closed() {
                break;
            }
            if let Some(jpeg) = capture_jpeg_bytes(max_w, quality) {
                let mut chunk = Vec::with_capacity(jpeg.len() + 128);
                let hdr = format!(
                    "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                    jpeg.len()
                );
                chunk.extend_from_slice(hdr.as_bytes());
                chunk.extend_from_slice(&jpeg);
                chunk.extend_from_slice(b"\r\n");
                if tx.blocking_send(Ok(chunk)).is_err() {
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
        }
    });

    #[cfg(not(target_os = "windows"))]
    drop(tx);

    let body_stream = futures_util::stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|item| (item, rx))
    });

    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "multipart/x-mixed-replace; boundary=frame",
        )
        .header(header::CACHE_CONTROL, "no-store, no-cache, must-revalidate")
        .body(Body::from_stream(body_stream))
        .unwrap()
}

pub async fn mouse_action(Json(req): Json<MouseReq>) -> Json<serde_json::Value> {
    #[cfg(target_os = "windows")]
    {
        const SM_CXSCREEN: i32 = 0;
        const SM_CYSCREEN: i32 = 1;
        const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
        const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
        const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
        const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
        const MOUSEEVENTF_WHEEL: u32 = 0x0800;

        unsafe {
            if let (Some(nx), Some(ny)) = (req.x, req.y) {
                let sw = GetSystemMetrics(SM_CXSCREEN).max(1) as f64;
                let sh = GetSystemMetrics(SM_CYSCREEN).max(1) as f64;
                let px = (nx.clamp(0.0, 1.0) * (sw - 1.0)) as i32;
                let py = (ny.clamp(0.0, 1.0) * (sh - 1.0)) as i32;
                SetCursorPos(px, py);
            }
            match req.kind.as_str() {
                "move" => {}
                "click" => {
                    mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
                    mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
                }
                "double_click" => {
                    for _ in 0..2 {
                        mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
                        mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
                    }
                }
                "right_click" => {
                    mouse_event(MOUSEEVENTF_RIGHTDOWN, 0, 0, 0, 0);
                    mouse_event(MOUSEEVENTF_RIGHTUP, 0, 0, 0, 0);
                }
                "scroll" => {
                    let d = req.delta.unwrap_or(-120);
                    mouse_event(MOUSEEVENTF_WHEEL, 0, 0, d, 0);
                }
                _ => return Json(serde_json::json!({ "ok": false, "error": "أمر ماوس غير معروف" })),
            }
        }
        Json(serde_json::json!({ "ok": true }))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = req;
        Json(serde_json::json!({ "ok": false, "error": "ويندوز فقط" }))
    }
}

#[cfg(target_os = "windows")]
fn send_unicode_text(text: &str) {
    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_UNICODE: u32 = 0x0004;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    let mut inputs = Vec::new();
    for ch in text.encode_utf16() {
        inputs.push(WinInput {
            r#type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeyboardInput {
                    w_vk: 0,
                    w_scan: ch,
                    dw_flags: KEYEVENTF_UNICODE,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        });
        inputs.push(WinInput {
            r#type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeyboardInput {
                    w_vk: 0,
                    w_scan: ch,
                    dw_flags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        });
    }
    if !inputs.is_empty() {
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                core::mem::size_of::<WinInput>() as i32,
            );
        }
    }
}

pub async fn keyboard_action(Json(req): Json<KeyboardReq>) -> Json<serde_json::Value> {
    #[cfg(target_os = "windows")]
    {
        if let Some(text) = req.text {
            if !text.is_empty() {
                send_unicode_text(&text);
            }
        }
        if let Some(key) = req.key {
            match key.as_str() {
                "enter" => press_vk(0x0D),
                "backspace" => press_vk(0x08),
                "tab" => press_vk(0x09),
                "esc" => press_vk(0x1B),
                "space" => press_vk(0x20),
                "left" => press_vk(0x25),
                "up" => press_vk(0x26),
                "right" => press_vk(0x27),
                "down" => press_vk(0x28),
                "ctrl_c" => unsafe {
                    keybd_event(0x11, 0, 0, 0);
                    keybd_event(0x43, 0, 0, 0);
                    keybd_event(0x43, 0, 2, 0);
                    keybd_event(0x11, 0, 2, 0);
                },
                "ctrl_v" => unsafe {
                    keybd_event(0x11, 0, 0, 0);
                    keybd_event(0x56, 0, 0, 0);
                    keybd_event(0x56, 0, 2, 0);
                    keybd_event(0x11, 0, 2, 0);
                },
                "alt_tab" => unsafe {
                    keybd_event(0x12, 0, 0, 0);
                    keybd_event(0x09, 0, 0, 0);
                    keybd_event(0x09, 0, 2, 0);
                    keybd_event(0x12, 0, 2, 0);
                },
                _ => {}
            }
        }
        Json(serde_json::json!({ "ok": true }))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = req;
        Json(serde_json::json!({ "ok": false, "error": "ويندوز فقط" }))
    }
}

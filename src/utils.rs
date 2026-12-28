use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
    if !path.exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}

pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(val) = serde_json::from_str::<T>(&content) {
            return val;
        }
    }
    T::default()
}

pub fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        ensure_dir(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(path, data).map_err(|e| e.to_string())
}

pub fn get_local_ip() -> String {
    local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

pub fn send_windows_notification(title: &str, body: &str) {
    let safe_title = title.replace('\'', "''").replace('"', "");
    let safe_body = body.replace('\'', "''").replace('"', "");
    #[cfg(target_os = "windows")]
    {
        let script = format!(
            r#"Add-Type -AssemblyName System.Windows.Forms;
Add-Type -AssemblyName System.Drawing;
$notify = New-Object System.Windows.Forms.NotifyIcon;
$notify.Icon = [System.Drawing.SystemIcons]::Information;
$notify.BalloonTipTitle = '{safe_title}';
$notify.BalloonTipText = '{safe_body}';
$notify.Visible = $true;
$notify.ShowBalloonTip(6000);
Start-Sleep -Seconds 6;
$notify.Dispose();"#
        );
        let mut cmd = std::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let _ = cmd.spawn();
    }
}

pub fn open_path_or_url(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()
            .map_err(|e| format!("فشل الفتح: {e}"))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = target;
        Err("غير مدعوم على هذا النظام".to_string())
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let invalid = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    let cleaned: String = name
        .chars()
        .map(|c| if invalid.contains(&c) { '_' } else { c })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "file".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn data_root() -> PathBuf {
    let dir = if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("MhammadHub").join("data")
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("data")
    };
    let _ = ensure_dir(&dir);

    // One-time safe migration from legacy ./data next to executable if new AppData dir is empty
    let legacy = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("data");
    if legacy != dir && legacy.exists() {
        let marker = dir.join(".migrated_v4");
        if !marker.exists() {
            copy_dir_if_missing(&legacy, &dir);
            let _ = fs::write(&marker, "ok");
        }
    }

    let _ = ensure_dir(&dir.join("notes"));
    let _ = ensure_dir(&dir.join("pdfs"));
    let _ = ensure_dir(&dir.join("downloads"));
    let _ = ensure_dir(&dir.join("received"));
    let _ = ensure_dir(&dir.join("airdrop"));
    let _ = ensure_dir(&dir.join("intercom"));
    let _ = ensure_dir(&dir.join("images_out"));
    dir
}

fn copy_dir_if_missing(src: &Path, dst: &Path) {
    let Ok(rd) = fs::read_dir(src) else {
        return;
    };
    for entry in rd.filter_map(|e| e.ok()) {
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            let _ = ensure_dir(&target);
            copy_dir_if_missing(&p, &target);
        } else if !target.exists() {
            let _ = fs::copy(&p, &target);
        }
    }
}

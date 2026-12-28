use axum::Json;
use serde::{Deserialize, Serialize};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Serialize)]
pub struct LanDevice {
    pub ip: String,
    pub mac: String,
    pub kind: String,
}

#[derive(Debug, Serialize)]
pub struct PingResult {
    pub host: String,
    pub label: String,
    pub avg_ms: Option<u32>,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct PingReq {
    pub host: Option<String>,
}

fn hidden_cmd(prog: &str) -> Command {
    let mut cmd = Command::new(prog);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub async fn scan_lan_devices() -> Json<serde_json::Value> {
    let devices = tokio::task::spawn_blocking(|| {
        let mut list: Vec<LanDevice> = Vec::new();
        #[cfg(target_os = "windows")]
        {
            if let Ok(out) = hidden_cmd("arp").args(["-a"]).output() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        let ip = parts[0];
                        let mac = parts[1];
                        let kind = parts[2];
                        if ip.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                            && mac.contains('-')
                            && mac != "ff-ff-ff-ff-ff-ff"
                            && !ip.starts_with("224.")
                            && !ip.starts_with("239.")
                            && !ip.ends_with(".255")
                        {
                            list.push(LanDevice {
                                ip: ip.to_string(),
                                mac: mac.to_uppercase(),
                                kind: kind.to_string(),
                            });
                        }
                    }
                }
            }
        }
        list
    })
    .await
    .unwrap_or_default();

    Json(serde_json::json!({
        "ok": true,
        "count": devices.len(),
        "devices": devices
    }))
}

fn run_ping(host: &str) -> Option<u32> {
    let out = hidden_cmd("ping").args(["-n", "2", "-w", "1000", host]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    // Support both English ("Average = 12ms") and numeric ms extraction
    for line in text.lines() {
        let lower = line.to_lowercase();
        if lower.contains("average") || lower.contains("المتوسط") {
            if let Some(after_eq) = line.rsplit('=').next() {
                let digits: String = after_eq.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(ms) = digits.parse::<u32>() {
                    return Some(ms);
                }
            }
        }
    }
    // Fallback: parse first "time=XXms" or "time<1ms"
    for token in text.split_whitespace() {
        let lower = token.to_lowercase();
        if lower.starts_with("time=") || lower.starts_with("time<") {
            let digits: String = token.chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(ms) = digits.parse::<u32>() {
                return Some(ms.max(1));
            }
        }
    }
    None
}

pub async fn ping_hosts(Json(req): Json<PingReq>) -> Json<serde_json::Value> {
    let custom = req.host.unwrap_or_default().trim().to_string();
    let res = tokio::task::spawn_blocking(move || {
        let mut targets = vec![
            ("1.1.1.1".to_string(), "Cloudflare DNS".to_string()),
            ("8.8.8.8".to_string(), "Google DNS".to_string()),
            ("github.com".to_string(), "GitHub".to_string()),
        ];
        if !custom.is_empty() {
            targets.insert(0, (custom.clone(), "مخصص".to_string()));
        }
        let mut results = Vec::new();
        for (host, label) in targets {
            let avg = run_ping(&host);
            let status = match avg {
                Some(ms) if ms < 40 => "ممتاز 🟢".to_string(),
                Some(ms) if ms < 100 => "جيد 🟡".to_string(),
                Some(_) => "بطيء 🟠".to_string(),
                None => "لا يستجيب 🔴".to_string(),
            };
            results.push(PingResult {
                host,
                label,
                avg_ms: avg,
                status,
            });
        }
        results
    })
    .await
    .unwrap_or_default();

    Json(serde_json::json!({ "ok": true, "results": res }))
}

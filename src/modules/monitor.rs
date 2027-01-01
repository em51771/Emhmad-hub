use axum::{extract::State, Json};
use chrono::Local;
use serde::Serialize;
use sysinfo::Disks;

use crate::state::{AppState, PerfSnapshot};

#[derive(Debug, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub memory_mb: f64,
}

#[derive(Debug, Serialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub total_gb: f64,
    pub used_gb: f64,
    pub percent: f64,
}

#[derive(Debug, Serialize)]
pub struct GpuInfo {
    pub name: String,
    pub utilization: Option<f32>,
    pub memory_used_mb: Option<f64>,
    pub memory_total_mb: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct SystemMetrics {
    pub cpu_usage: f32,
    pub cpu_cores: usize,
    pub cpu_name: String,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: f64,
    pub net_rx_bytes: u64,
    pub net_tx_bytes: u64,
    pub gpu: GpuInfo,
    pub disks: Vec<DiskInfo>,
    pub top_processes: Vec<ProcessInfo>,
    pub uptime_secs: u64,
}

fn query_gpu() -> GpuInfo {
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = std::process::Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,utilization.gpu,memory.used,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = s.lines().next() {
                    let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();
                    if parts.len() >= 4 {
                        return GpuInfo {
                            name: parts[0].to_string(),
                            utilization: parts[1].parse().ok(),
                            memory_used_mb: parts[2].parse().ok(),
                            memory_total_mb: parts[3].parse().ok(),
                        };
                    }
                }
            }
        }
    }
    GpuInfo {
        name: "GPU (عام / مدمج)".to_string(),
        utilization: None,
        memory_used_mb: None,
        memory_total_mb: None,
    }
}

pub async fn get_metrics(State(state): State<AppState>) -> Json<SystemMetrics> {
    let gpu = tokio::task::spawn_blocking(query_gpu)
        .await
        .unwrap_or(GpuInfo {
            name: "غير متاح".to_string(),
            utilization: None,
            memory_used_mb: None,
            memory_total_mb: None,
        });

    let mut sys = state.sys.lock().unwrap();
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All);

    let cpu_usage = sys.global_cpu_usage();
    let cpu_cores = sys.cpus().len();
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_default();

    let total_ram = sys.total_memory() as f64 / 1_073_741_824.0;
    let used_ram = sys.used_memory() as f64 / 1_073_741_824.0;
    let ram_percent = if total_ram > 0.0 {
        (used_ram / total_ram) * 100.0
    } else {
        0.0
    };

    let mut procs: Vec<ProcessInfo> = sys
        .processes()
        .values()
        .map(|p| ProcessInfo {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu: p.cpu_usage(),
            memory_mb: p.memory() as f64 / 1_048_576.0,
        })
        .collect();
    procs.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
    procs.truncate(12);
    drop(sys);

    let mut networks = state.networks.lock().unwrap();
    networks.refresh();
    let mut net_rx_bytes = 0u64;
    let mut net_tx_bytes = 0u64;
    for (_name, data) in networks.iter() {
        net_rx_bytes += data.received();
        net_tx_bytes += data.transmitted();
    }
    drop(networks);

    let disks_list = Disks::new_with_refreshed_list();
    let disks: Vec<DiskInfo> = disks_list
        .iter()
        .map(|d| {
            let total = d.total_space() as f64 / 1_073_741_824.0;
            let avail = d.available_space() as f64 / 1_073_741_824.0;
            let used = (total - avail).max(0.0);
            let percent = if total > 0.0 { (used / total) * 100.0 } else { 0.0 };
            DiskInfo {
                name: d.name().to_string_lossy().to_string(),
                mount: d.mount_point().to_string_lossy().to_string(),
                total_gb: total,
                used_gb: used,
                percent,
            }
        })
        .collect();

    Json(SystemMetrics {
        cpu_usage,
        cpu_cores,
        cpu_name,
        ram_used_gb: used_ram,
        ram_total_gb: total_ram,
        ram_percent,
        net_rx_bytes,
        net_tx_bytes,
        gpu,
        disks,
        top_processes: procs,
        uptime_secs: sysinfo::System::uptime(),
    })
}

pub fn spawn_perf_logger(state: AppState) {
    tokio::spawn(async move {
        let mut last_ram_alert = std::time::Instant::now()
            .checked_sub(std::time::Duration::from_secs(600))
            .unwrap_or_else(std::time::Instant::now);
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
            let (cpu, ram_pct, top_proc, top_proc_mb) = {
                let mut sys = state.sys.lock().unwrap();
                sys.refresh_cpu_usage();
                sys.refresh_memory();
                sys.refresh_processes(sysinfo::ProcessesToUpdate::All);
                let cpu = sys.global_cpu_usage();
                let total_ram = sys.total_memory() as f64;
                let used_ram = sys.used_memory() as f64;
                let ram_pct = if total_ram > 0.0 {
                    (used_ram / total_ram) * 100.0
                } else {
                    0.0
                };
                let (tname, tmb) = sys
                    .processes()
                    .values()
                    .max_by(|a, b| a.memory().cmp(&b.memory()))
                    .map(|p| {
                        (
                            p.name().to_string_lossy().to_string(),
                            p.memory() as f64 / 1_048_576.0,
                        )
                    })
                    .unwrap_or_else(|| ("-".to_string(), 0.0));
                (cpu, ram_pct, tname, tmb)
            };

            // Automatic high-RAM warning notification (10-minute cooldown)
            if ram_pct >= 90.0 && last_ram_alert.elapsed() >= std::time::Duration::from_secs(600) {
                last_ram_alert = std::time::Instant::now();
                crate::utils::send_windows_notification(
                    "Baytak Hub — تحذير الذاكرة (RAM > 90%)",
                    &format!(
                        "الاستهلاك وصل {:.0}%. أكبر برنامج: {} ({:.0} MB).",
                        ram_pct, top_proc, top_proc_mb
                    ),
                );
            }

            let mut hist = state.perf_history.lock().unwrap();
            hist.push(PerfSnapshot {
                time: Local::now().format("%H:%M:%S").to_string(),
                cpu,
                ram_percent: ram_pct,
                top_proc,
                top_proc_mb,
            });
            if hist.len() > 240 {
                hist.remove(0);
            }
        }
    });
}

pub async fn get_diagnostics(State(state): State<AppState>) -> Json<serde_json::Value> {
    let hist = state.perf_history.lock().unwrap().clone();
    let samples = hist.len();
    let peak_cpu = hist.iter().map(|s| s.cpu).fold(0.0f32, f32::max);
    let avg_cpu = if samples > 0 {
        hist.iter().map(|s| s.cpu).sum::<f32>() / samples as f32
    } else {
        0.0
    };
    let peak_ram = hist.iter().map(|s| s.ram_percent).fold(0.0f64, f64::max);
    let (top_proc_name, top_proc_mb) = hist
        .iter()
        .max_by(|a, b| a.top_proc_mb.partial_cmp(&b.top_proc_mb).unwrap_or(std::cmp::Ordering::Equal))
        .map(|e| (e.top_proc.clone(), e.top_proc_mb))
        .unwrap_or_else(|| ("-".to_string(), 0.0));

    let mut alerts: Vec<String> = Vec::new();
    let disks_list = Disks::new_with_refreshed_list();
    for d in disks_list.iter() {
        let total = d.total_space() as f64;
        let avail = d.available_space() as f64;
        if total > 0.0 {
            let pct = ((total - avail) / total) * 100.0;
            if pct >= 88.0 {
                alerts.push(format!(
                    "⚠️ القرص {} ممتلئ بنسبة {:.0}% — يُنصح بتنظيف الملفات المؤقتة أو المكررة.",
                    d.mount_point().to_string_lossy(),
                    pct
                ));
            }
        }
    }
    if let Some(last) = hist.last() {
        if last.ram_percent >= 85.0 {
            alerts.push(format!(
                "⚠️ استهلاك الذاكرة مرتفع جداً ({:.0}%) — أكبر مستهلك: {}",
                last.ram_percent, last.top_proc
            ));
        }
        if last.cpu >= 85.0 {
            alerts.push(format!("⚠️ ضغط مرتفع على المعالج ({:.0}%)", last.cpu));
        }
    }
    if alerts.is_empty() {
        alerts.push("✅ حالة الجهاز ممتازة ولا توجد تنبيهات أداء حالياً.".to_string());
    }

    let mut recent = hist;
    if recent.len() > 20 {
        recent = recent[recent.len() - 20..].to_vec();
    }
    recent.reverse();

    Json(serde_json::json!({
        "samples": samples,
        "peak_cpu": peak_cpu,
        "avg_cpu": avg_cpu,
        "peak_ram": peak_ram,
        "top_proc": top_proc_name,
        "top_proc_mb": top_proc_mb,
        "alerts": alerts,
        "recent": recent
    }))
}

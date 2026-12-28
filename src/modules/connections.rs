use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use sysinfo::{Pid, System};

use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ConnectionEntry {
    pub proto: String,
    pub local_addr: String,
    pub remote_addr: String,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
}

#[derive(Debug, Deserialize)]
pub struct KillReq {
    pub pid: u32,
}

pub async fn list_connections(State(state): State<AppState>) -> Json<Vec<ConnectionEntry>> {
    let proc_map: HashMap<u32, String> = {
        let mut sys = state.sys.lock().unwrap();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All);
        sys.processes()
            .iter()
            .map(|(pid, p)| (pid.as_u32(), p.name().to_string_lossy().to_string()))
            .collect()
    };

    let entries = tokio::task::spawn_blocking(move || {
        let mut list = Vec::new();
        #[cfg(target_os = "windows")]
        {
            if let Ok(out) = std::process::Command::new("netstat")
                .args(["-ano"])
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 4 && (parts[0] == "TCP" || parts[0] == "UDP") {
                        let proto = parts[0].to_string();
                        let local_addr = parts[1].to_string();
                        let remote_addr = parts[2].to_string();
                        let (conn_state, pid_str) = if proto == "TCP" && parts.len() >= 5 {
                            (parts[3].to_string(), parts[4])
                        } else {
                            ("ACTIVE".to_string(), parts[3])
                        };
                        let pid: u32 = pid_str.parse().unwrap_or(0);
                        let process_name = proc_map
                            .get(&pid)
                            .cloned()
                            .unwrap_or_else(|| if pid == 0 { "System Idle".to_string() } else { "Unknown".to_string() });
                        list.push(ConnectionEntry {
                            proto,
                            local_addr,
                            remote_addr,
                            state: conn_state,
                            pid,
                            process_name,
                        });
                    }
                }
            }
        }
        list.sort_by(|a, b| {
            let a_est = a.state == "ESTABLISHED";
            let b_est = b.state == "ESTABLISHED";
            b_est.cmp(&a_est).then(a.process_name.cmp(&b.process_name))
        });
        list
    })
    .await
    .unwrap_or_default();

    Json(entries)
}

pub async fn kill_process(Json(req): Json<KillReq>) -> Json<serde_json::Value> {
    if req.pid <= 4 {
        return Json(serde_json::json!({ "ok": false, "error": "لا يمكن إنهاء عمليات النظام الأساسية" }));
    }
    let mut sys = System::new_all();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All);
    if let Some(p) = sys.process(Pid::from_u32(req.pid)) {
        if p.kill() {
            return Json(serde_json::json!({ "ok": true }));
        }
    }
    Json(serde_json::json!({ "ok": false, "error": "تعذر إنهاء العملية (قد تحتاج صلاحية مسؤول)" }))
}

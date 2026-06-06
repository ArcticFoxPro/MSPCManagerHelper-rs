use std::os::windows::process::CommandExt;
use std::process::Command;

pub fn kill_by_name(name: &str) -> bool {
    Command::new("taskkill.exe")
        .args(["/F", "/IM", name])
        .creation_flags(0x08000000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn kill_by_pid(pid: &str) -> bool {
    Command::new("taskkill.exe")
        .args(["/PID", pid, "/F"])
        .creation_flags(0x08000000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn find_pids(process_name: &str) -> Vec<String> {
    let output = match Command::new("tasklist.exe")
        .creation_flags(0x08000000)
        .output()
    {
        Ok(o) => o,
        Err(_) => return vec![],
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut pids = Vec::new();
    for line in stdout.lines() {
        if line.contains(process_name) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                pids.push(parts[1].to_string());
            }
        }
    }
    pids
}

pub fn kill_edge_webview_setup() {
    for pid in find_pids("MicrosoftEdgeWebView2Setup.exe") {
        kill_by_pid(&pid);
    }
    for pid in find_pids("MicrosoftEdgeUpdate.exe") {
        kill_by_pid(&pid);
    }
}

pub fn is_process_running(name: &str) -> bool {
    let output = Command::new("tasklist.exe")
        .creation_flags(0x08000000)
        .output();
    match output {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout);
            stdout.to_lowercase().contains(&name.to_lowercase())
        }
        Err(_) => false,
    }
}

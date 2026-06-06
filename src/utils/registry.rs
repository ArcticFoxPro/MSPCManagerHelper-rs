use std::os::windows::process::CommandExt;
use std::process::Command;

pub fn read_string(hive: &str, path: &str, value_name: &str) -> Option<String> {
    let reg_key = match hive {
        "HKLM" => "HKLM",
        "HKCU" => "HKCU",
        _ => return None,
    };
    let output = Command::new("reg.exe")
        .args([
            "query",
            &format!("{reg_key}\\{}", path),
            "/v",
            value_name,
        ])
        .creation_flags(0x08000000)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.contains(value_name) {
            if let Some(idx) = trimmed.find("REG_SZ") {
                return Some(trimmed[idx + 6..].trim().to_string());
            }
            if let Some(idx) = trimmed.find("REG_DWORD") {
                return Some(trimmed[idx + 9..].trim().to_string());
            }
        }
    }
    None
}

pub fn read_dword(hive: &str, path: &str, value_name: &str) -> Option<u32> {
    read_string(hive, path, value_name)?
        .parse::<u32>()
        .ok()
}

pub fn delete_key(hive: &str, path: &str) -> bool {
    let reg_key = match hive {
        "HKLM" => "HKLM",
        "HKCU" => "HKCU",
        _ => return false,
    };
    Command::new("reg.exe")
        .args(["delete", &format!("{reg_key}\\{}", path), "/f"])
        .creation_flags(0x08000000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn delete_value(hive: &str, path: &str, value_name: &str) -> bool {
    let reg_key = match hive {
        "HKLM" => "HKLM",
        "HKCU" => "HKCU",
        _ => return false,
    };
    Command::new("reg.exe")
        .args([
            "delete",
            &format!("{reg_key}\\{}", path),
            "/v",
            value_name,
            "/f",
        ])
        .creation_flags(0x08000000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn add_value(
    hive: &str,
    path: &str,
    value_name: &str,
    value_type: &str,
    value: &str,
) -> bool {
    let reg_key = match hive {
        "HKLM" => "HKLM",
        "HKCU" => "HKCU",
        _ => return false,
    };
    Command::new("reg.exe")
        .args([
            "add",
            &format!("{reg_key}\\{}", path),
            "/v",
            value_name,
            "/t",
            value_type,
            "/d",
            value,
            "/f",
        ])
        .creation_flags(0x08000000)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn enum_subkeys(hive: &str, path: &str) -> Vec<String> {
    let reg_key = match hive {
        "HKLM" => "HKLM",
        "HKCU" => "HKCU",
        _ => return vec![],
    };
    let output = match Command::new("reg.exe")
        .args(["query", &format!("{reg_key}\\{}", path)])
        .creation_flags(0x08000000)
        .output()
    {
        Ok(o) => o,
        Err(_) => return vec![],
    };

    if !output.status.success() {
        return vec![];
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut keys = Vec::new();
    let mut skip_next = false;
    for line in stdout.lines() {
        let trimmed = line.trim();
        if skip_next {
            skip_next = false;
            continue;
        }
        if trimmed.starts_with("HKEY_") && !trimmed.ends_with('\\') && trimmed.contains('\\') {
            if let Some(name) = trimmed.rsplit('\\').next() {
                if !name.is_empty() {
                    keys.push(name.to_string());
                }
            }
        }
    }
    keys
}

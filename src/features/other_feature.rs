use crate::translator::Translator;
use crate::utils;
use std::path::PathBuf;

pub fn view_installed_antivirus(t: &Translator) -> String {
    let (code, stdout, stderr) = utils::run_powershell(
        "Get-CimInstance -Namespace ROOT\\SecurityCenter2 -ClassName AntiVirusProduct",
    );

    if code != 0 {
        return format!("{}: {}", t.translate("powershell_error"), stderr);
    }

    if stdout.trim().is_empty() {
        return t.translate("no_results");
    }

    let mut result = String::new();
    result.push_str(&format!(
        "{}\n",
        t.translate("only_products_registered_to_Windows_Security_are_supported")
    ));

    for block in stdout.split("\n\n") {
        let mut display_name = String::new();
        let mut instance_guid = String::new();
        let mut path_to_exe = String::new();
        let mut product_state = String::new();

        for line in block.lines() {
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim();
                let value = value.trim();
                match key {
                    "displayName" => display_name = value.to_string(),
                    "instanceGuid" => instance_guid = value.to_string(),
                    "pathToSignedProductExe" => path_to_exe = value.to_string(),
                    "productState" => product_state = value.to_string(),
                    _ => {}
                }
            }
        }

        if !display_name.is_empty() {
            result.push_str(&format!(
                "{}: {}\n{}: {}\n{}: {}\n{}: {}\n\n",
                t.translate("display_name"),
                display_name,
                t.translate("instance_GUID"),
                instance_guid,
                t.translate("path_to_signed_product_exe"),
                path_to_exe,
                t.translate("product_status"),
                product_state,
            ));
        }
    }

    result
}

pub fn developer_options(t: &Translator) -> String {
    let (code, _, _) =
        utils::run_cmd("start \"Developer Settings\" \"ms-settings:developers\"");
    if code == 0 {
        t.translate("developer_options_opened")
    } else {
        t.translate("developer_options_error")
    }
}

pub fn repair_edge_wv2_setup(t: &Translator) -> String {
    let key_name = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\MicrosoftEdgeUpdate.exe";

    // Delete the key first
    utils::registry::delete_key("HKLM", key_name.rsplit('\\').next().unwrap_or(""));

    // Add DisableExceptionChainValidation value
    let success = utils::registry::add_value(
        "HKLM",
        key_name,
        "DisableExceptionChainValidation",
        "REG_DWORD",
        "0",
    );

    if success {
        t.translate("repair_edge_wv2_setup_completed")
    } else {
        t.translate("repair_edge_wv2_setup_error")
    }
}

pub fn pc_manager_docs(t: &Translator) -> String {
    let url = if t.locale.contains("zh-cn") {
        "https://docs.qq.com/doc/DR2FrVkJmT0NuZ0Zx"
    } else {
        "https://mspcmanager.github.io/mspcm-docs"
    };

    let _ = open::that(url);
    t.translate("pc_manager_docs_opened")
}

pub fn restart_pc_manager_service(t: &Translator) -> String {
    let service_name = "PCManager Service Store";

    // Check if service exists
    let (code, _, _) = utils::run_powershell(&format!(
        "Get-Service -Name \"{}\"",
        service_name
    ));

    if code != 0 {
        return t.translate("pc_manager_service_error_code_1060");
    }

    // Stop service
    utils::run_powershell(&format!("Stop-Service -Name \"{}\" -Force", service_name));

    // Start service
    let (code, _, stderr) = utils::run_powershell(&format!(
        "Start-Service -Name \"{}\"",
        service_name
    ));

    if code == 0 {
        t.translate("pc_manager_service_restarted_successfully")
    } else {
        format!(
            "{}: {}",
            t.translate("start_pc_manager_service_error"),
            stderr
        )
    }
}

pub fn switch_pc_manager_region(t: &Translator) -> String {
    let (code, _, _) =
        utils::run_cmd("start \"Region Settings\" \"ms-settings:regionformatting\"");
    if code == 0 {
        t.translate("how_to_switch_pc_manager_region")
    } else {
        t.translate("error_opening_ms-settings")
    }
}

pub fn compute_files_hash(t: &Translator) -> String {
    let files = match rfd::FileDialog::new().pick_files() {
        Some(f) => f,
        None => return t.translate("no_compute_files_selected"),
    };

    use std::io::Read;
    let mut result = String::new();

    for file in &files {
        result.push_str(&format!("{}: {}\n", t.translate("path_to_compute_files"), file.display()));

        if let Ok(mut f) = std::fs::File::open(file) {
            let mut content = Vec::new();
            let _ = f.read_to_end(&mut content);

            let md5 = format!("{:x}", md5::compute(&content));
            use sha1::Digest;
            let sha1 = sha1::Sha1::digest(&content);
            let sha256 = sha256::digest(&content);

            result.push_str(&format!("MD5:\n{}\n\n", md5));
            result.push_str(&format!("SHA1:\n{}\n\n", sha1.iter().map(|b| format!("{:02x}", b)).collect::<String>()));
            result.push_str(&format!("SHA256:\n{}\n\n", sha256));
        }
    }

    result.push_str(&t.translate("compute_files_hash_success"));
    result
}

pub fn get_pc_manager_dependencies_version(t: &Translator) -> String {
    let mut result = String::new();

    // Check system WebView2
    let build = crate::utils::registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .and_then(|b| b.parse::<u32>().ok())
    .unwrap_or(0);

    if build >= 26100 {
        let sys_root = std::env::var("SystemRoot").unwrap_or_default();
        let wv2_path = PathBuf::from(&sys_root)
            .join("System32")
            .join("Microsoft-Edge-WebView")
            .join("msedgewebview2.exe");

        if wv2_path.exists() {
            let ps_cmd = format!(
                "$p = [System.Diagnostics.FileVersionInfo]::GetVersionInfo(\"{}\"); $p.ProductVersion",
                wv2_path.display()
            );
            let (_, stdout, _) = utils::run_powershell(&ps_cmd);
            result.push_str(&format!(
                "{}:\n{}\n",
                t.translate("system_msedge_webview2_version"),
                stdout.trim()
            ));
        } else {
            result.push_str(&format!("{}\n", t.translate("system_msedge_webview2_not_exists")));
        }
    } else {
        result.push_str(&format!("{}\n", t.translate("system_msedge_webview2_not_exists")));
    }

    // Check global WebView2
    let wv2_ver = crate::utils::registry::read_string(
        "HKLM",
        r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        "pv",
    );
    match wv2_ver {
        Some(v) => result.push_str(&format!("{}:\n{}\n", t.translate("global_msedge_webview2_version"), v)),
        None => result.push_str(&format!("{}\n", t.translate("msedge_webview2_version_registry_key_not_found"))),
    }

    // Check Windows App Runtime
    let ps_cmd = "Get-AppxPackage -Name '*WindowsAppRuntime*' | Select-Object Name, Version, PackageFullName | Sort-Object Version | ConvertTo-Json";
    let (_, stdout, _) = utils::run_powershell(ps_cmd);

    result.push_str(&format!(
        "\n{}:\n----------\n",
        t.translate("windows_app_runtime_versions")
    ));

    if let Ok(packages) = serde_json::from_str::<serde_json::Value>(&stdout) {
        let arr = match packages {
            serde_json::Value::Array(a) => a,
            serde_json::Value::Object(_) => vec![packages],
            _ => vec![],
        };
        for pkg in &arr {
            if let Some(name) = pkg.get("Name").and_then(|v| v.as_str()) {
                if let Some(version) = pkg.get("Version").and_then(|v| v.as_str()) {
                    result.push_str(&format!("{}\n{}\n\n", name, version));
                }
            }
        }
    }

    result
}

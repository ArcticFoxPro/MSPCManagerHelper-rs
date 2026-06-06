use crate::translator::Translator;
use crate::utils;
use std::path::PathBuf;

pub fn uninstall_for_all_users_in_dism(t: &Translator) -> String {
    // Get provisioned packages
    let (code, stdout, _) =
        utils::run_command_hidden("Dism.exe", &["/Online", "/Get-ProvisionedAppxPackages"]);

    if code == 740 {
        return format!(
            "{}\n\n{}",
            t.translate("uninstall_for_all_users_in_dism_error_code_740"),
            stdout.trim()
        );
    }

    // Filter for PC Manager packages
    let mut packages_to_remove = Vec::new();
    for line in stdout.lines() {
        if line.contains("PackageName :")
            && (line.contains("Microsoft.MicrosoftPCManager")
                || line.contains("Microsoft.PCManager"))
        {
            if let Some(name) = line.split("PackageName : ").nth(1) {
                packages_to_remove.push(name.trim().to_string());
            }
        }
    }

    // Remove provisioned packages
    for pkg in &packages_to_remove {
        let (_, _, stderr) = utils::run_command_hidden(
            "Dism.exe",
            &[
                "/Online",
                "/Remove-ProvisionedAppxPackage",
                &format!("/PackageName:{}", pkg),
            ],
        );
        if !stderr.is_empty() {
            return format!(
                "{}: {}",
                t.translate("uninstall_for_all_users_in_dism_error"),
                stderr.trim()
            );
        }
    }

    // Uninstall for all users and current user
    let ps_new_all = "Get-AppxPackage -AllUsers | Where-Object {$_.Name -like 'Microsoft.MicrosoftPCManager'} | Remove-AppxPackage -AllUsers";
    let ps_old_all = "Get-AppxPackage -AllUsers | Where-Object {$_.Name -like 'Microsoft.PCManager'} | Remove-AppxPackage -AllUsers";
    let ps_new_user = "Get-AppxPackage | Where-Object {$_.Name -like '*Microsoft.MicrosoftPCManager*'} | ForEach-Object {Remove-AppxPackage -Package $_.PackageFullName}";
    let ps_old_user = "Get-AppxPackage | Where-Object {$_.Name -like '*Microsoft.PCManager*'} | ForEach-Object {Remove-AppxPackage -Package $_.PackageFullName}";

    let r1 = utils::run_powershell(ps_new_all);
    let r2 = utils::run_powershell(ps_old_all);
    let r3 = utils::run_powershell(ps_new_user);
    let r4 = utils::run_powershell(ps_old_user);

    let all_ok = r1.0 == 0 && r2.0 == 0 && r3.0 == 0 && r4.0 == 0;

    if all_ok {
        cleanup_pc_manager_files(t, true)
    } else {
        format!(
            "{}\n{}: {}\n{}: {}\n{}: {}\n{}: {}",
            t.translate("uninstall_for_all_users_in_dism_error"),
            t.translate("uninstall_for_all_users_in_dism_error_code"),
            r1.0,
            t.translate("uninstall_for_all_users_in_dism_error_code"),
            r2.0,
            t.translate("uninstall_for_all_users_in_dism_error_code"),
            r3.0,
            t.translate("uninstall_for_all_users_in_dism_error_code"),
            r4.0,
        )
    }
}

pub fn uninstall_for_all_users(t: &Translator) -> String {
    let ps_new_all = "Get-AppxPackage -AllUsers | Where-Object {$_.Name -like 'Microsoft.MicrosoftPCManager'} | Remove-AppxPackage -AllUsers";
    let ps_old_all = "Get-AppxPackage -AllUsers | Where-Object {$_.Name -like 'Microsoft.PCManager'} | Remove-AppxPackage -AllUsers";
    let ps_new_user = "Get-AppxPackage | Where-Object {$_.Name -like '*Microsoft.MicrosoftPCManager*'} | ForEach-Object {Remove-AppxPackage -Package $_.PackageFullName}";
    let ps_old_user = "Get-AppxPackage | Where-Object {$_.Name -like '*Microsoft.PCManager*'} | ForEach-Object {Remove-AppxPackage -Package $_.PackageFullName}";

    let r1 = utils::run_powershell(ps_new_all);
    let r2 = utils::run_powershell(ps_old_all);
    let r3 = utils::run_powershell(ps_new_user);
    let r4 = utils::run_powershell(ps_old_user);

    let all_ok = r1.0 == 0 && r2.0 == 0 && r3.0 == 0 && r4.0 == 0;

    if all_ok {
        cleanup_pc_manager_files(t, false)
    } else {
        format!(
            "{}\n{}: {}\n{}: {}\n{}: {}\n{}: {}",
            t.translate("uninstall_for_all_users_error"),
            t.translate("uninstall_for_all_users_error_code"),
            r1.0,
            t.translate("uninstall_for_all_users_error_code"),
            r2.0,
            t.translate("uninstall_for_all_users_error_code"),
            r3.0,
            t.translate("uninstall_for_all_users_error_code"),
            r4.0,
        )
    }
}

pub fn uninstall_for_current_user(t: &Translator) -> String {
    let ps_new = "Get-AppxPackage | Where-Object {$_.Name -like '*Microsoft.MicrosoftPCManager*'} | ForEach-Object {Remove-AppxPackage -Package $_.PackageFullName}";
    let ps_old = "Get-AppxPackage | Where-Object {$_.Name -like '*Microsoft.PCManager*'} | ForEach-Object {Remove-AppxPackage -Package $_.PackageFullName}";

    let r1 = utils::run_powershell(ps_new);
    let r2 = utils::run_powershell(ps_old);

    if r1.0 == 0 && r2.0 == 0 {
        cleanup_pc_manager_files(t, false)
    } else {
        format!(
            "{}\n{}: {}\n{}: {}",
            t.translate("uninstall_for_current_user_error"),
            t.translate("uninstall_for_current_user_error_code"),
            r1.0,
            t.translate("uninstall_for_current_user_error_code"),
            r2.0,
        )
    }
}

pub fn uninstall_pc_manager_beta(t: &Translator) -> String {
    let uninstaller = PathBuf::from(std::env::var("ProgramFiles").unwrap_or_default())
        .join("Microsoft PC Manager")
        .join("Uninst.exe");

    if uninstaller.exists() {
        let _ = utils::run_command_hidden(uninstaller.to_str().unwrap_or(""), &[]);
    }

    // Clean up beta folders
    let local_app = PathBuf::from(std::env::var("LocalAppData").unwrap_or_default());
    let program_data = PathBuf::from(std::env::var("ProgramData").unwrap_or_default());

    let folders = vec![
        local_app.join("PC Manager Store"),
        local_app.join("Windows Master Store"),
        program_data.join("Windows Master Setup"),
        program_data.join("Windows Master Store"),
    ];

    for folder in &folders {
        if folder.exists() {
            let _ = std::fs::remove_dir_all(folder);
        }
    }

    // Delete registry keys
    utils::registry::delete_key(
        "HKLM",
        r"SOFTWARE\WOW6432Node\MSPCManager Store",
    );
    utils::registry::delete_key(
        "HKLM",
        r"SOFTWARE\WOW6432Node\MSPCManager",
    );

    t.translate("uninstall_pc_manager_beta_success")
}

pub fn remove_edge_webview2_folder(t: &Translator) -> String {
    let program_files_x86 = std::env::var("ProgramFiles(x86)")
        .map(PathBuf::from)
        .unwrap_or_default();
    let edge_webview = program_files_x86.join("Microsoft").join("EdgeWebView");

    if edge_webview.exists() {
        let _ = std::fs::remove_dir_all(&edge_webview);
        t.translate("remove_microsoft_edge_webview2_folder_success")
    } else {
        let microsoft_dir = program_files_x86.join("Microsoft");
        if microsoft_dir.exists() {
            let _ = std::fs::remove_dir_all(&microsoft_dir);
            t.translate("remove_microsoft_edge_webview2_folder_success")
        } else {
            t.translate("remove_microsoft_edge_webview2_folder_not_found")
        }
    }
}

fn cleanup_pc_manager_files(t: &Translator, is_dism: bool) -> String {
    let mut messages = Vec::new();

    let local_app = PathBuf::from(std::env::var("LocalAppData").unwrap_or_default());
    let program_data = PathBuf::from(std::env::var("ProgramData").unwrap_or_default());
    let system_root = PathBuf::from(std::env::var("SystemRoot").unwrap_or_default());
    let temp_dir = std::env::temp_dir();

    let folders = vec![
        local_app.join("Packages").join("Microsoft.MicrosoftPCManager_8wekyb3d8bbwe"),
        local_app.join("Packages").join("Microsoft.PCManager_8wekyb3d8bbwe"),
        local_app.join("PC Manager Store"),
        local_app.join("Windows Master Store"),
        program_data.join("Windows Master Setup"),
        program_data.join("Windows Master Store"),
        system_root.join("System32").join("config").join("systemprofile").join("AppData").join("Local").join("Packages").join("Microsoft.MicrosoftPCManager_8wekyb3d8bbwe"),
        system_root.join("System32").join("config").join("systemprofile").join("AppData").join("Local").join("Packages").join("Microsoft.PCManager_8wekyb3d8bbwe"),
        system_root.join("System32").join("config").join("systemprofile").join("AppData").join("Local").join("Windows Master"),
        system_root.join("System32").join("config").join("systemprofile").join("AppData").join("Local").join("Windows Master Store"),
        temp_dir.join("WM Scan Test"),
    ];

    messages.push(if is_dism {
        t.translate("clearing_configuration_files_for_all_users_in_dism")
    } else {
        t.translate("clearing_configuration_files_for_all_users")
    });

    for folder in &folders {
        if folder.exists() {
            match std::fs::remove_dir_all(folder) {
                Ok(_) => messages.push(format!("-{}", folder.display())),
                Err(e) => messages.push(format!("{}: {}", folder.display(), e)),
            }
        }
    }

    // Delete registry key
    utils::registry::delete_key("HKLM", r"SOFTWARE\WOW6432Node\MSPCManager Store");
    messages.push(format!(
        "-{}",
        r"HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\MSPCManager Store"
    ));

    messages.join("\n")
}

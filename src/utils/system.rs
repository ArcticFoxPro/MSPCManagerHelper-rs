use crate::utils::registry;
use crate::translator::Translator;

pub fn check_system_requirements(t: &Translator) -> String {
    match registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    ) {
        Some(build) => {
            if build.parse::<u32>().unwrap_or(0) < 19042 {
                t.translate("failure_to_meet_system_requirements")
            } else {
                t.translate("meet_system_requirements")
            }
        }
        None => t.translate("cannot_read_version"),
    }
}

pub fn check_admin_approval_mode() -> bool {
    let build = registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .and_then(|b| b.parse::<u32>().ok())
    .unwrap_or(0);

    if build < 26100 {
        return false;
    }

    registry::read_dword(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
        "TypeOfAdminApprovalMode",
    )
    .map(|v| v == 2)
    .unwrap_or(false)
}

pub fn check_server_core() -> bool {
    let install_type = registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "InstallationType",
    )
    .unwrap_or_default();

    if install_type != "Server" {
        return false;
    }

    registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Server",
        "ClientExperienceEnabled",
    )
    .is_none()
}

pub fn get_windows_info() -> Option<String> {
    let display_version = registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
    )?;
    let edition_id = registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "EditionID",
    )
    .unwrap_or_default();
    let build_lab = registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "BuildLabEx",
    )
    .unwrap_or_default();
    let build_number = registry::read_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .unwrap_or_default();
    let ubr = registry::read_dword(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "UBR",
    )
    .unwrap_or(0);

    Some(format!(
        "Microsoft Windows {display_version} {build_number}.{ubr} {edition_id}\n{build_lab}"
    ))
}

pub fn get_pc_manager_version() -> Option<String> {
    // Try new AppxAllUserStore
    let keys = registry::enum_subkeys(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications",
    );
    for key in &keys {
        if key.contains("Microsoft.MicrosoftPCManager_") || key.contains("Microsoft.PCManager_") {
            return key.split('_').nth(1).map(|s| s.to_string());
        }
    }

    // Try HKCU schemas (new)
    if let Some(name) = registry::read_string(
        "HKCU",
        r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\Microsoft.MicrosoftPCManager_8wekyb3d8bbwe\Schemas",
        "PackageFullName",
    ) {
        return name.split('_').nth(1).map(|s| s.to_string());
    }

    // Try HKCU schemas (old)
    if let Some(name) = registry::read_string(
        "HKCU",
        r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\Microsoft.PCManager_8wekyb3d8bbwe\Schemas",
        "PackageFullName",
    ) {
        return name.split('_').nth(1).map(|s| s.to_string());
    }

    // Try EXE installer
    registry::read_string(
        "HKLM",
        r"SOFTWARE\WOW6432Node\MSPCManager Store",
        "ProductVersion",
    )
}

pub fn get_pc_manager_beta_version() -> Option<String> {
    registry::read_string(
        "HKLM",
        r"SOFTWARE\WOW6432Node\MSPCManager",
        "ProductVersion",
    )
    .or_else(|| {
        registry::read_string(
            "HKLM",
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\MSPCManager",
            "ProductVersion",
        )
    })
}

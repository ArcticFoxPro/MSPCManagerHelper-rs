use crate::translator::Translator;
use crate::utils;

pub fn download_from_winget(t: &Translator) -> String {
    let (code, _, _stderr) = utils::run_command_hidden("where.exe", &["winget.exe"]);
    if code != 0 {
        return t.translate("winget_not_installed");
    }

    let (code, stdout, stderr) = utils::run_command_hidden(
        "winget.exe",
        &[
            "search",
            "Microsoft PC Manager",
            "--source",
            "msstore",
            "--accept-source-agreements",
        ],
    );

    if code != 0 {
        return match code as u32 {
            2316632067 => t.translate("winget_not_internet_connection"),
            2316632084 => t.translate("winget_no_results_found"),
            2316632139 => t.translate("winget_source_reset_needed"),
            _ => format!(
                "{}\n{}: {}\n{}: {}\n{}: {}",
                t.translate("winget_error"),
                t.translate("winget_error_info"),
                stderr.trim(),
                t.translate("winget_error_code"),
                code,
                t.translate("winget_output"),
                stdout.trim()
            ),
        };
    }

    let (code, stdout, stderr) = utils::run_command_hidden(
        "winget.exe",
        &[
            "install",
            "Microsoft PC Manager",
            "--source",
            "msstore",
            "--accept-source-agreements",
            "--accept-package-agreements",
        ],
    );

    if code != 0 {
        if code as u32 == 2316632107 {
            return t.translate("already_installed_pc_manager_from_winget");
        }
        return format!(
            "{}\n{}: {}\n{}: {}\n{}: {}",
            t.translate("winget_error"),
            t.translate("winget_error_info"),
            stderr.trim(),
            t.translate("winget_error_code"),
            code,
            t.translate("winget_output"),
            stdout.trim()
        );
    }

    t.translate("pc_manager_has_been_installed_from_winget")
}

pub fn download_from_msstore(t: &Translator) -> String {
    let (code, _, _) = utils::run_command_hidden("where.exe", &["store.exe"]);
    if code == 0 {
        let (code2, _, _) = utils::run_cmd(
            "start \"Microsoft Store\" \"ms-windows-store://pdp/?ProductId=9PM860492SZD\"",
        );
        if code2 == 0 {
            return t.translate("download_from_msstore_app_opened");
        }
    }

    let (code, _, _) = utils::run_command_hidden("where.exe", &["microsoftstore.exe"]);
    if code == 0 {
        let (code2, _, _) = utils::run_cmd(
            "start \"Microsoft Store\" \"ms-windows-store://pdp/?ProductId=9PM860492SZD\"",
        );
        if code2 == 0 {
            return t.translate("download_from_msstore_app_opened");
        }
    }

    let _ = open::that("https://apps.microsoft.com/detail/9PM860492SZD");
    t.translate("download_from_msstore_site_opened")
}

pub fn install_for_all_users(t: &Translator) -> String {
    let path = match rfd::FileDialog::new()
        .add_filter(
            "MSIX/Appx",
            &["msix", "msixbundle", "appx", "appxbundle"],
        )
        .pick_file()
    {
        Some(p) => p,
        None => return t.translate("no_files_selected"),
    };

    let cmd = format!(
        "Dism.exe /Online /Add-ProvisionedAppxPackage /PackagePath:\"{}\" /SkipLicense",
        path.display()
    );

    let (code, _stdout, stderr) = utils::run_cmd(&cmd);
    if code == 0 {
        t.translate("install_for_all_users_success")
    } else {
        format!("{}\n{}", t.translate("install_for_all_users_error"), stderr)
    }
}

pub fn install_for_current_user(t: &Translator) -> String {
    let path = match rfd::FileDialog::new()
        .add_filter(
            "MSIX/Appx",
            &["msix", "msixbundle", "appx", "appxbundle"],
        )
        .pick_file()
    {
        Some(p) => p,
        None => return t.translate("no_files_selected"),
    };

    let ps_cmd = format!(
        "Add-AppxPackage -Path \"{}\"",
        path.display()
    );

    let (code, _stdout, stderr) = utils::run_powershell(&ps_cmd);
    if code == 0 {
        t.translate("install_for_current_user_success")
    } else {
        format!(
            "{}\n{}",
            t.translate("install_for_current_user_error"),
            stderr
        )
    }
}

pub fn reinstall_pc_manager(t: &Translator) -> String {
    let ps_cmd = "Get-AppxPackage -AllUsers *Microsoft.MicrosoftPCManager* | Foreach {Add-AppxPackage -DisableDevelopmentMode -Register \"$($_.InstallLocation)\\AppxManifest.xml\"}";
    let (code, stdout, stderr) = utils::run_powershell(ps_cmd);

    if code == 0 {
        if stderr.contains("0x80073D02") {
            return format!(
                "{}\n\n{}\n{}",
                t.translate("reintsall_pc_manager_error_code_0x80073D02"),
                stdout,
                stderr
            );
        }
        t.translate("reinstall_pc_manager_success")
    } else if code == 1 {
        format!(
            "{}\n\n{}\n{}",
            t.translate("reintsall_pc_manager_error_code_1"),
            stdout,
            stderr
        )
    } else if code == 2 {
        format!(
            "{}\n\n{}\n{}",
            t.translate("reintsall_pc_manager_error_code_2"),
            stdout,
            stderr
        )
    } else {
        format!(
            "{}\n{}: {}\n\n{}\n{}",
            t.translate("reinstall_pc_manager_error"),
            t.translate("reinstall_pc_manager_error_code"),
            code,
            stdout,
            stderr
        )
    }
}

pub fn update_from_application_package(t: &Translator) -> String {
    let path = match rfd::FileDialog::new()
        .add_filter(
            "MSIX/Appx",
            &["msix", "msixbundle", "appx", "appxbundle"],
        )
        .pick_file()
    {
        Some(p) => p,
        None => return t.translate("no_files_selected"),
    };

    let ps_cmd = format!(
        "Add-AppxPackage -Path \"{}\"",
        path.display()
    );

    let (code, _stdout, stderr) = utils::run_powershell(&ps_cmd);
    if code == 0 {
        t.translate("update_from_application_package_success")
    } else {
        format!(
            "{}\n{}",
            t.translate("update_from_application_package_error"),
            stderr
        )
    }
}

pub fn install_wv2_runtime(t: &Translator) -> String {
    let temp_dir = std::env::temp_dir().join("MSPCManagerHelper");
    let _ = std::fs::create_dir_all(&temp_dir);
    let installer_path = temp_dir.join("MicrosoftEdgeWebView2Setup.exe");
    let download_url = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

    let result = std::fs::write(
        &installer_path,
        reqwest::blocking::get(download_url)
            .and_then(|r| Ok(r.bytes()?.to_vec()))
            .unwrap_or_default(),
    );

    if result.is_err() {
        let _ = std::fs::remove_dir_all(&temp_dir);
        return t.translate("wv2_download_error");
    }

    let (code, _stdout, _stderr) = utils::run_command_hidden(
        installer_path.to_str().unwrap_or(""),
        &["/install"],
    );

    let _ = std::fs::remove_dir_all(&temp_dir);

    match code as u32 {
        0 => format!(
            "{}\n{}",
            t.translate("wv2_runtime_install_success"),
            t.translate("wv2_runtime_installer_download_link")
        ),
        2147747880 => format!(
            "{}: {}\n{}",
            t.translate("wv2_installer_exit_code"),
            code,
            t.translate("wv2_runtime_already_installed")
        ),
        _ => format!(
            "{}: {}\n{}",
            t.translate("wv2_installer_exit_code"),
            code,
            t.translate("wv2_installer_error")
        ),
    }
}

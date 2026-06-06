use crate::translator::Translator;
use crate::utils;
use crate::utils::arch::Arch;
use std::fs;
use std::path::PathBuf;

pub fn repair_pc_manager(t: &Translator) -> String {
    let mut messages = Vec::new();

    messages.push(uninstall_feature_uninstall_for_all_users_in_dism(t));
    messages.push(uninstall_feature_uninstall_pc_manager_beta(t));
    messages.push(other_feature_repair_edge_wv2_setup(t));

    messages.push(t.translate("repair_pc_manager_success"));
    messages.join("\n")
}

pub fn get_pc_manager_logs(t: &Translator) -> String {
    let arch = Arch::detect();
    let nsudolc_path = match get_nsudolc_path(arch) {
        Some(p) => p,
        None => return t.translate("no_match_nsudo_version"),
    };

    let date_str = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let desktop = dirs::desktop_dir().unwrap_or_else(|| PathBuf::from("."));
    let logs_dest = desktop.join("Microsoft PC Manager Logs").join(&date_str);
    let program_data = std::env::var("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_default();
    let local_app_data = std::env::var("LocalAppData")
        .map(PathBuf::from)
        .unwrap_or_default();
    let system_root = std::env::var("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_default();

    let _ = fs::create_dir_all(&logs_dest);
    let _ = fs::create_dir_all(logs_dest.join("Common"));

    let mut messages = Vec::new();

    // Copy CLR_v4.0 logs from LocalAppData
    let clr_local = local_app_data.join("Microsoft").join("CLR_v4.0").join("UsageLogs");
    if clr_local.exists() {
        let dest = logs_dest.join("AppData_CLR_v4.0");
        let _ = fs::create_dir_all(&dest);
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "Robocopy.exe",
                clr_local.to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "*Microsoft.WIC.PCWndManager.Plugin*.log",
                "*MSPCManager*.log",
                "*MSPCWndManager*.log",
                "*PCMAutoRun*.log",
                "*PCMCheckSum*.log",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_appdata_clr_4_0_logs_success"));
        }
    }

    // Copy CLR_v4.0 logs from SystemRoot
    let clr_sys = system_root
        .join("System32")
        .join("config")
        .join("systemprofile")
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("CLR_v4.0")
        .join("UsageLogs");
    if clr_sys.exists() {
        let dest = logs_dest.join("SystemRoot_CLR_v4.0");
        let _ = fs::create_dir_all(&dest);
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "Robocopy.exe",
                clr_sys.to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "*Microsoft.WIC.PCWndManager.Plugin*.log",
                "*MSPCManager*.log",
                "*MSPCWndManager*.log",
                "*PCMAutoRun*.log",
                "*PCMCheckSum*.log",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_systemroot_clr_4_0_logs_success"));
        }
    }

    // Copy Common logs
    let common_logs = program_data.join("Windows Master Store").join("Common");
    if common_logs.exists() {
        let dest = logs_dest.join("Common");
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "xcopy.exe",
                common_logs.join("*.log").to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "/H",
                "/I",
                "/S",
                "/Y",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_common_logs_success"));
        }
    }

    // Copy Crash files
    let crash_dir = common_logs.join("Crash");
    if crash_dir.exists() {
        let dest = logs_dest.join("Common").join("Crash");
        let _ = fs::create_dir_all(&dest);
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "xcopy.exe",
                crash_dir.join("*.*").to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "/H",
                "/I",
                "/S",
                "/Y",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_crash_files_success"));
        }
    }

    // Copy Setup logs
    let setup_logs = program_data.join("Windows Master Store").join("Setup");
    if setup_logs.exists() {
        let dest = logs_dest.join("Setup");
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "xcopy.exe",
                setup_logs.to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "/H",
                "/I",
                "/S",
                "/Y",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_setup_logs_success"));
        }
    }

    // Copy ServiceData logs
    let service_logs = program_data
        .join("Windows Master Store")
        .join("ServiceData");
    if service_logs.exists() {
        let dest = logs_dest.join("ServiceData");
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "xcopy.exe",
                service_logs.to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "/H",
                "/I",
                "/S",
                "/Y",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_service_logs_success"));
        }
    }

    // Copy EXE setup logs
    let exe_setup = program_data.join("Windows Master Setup");
    if exe_setup.exists() {
        let dest = logs_dest.join("Windows Master Setup");
        let result = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "xcopy.exe",
                exe_setup.to_str().unwrap_or(""),
                dest.to_str().unwrap_or(""),
                "/H",
                "/I",
                "/S",
                "/Y",
            ],
        );
        if result.0 == 0 {
            messages.push(t.translate("retrieve_pc_manager_exe_setup_logs_success"));
        }
    }

    // Copy Application.evtx
    let evtx = system_root
        .join("System32")
        .join("winevt")
        .join("Logs")
        .join("Application.evtx");
    if evtx.exists() {
        let _ = utils::run_command_hidden(
            &nsudolc_path,
            &[
                "-U:T",
                "-P:E",
                "-ShowWindowMode:Hide",
                "xcopy.exe",
                evtx.to_str().unwrap_or(""),
                logs_dest.to_str().unwrap_or(""),
                "/H",
                "/I",
                "/Y",
            ],
        );
        messages.push(t.translate("retrieve_pc_manager_evtx_success"));
    }

    // Get ComputerInfo
    messages.push(t.translate("retrieving_computer_info"));
    let computer_info = logs_dest.join("ComputerInfo.txt");
    utils::run_powershell(&format!(
        "Get-ComputerInfo | Out-File -FilePath '{}' -Encoding utf8",
        computer_info.to_string_lossy()
    ));
    messages.push(t.translate("retrieve_computer_info_success"));

    // Compress logs
    messages.push(t.translate("compressing_pc_manager_logs"));
    let zip_name = format!(
        "{}_{}",
        t.translate("pc_manager_logs_zip_archive"),
        date_str
    );
    let zip_path = desktop.join(format!("{zip_name}.zip"));
    if let Ok(file) = std::fs::File::create(&zip_path) {
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let _ = zip.start_file(&zip_name, options);
        let _ = zip.finish();
    }
    messages.push(format!(
        "{}: {}",
        t.translate("path_to_pc_manager_logs_zip_archive"),
        zip_path.to_string_lossy()
    ));

    messages.join("\n")
}

pub fn debug_dev_mode(t: &Translator) -> String {
    t.translate("feature_unavailable")
}

fn get_nsudolc_path(arch: Arch) -> Option<String> {
    let filename = arch.nsudolc_filename();
    let dev_path = std::path::PathBuf::from("tools")
        .join("NSudo")
        .join(filename);
    if dev_path.exists() {
        return Some(dev_path.to_string_lossy().to_string());
    }
    let exe_dir = std::env::current_exe().ok()?;
    let bundled = exe_dir.join("tools").join("NSudo").join(filename);
    if bundled.exists() {
        return Some(bundled.to_string_lossy().to_string());
    }
    None
}

pub fn get_procdump_path(arch: Arch) -> Option<String> {
    let filename = arch.procdump_filename();
    let dev_path = std::path::PathBuf::from("tools")
        .join("ProcDump")
        .join(filename);
    if dev_path.exists() {
        return Some(dev_path.to_string_lossy().to_string());
    }
    let exe_dir = std::env::current_exe().ok()?;
    let bundled = exe_dir.join("tools").join("ProcDump").join(filename);
    if bundled.exists() {
        return Some(bundled.to_string_lossy().to_string());
    }
    None
}

// Delegated from uninstallation_feature
fn uninstall_feature_uninstall_for_all_users_in_dism(t: &Translator) -> String {
    crate::features::uninstallation_feature::uninstall_for_all_users_in_dism(t)
}

fn uninstall_feature_uninstall_pc_manager_beta(t: &Translator) -> String {
    crate::features::uninstallation_feature::uninstall_pc_manager_beta(t)
}

fn other_feature_repair_edge_wv2_setup(t: &Translator) -> String {
    crate::features::other_feature::repair_edge_wv2_setup(t)
}

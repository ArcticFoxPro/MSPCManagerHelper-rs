use std::os::windows::process::CommandExt;
use std::process::Command;

pub mod admin;
pub mod arch;
pub mod registry;
pub mod process;
pub mod system;

pub fn run_command_hidden(cmd: &str, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(cmd)
        .args(args)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .map_err(|e| e.to_string());

    match output {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        ),
        Err(e) => (-1, String::new(), e),
    }
}

pub fn run_powershell(command: &str) -> (i32, String, String) {
    run_command_hidden("powershell.exe", &["-NoProfile", "-Command", command])
}

pub fn run_cmd(command: &str) -> (i32, String, String) {
    run_command_hidden("cmd.exe", &["/C", command])
}

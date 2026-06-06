use crate::utils::registry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X64,
    Arm64,
    Unknown,
}

impl Arch {
    pub fn detect() -> Self {
        if let Some(val) = registry::read_string(
            "HKLM",
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            "PROCESSOR_ARCHITECTURE",
        ) {
            match val.as_str() {
                "AMD64" => Arch::X64,
                "ARM64" => Arch::Arm64,
                _ => Arch::Unknown,
            }
        } else {
            Arch::Unknown
        }
    }

    pub fn nsudolc_filename(&self) -> &str {
        match self {
            Arch::X64 => "NSudoLC_x64.exe",
            Arch::Arm64 => "NSudoLC_ARM64.exe",
            Arch::Unknown => "NSudoLC_x64.exe",
        }
    }

    pub fn procdump_filename(&self) -> &str {
        match self {
            Arch::X64 => "procdump64.exe",
            Arch::Arm64 => "procdump64a.exe",
            Arch::Unknown => "procdump64.exe",
        }
    }
}

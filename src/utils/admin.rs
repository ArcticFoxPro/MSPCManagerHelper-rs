use std::ffi::CString;
use std::os::raw::c_int;

#[link(name = "shell32")]
unsafe extern "system" {
    fn IsUserAnAdmin() -> c_int;
    fn ShellExecuteA(
        hwnd: *mut core::ffi::c_void,
        lpOperation: *const u8,
        lpFile: *const u8,
        lpParameters: *const u8,
        lpDirectory: *const u8,
        nShowCmd: c_int,
    ) -> isize;
}

pub fn is_administrator() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

pub fn run_as_administrator(exe_path: &str) {
    let operation = CString::new("runas").unwrap();
    let file = CString::new(exe_path).unwrap();
    unsafe {
        ShellExecuteA(
            std::ptr::null_mut(),
            operation.as_ptr() as *const u8,
            file.as_ptr() as *const u8,
            std::ptr::null(),
            std::ptr::null(),
            1,
        );
    }
}

pub fn is_devmode() -> bool {
    std::env::args().any(|a| a.to_lowercase() == "/devmode" || a.to_lowercase() == "-devmode")
}

pub fn is_debugdevmode() -> bool {
    std::env::args().any(|a| a.to_lowercase() == "/debugdevmode" || a.to_lowercase() == "-debugdevmode")
}

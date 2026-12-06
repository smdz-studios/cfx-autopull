use std::{path::{Path, PathBuf}, process::Command};

#[cfg(windows)]
pub fn wake_window() {
    use std::{ffi::c_void, ptr};
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn ShowWindow(window: *mut c_void, command: i32) -> i32;
        fn SetForegroundWindow(window: *mut c_void) -> i32;
    }
    let title: Vec<u16> = "CFX AutoPull".encode_utf16().chain(Some(0)).collect();
    unsafe {
        let window = FindWindowW(ptr::null(), title.as_ptr());
        if !window.is_null() { ShowWindow(window, 9); SetForegroundWindow(window); }
    }
}

#[cfg(windows)]
pub fn pick_folder() -> Option<PathBuf> { rfd::FileDialog::new().pick_folder() }
#[cfg(not(windows))]
pub fn pick_folder() -> Option<PathBuf> { None }

pub fn open_repository(path: &Path) -> Result<(), String> {
    if !path.is_dir() { return Err("Repository directory not found".into()); }
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("GitHub Desktop not found")?).join("GitHubDesktop");
    let mut candidates: Vec<_> = std::fs::read_dir(root).into_iter().flatten().flatten()
        .map(|entry| entry.path().join("GitHubDesktop.exe")).filter(|p| p.is_file()).collect();
    candidates.sort();
    let exe = candidates.pop().ok_or("GitHub Desktop not found")?;
    let mut arg = std::ffi::OsString::from("--cli-open=");
    arg.push(path);
    Command::new(exe).arg(arg).spawn().map(|_| ()).map_err(|e| e.to_string())
}

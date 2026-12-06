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
    let title: Vec<u16> = crate::WINDOW_TITLE.encode_utf16().chain(Some(0)).collect();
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

#[cfg(windows)]
pub fn save_log(text: &str) -> Result<(), String> {
    if let Some(path) = rfd::FileDialog::new().set_file_name("CFX-AutoPull-Activity.txt").add_filter("Text", &["txt"]).save_file() {
        std::fs::write(path, text).map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[cfg(not(windows))]
pub fn save_log(_: &str) -> Result<(), String> { Err("File dialog unavailable".into()) }

#[cfg(windows)]
pub fn online() -> bool {
    #[link(name = "wininet")]
    extern "system" { fn InternetGetConnectedState(flags: *mut u32, reserved: u32) -> i32; }
    let mut flags = 0;
    unsafe { InternetGetConnectedState(&mut flags, 0) != 0 }
}
#[cfg(not(windows))]
pub fn online() -> bool { true }

fn recent_desktop_paths() -> Vec<PathBuf> {
    use std::io::{Read, Seek, SeekFrom};
    let Some(appdata) = std::env::var_os("APPDATA") else { return Vec::new(); };
    let folder = PathBuf::from(appdata).join("GitHub Desktop/logs");
    let mut files: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "log")).collect();
    files.sort();
    let mut paths = Vec::new();
    for path in files.iter().rev().take(10) {
        let Ok(mut file) = std::fs::File::open(path) else { continue; };
        let Ok(length) = file.metadata().map(|m| m.len()) else { continue; };
        if file.seek(SeekFrom::Start(length.saturating_sub(2 * 1024 * 1024))).is_err() { continue; }
        let mut bytes = Vec::new();
        if file.take(2 * 1024 * 1024).read_to_end(&mut bytes).is_err() { continue; }
        for line in String::from_utf8_lossy(&bytes).lines() {
            if let Some((_, rest)) = line.split_once("[AppStore] adding repository at ") {
                if let Some(path) = rest.strip_suffix(" to store") {
                    let path = PathBuf::from(path);
                    if path.is_absolute() && path.join(".git").exists() { paths.push(path); }
                    if paths.len() >= 500 { return paths; }
                }
            }
        }
    }
    paths
}

pub fn discover(root: Option<PathBuf>) -> Vec<crate::config::Repository> {
    use std::collections::{HashSet, VecDeque};
    let mut queue = VecDeque::new();
    if let Some(root) = root { queue.push_back((root, 0)); }
    else {
        for path in recent_desktop_paths() { queue.push_back((path, 0)); }
        if let Some(home) = std::env::var_os("USERPROFILE") {
        let home = PathBuf::from(home);
        for root in [home.join("Documents/GitHub"), home.join("OneDrive/Documents/GitHub"), home.join("Documents")] {
            if root.is_dir() { queue.push_back((root, 0)); }
        }
    }
        }
    let Ok(exe) = crate::git::executable() else { return Vec::new(); };
    let mut visited = HashSet::new();
    let mut result = Vec::new();
    while let Some((path, depth)) = queue.pop_front() {
        if visited.len() >= 2500 || result.len() >= 200 { break; }
        let Ok(path) = path.canonicalize() else { continue; };
        if !visited.insert(path.clone()) { continue; }
        if path.join(".git").exists() {
            if let Ok((branch, _, _)) = crate::git::inspect(&exe, &path) {
                if crate::git::valid_branch(&branch) {
                    let display = path.to_string_lossy();
                    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    result.push(crate::config::Repository { path: if display.starts_with(r"\\?\UNC\") { format!(r"\\{}", &display[8..]) } else { display.strip_prefix(r"\\?\").unwrap_or(&display).to_owned() }, branch, resource: name, enabled: false, deploy: false });
                }
            }
            continue;
        }
        if depth >= 5 { continue; }
        for item in std::fs::read_dir(&path).into_iter().flatten().flatten() {
            if queue.len() >= 2500 { break; }
            if item.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink()) {
                let name = item.file_name().to_string_lossy().into_owned();
                if !name.starts_with('.') && !matches!(name.as_str(), "node_modules" | "target" | "AppData" | "cache" | "dist") {
                    queue.push_back((item.path(), depth + 1));
                }
            }
        }
    }
    result.sort_by(|a,b| a.path.cmp(&b.path));
    result
}

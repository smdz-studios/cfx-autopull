#[cfg(windows)]
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .map_err(|e| format!("Windows startup registry: {e}"))?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let path = exe.to_str().ok_or("Unsupported executable path")?;
        let command = format!("\"{path}\" --startup");
        key.set_value("CFX AutoPull", &command).map_err(|e| e.to_string())
    } else {
        match key.delete_value("CFX AutoPull") {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(not(windows))]
pub fn set_enabled(_: bool) -> Result<(), String> {
    Err("Windows startup is available only on Windows".into())
}

pub fn launched_by_windows() -> bool {
    std::env::args_os().skip(1).any(|arg| arg == "--startup")
}

#[cfg(windows)]
pub struct Instance(*mut std::ffi::c_void);

#[cfg(windows)]
impl Instance {
    pub fn acquire() -> Option<Self> {
        use std::{ffi::c_void, ptr};
        #[link(name = "kernel32")]
        extern "system" {
            fn CreateMutexW(attributes: *mut c_void, initial_owner: i32, name: *const u16) -> *mut c_void;
            fn GetLastError() -> u32;
            fn CloseHandle(handle: *mut c_void) -> i32;
        }
        #[link(name = "user32")]
        extern "system" {
            fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
            fn ShowWindow(window: *mut c_void, command: i32) -> i32;
            fn SetForegroundWindow(window: *mut c_void) -> i32;
        }
        let name: Vec<u16> = "Local\\SMDZ.CFXAutoPull".encode_utf16().chain(Some(0)).collect();
        unsafe {
            let handle = CreateMutexW(ptr::null_mut(), 0, name.as_ptr());
            if handle.is_null() { return None; }
            if GetLastError() == 183 {
                CloseHandle(handle);
                if !launched_by_windows() {
                    let title: Vec<u16> = crate::WINDOW_TITLE.encode_utf16().chain(Some(0)).collect();
                    let window = FindWindowW(ptr::null(), title.as_ptr());
                    if !window.is_null() {
                        ShowWindow(window, 9);
                        SetForegroundWindow(window);
                    }
                }
                return None;
            }
            Some(Self(handle))
        }
    }
}

#[cfg(windows)]
impl Drop for Instance {
    fn drop(&mut self) {
        #[link(name = "kernel32")]
        extern "system" { fn CloseHandle(handle: *mut std::ffi::c_void) -> i32; }
        unsafe { CloseHandle(self.0); }
    }
}

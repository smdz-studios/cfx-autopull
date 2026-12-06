//! Windows DPAPI, scoped to the current Windows user.

#[cfg(windows)]
mod platform {
    use std::{ffi::c_void, ptr, slice};

    #[repr(C)]
    struct Blob {
        len: u32,
        data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(input: *const Blob, description: *const u16, entropy: *const Blob,
            reserved: *mut c_void, prompt: *mut c_void, flags: u32, output: *mut Blob) -> i32;
        fn CryptUnprotectData(input: *const Blob, description: *mut *mut u16, entropy: *const Blob,
            reserved: *mut c_void, prompt: *mut c_void, flags: u32, output: *mut Blob) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    const UI_FORBIDDEN: u32 = 1;

    fn transform(input: &[u8], protect: bool) -> Result<Vec<u8>, String> {
        if input.is_empty() || input.len() > u32::MAX as usize {
            return Err("Invalid credential data".into());
        }
        let blob = Blob { len: input.len() as u32, data: input.as_ptr() as *mut u8 };
        let mut output = Blob { len: 0, data: ptr::null_mut() };
        let ok = unsafe {
            if protect {
                CryptProtectData(&blob, ptr::null(), ptr::null(), ptr::null_mut(), ptr::null_mut(), UI_FORBIDDEN, &mut output)
            } else {
                CryptUnprotectData(&blob, ptr::null_mut(), ptr::null(), ptr::null_mut(), ptr::null_mut(), UI_FORBIDDEN, &mut output)
            }
        };
        if ok == 0 || output.data.is_null() {
            if !output.data.is_null() {
                unsafe { LocalFree(output.data.cast()); }
            }
            return Err("Windows credential protection failed".into());
        }
        let result = unsafe {
            let bytes = slice::from_raw_parts(output.data, output.len as usize).to_vec();
            if !protect {
                for i in 0..output.len as usize {
                    ptr::write_volatile(output.data.add(i), 0);
                }
            }
            LocalFree(output.data.cast());
            bytes
        };
        Ok(result)
    }

    pub fn protect(password: &str) -> Result<Vec<u8>, String> {
        transform(password.as_bytes(), true)
    }

    pub fn unprotect(data: &[u8]) -> Result<String, String> {
        String::from_utf8(transform(data, false)?).map_err(|_| "Invalid saved credential".into())
    }
}

#[cfg(windows)]
pub use platform::{protect, unprotect};

#[cfg(not(windows))]
pub fn protect(_: &str) -> Result<Vec<u8>, String> {
    Err("Persistent credentials are only supported on Windows".into())
}

#[cfg(not(windows))]
pub fn unprotect(_: &[u8]) -> Result<String, String> {
    Err("Persistent credentials are only supported on Windows".into())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn dpapi_round_trip() {
        let password = "example-test-password";
        let encrypted = protect(password).expect("protect");
        assert_ne!(encrypted, password.as_bytes());
        assert_eq!(unprotect(&encrypted).expect("unprotect"), password);
    }

    #[test]
    fn invalid_ciphertext_is_rejected() {
        assert!(unprotect(b"invalid ciphertext").is_err());
    }
}

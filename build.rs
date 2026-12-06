#[path = "src/app_icon.rs"]
mod app_icon;

fn main() {
    println!("cargo:rerun-if-changed=src/app_icon.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let size = 64u32;
    let pixels = app_icon::rgba(size);
    let mut ico = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    let bytes = 40 + size * size * 4 + 8 * size;
    ico.extend_from_slice(&bytes.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    for value in [40u32, size, size * 2] { ico.extend_from_slice(&value.to_le_bytes()); }
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    for value in [0u32, size * size * 4, 0, 0, 0, 0] { ico.extend_from_slice(&value.to_le_bytes()); }
    for y in (0..size as usize).rev() {
        for x in 0..size as usize {
            let i = (y * size as usize + x) * 4;
            ico.extend_from_slice(&[pixels[i+2], pixels[i+1], pixels[i], pixels[i+3]]);
        }
    }
    ico.resize(22 + bytes as usize, 0);
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("app.ico");
    std::fs::write(&path, ico).unwrap();
    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon(path.to_str().unwrap()).compile().unwrap();
}

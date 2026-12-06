use std::path::PathBuf;

pub fn missing_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("eden-test-missing-{}-{name}", std::process::id()))
}

#[cfg(windows)]
pub fn init_com() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
    }
}

/// Linux has no COM; the shell-operation tests run against the plain
/// filesystem implementations there.
#[cfg(target_os = "linux")]
pub fn init_com() {}

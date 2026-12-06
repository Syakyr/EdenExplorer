//! Copy/move execution for "paste here". Windows goes through the shell's
//! `IFileOperation` (undo support, progress, conflict UI); Linux does the
//! filesystem operation directly.

#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
#[cfg(windows)]
use windows::Win32::UI::Shell::{
    FILEOPERATION_FLAGS, FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName,
};
#[cfg(windows)]
use windows::core::{PCWSTR, Result};

#[cfg(windows)]
fn same_drive(a: &Path, b: &Path) -> bool {
    a.components().next() == b.components().next()
}

#[cfg(windows)]
pub fn show_copy_move_dialog(sources: Vec<PathBuf>, destination: &PathBuf) -> Result<()> {
    if sources.is_empty() {
        return Ok(());
    }

    unsafe {
        let result = (|| {
            let file_op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;

            // Minimal flags (safe default)
            file_op.SetOperationFlags(FILEOPERATION_FLAGS(0))?;

            // Destination
            let dest_w: Vec<u16> = destination
                .as_os_str()
                .encode_wide()
                .chain(Some(0))
                .collect();

            let dest_item: IShellItem = SHCreateItemFromParsingName(PCWSTR(dest_w.as_ptr()), None)?;

            for src in &sources {
                let src_w: Vec<u16> = src.as_os_str().encode_wide().chain(Some(0)).collect();

                let src_item: IShellItem =
                    SHCreateItemFromParsingName(PCWSTR(src_w.as_ptr()), None)?;

                if same_drive(src, destination) {
                    // 4th argument is the rename-to item; keep None for same-name move/copy.
                    file_op.MoveItem(&src_item, Some(&dest_item), None, None)?;
                } else {
                    file_op.CopyItem(&src_item, Some(&dest_item), None, None)?;
                }
            }

            file_op.PerformOperations()?;

            Ok(())
        })();

        result
    }
}

/// True when both paths live on the same mounted filesystem, so a rename
/// suffices and a copy would be wasted work.
/// st_dev via stat(2); std's Metadata does not expose the device id.
/// glibc's struct stat starts with st_dev (u64) on this ABI, so an
/// oversized u64 buffer is enough.
#[cfg(target_os = "linux")]
fn file_system_id(path: &Path) -> std::io::Result<u64> {
    unsafe extern "C" {
        fn stat(path: *const std::ffi::c_char, buf: *mut u64) -> i32;
    }

    let c_path = std::ffi::CString::new(path.as_os_str().to_string_lossy().as_bytes())
        .map_err(|_| std::io::Error::other("path contains a NUL byte"))?;
    let mut buf = [0u64; 8];
    if unsafe { stat(c_path.as_ptr(), buf.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(buf[0])
}

#[cfg(target_os = "linux")]
fn same_filesystem(a: &Path, b: &Path) -> std::io::Result<bool> {
    Ok(file_system_id(a)? == file_system_id(b)?)
}

#[cfg(target_os = "linux")]
fn copy_into(src: &Path, dest_dir: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        let target = dest_dir.join(src.file_name().expect("directory has a name"));
        std::fs::create_dir_all(&target)?;
        for entry in std::fs::read_dir(src)? {
            copy_into(&entry?.path(), &target)?;
        }
        Ok(())
    } else {
        std::fs::copy(
            src,
            dest_dir.join(src.file_name().expect("file has a name")),
        )?;
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub fn show_copy_move_dialog(sources: Vec<PathBuf>, destination: &PathBuf) -> std::io::Result<()> {
    if sources.is_empty() {
        return Ok(());
    }

    for src in &sources {
        let name = src
            .file_name()
            .ok_or_else(|| std::io::Error::other(format!("{} has no name", src.display())))?;

        if same_filesystem(src, destination)? {
            std::fs::rename(src, destination.join(name))?;
        } else {
            copy_into(src, destination)?;
        }
    }

    Ok(())
}

use crate::core::fs::{MY_PC_PATH, MY_RECYCLE_BIN_PATH};
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use rust_embed::RustEmbed;
use std::borrow::Cow;
#[cfg(windows)]
use std::ffi::c_void;
#[cfg(windows)]
use std::mem::size_of;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Mutex;
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::Duration;
use unic_langid::LanguageIdentifier;
#[cfg(windows)]
use windows::Win32::Foundation::CloseHandle;
#[cfg(windows)]
use windows::Win32::Foundation::ERROR_ALREADY_EXISTS;
#[cfg(windows)]
use windows::Win32::Foundation::HANDLE;
#[cfg(windows)]
use windows::Win32::Foundation::{GetLastError, HWND, LPARAM, WPARAM};
#[cfg(windows)]
use windows::Win32::Globalization::GetUserDefaultUILanguage;
#[cfg(windows)]
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
#[cfg(windows)]
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SW_RESTORE, SendMessageW, SetForegroundWindow, ShowWindow, WM_COPYDATA,
};
#[cfg(windows)]
use windows::core::PCWSTR;

#[derive(RustEmbed)]
#[folder = "locales/"]
struct LaunchLocalizations;

const INSTANCE_MUTEX: &str = "Local\\EdenExplorer.SingleInstance.v1";
const WINDOW_TITLE: &str = "EdenExplorer";
const COPYDATA_ID: usize = 0x4544_454e;
static FORWARDED_PATHS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
#[cfg(windows)]
const LANGUAGE_MAP: &[(u16, &str)] = &[
    // English
    (0x0409, "en-US"),
    (0x0809, "en-US"),
    (0x0C09, "en-US"),
    (0x1009, "en-US"),
    (0x1409, "en-US"),
    (0x1809, "en-US"),
    (0x1C09, "en-US"),
    (0x2009, "en-US"),
    (0x2409, "en-US"),
    (0x2809, "en-US"),
    (0x2C09, "en-US"),
    (0x3009, "en-US"),
    (0x3409, "en-US"),
    // Indonesian
    (0x0421, "id-ID"),
    // Japanese
    (0x0411, "ja-JP"),
    // Chinese
    (0x0404, "zh-TW"),
    (0x0804, "zh-CN"),
    (0x0C04, "zh-HK"),
];

/// Windows: owns the single-instance mutex handle.
#[cfg(windows)]
pub struct InstanceGuard {
    handle: HANDLE,
}

/// Linux: owns the flock'd lock file; dropping it closes the file and
/// releases the lock.
#[cfg(target_os = "linux")]
pub struct InstanceGuard {
    _lock: std::fs::File,
}

#[derive(Debug, Default)]
pub struct LaunchOptions {
    pub paths: Vec<PathBuf>,
    pub new_window: bool,
}

#[derive(Debug)]
pub enum LaunchError {
    UnknownOption(String),
    InvalidDirectory(PathBuf),
    MutexCreate(String),
    WindowNotReady,
    WindowRejected,
}

impl LaunchError {
    pub fn message(&self) -> String {
        let i18n = LaunchI18n::new();

        match self {
            Self::UnknownOption(option) => {
                let mut args = FluentArgs::new();
                args.set("option", option.as_str());
                i18n.tr_args("launch-unknown-option", &args)
            }

            Self::InvalidDirectory(path) => {
                let mut args = FluentArgs::new();
                args.set("path", path.display().to_string());
                i18n.tr_args("launch-invalid-directory", &args)
            }

            Self::MutexCreate(error) => {
                let mut args = FluentArgs::new();
                args.set("error", error.as_str());
                i18n.tr_args("launch-mutex-create", &args)
            }

            Self::WindowNotReady => i18n.tr("launch-window-not-ready"),

            Self::WindowRejected => i18n.tr("launch-window-rejected"),
        }
    }
}

struct LaunchI18n {
    primary: FluentBundle<FluentResource>,
    fallback: FluentBundle<FluentResource>,
}

impl LaunchI18n {
    fn new() -> Self {
        let locale = system_locale();
        println!("Windows locale: {}", locale);

        let langid = LanguageIdentifier::from_str(&locale)
            .unwrap_or_else(|_| LanguageIdentifier::from_str("en-US").unwrap());

        let mut primary = FluentBundle::new(vec![langid]);
        primary.set_use_isolating(false);
        load_locale(&mut primary, &locale);

        let mut fallback = FluentBundle::new(vec![LanguageIdentifier::from_str("en-US").unwrap()]);
        fallback.set_use_isolating(false);
        load_locale(&mut fallback, "en-US");

        Self { primary, fallback }
    }

    fn format_bundle(
        bundle: &FluentBundle<FluentResource>,
        key: &str,
        args: Option<&FluentArgs>,
    ) -> Option<String> {
        let message = bundle.get_message(key)?;
        let pattern = message.value()?;

        let mut errors = Vec::new();

        Some(
            bundle
                .format_pattern(pattern, args, &mut errors)
                .to_string(),
        )
    }

    fn tr(&self, key: &str) -> String {
        Self::format_bundle(&self.primary, key, None)
            .or_else(|| Self::format_bundle(&self.fallback, key, None))
            .unwrap_or_else(|| key.to_string())
    }

    fn tr_args(&self, key: &str, args: &FluentArgs) -> String {
        Self::format_bundle(&self.primary, key, Some(args))
            .or_else(|| Self::format_bundle(&self.fallback, key, Some(args)))
            .unwrap_or_else(|| key.to_string())
    }
}

#[cfg(windows)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.handle);
            let _ = CloseHandle(self.handle);
        }
    }
}

#[cfg(target_os = "linux")]
pub fn system_locale() -> String {
    sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string())
}

#[cfg(windows)]
pub fn system_locale() -> String {
    let langid = unsafe { GetUserDefaultUILanguage() };

    LANGUAGE_MAP
        .iter()
        .find(|(id, _)| *id == langid)
        .map(|(_, locale)| (*locale).to_string())
        .unwrap_or_else(|| "en-US".to_string())
}

pub fn parse_args<I, S>(args: I) -> Result<LaunchOptions, LaunchError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut options = LaunchOptions::default();
    let mut after_double_dash = false;

    for raw in args.into_iter().skip(1) {
        let arg = raw.into();
        if !after_double_dash && arg == "--" {
            after_double_dash = true;
        } else if !after_double_dash && arg == "--new-window" {
            options.new_window = true;
        } else if !after_double_dash && arg.starts_with('-') {
            return Err(LaunchError::UnknownOption(arg));
        } else if !arg.is_empty() {
            options.paths.push(normalize_path(PathBuf::from(arg)));
        }
    }

    Ok(options)
}

pub fn existing_directories(options: &LaunchOptions) -> Result<Vec<PathBuf>, LaunchError> {
    let mut paths = Vec::with_capacity(options.paths.len());

    for path in &options.paths {
        if !is_virtual_path(path) && !path.is_dir() {
            return Err(LaunchError::InvalidDirectory(path.clone()));
        }

        paths.push(path.clone());
    }

    Ok(paths)
}

#[cfg(target_os = "linux")]
fn runtime_dir() -> PathBuf {
    dirs::runtime_dir().unwrap_or_else(std::env::temp_dir)
}

/// Primary instance: listen for paths forwarded by later launches over a
/// unix socket in the runtime dir (user-only by construction).
#[cfg(target_os = "linux")]
fn spawn_path_listener(lock_path: &Path) {
    use std::io::Read;
    use std::os::unix::net::UnixListener;

    let sock_path = lock_path.with_extension("sock");
    let _ = std::fs::remove_file(&sock_path);
    let Ok(listener) = UnixListener::bind(&sock_path) else {
        return;
    };

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = String::new();
            if stream.read_to_string(&mut buf).is_err() {
                continue;
            }
            let paths: Vec<PathBuf> = buf
                .lines()
                .map(PathBuf::from)
                .filter(|path| is_virtual_path(path) || path.is_dir())
                .collect();
            if paths.is_empty() {
                continue;
            }
            if let Ok(mut pending) = FORWARDED_PATHS.lock() {
                pending.extend(paths);
            }
            crate::gui::windows::windowsoverrides::request_repaint();
        }
        let _ = std::fs::remove_file(&sock_path);
    });
}

#[cfg(target_os = "linux")]
pub fn acquire_or_forward(paths: &[PathBuf]) -> Result<Option<InstanceGuard>, LaunchError> {
    use std::os::unix::io::AsRawFd;

    unsafe extern "C" {
        fn flock(fd: i32, operation: i32) -> i32;
    }
    const LOCK_EX_NB: i32 = 0x2 | 0x4;

    let lock_path = runtime_dir().join("EdenExplorer.SingleInstance.lock");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|e| LaunchError::MutexCreate(e.to_string()))?;

    if unsafe { flock(file.as_raw_fd(), LOCK_EX_NB) } != 0 {
        // Another instance holds the lock: forward and exit.
        return forward_paths_linux(paths).map(|_| None);
    }

    spawn_path_listener(&lock_path);
    Ok(Some(InstanceGuard { _lock: file }))
}

#[cfg(windows)]
pub fn acquire_or_forward(paths: &[PathBuf]) -> Result<Option<InstanceGuard>, LaunchError> {
    let name = wide(INSTANCE_MUTEX);
    let handle = unsafe { CreateMutexW(None, true, PCWSTR(name.as_ptr())) }
        .map_err(|e| LaunchError::MutexCreate(e.to_string()))?;

    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        let result = forward_paths(paths);
        unsafe {
            let _ = CloseHandle(handle);
        }
        result.map(|_| None)
    } else {
        Ok(Some(InstanceGuard { handle }))
    }
}

#[cfg(windows)]
pub fn receive_copydata(lparam: LPARAM) -> bool {
    let data = unsafe { (lparam.0 as *const COPYDATASTRUCT).as_ref() };
    let Some(data) = data else { return false };
    if data.dwData != COPYDATA_ID || data.cbData == 0 || data.lpData.is_null() {
        return false;
    }

    let units = data.cbData as usize / size_of::<u16>();
    let words = unsafe { std::slice::from_raw_parts(data.lpData as *const u16, units) };
    let paths = words
        .split(|unit| *unit == 0)
        .take_while(|part| !part.is_empty())
        .map(String::from_utf16_lossy)
        .map(PathBuf::from)
        .filter(|path| is_virtual_path(path) || path.is_dir())
        .collect::<Vec<_>>();
    if let Ok(mut pending) = FORWARDED_PATHS.lock() {
        pending.extend(paths);
    }
    true
}

pub fn take_forwarded_paths() -> Vec<PathBuf> {
    FORWARDED_PATHS
        .lock()
        .map(|mut paths| std::mem::take(&mut *paths))
        .unwrap_or_default()
}

#[cfg(windows)]
fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn load_locale(bundle: &mut FluentBundle<FluentResource>, locale: &str) {
    let path = format!("{}/main.ftl", locale);
    let file = match LaunchLocalizations::get(&path) {
        Some(file) => file,
        None => {
            println!("Missing locale file: {}", path);
            return;
        }
    };

    let source = match file.data {
        Cow::Borrowed(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_owned(),
            Err(e) => {
                println!("UTF-8 error: {:?}", e);
                return;
            }
        },
        Cow::Owned(bytes) => match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(e) => {
                println!("UTF-8 error: {:?}", e);
                return;
            }
        },
    };

    let resource = match FluentResource::try_new(source) {
        Ok(resource) => resource,
        Err((_, errors)) => {
            println!("Fluent parse errors: {:?}", errors);
            return;
        }
    };

    if let Err(errors) = bundle.add_resource(resource) {
        println!("add_resource errors: {:?}", errors);
    }
}

/// Linux forwarding: newline-joined paths over the runtime-dir unix socket.
#[cfg(target_os = "linux")]
fn forward_paths_linux(paths: &[PathBuf]) -> Result<(), LaunchError> {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let sock_path = runtime_dir().join("EdenExplorer.SingleInstance.sock");
    let mut stream = UnixStream::connect(&sock_path).map_err(|_| LaunchError::WindowNotReady)?;
    let payload: Vec<String> = paths
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    stream
        .write_all(payload.join("\n").as_bytes())
        .map_err(|_| LaunchError::WindowRejected)?;
    stream.flush().ok();
    Ok(())
}

#[cfg(windows)]
fn forward_paths(paths: &[PathBuf]) -> Result<(), LaunchError> {
    let mut payload: Vec<u16> = Vec::new();
    for path in paths {
        payload.extend(path.as_os_str().encode_wide());
        payload.push(0);
    }
    payload.push(0);

    let title = wide(WINDOW_TITLE);
    let mut hwnd = HWND::default();
    for _ in 0..30 {
        hwnd = unsafe { FindWindowW(None, PCWSTR(title.as_ptr())) }.unwrap_or_default();
        if !hwnd.is_invalid() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    if hwnd.is_invalid() {
        return Err(LaunchError::WindowNotReady);
    }

    let data = COPYDATASTRUCT {
        dwData: COPYDATA_ID,
        cbData: (payload.len() * size_of::<u16>()) as u32,
        lpData: payload.as_ptr() as *mut c_void,
    };
    let mut delivered = false;
    for _ in 0..20 {
        let result = unsafe {
            SendMessageW(
                hwnd,
                WM_COPYDATA,
                Some(WPARAM(0)),
                Some(LPARAM(&data as *const COPYDATASTRUCT as isize)),
            )
        };
        if result.0 != 0 {
            delivered = true;
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    if !delivered {
        return Err(LaunchError::WindowRejected);
    }
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
    Ok(())
}

pub fn normalize_path(path: PathBuf) -> PathBuf {
    let value = path.to_string_lossy();

    if value.eq_ignore_ascii_case(MY_PC_PATH)
        || value.eq_ignore_ascii_case("file:\\")
        || value.eq_ignore_ascii_case("shell:MyComputerFolder")
    {
        return PathBuf::from(MY_PC_PATH);
    }

    if value.eq_ignore_ascii_case(MY_RECYCLE_BIN_PATH)
        || value.eq_ignore_ascii_case("shell:RecycleBinFolder")
    {
        return PathBuf::from(MY_RECYCLE_BIN_PATH);
    }

    path
}

pub fn is_virtual_path(path: &Path) -> bool {
    matches!(
        path.to_string_lossy().as_ref(),
        MY_PC_PATH | MY_RECYCLE_BIN_PATH
    )
}

#[cfg(test)]
#[path = "../../tests/unit/launch.rs"]
mod tests;

//! Linux backend. Stubs where a Windows service has no counterpart yet;
//! each one says what the real implementation needs.

/// Opaque stand-in for `HWND`. Linux window functions in the GUI layer take
/// or pass this without ever inspecting it; winit owns the real window.
#[derive(Clone, Copy, Default)]
pub struct WindowHandle;

/// APIs that take an `isize` window handle on Windows get 0 here; the Linux
/// backend never has a raw handle to pass.
pub fn window_handle_value(_hwnd: Option<WindowHandle>) -> isize {
    0
}

/// No COM on Linux. Shell integrations (portal file dialogs, icon theme
/// lookups) initialize per call, so there is nothing to do at startup.
pub fn init_os_services() {}

/// COSMIC and other Wayland compositors draw native decorations. Eden's
/// frameless chrome relies on Win32 window hooks that do not exist here.
pub fn custom_chrome() -> bool {
    false
}

/// Primary monitor size before the window exists. winit cannot report a
/// monitor until a window is created, so this falls back to a common
/// default: centering still works, and FullScreen mode gets corrected once
/// the window is mapped. Replace with a winit monitor query if the default
/// ever misizes a real window.
pub fn screen_size() -> (f32, f32) {
    (1920.0, 1080.0)
}

/// No modal system before the window loop exists; the launch error already
/// reached stderr through `show_launch_error`.
pub fn show_fatal_error(message: &str) {
    eprintln!("EdenExplorer: {message}");
}

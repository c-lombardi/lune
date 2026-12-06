#![expect(unsafe_code, reason = "creating and destroying a Win32 window")]

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WINDOW_STYLE,
};
use windows::core::w;

pub struct HiddenWindow(HWND);

impl HiddenWindow {
    /// Must be called on the Qt (main) thread, whose event loop pumps
    /// the window's messages.
    pub fn new() -> windows::core::Result<Self> {
        // SAFETY: plain FFI with valid arguments; the built-in STATIC class
        // needs no registration, and the handle is owned by the result.
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!("Lune"),
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
        }?;
        Ok(Self(hwnd))
    }

    pub fn hwnd(&self) -> *mut std::ffi::c_void {
        self.0.0
    }
}

impl Drop for HiddenWindow {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateWindowExW on this thread and
        // is destroyed only here.
        if let Err(err) = unsafe { DestroyWindow(self.0) } {
            tracing::debug!(%err, "could not destroy the media controls window");
        }
    }
}

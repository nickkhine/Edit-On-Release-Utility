use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyNameTextW, MAPVK_VK_TO_VSC, MapVirtualKeyW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};

use crate::APP_NAME;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Two instances would double every beep, so only allow one per user session.
/// The mutex handle is intentionally never closed; Windows releases it when the process exits.
pub fn already_running() -> bool {
    let name = wide("Local\\EditOnReleaseTrainer");
    unsafe {
        let handle = CreateMutexW(null(), 0, name.as_ptr());
        !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS
    }
}

pub fn show_message(text: &str) {
    let text = wide(text);
    let caption = wide(APP_NAME);
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

/// Human-readable name for a virtual-key code using the active keyboard layout (e.g. "E", "F8", "Space").
pub fn key_name(vk: u16) -> String {
    let scan_code = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) };
    let mut lparam = (scan_code as i32) << 16;
    // Navigation keys share scan codes with the numpad; the extended bit picks the non-numpad name.
    if matches!(vk, 0x21..=0x28 | 0x2D | 0x2E | 0x5B..=0x5D | 0x6F | 0x90) {
        lparam |= 1 << 24;
    }
    let mut buf = [0u16; 64];
    let len = unsafe { GetKeyNameTextW(lparam, buf.as_mut_ptr(), buf.len() as i32) };
    if len > 0 {
        String::from_utf16_lossy(&buf[..len as usize])
    } else {
        format!("Key 0x{vk:02X}")
    }
}

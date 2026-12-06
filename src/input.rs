//! Global input detection via the Windows Raw Input API.
//!
//! Raw Input is used instead of low-level hooks (WH_KEYBOARD_LL / WH_MOUSE_LL, which is what
//! pynput uses) because hooks sit *in* the input chain: Windows waits for the hook callback before
//! delivering each key press and mouse move to the game. Raw Input is a passive copy of the event,
//! so this app cannot add input latency to Fortnite, and it runs on its own high-priority thread so
//! it is never blocked by UI rendering.

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;

use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    RegisterClassW, WM_INPUT, WNDCLASSW,
};

use crate::audio::Sound;
use crate::binding::{Binding, MouseButton, VK_ESCAPE};
use crate::shared::Shared;
use crate::win;

const RI_KEY_BREAK: u16 = 0x01;
const RI_MOUSE_LEFT_BUTTON_DOWN: u16 = 0x0001;
const RI_MOUSE_LEFT_BUTTON_UP: u16 = 0x0002;
const RI_MOUSE_RIGHT_BUTTON_DOWN: u16 = 0x0004;
const RI_MOUSE_MIDDLE_BUTTON_DOWN: u16 = 0x0010;
const RI_MOUSE_BUTTON_4_DOWN: u16 = 0x0040;
const RI_MOUSE_BUTTON_5_DOWN: u16 = 0x0100;

const HID_USAGE_PAGE_GENERIC: u16 = 0x01;
const HID_USAGE_MOUSE: u16 = 0x02;
const HID_USAGE_KEYBOARD: u16 = 0x06;

pub fn spawn(shared: Arc<Shared>) {
    thread::Builder::new()
        .name("raw-input".into())
        .spawn(move || {
            if let Err(message) = run(shared) {
                win::show_message(&format!("Could not start input detection: {message}"));
            }
        })
        .expect("failed to spawn input thread");
}

enum RawEvent {
    Key { vk: u16, down: bool },
    Mouse { button_flags: u16 },
}

fn run(shared: Arc<Shared>) -> Result<(), &'static str> {
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);

        let class_name = win::wide("EditOnReleaseTrainerRawInput");
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(DefWindowProcW),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return Err("RegisterClassW failed");
        }

        // Message-only window: invisible, exists purely as the target for WM_INPUT.
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err("CreateWindowExW failed");
        }

        // RIDEV_INPUTSINK delivers input even while another window (the game) has focus.
        let devices = [HID_USAGE_MOUSE, HID_USAGE_KEYBOARD].map(|usage| RAWINPUTDEVICE {
            usUsagePage: HID_USAGE_PAGE_GENERIC,
            usUsage: usage,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        });
        if RegisterRawInputDevices(
            devices.as_ptr(),
            devices.len() as u32,
            size_of::<RAWINPUTDEVICE>() as u32,
        ) == 0
        {
            return Err("RegisterRawInputDevices failed");
        }

        let mut detector = Detector::new(shared);
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_INPUT {
                if let Some(event) = read_raw_input(msg.lParam as HRAWINPUT) {
                    detector.handle(event);
                }
            }
            // Raw input requires DefWindowProc to run for WM_INPUT so Windows can free the event.
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

fn read_raw_input(handle: HRAWINPUT) -> Option<RawEvent> {
    unsafe {
        let mut raw: RAWINPUT = zeroed();
        let mut size = size_of::<RAWINPUT>() as u32;
        let read = GetRawInputData(
            handle,
            RID_INPUT,
            &mut raw as *mut RAWINPUT as *mut _,
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if read == 0 || read == u32::MAX {
            return None;
        }
        match raw.header.dwType {
            RIM_TYPEKEYBOARD => {
                let keyboard = raw.data.keyboard;
                // 0xFF is a fake key Windows emits as part of some escape sequences.
                (keyboard.VKey != 0 && keyboard.VKey < 0xFF).then_some(RawEvent::Key {
                    vk: keyboard.VKey,
                    down: keyboard.Flags & RI_KEY_BREAK == 0,
                })
            }
            RIM_TYPEMOUSE => Some(RawEvent::Mouse {
                button_flags: raw.data.mouse.Anonymous.Anonymous.usButtonFlags,
            }),
            _ => None,
        }
    }
}

struct Detector {
    shared: Arc<Shared>,
    left_down: bool,
    /// Holding a key generates auto-repeat key-downs; only the initial press should count.
    keys_down: [bool; 256],
}

impl Detector {
    fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            left_down: false,
            keys_down: [false; 256],
        }
    }

    fn handle(&mut self, event: RawEvent) {
        match event {
            RawEvent::Key { vk, down } => {
                let was_down = std::mem::replace(&mut self.keys_down[vk as usize & 0xFF], down);
                if down && !was_down {
                    self.on_press(Binding::Key(vk));
                }
            }
            RawEvent::Mouse { button_flags } => {
                if button_flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0 {
                    self.left_down = true;
                }
                if button_flags & RI_MOUSE_LEFT_BUTTON_UP != 0 {
                    self.left_down = false;
                }
                for (flag, button) in [
                    (RI_MOUSE_RIGHT_BUTTON_DOWN, MouseButton::Right),
                    (RI_MOUSE_MIDDLE_BUTTON_DOWN, MouseButton::Middle),
                    (RI_MOUSE_BUTTON_4_DOWN, MouseButton::Back),
                    (RI_MOUSE_BUTTON_5_DOWN, MouseButton::Forward),
                ] {
                    if button_flags & flag != 0 {
                        self.on_press(Binding::Mouse(button));
                    }
                }
            }
        }
    }

    fn on_press(&mut self, pressed: Binding) {
        let shared = &self.shared;
        let bindings = shared.bindings();

        if let Some(target) = bindings.capturing {
            if pressed == Binding::Key(VK_ESCAPE) {
                shared.cancel_capture();
            } else {
                shared.bind(target, pressed);
            }
            shared.request_repaint();
        } else if pressed == bindings.toggle {
            shared.toggle_enabled();
        } else if pressed == bindings.edit && self.left_down && shared.is_enabled() {
            shared.audio.play(Sound::Mistake);
            shared.mistakes.fetch_add(1, Ordering::Relaxed);
            shared.request_repaint();
        }
    }
}

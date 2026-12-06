use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use eframe::egui;

use crate::audio::{Audio, Sound};
use crate::binding::Binding;
use crate::config::Config;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Edit,
    Toggle,
}

#[derive(Clone, Copy, Debug)]
pub struct Bindings {
    pub edit: Binding,
    pub toggle: Binding,
    /// Set while the UI is waiting for the user to press a new key for `Target`.
    pub capturing: Option<Target>,
}

/// State shared between the UI thread and the raw input thread.
pub struct Shared {
    pub audio: Arc<Audio>,
    pub mistakes: AtomicU32,
    enabled: AtomicBool,
    bindings: Mutex<Bindings>,
    repaint: OnceLock<egui::Context>,
}

impl Shared {
    pub fn new(audio: Arc<Audio>, config: &Config) -> Self {
        Self {
            audio,
            mistakes: AtomicU32::new(0),
            enabled: AtomicBool::new(true),
            bindings: Mutex::new(Bindings {
                edit: config.edit_binding,
                toggle: config.toggle_binding,
                capturing: None,
            }),
            repaint: OnceLock::new(),
        }
    }

    pub fn set_repaint_context(&self, ctx: egui::Context) {
        let _ = self.repaint.set(ctx);
    }

    /// Wakes the UI so changes made from the input thread show up immediately.
    pub fn request_repaint(&self) {
        if let Some(ctx) = self.repaint.get() {
            ctx.request_repaint();
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }

    pub fn toggle_enabled(&self) {
        let now_enabled = !self.enabled.fetch_xor(true, Ordering::AcqRel);
        self.audio
            .play(if now_enabled { Sound::On } else { Sound::Off });
        self.request_repaint();
    }

    pub fn bindings(&self) -> Bindings {
        *self.lock()
    }

    pub fn begin_capture(&self, target: Target) {
        self.lock().capturing = Some(target);
    }

    pub fn cancel_capture(&self) {
        self.lock().capturing = None;
    }

    /// Returns false (and keeps capturing) if `binding` is already used by the other action.
    pub fn bind(&self, target: Target, binding: Binding) -> bool {
        let mut guard = self.lock();
        let bindings = &mut *guard;
        let (slot, other) = match target {
            Target::Edit => (&mut bindings.edit, bindings.toggle),
            Target::Toggle => (&mut bindings.toggle, bindings.edit),
        };
        if binding == other {
            return false;
        }
        *slot = binding;
        bindings.capturing = None;
        true
    }

    fn lock(&self) -> MutexGuard<'_, Bindings> {
        self.bindings
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

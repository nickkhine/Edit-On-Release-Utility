use serde::{Deserialize, Serialize};

use crate::win;

pub const VK_ESCAPE: u16 = 0x1B;
const VK_E: u16 = 0x45;
const VK_F8: u16 = 0x77;

/// Left click is deliberately not bindable: it is the "holding a build" half of the detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButton {
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Binding {
    /// Windows virtual-key code.
    Key(u16),
    Mouse(MouseButton),
}

impl Binding {
    pub const DEFAULT_EDIT: Binding = Binding::Key(VK_E);
    pub const DEFAULT_TOGGLE: Binding = Binding::Key(VK_F8);

    pub fn label(self) -> String {
        match self {
            Binding::Key(vk) => win::key_name(vk),
            Binding::Mouse(MouseButton::Right) => "Right Click".to_owned(),
            Binding::Mouse(MouseButton::Middle) => "Middle Click".to_owned(),
            Binding::Mouse(MouseButton::Back) => "Mouse 4".to_owned(),
            Binding::Mouse(MouseButton::Forward) => "Mouse 5".to_owned(),
        }
    }
}

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::binding::Binding;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 0..=100
    pub volume: u32,
    pub edit_binding: Binding,
    pub toggle_binding: Binding,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            volume: 70,
            edit_binding: Binding::DEFAULT_EDIT,
            toggle_binding: Binding::DEFAULT_TOGGLE,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let mut config: Config = path()
            .and_then(|p| fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        config.volume = config.volume.min(100);
        if config.edit_binding == config.toggle_binding {
            config.edit_binding = Binding::DEFAULT_EDIT;
            config.toggle_binding = Binding::DEFAULT_TOGGLE;
        }
        config
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

fn path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| {
        PathBuf::from(dir)
            .join("EditOnReleaseTrainer")
            .join("config.json")
    })
}

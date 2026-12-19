use serde::{Deserialize, Serialize};

pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub version: u32,
    pub device: DeviceConfig,
    pub layers: Vec<LayerConfig>,
    pub scripts: Vec<Script>,
    #[serde(default)]
    pub settings: Settings,
}

impl Config {
    /// More than one layer on the 6-1 model means virtual layers handled by
    /// the agent: the hardware only stores a trigger per control.
    pub fn uses_virtual_layers(&self) -> bool {
        self.layers.len() > 1
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceConfig {
    pub vid: String,
    pub pid: String,
    pub model: String,
    pub layers: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerConfig {
    pub id: String,
    pub name: String,
    pub controls: Vec<Control>,
    pub led: LedConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Control {
    pub id: String,
    pub label: String,
    #[serde(flatten)]
    pub binding: Binding,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Binding {
    Native {
        action: NativeAction,
    },
    Script {
        script_id: String,
        #[serde(default)]
        trigger: Option<String>,
    },
    LayerSwitch {
        action: LayerSwitchAction,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum LayerSwitchAction {
    Next,
    Prev,
    Set { layer_id: String },
}

impl LayerSwitchAction {
    pub fn target_index(&self, current: usize, layers: &[LayerConfig]) -> Option<usize> {
        let count = layers.len();
        if count == 0 {
            return None;
        }
        let current = current.min(count - 1);
        Some(match self {
            LayerSwitchAction::Next => (current + 1) % count,
            LayerSwitchAction::Prev => (current + count - 1) % count,
            LayerSwitchAction::Set { layer_id } => {
                layers.iter().position(|layer| &layer.id == layer_id)?
            }
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum NativeAction {
    Key {
        key: String,
        #[serde(default)]
        modifiers: Vec<String>,
    },
    Sequence {
        chords: Vec<Chord>,
        #[serde(default)]
        delay_ms: u16,
    },
    Media {
        key: String,
    },
    Mouse {
        action: MouseAction,
    },
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chord {
    pub key: String,
    #[serde(default)]
    pub modifiers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum MouseAction {
    Click {
        button: String,
        #[serde(default)]
        double: bool,
        #[serde(default)]
        modifiers: Vec<String>,
    },
    Wheel {
        delta: i8,
        #[serde(default)]
        modifiers: Vec<String>,
    },
    Move {
        dx: i8,
        dy: i8,
        #[serde(default)]
        modifiers: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LedConfig {
    pub mode: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Script {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub concurrency: Concurrency,
    #[serde(default)]
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Concurrency {
    #[default]
    Inherit,
    Restart,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Step {
    Launch {
        path: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        delay_after: u64,
    },
    OpenUrl {
        url: String,
        #[serde(default)]
        delay_after: u64,
    },
    RunCommand {
        command: String,
        shell: Shell,
        #[serde(default)]
        wait: bool,
        #[serde(default)]
        delay_after: u64,
    },
    Hotkey {
        key: String,
        #[serde(default)]
        modifiers: Vec<String>,
        #[serde(default)]
        delay_after: u64,
    },
    TypeText {
        text: String,
        #[serde(default)]
        interval_ms: u64,
        #[serde(default)]
        delay_after: u64,
    },
    Delay {
        ms: u64,
    },
    MouseClick {
        button: String,
        #[serde(default)]
        double: bool,
        #[serde(default)]
        delay_after: u64,
    },
    MouseMove {
        dx: i32,
        dy: i32,
        #[serde(default)]
        delay_after: u64,
    },
    MouseScroll {
        delta: i32,
        #[serde(default)]
        delay_after: u64,
    },
    Media {
        key: String,
        #[serde(default)]
        delay_after: u64,
    },
    Notify {
        title: String,
        body: String,
        #[serde(default)]
        delay_after: u64,
    },
    FocusWindow {
        title: String,
        #[serde(default)]
        delay_after: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shell {
    Cmd,
    PowerShell,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub autostart: bool,
    pub close_to_tray: bool,
    pub trigger_prefix: String,
    pub script_concurrency: Concurrency,
    pub language: String,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autostart: true,
            close_to_tray: true,
            trigger_prefix: "rctrl-ralt-rshift".to_string(),
            script_concurrency: Concurrency::Restart,
            language: "ru".to_string(),
            theme: "dark".to_string(),
        }
    }
}

impl Step {
    pub fn delay_after(&self) -> u64 {
        match self {
            Step::Launch { delay_after, .. }
            | Step::OpenUrl { delay_after, .. }
            | Step::RunCommand { delay_after, .. }
            | Step::Hotkey { delay_after, .. }
            | Step::TypeText { delay_after, .. }
            | Step::MouseClick { delay_after, .. }
            | Step::MouseMove { delay_after, .. }
            | Step::MouseScroll { delay_after, .. }
            | Step::Media { delay_after, .. }
            | Step::Notify { delay_after, .. }
            | Step::FocusWindow { delay_after, .. } => *delay_after,
            Step::Delay { .. } => 0,
        }
    }
}

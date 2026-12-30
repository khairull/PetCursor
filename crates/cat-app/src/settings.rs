use cat_core::{Accessory, Act, Pattern, Power, Style};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PointerStyle {
    PawPrint,
    Dot,
    Arrow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedSettings {
    pub selected: String,
    pub language: String,
    pub toy: String,
    pub enabled: bool,
    pub dark_mode: bool,
    pub pointer_style: PointerStyle,
    pub pointer_color: Option<String>,
    pub always_in_front: bool,
    pub show_everywhere: bool,
    pub typing_corner: String,
    pub show_in_screenshots: bool,
    pub naps: bool,
    pub sounds: bool,
    pub ambient_sounds: bool,
    pub ambient_interval_secs: f64,
    pub music_vibe: bool,
    pub window_perching: bool,
    pub speech_bubbles: bool,
    pub shading: bool,
    pub cpu_saver: bool,
    pub cpu_threshold: f64,
    pub size: f64,
    pub cursor_distance: f64,
    pub opacity: f64,
    pub sound_volume: f64,
    pub power_override: Option<Power>,
    pub custom_fur: Option<String>,
    pub custom_fur2: Option<String>,
    pub custom_inner: Option<String>,
    pub custom_eye: Option<String>,
    pub custom_outline: Option<String>,
    pub custom_accent: Option<String>,
    pub custom_accessory_color: Option<String>,
    pub custom_pattern: Option<Pattern>,
    pub custom_accessory: Option<Accessory>,
    pub random_actions: Vec<String>,
}

impl Default for SavedSettings {
    fn default() -> Self {
        Self {
            selected: "midnight".into(),
            language: "".into(),
            toy: "yarn".into(),
            enabled: true,
            dark_mode: true,
            pointer_style: PointerStyle::Dot,
            pointer_color: None,
            always_in_front: true,
            show_everywhere: false,
            typing_corner: "bottom-right".into(),
            show_in_screenshots: true,
            naps: true,
            sounds: true,
            ambient_sounds: true,
            ambient_interval_secs: 33.0,
            music_vibe: true,
            window_perching: true,
            speech_bubbles: true,
            shading: true,
            cpu_saver: true,
            cpu_threshold: 90.0,
            size: 72.0,
            cursor_distance: 33.0,
            opacity: 1.0,
            sound_volume: 0.6,
            power_override: None,
            custom_fur: None,
            custom_fur2: None,
            custom_inner: None,
            custom_eye: None,
            custom_outline: None,
            custom_accent: None,
            custom_accessory_color: None,
            custom_pattern: None,
            custom_accessory: None,
            random_actions: vec![
                "play".into(),
                "knead".into(),
                "sneeze".into(),
                "chase_tail".into(),
                "backflip".into(),
                "jump".into(),
                "yawn".into(),
                "wave".into(),
                "dance".into(),
            ],
        }
    }
}

impl SavedSettings {
    pub fn resolve_style(&self, base: &Style) -> Style {
        let mut s = base.clone();
        if let Some(ref c) = self.custom_fur {
            s.fur = c.clone();
        }
        if let Some(ref c) = self.custom_fur2 {
            s.fur2 = c.clone();
        }
        if let Some(ref c) = self.custom_inner {
            s.inner = c.clone();
        }
        if let Some(ref c) = self.custom_eye {
            s.eye = c.clone();
        }
        if let Some(ref c) = self.custom_outline {
            s.outline = c.clone();
        }
        if let Some(ref c) = self.custom_accent {
            s.accent = c.clone();
        }
        if let Some(ref c) = self.custom_accessory_color {
            s.accessory_color = c.clone();
        }
        if let Some(p) = self.custom_pattern {
            s.pattern = p;
        }
        if let Some(a) = self.custom_accessory {
            s.accessory = a;
        }
        s
    }

    pub fn resolved_random_acts(&self) -> Vec<Act> {
        self.random_actions
            .iter()
            .filter_map(|id| match id.as_str() {
                "play" => Some(Act::Play),
                "knead" => Some(Act::Knead),
                "sneeze" => Some(Act::Sneeze),
                "chase_tail" => Some(Act::ChaseTail),
                "backflip" => Some(Act::Backflip),
                "jump" => Some(Act::Jump),
                "yawn" => Some(Act::Yawn),
                "wave" => Some(Act::Wave),
                "dance" => Some(Act::Dance),
                "stretch" => Some(Act::Stretch),
                "startle" => Some(Act::Startle),
                _ => None,
            })
            .collect()
    }

    pub fn clear_custom_style(&mut self) {
        self.custom_fur = None;
        self.custom_fur2 = None;
        self.custom_inner = None;
        self.custom_eye = None;
        self.custom_outline = None;
        self.custom_accent = None;
        self.custom_accessory_color = None;
        self.custom_pattern = None;
        self.custom_accessory = None;
        self.power_override = None;
    }
}

pub fn app_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Cat Cursor Rs");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn settings_path() -> PathBuf {
    app_dir().join("settings.json")
}

pub fn quit_signal_path() -> PathBuf {
    app_dir().join("quit.signal")
}

pub fn load_settings() -> SavedSettings {
    let path = settings_path();
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(s) = serde_json::from_str::<SavedSettings>(&raw) {
            return s;
        }
    }
    SavedSettings::default()
}

pub fn save_settings(s: &SavedSettings) {
    let path = settings_path();
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(path, json);
    }
}

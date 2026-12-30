use glam::Vec4;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animal {
    Cat = 0,
    Fox = 1,
    Bunny = 2,
    Bear = 3,
    Dog = 4,
    Picture = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    Solid = 0,
    Tabby = 1,
    Tuxedo = 2,
    Patches = 3,
    Points = 4,
    Spots = 5,
    Suit = 6,
    Hood = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accessory {
    None = 0,
    Collar = 1,
    Bow = 2,
    #[serde(alias = "santa")]
    Kopiah = 3,
    Cape = 4,
    Orange = 5,
    Glasses = 6,
    Crown = 7,
    Scarf = 8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Power {
    None = 0,
    Lightning = 1,
    Fire = 2,
    Ice = 3,
    Quake = 4,
    Shadow = 5,
    Stars = 6,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Style {
    pub id: String,
    pub name: String,
    pub animal: Animal,
    pub pattern: Pattern,
    pub fur: String,
    pub fur2: String,
    pub eye: String,
    pub pupil: String,
    pub pupil_size: f32,
    pub eye_size: f32,
    pub outline: String,
    pub outline_width: f32,
    pub inner: String,
    pub nose: bool,
    pub accent: String,
    pub accessory: Accessory,
    pub accessory_color: String,
    #[serde(default)]
    pub power: Option<Power>,
    pub chub: f32,
    pub head: f32,
    pub ears: f32,
    pub tail: f32,
    pub fluff: f32,
    pub word: String,
    pub emoji: String,
    pub image_file: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            id: "midnight".to_string(),
            name: "Midnight".to_string(),
            animal: Animal::Cat,
            pattern: Pattern::Solid,
            fur: "050505".to_string(),
            fur2: "2A2A2A".to_string(),
            eye: "E5B437".to_string(),
            pupil: "050505".to_string(),
            pupil_size: 0.68,
            eye_size: 1.0,
            outline: "FAFAF7".to_string(),
            outline_width: 1.0,
            inner: "161616".to_string(),
            nose: false,
            accent: "E5B437".to_string(),
            accessory: Accessory::None,
            accessory_color: "D8392F".to_string(),
            power: None,
            chub: 1.0,
            head: 1.0,
            ears: 1.0,
            tail: 1.0,
            fluff: 1.0,
            word: "MEOW!".to_string(),
            emoji: "\u{1F438}".to_string(),
            image_file: None,
        }
    }
}

impl Style {
    pub fn builtins() -> Vec<Style> {
        vec![
            Style::default(),
            Style {
                id: "marmalade".into(),
                name: "Marmalade".into(),
                pattern: Pattern::Tabby,
                fur: "F29234".into(),
                fur2: "C25A1E".into(),
                eye: "F5C85B".into(),
                pupil: "1A1210".into(),
                pupil_size: 0.78,
                inner: "FAD0A8".into(),
                nose: true,
                ..Default::default()
            },
            Style {
                id: "tuxedo".into(),
                name: "Tuxedo".into(),
                pattern: Pattern::Tuxedo,
                fur: "17181C".into(),
                fur2: "FBFAF6".into(),
                eye: "8CCB5E".into(),
                pupil: "0B0B0B".into(),
                pupil_size: 0.70,
                outline: "D9DCE3".into(),
                inner: "E9A7A7".into(),
                nose: true,
                accessory: Accessory::Bow,
                ..Default::default()
            },
            Style {
                id: "calico".into(),
                name: "Calico".into(),
                pattern: Pattern::Patches,
                fur: "FBF5EA".into(),
                fur2: "E58A3A".into(),
                eye: "5B9E6B".into(),
                pupil: "171310".into(),
                pupil_size: 0.74,
                outline: "C9BBA6".into(),
                inner: "F2B6AC".into(),
                nose: true,
                ..Default::default()
            },
            Style {
                id: "siamese".into(),
                name: "Siamese".into(),
                pattern: Pattern::Points,
                fur: "EFE2CC".into(),
                fur2: "4A382F".into(),
                eye: "6FB6E8".into(),
                pupil: "14202B".into(),
                pupil_size: 0.62,
                inner: "6B5145".into(),
                ..Default::default()
            },
            Style {
                id: "smoke".into(),
                name: "Smoke".into(),
                pattern: Pattern::Tabby,
                fur: "8E97A3".into(),
                fur2: "59626F".into(),
                eye: "F2D24B".into(),
                pupil: "15181C".into(),
                pupil_size: 0.66,
                inner: "C8A3A6".into(),
                nose: true,
                accessory: Accessory::Collar,
                chub: 1.1,
                ..Default::default()
            },
            Style {
                id: "fox".into(),
                name: "Fox".into(),
                animal: Animal::Fox,
                pattern: Pattern::Tuxedo,
                fur: "E2642B".into(),
                fur2: "FFF6EA".into(),
                eye: "2A1712".into(),
                pupil: "1A0E0A".into(),
                pupil_size: 0.9,
                eye_size: 0.85,
                inner: "3A2019".into(),
                nose: true,
                ears: 1.05,
                tail: 1.05,
                fluff: 2.6,
                word: "YIP!".into(),
                ..Default::default()
            },
            Style {
                id: "bunny".into(),
                name: "Bunny".into(),
                animal: Animal::Bunny,
                fur: "FFF9F3".into(),
                fur2: "F3DCD3".into(),
                eye: "3A2B2B".into(),
                pupil: "241919".into(),
                pupil_size: 0.9,
                outline: "D9C6BF".into(),
                inner: "F6B8BE".into(),
                nose: true,
                accent: "F08CA0".into(),
                word: "SQUEAK!".into(),
                ..Default::default()
            },
            Style {
                id: "bear".into(),
                name: "Bear".into(),
                animal: Animal::Bear,
                fur: "8A5A3A".into(),
                fur2: "D9B48C".into(),
                eye: "20130C".into(),
                pupil: "160C07".into(),
                pupil_size: 0.9,
                eye_size: 0.8,
                inner: "D9B48C".into(),
                nose: true,
                chub: 1.18,
                word: "ROAR!".into(),
                ..Default::default()
            },
            Style {
                id: "puppy".into(),
                name: "Puppy".into(),
                animal: Animal::Dog,
                pattern: Pattern::Patches,
                fur: "FFF4E2".into(),
                fur2: "A86A3D".into(),
                eye: "2A1B12".into(),
                pupil: "1B110B".into(),
                pupil_size: 0.9,
                outline: "CDB79C".into(),
                inner: "A86A3D".into(),
                nose: true,
                accessory: Accessory::Collar,
                accessory_color: "3E8EDE".into(),
                word: "WOOF!".into(),
                ..Default::default()
            },
            Style {
                id: "santri".into(),
                name: "Santri Paws".into(),
                fur: "F7F3EA".into(),
                fur2: "E5DEC9".into(),
                eye: "4E8C5A".into(),
                pupil: "121412".into(),
                pupil_size: 0.72,
                outline: "D0C8B8".into(),
                inner: "F2B6AC".into(),
                nose: true,
                accessory: Accessory::Kopiah,
                accessory_color: "151519".into(),
                ..Default::default()
            },
            Style {
                id: "frog".into(),
                name: "Emoji".into(),
                animal: Animal::Picture,
                word: "RIBBIT!".into(),
                ..Default::default()
            },
            Style {
                id: "capybara".into(),
                name: "Capybara".into(),
                animal: Animal::Bear,
                pattern: Pattern::Points,
                fur: "9E7450".into(),
                fur2: "694832".into(),
                eye: "1D140E".into(),
                pupil: "120C08".into(),
                pupil_size: 0.9,
                eye_size: 0.72,
                outline: "E5D8C8".into(),
                inner: "694832".into(),
                nose: true,
                accent: "F28C28".into(),
                accessory: Accessory::Orange,
                accessory_color: "F28C28".into(),
                chub: 1.28,
                tail: 0.15,
                word: "CHILL~".into(),
                ..Default::default()
            },
            Style {
                id: "redpanda".into(),
                name: "Red Panda".into(),
                animal: Animal::Fox,
                pattern: Pattern::Tuxedo,
                fur: "C84A24".into(),
                fur2: "FFF4E6".into(),
                eye: "1F130E".into(),
                pupil: "120A07".into(),
                pupil_size: 0.9,
                eye_size: 0.85,
                inner: "2E1B16".into(),
                nose: true,
                ears: 0.95,
                tail: 1.05,
                fluff: 2.5,
                word: "SQUEAK!".into(),
                ..Default::default()
            },
            Style {
                id: "oyen".into(),
                name: "Oyen".into(),
                animal: Animal::Cat,
                pattern: Pattern::Tabby,
                fur: "F5821F".into(),
                fur2: "B5480E".into(),
                eye: "FFFFFF".into(),
                pupil: "1A1008".into(),
                pupil_size: 0.85,
                inner: "F7B27C".into(),
                nose: true,
                word: "MEONG!".into(),
                ..Default::default()
            },
            Style {
                id: "voltpaw".into(),
                name: "Voltpaw".into(),
                animal: Animal::Cat,
                pattern: Pattern::Hood,
                fur: "FFD9A0".into(),
                fur2: "4B2A9B".into(),
                eye: "FFFFFF".into(),
                pupil: "1B1036".into(),
                pupil_size: 0.72,
                inner: "FFC83D".into(),
                nose: true,
                accent: "27C4F5".into(),
                accessory: Accessory::Cape,
                accessory_color: "FFC21F".into(),
                power: Some(Power::Lightning),
                word: "ZAP!".into(),
                ..Default::default()
            },
            Style {
                id: "emberfox".into(),
                name: "Emberfox".into(),
                animal: Animal::Fox,
                pattern: Pattern::Suit,
                fur: "E2642B".into(),
                fur2: "2C2A33".into(),
                eye: "FFFFFF".into(),
                pupil: "1A0E0A".into(),
                pupil_size: 0.75,
                eye_size: 0.95,
                inner: "3A2019".into(),
                nose: true,
                accent: "FF7A1A".into(),
                accessory: Accessory::Cape,
                accessory_color: "E8352B".into(),
                power: Some(Power::Fire),
                ears: 1.05,
                tail: 1.05,
                fluff: 2.6,
                word: "FWOOSH!".into(),
                ..Default::default()
            },
            Style {
                id: "frostbun".into(),
                name: "Frostbun".into(),
                animal: Animal::Bunny,
                pattern: Pattern::Suit,
                fur: "FFFFFF".into(),
                fur2: "3D8FD1".into(),
                eye: "FFFFFF".into(),
                pupil: "123A5E".into(),
                pupil_size: 0.78,
                outline: "D3E6F2".into(),
                inner: "A9DCF5".into(),
                nose: true,
                accent: "5BC4F0".into(),
                accessory: Accessory::Cape,
                accessory_color: "BFEAFB".into(),
                power: Some(Power::Ice),
                word: "BRRR!".into(),
                ..Default::default()
            },
            Style {
                id: "bouldor".into(),
                name: "Bouldor".into(),
                animal: Animal::Bear,
                pattern: Pattern::Suit,
                fur: "A8704A".into(),
                fur2: "1F8A63".into(),
                eye: "FFFFFF".into(),
                pupil: "160C07".into(),
                pupil_size: 0.75,
                eye_size: 0.9,
                inner: "D9B48C".into(),
                nose: true,
                accent: "E0A03A".into(),
                accessory: Accessory::Cape,
                accessory_color: "E8702A".into(),
                power: Some(Power::Quake),
                chub: 1.24,
                word: "BOOM!".into(),
                ..Default::default()
            },
            Style {
                id: "duskclaw".into(),
                name: "Duskclaw".into(),
                animal: Animal::Cat,
                pattern: Pattern::Hood,
                fur: "8D8797".into(),
                fur2: "1E1B2B".into(),
                eye: "7CF0B4".into(),
                pupil: "10131A".into(),
                pupil_size: 0.5,
                inner: "4A3F6B".into(),
                accent: "7A4FE0".into(),
                accessory: Accessory::Cape,
                accessory_color: "5038B0".into(),
                power: Some(Power::Shadow),
                word: "POOF!".into(),
                ..Default::default()
            },
            Style {
                id: "novahound".into(),
                name: "Novahound".into(),
                animal: Animal::Dog,
                pattern: Pattern::Suit,
                fur: "FFF4E2".into(),
                fur2: "0F8B8D".into(),
                eye: "FFFFFF".into(),
                pupil: "1B110B".into(),
                pupil_size: 0.78,
                outline: "CDB79C".into(),
                inner: "A86A3D".into(),
                nose: true,
                accent: "FFC933".into(),
                accessory: Accessory::Cape,
                accessory_color: "F0569A".into(),
                power: Some(Power::Stars),
                word: "TA-DA!".into(),
                ..Default::default()
            },
        ]
    }

    pub fn hex_vec(hex: &str) -> Vec4 {
        let hex = hex.trim_start_matches('#');
        if hex.len() < 6 {
            return Vec4::new(0.0, 0.0, 0.0, 1.0);
        }
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
        Vec4::new(r, g, b, 1.0)
    }
}

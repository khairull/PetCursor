use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct Language {
    pub id: String,
    pub code: String,
    pub name: String,
    pub author: String,
    pub texts: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct RawLanguageFile {
    language: Option<String>,
    code: Option<String>,
    author: Option<String>,
    texts: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug)]
pub enum LangError {
    BadJson,
    BadEmpty,
}

impl std::fmt::Display for LangError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LangError::BadJson => write!(f, "language.badJson"),
            LangError::BadEmpty => write!(f, "language.badEmpty"),
        }
    }
}

impl std::error::Error for LangError {}

impl Language {
    pub fn parse(
        json: &str,
        id: impl Into<String>,
        english: Option<&HashMap<String, String>>,
    ) -> Result<Self, LangError> {
        if json.len() >= 1_000_000 {
            return Err(LangError::BadJson);
        }
        let clean = json.trim_start_matches('\u{FEFF}');
        let raw: RawLanguageFile = serde_json::from_str(clean).map_err(|_| LangError::BadJson)?;

        let sanitize = |s: Option<String>| -> String {
            let filtered: String = s
                .unwrap_or_default()
                .chars()
                .filter(|c| !c.is_control())
                .collect();
            let trimmed = filtered.trim();
            trimmed.chars().take(40).collect()
        };

        let name = sanitize(raw.language);
        let code = sanitize(raw.code);
        let author = sanitize(raw.author);

        let mut texts = HashMap::new();
        if let Some(raw_texts) = raw.texts {
            for (k, v) in raw_texts {
                if let Some(s) = v.as_str() {
                    if let Some(en) = english {
                        let orig = en.get(&k).or_else(|| en.get(base_key(&k)));
                        let Some(o) = orig else { continue };
                        if s.trim().is_empty() || s.len() > 600 {
                            continue;
                        }
                        if !slots(o).is_subset(&slots(s)) {
                            continue;
                        }
                    }
                    texts.insert(k, s.to_string());
                }
            }
        }

        if name.is_empty() || texts.is_empty() {
            return Err(LangError::BadEmpty);
        }

        Ok(Self {
            id: id.into(),
            code,
            name,
            author,
            texts,
        })
    }
}

pub fn base_key(k: &str) -> &str {
    k.strip_suffix(".mac")
        .or_else(|| k.strip_suffix(".windows"))
        .unwrap_or(k)
}

fn slots(s: &str) -> HashSet<&str> {
    let mut out = HashSet::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if let Some(end) = s[i + 1..].find('}') {
                let inner = &s[i + 1..i + 1 + end];
                if !inner.is_empty() && inner.bytes().all(|b| b.is_ascii_lowercase()) {
                    out.insert(&s[i..=i + 1 + end]);
                }
                i += end + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

pub struct Lang {
    english: Language,
    all: Vec<Language>,
    current_idx: usize,
}

impl Default for Lang {
    fn default() -> Self {
        Self::new()
    }
}

impl Lang {
    pub fn new() -> Self {
        let english = Language::parse(
            include_str!("../../../android/app/src/main/assets/languages/en.json"),
            "en",
            None,
        )
        .expect("embedded en.json must be valid");

        let shipped = [(
            "id",
            include_str!("../../../android/app/src/main/assets/languages/id.json"),
        )];

        let mut others = Vec::new();
        for (id, json) in shipped {
            if let Ok(lang) = Language::parse(json, id, Some(&english.texts)) {
                others.push(lang);
            }
        }
        others.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        let mut all = Vec::with_capacity(1 + others.len());
        all.push(english.clone());
        all.extend(others);

        Self {
            english,
            all,
            current_idx: 0,
        }
    }

    pub fn all(&self) -> &[Language] {
        &self.all
    }

    pub fn current(&self) -> &Language {
        &self.all[self.current_idx]
    }

    pub fn use_lang(&mut self, id: &str) {
        if let Some(idx) = self.all.iter().position(|l| l.id == id) {
            self.current_idx = idx;
        } else {
            self.current_idx = 0;
        }
    }

    pub fn get(&self, key: &str, fill: &[(&str, &str)]) -> String {
        let now = &self.all[self.current_idx].texts;
        let en = &self.english.texts;
        let win_key = format!("{key}.windows");

        let template = now
            .get(&win_key)
            .or_else(|| now.get(key))
            .or_else(|| en.get(&win_key))
            .or_else(|| en.get(key));

        let Some(mut s) = template.cloned() else {
            return key.to_string();
        };

        for (name, val) in fill {
            let pat = format!("{{{name}}}");
            s = s.replace(&pat, val);
        }
        s
    }
}

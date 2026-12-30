//! A complete built-in dictionary and optional editable UTF-8 files.
use crate::{session::Labels, voxel::assets};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Zh,
    En,
    Ja,
}
impl Language {
    pub const ALL: [Self; 3] = [Self::Zh, Self::En, Self::Ja];
    pub fn detect(tag: &str) -> Self {
        match tag
            .split(['-', '_', '.'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "zh" => Self::Zh,
            "ja" => Self::Ja,
            _ => Self::En,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::Zh => "zh",
            Self::En => "en",
            Self::Ja => "ja",
        }
    }
    fn builtin(self) -> &'static str {
        match self {
            Self::Zh => include_str!("../../assets/i18n/zh.toml"),
            Self::En => include_str!("../../assets/i18n/en.toml"),
            Self::Ja => include_str!("../../assets/i18n/ja.toml"),
        }
    }
    pub fn labels(self, local: &Labels) -> Labels {
        let mut out: Labels = toml::from_str(self.builtin()).expect("Complete dictionary");
        let path = assets().join("i18n").join(format!("{}.toml", self.code()));
        if let Ok(extra) = std::fs::read_to_string(path)
            && let Ok(extra) = toml::from_str::<Labels>(&extra)
        {
            for (name, word) in extra {
                if !word.trim().is_empty() {
                    out.insert(name, word);
                }
            }
        }
        if self == Self::Zh {
            let stock: Labels = toml::from_str(include_str!("../../config/zh.toml")).unwrap();
            for (k, v) in local {
                if !v.trim().is_empty() && stock.get(k) != Some(v) {
                    out.insert(k.clone(), v.clone());
                }
            }
        }
        for (key, count) in [
            ("characters", 2),
            ("side", 2),
            ("qualities", 3),
            ("actions", 5),
            ("ed_tools", bomber_core::paint::TOOLS.len()),
            ("ed_tips", bomber_core::paint::TOOLS.len()),
        ] {
            let mut fields = out[key].split('|');
            if fields.clone().count() != count || fields.any(|w| w.trim().is_empty()) {
                let stock: Labels = toml::from_str(self.builtin()).unwrap();
                out.insert(key.into(), stock[key].clone());
            }
        }
        out
    }
    pub fn system() -> Self {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultLocaleName(buffer: *mut u16, len: i32) -> i32;
            }
            let mut name = [0u16; 85];
            let n = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
            if n > 1 {
                return Self::detect(&String::from_utf16_lossy(&name[..n as usize - 1]));
            }
        }
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(tag) = std::env::var(key)
                && !tag.is_empty()
            {
                return Self::detect(&tag);
            }
        }
        Self::En
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editable_lists_keep_exactly_one_label_per_slot() {
        let stock: Labels = toml::from_str(Language::Zh.builtin()).unwrap();
        let local = Labels::from([
            ("characters".into(), "A|B|".into()),
            ("actions".into(), "Up|Left|Down|Right|Drop|".into()),
            ("side".into(), "Left|  |Right".into()),
            ("qualities".into(), "Low| |High".into()),
            ("ed_tools".into(), "a|b|c|d|e|f|g|h|i|j".into()),
            ("ed_tips".into(), "a|b|c|d|e|f|g|h|i|j|k|l|m|".into()),
        ]);
        let labels = Language::Zh.labels(&local);
        for key in local.keys() {
            assert_eq!(labels[key], stock[key]);
        }
        let custom = Labels::from([("characters".into(), "A|B".into())]);
        assert_eq!(Language::Zh.labels(&custom)["characters"], "A|B");
    }

    #[test]
    fn complete_dictionaries_and_stock_glyphs() {
        let base: Labels = toml::from_str(Language::Zh.builtin()).unwrap();
        let bytes = std::fs::read(assets().join("font/NotoSansSC.ttf")).unwrap();
        let font = swash::FontRef::from_index(&bytes, 0).unwrap();
        let cmap = font.charmap();
        for lang in Language::ALL {
            let labels: Labels = toml::from_str(lang.builtin()).unwrap();
            assert!(base.keys().eq(labels.keys()), "{lang:?}");
            for key in ["ed_tools", "ed_tips"] {
                let entries: Vec<_> = labels[key].split('|').collect();
                assert_eq!(
                    entries.len(),
                    bomber_core::paint::TOOLS.len(),
                    "{lang:?} {key}"
                );
                assert!(entries.iter().all(|s| !s.trim().is_empty()));
            }
            for (key, v) in labels {
                assert_eq!(
                    v.split('|').count(),
                    base[&key].split('|').count(),
                    "{lang:?} {key}"
                );
                for c in v.chars().filter(|c| !c.is_whitespace() && *c != '|') {
                    assert!(cmap.map(c) != 0, "{lang:?} {key} missing {c}");
                }
            }
        }
        for (tag, expected) in [
            ("zh-Hant", Language::Zh),
            ("JA_jp.UTF-8", Language::Ja),
            ("en", Language::En),
            ("fr-FR", Language::En),
        ] {
            assert_eq!(Language::detect(tag), expected);
        }
    }
}

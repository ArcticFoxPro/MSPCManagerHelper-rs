use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
pub struct Translator {
    pub locale: String,
    translations: HashMap<String, String>,
    pub current_language: String,
}

impl Translator {
    pub fn new(locale: &str) -> Self {
        let mut t = Self {
            locale: locale.to_string(),
            translations: HashMap::new(),
            current_language: String::new(),
        };
        t.load_from_locale(locale);
        t
    }

    pub fn from_file(path: &str) -> Self {
        let mut t = Self {
            locale: path.to_string(),
            translations: HashMap::new(),
            current_language: String::new(),
        };
        t.load_from_path(path);
        t
    }

    fn load_from_locale(&mut self, locale: &str) {
        let base = Self::locales_dir();
        let path = base.join(format!("{locale}.json"));
        if path.exists() {
            self.load_from_path(path.to_str().unwrap_or(""));
        }
    }

    fn load_from_path(&mut self, path: &str) {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&content) {
                self.translations = map;
            }
        }
        self.locale = path.to_string();
        let key = self.translate("current_language");
        self.current_language = self.translate(&key);
    }

    pub fn locales_dir() -> PathBuf {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_default();
        let dev_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("locales");
        if dev_dir.exists() {
            return dev_dir;
        }
        exe_dir.join("locales")
    }

    pub fn available_locales() -> Vec<(String, String)> {
        let dir = Self::locales_dir();
        let mut result = Vec::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".json") {
                    let locale = name.trim_end_matches(".json").to_string();
                    let t = Translator::new(&locale);
                    let display = t.translate("current_language");
                    result.push((locale, display));
                }
            }
        }
        if result.is_empty() {
            result.push(("en-us".into(), "English (United States)".into()));
            result.push(("zh-cn".into(), "中文 (简体)".into()));
            result.push(("zh-tw".into(), "中文 (繁體)".into()));
        }
        result
    }

    pub fn translate(&self, key: &str) -> String {
        self.translations
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }
}

use crate::i18n::Language;
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const DEFAULT_RECENT_FILES_LIMIT: usize = 10;
pub const MAX_RECENT_FILES_LIMIT: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub language: String,
    pub theme: String,
    pub view_mode: String,
    pub last_file: Option<String>,
    pub recent_files_limit: usize,
    pub recent_files: Vec<String>,
    pub library_collapsed: bool,
    pub outline_collapsed: bool,
    pub inspector_collapsed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "en".to_owned(),
            theme: "light".to_owned(),
            view_mode: "design".to_owned(),
            last_file: None,
            recent_files_limit: DEFAULT_RECENT_FILES_LIMIT,
            recent_files: Vec::new(),
            library_collapsed: false,
            outline_collapsed: false,
            inspector_collapsed: false,
        }
    }
}

impl AppConfig {
    pub fn clamp_recent_limit(limit: usize) -> usize {
        limit.min(MAX_RECENT_FILES_LIMIT)
    }

    pub fn record_recent_file(&mut self, path: &str) {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_files.retain(|p| p != trimmed);
        if self.recent_files_limit > 0 {
            self.recent_files.insert(0, trimmed.to_owned());
            self.recent_files.truncate(self.recent_files_limit);
        }
    }

    pub fn set_recent_files_limit(&mut self, limit: usize) {
        self.recent_files_limit = Self::clamp_recent_limit(limit);
        self.recent_files.truncate(self.recent_files_limit);
    }

    pub fn clear_recent_files(&mut self) {
        self.recent_files.clear();
    }

    pub fn to_properties_string(&self) -> String {
        let last_file = self
            .last_file
            .as_deref()
            .map(escape_prop_value)
            .unwrap_or_default();
        let mut out = format!(
            "# Kit Designer configuration\n\
             language={}\n\
             theme={}\n\
             view_mode={}\n\
             last_file={}\n\
             recent_files_limit={}\n\
             library_collapsed={}\n\
             outline_collapsed={}\n\
             inspector_collapsed={}\n",
            escape_prop_value(&self.language),
            escape_prop_value(&self.theme),
            escape_prop_value(&self.view_mode),
            last_file,
            Self::clamp_recent_limit(self.recent_files_limit),
            self.library_collapsed,
            self.outline_collapsed,
            self.inspector_collapsed,
        );
        for (idx, path) in self
            .recent_files
            .iter()
            .take(Self::clamp_recent_limit(self.recent_files_limit))
            .enumerate()
        {
            out.push_str(&format!("recent_file.{idx}={}\n", escape_prop_value(path)));
        }
        out
    }

    pub fn from_properties_str(raw: &str) -> Self {
        let mut cfg = Self::default();
        let mut indexed_recent: Vec<(usize, String)> = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
                continue;
            }
            let Some((raw_key, raw_val)) = trimmed.split_once('=').or_else(|| trimmed.split_once(':')) else {
                continue;
            };
            let key = raw_key.trim();
            let val = unescape_prop_value(raw_val.trim_start());
            match key {
                "language" if !val.is_empty() => cfg.language = val,
                "theme" => {
                    cfg.theme = match val.to_ascii_lowercase().as_str() {
                        "dark" => "dark".to_owned(),
                        _ => "light".to_owned(),
                    };
                }
                "view_mode" => {
                    cfg.view_mode = match val.to_ascii_lowercase().as_str() {
                        "split" => "split".to_owned(),
                        "xml" => "xml".to_owned(),
                        "preview" => "preview".to_owned(),
                        _ => "design".to_owned(),
                    };
                }
                "last_file" => {
                    cfg.last_file = if val.is_empty() { None } else { Some(val) };
                }
                "recent_files_limit" => {
                    if let Ok(parsed) = val.trim().parse::<usize>() {
                        cfg.recent_files_limit = Self::clamp_recent_limit(parsed);
                    }
                }
                "library_collapsed" => {
                    cfg.library_collapsed = parse_prop_bool(&val);
                }
                "outline_collapsed" => {
                    cfg.outline_collapsed = parse_prop_bool(&val);
                }
                "inspector_collapsed" => {
                    cfg.inspector_collapsed = parse_prop_bool(&val);
                }
                _ => {
                    if let Some(idx_str) = key.strip_prefix("recent_file.")
                        && let Ok(idx) = idx_str.parse::<usize>()
                        && !val.is_empty()
                    {
                        indexed_recent.push((idx, val));
                    }
                }
            }
        }
        indexed_recent.sort_by_key(|(idx, _)| *idx);
        for (_, path) in indexed_recent {
            if !cfg.recent_files.contains(&path) {
                cfg.recent_files.push(path);
            }
        }
        cfg.recent_files.truncate(cfg.recent_files_limit);
        cfg
    }
}

fn parse_prop_bool(raw: &str) -> bool {
    matches!(
        raw.trim().to_ascii_lowercase().as_str(),
        "true" | "1" | "yes"
    )
}

fn escape_prop_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str(r"\\"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_prop_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct LegacyUserPrefs {
    #[serde(default)]
    language: Option<String>,
}

fn user_home_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

/// Application home folder: `~/.kit-designer`.
pub fn app_dir() -> Option<PathBuf> {
    user_home_dir().map(|home| home.join(".kit-designer"))
}

/// Main `.properties` configuration file: `~/.kit-designer/config.properties`.
pub fn config_path() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join("config.properties"))
}

/// Log directory: `~/.kit-designer/logs`.
pub fn logs_dir() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join("logs"))
}

/// Primary log file: `~/.kit-designer/logs/kit-designer.log`.
pub fn log_file_path() -> Option<PathBuf> {
    logs_dir().map(|dir| dir.join("kit-designer.log"))
}

fn legacy_prefs_json_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(|dir| PathBuf::from(dir).join("kit-designer").join("prefs.json"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("kit-designer")
                .join("prefs.json")
        })
    }
}

/// Ensures `~/.kit-designer/`, `~/.kit-designer/logs/`, and `~/.kit-designer/config.properties`
/// exist on disk.
pub fn ensure_app_dirs() -> Result<PathBuf, String> {
    let dir = app_dir().ok_or("Could not determine user home directory")?;
    let logs = dir.join("logs");
    std::fs::create_dir_all(&logs)
        .map_err(|e| format!("Failed to create {}: {e}", logs.display()))?;

    let cfg_file = dir.join("config.properties");
    if !cfg_file.exists() {
        let cfg = load_config_from(&cfg_file, legacy_prefs_json_path().as_deref());
        save_config_to(&cfg_file, &cfg)?;
    }
    Ok(dir)
}

pub fn load_config_from(path: &Path, legacy_json: Option<&Path>) -> AppConfig {
    if let Ok(raw) = std::fs::read_to_string(path) {
        return AppConfig::from_properties_str(&raw);
    }
    if let Some(legacy_path) = legacy_json
        && let Ok(raw) = std::fs::read_to_string(legacy_path)
        && let Ok(legacy) = serde_json::from_str::<LegacyUserPrefs>(&raw)
        && let Some(language) = legacy.language
        && !language.is_empty()
    {
        return AppConfig {
            language,
            ..AppConfig::default()
        };
    }
    AppConfig::default()
}

pub fn save_config_to(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {e}"))?;
    }
    std::fs::write(path, cfg.to_properties_string())
        .map_err(|e| format!("Failed to write properties file: {e}"))
}

pub fn load_config() -> AppConfig {
    let Some(path) = config_path() else {
        return AppConfig::default();
    };
    load_config_from(&path, legacy_prefs_json_path().as_deref())
}

pub fn save_config(cfg: &AppConfig) {
    let Some(path) = config_path() else {
        return;
    };
    if let Err(err) = save_config_to(&path, cfg) {
        crate::logger::warn("config", &err);
    }
}

pub fn save_language_to(path: &Path, lang: Language) -> Result<(), String> {
    let mut cfg = load_config_from(path, None);
    cfg.language = lang.code().to_owned();
    save_config_to(path, &cfg)
}

pub fn save_language(lang: Language) {
    let Some(path) = config_path() else {
        return;
    };
    if let Err(err) = save_language_to(&path, lang) {
        crate::logger::warn("config", &err);
    } else {
        crate::logger::info("config", &format!("Updated language={}", lang.code()));
    }
}

pub fn load_recent_files_limit() -> usize {
    load_config().recent_files_limit
}

pub fn save_recent_files_limit_to(path: &Path, limit: usize) -> Result<(), String> {
    let mut cfg = load_config_from(path, None);
    cfg.set_recent_files_limit(limit);
    save_config_to(path, &cfg)
}

pub fn save_recent_files_limit(limit: usize) {
    let Some(path) = config_path() else {
        return;
    };
    let clamped = AppConfig::clamp_recent_limit(limit);
    if let Err(err) = save_recent_files_limit_to(&path, clamped) {
        crate::logger::warn("config", &err);
    } else {
        crate::logger::info("config", &format!("Updated recent_files_limit={clamped}"));
    }
}

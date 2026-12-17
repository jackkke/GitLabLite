/// User interface preferences: theme mode and language.
///
/// These enums are shared by the persistence layer (raw string parsing) and the
/// UI layer (palette and dictionary lookup).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
            ThemeMode::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => Some(ThemeMode::Light),
            "dark" => Some(ThemeMode::Dark),
            "system" => Some(ThemeMode::System),
            _ => None,
        }
    }

    /// Parse an optional raw preference, defaulting to light.
    pub fn from_raw(raw: Option<&str>) -> Self {
        raw.and_then(Self::parse).unwrap_or(ThemeMode::Light)
    }
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Light
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn as_str(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let v = value.trim().to_ascii_lowercase();
        if v == "zh" || v.starts_with("zh-") || v.starts_with("zh_") {
            Some(Lang::Zh)
        } else if v == "en" || v.starts_with("en-") || v.starts_with("en_") {
            Some(Lang::En)
        } else {
            None
        }
    }

    /// Detect language from an OS locale string. Chinese → Zh, everything else → En.
    pub fn from_locale(locale: Option<&str>) -> Self {
        match locale {
            Some(loc) if loc.trim().to_ascii_lowercase().starts_with("zh") => Lang::Zh,
            _ => Lang::En,
        }
    }

    pub fn detect_system() -> Self {
        let locale = sys_locale::get_locale();
        Self::from_locale(locale.as_deref())
    }

    /// Parse a saved language preference; invalid or missing fall back to the system default.
    pub fn from_raw(raw: Option<&str>, system_default: Lang) -> Self {
        raw.and_then(Self::parse).unwrap_or(system_default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_defaults_to_light_for_missing_or_invalid() {
        assert_eq!(ThemeMode::from_raw(None), ThemeMode::Light);
        assert_eq!(ThemeMode::from_raw(Some("")), ThemeMode::Light);
        assert_eq!(ThemeMode::from_raw(Some("sepia")), ThemeMode::Light);
    }

    #[test]
    fn theme_parses_valid_values() {
        assert_eq!(ThemeMode::from_raw(Some("light")), ThemeMode::Light);
        assert_eq!(ThemeMode::from_raw(Some("DARK")), ThemeMode::Dark);
        assert_eq!(ThemeMode::from_raw(Some(" System ")), ThemeMode::System);
    }

    #[test]
    fn language_locale_mapping() {
        assert_eq!(Lang::from_locale(Some("zh-CN")), Lang::Zh);
        assert_eq!(Lang::from_locale(Some("zh_TW")), Lang::Zh);
        assert_eq!(Lang::from_locale(Some("en-US")), Lang::En);
        assert_eq!(Lang::from_locale(Some("fr-FR")), Lang::En);
        assert_eq!(Lang::from_locale(None), Lang::En);
    }

    #[test]
    fn language_raw_parsing_and_fallback() {
        assert_eq!(Lang::from_raw(Some("zh"), Lang::En), Lang::Zh);
        assert_eq!(Lang::from_raw(Some("en"), Lang::Zh), Lang::En);
        assert_eq!(Lang::from_raw(Some("garbage"), Lang::Zh), Lang::Zh);
        assert_eq!(Lang::from_raw(None, Lang::En), Lang::En);
    }
}

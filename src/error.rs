/// Application-level error with localized messages supplied by `crate::i18n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    EmptyCredentials,
    InvalidTokenFormat(String),
    AuthFailed,
    Forbidden,
    NetworkTimeout,
    Network(String),
    Http(u16),
    Parse(String),
    NotConnected,
    ConfigMissing,
    ConfigInvalid(String),
    CacheMissing,
    CacheParse(String),
    Io(String),
    NoSshUrl,
    NoHttpUrl,
    OpenBrowser(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for AppError {}

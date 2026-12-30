use crate::error::AppError;
use crate::preferences::{Lang, ThemeMode};

macro_rules! define_text {
    ($( $variant:ident => ($zh:expr, $en:expr) ),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Text {
            $( $variant, )*
        }

        impl Text {
            pub fn get(self, lang: Lang) -> &'static str {
                match (self, lang) {
                    $( (Text::$variant, Lang::Zh) => $zh, (Text::$variant, Lang::En) => $en, )*
                }
            }
        }

        pub const ALL_TEXT: &[Text] = &[ $( Text::$variant, )* ];
    };
}

define_text! {
    WelcomeSubtitle => ("浏览 GitLab Group 与 Project", "Browse GitLab groups and projects"),
    UrlLabel => ("URL", "URL"),
    TokenLabel => ("Token", "Token"),
    UrlPlaceholder => ("https://gitlab.example.com", "https://gitlab.example.com"),
    TokenPlaceholder => ("Personal Access Token", "Personal Access Token"),
    ShowToken => ("显示", "Show"),
    HideToken => ("隐藏", "Hide"),
    RememberConfig => ("记住配置", "Remember config"),
    Connect => ("连接", "Connect"),
    Connecting => ("正在连接...", "Connecting..."),
    CreateToken => ("创建 Token", "Create token"),
    ThemeLabel => ("主题", "Theme"),
    ThemeLight => ("浅色", "Light"),
    ThemeDark => ("深色", "Dark"),
    ThemeSystem => ("跟随系统", "System"),
    LanguageLabel => ("语言", "Language"),
    Refresh => ("刷新", "Refresh"),
    RefreshTooltip => (
        "清空本地缓存并重新从 GitLab 获取全部数据（已展开的节点会收起）",
        "Clear the local cache and re-fetch everything from GitLab (expanded nodes collapse)"
    ),
    RefreshGroup => ("刷新 Group", "Refresh group"),
    RefreshProject => ("刷新 Project", "Refresh project"),
    GroupRefreshed => ("Group 已刷新", "Group refreshed"),
    ProjectRefreshed => ("Project 已刷新", "Project refreshed"),
    RefreshedAll => ("全部数据已刷新", "All data refreshed"),
    Disconnect => ("断开连接", "Disconnect"),
    Settings => ("设置", "Settings"),
    SearchPlaceholder => ("搜索 Group / Project...", "Search Group / Project..."),
    ClearSearch => ("清空搜索", "Clear search"),
    LoadAllProjects => ("递归加载所有子 Group 的 Project", "Load projects for all sub-groups"),
    GroupDetails => ("Group 详情", "Group details"),
    ProjectDetails => ("Project 详情", "Project details"),
    RecentCommits => ("最近提交", "Recent commits"),
    FieldName => ("名称", "Name"),
    FieldFullPath => ("完整路径", "Full path"),
    FieldVisibility => ("可见性", "Visibility"),
    FieldWebUrl => ("Web URL", "Web URL"),
    FieldDefaultBranch => ("默认分支", "Default branch"),
    FieldLastActivity => ("最后活动", "Last activity"),
    FieldSubgroups => ("直接子 Group 数", "Direct sub-groups"),
    FieldProjects => ("直接 Project 数", "Direct projects"),
    ProjectsPending => ("待加载 (展开后获取)", "Pending (expand to load)"),
    NotAvailable => ("-", "-"),
    SelectHint => ("选择 Group 或 Project 查看详情", "Select a Group or Project to view details"),
    Copy => ("复制", "Copy"),
    CopyFieldHint => ("双击复制", "Double-click to copy"),
    CopyHttp => ("复制 HTTP", "Copy HTTP"),
    CopySsh => ("复制 SSH", "Copy SSH"),
    NoSshUrl => ("该项目没有 SSH URL", "This project has no SSH URL"),
    NoHttpUrl => ("该项目没有 HTTP URL", "This project has no HTTP URL"),
    Copied => ("已复制", "Copied"),
    CloneCommandCopied => ("已复制克隆命令", "Clone command copied"),
    CopyFailed => ("复制失败", "Copy failed"),
    NoCommits => ("暂无提交记录", "No commits"),
    NoDefaultBranch => ("无默认分支", "No default branch"),
    BrowserOpenFailed => ("打开浏览器失败", "Failed to open browser"),
    TokenPageOpened => ("已打开浏览器，请在 GitLab 页面创建 Token 后粘贴到此处", "Opened browser. Create a token and paste it here."),
    EnterUrlFirst => ("请先输入 GitLab URL", "Please enter GitLab URL first"),
    EnterUrlAndToken => ("请输入 GitLab URL 和 Token", "Please enter GitLab URL and Token"),
    ReadyStatus => ("就绪 - 请输入 GitLab URL 和 Token", "Ready - enter GitLab URL and Token"),
    LoadingGroupsStatus => ("正在加载 Group 层级...", "Loading Group hierarchy..."),
    CheckingCacheStatus => ("正在检查缓存...", "Checking cache..."),
    RestoringCacheStatus => ("正在从缓存恢复...", "Restoring from cache..."),
    VerifyingTokenStatus => ("正在验证 Token...", "Verifying token..."),
    RefreshingStatus => ("正在刷新...", "Refreshing..."),
    Loading => ("加载中...", "Loading..."),
    StatusAllProjectsLoaded => ("所有子 Group 的 Project 已加载", "All sub-group projects are already loaded"),
    DisconnectedStatus => ("已断开连接", "Disconnected"),
    AppTagline => ("轻量级 GitLab 浏览器", "A lightweight GitLab browser"),
    NoMatches => ("没有匹配项", "No matches"),
    EmptyTree => ("暂无 Group", "No groups"),
    OnlyGroupsCanLoad => ("仅 Group 节点可加载 Project", "Only Group nodes can load projects"),
}

/// Get a static text entry in the selected language.
pub fn tr(lang: Lang, text: Text) -> &'static str {
    text.get(lang)
}

pub fn theme_label(lang: Lang, mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => tr(lang, Text::ThemeLight),
        ThemeMode::Dark => tr(lang, Text::ThemeDark),
        ThemeMode::System => tr(lang, Text::ThemeSystem),
    }
}

/// Status bar: connected with group count.
pub fn status_connected(lang: Lang, groups: usize, from_cache: bool) -> String {
    match (lang, from_cache) {
        (Lang::Zh, true) => format!("{} 个 Group | 已从缓存恢复 | 展开节点以加载 Project", groups),
        (Lang::Zh, false) => format!("{} 个 Group | 展开节点以加载 Project", groups),
        (Lang::En, true) => format!("{} groups | restored from cache | expand a node to load projects", groups),
        (Lang::En, false) => format!("{} groups | expand a node to load projects", groups),
    }
}

/// Status bar: total counts after loading projects.
pub fn status_counts(lang: Lang, groups: usize, projects: usize) -> String {
    match lang {
        Lang::Zh => format!("{} 个 Group, {} 个 Project", groups, projects),
        Lang::En => format!("{} groups, {} projects", groups, projects),
    }
}

pub fn status_loading_projects(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Zh => format!("正在加载 {} 下的 Project...", name),
        Lang::En => format!("Loading projects under {}...", name),
    }
}

pub fn status_loading_leaf(lang: Lang, count: usize) -> String {
    match lang {
        Lang::Zh => format!("正在并行加载 {} 个 Group 的 Project...", count),
        Lang::En => format!("Loading projects for {} groups in parallel...", count),
    }
}

pub fn status_refreshing_group(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Zh => format!("正在刷新 {} 的 Project...", name),
        Lang::En => format!("Refreshing projects under {}...", name),
    }
}

pub fn status_refreshing_project(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Zh => format!("正在刷新 Project {}...", name),
        Lang::En => format!("Refreshing project {}...", name),
    }
}

pub fn status_batch_done(
    lang: Lang,
    ok: usize,
    fail: usize,
    groups: usize,
    projects: usize,
) -> String {
    match lang {
        Lang::Zh => {
            if fail > 0 {
                format!(
                    "{} 个成功, {} 个失败 | {} 个 Group, {} 个 Project",
                    ok, fail, groups, projects
                )
            } else {
                format!(
                    "{} 个 Group 全部加载完成 | {} 个 Group, {} 个 Project",
                    ok, groups, projects
                )
            }
        }
        Lang::En => {
            if fail > 0 {
                format!(
                    "{} succeeded, {} failed | {} groups, {} projects",
                    ok, fail, groups, projects
                )
            } else {
                format!(
                    "All {} groups loaded | {} groups, {} projects",
                    ok, groups, projects
                )
            }
        }
    }
}

pub fn status_load_failed(lang: Lang, error: &str) -> String {
    match lang {
        Lang::Zh => format!("加载失败: {}", error),
        Lang::En => format!("Load failed: {}", error),
    }
}

/// Localized error message for any application error.
pub fn error_text(lang: Lang, err: &AppError) -> String {
    match err {
        AppError::EmptyCredentials => tr(lang, Text::EnterUrlAndToken).to_string(),
        AppError::InvalidTokenFormat(detail) => match lang {
            Lang::Zh => format!("无效的 Token: {}", detail),
            Lang::En => format!("Invalid token: {}", detail),
        },
        AppError::AuthFailed => match lang {
            Lang::Zh => "认证失败：请检查 Token 是否有效且具有 read_api 权限".to_string(),
            Lang::En => "Authentication failed: check that the token is valid and has read_api scope".to_string(),
        },
        AppError::Forbidden => match lang {
            Lang::Zh => "权限不足：Token 需要至少 read_api 权限".to_string(),
            Lang::En => "Permission denied: the token needs at least read_api scope".to_string(),
        },
        AppError::NetworkTimeout => match lang {
            Lang::Zh => "网络超时：无法连接到 GitLab，请检查地址和网络".to_string(),
            Lang::En => "Network timeout: cannot reach GitLab, check the URL and network".to_string(),
        },
        AppError::Network(detail) => match lang {
            Lang::Zh => format!("网络错误：{}", detail),
            Lang::En => format!("Network error: {}", detail),
        },
        AppError::Http(status) => match lang {
            Lang::Zh => format!("API 请求失败: HTTP {}", status),
            Lang::En => format!("API request failed: HTTP {}", status),
        },
        AppError::Parse(detail) => match lang {
            Lang::Zh => format!("解析数据失败: {}", detail),
            Lang::En => format!("Failed to parse data: {}", detail),
        },
        AppError::NotConnected => match lang {
            Lang::Zh => "未连接，请先连接 GitLab".to_string(),
            Lang::En => "Not connected, connect to GitLab first".to_string(),
        },
        AppError::ConfigMissing => match lang {
            Lang::Zh => "配置文件不存在".to_string(),
            Lang::En => "Configuration file does not exist".to_string(),
        },
        AppError::ConfigInvalid(detail) => match lang {
            Lang::Zh => format!("解析配置文件失败: {}", detail),
            Lang::En => format!("Failed to parse configuration file: {}", detail),
        },
        AppError::CacheMissing => match lang {
            Lang::Zh => "没有可用的缓存".to_string(),
            Lang::En => "No cache available".to_string(),
        },
        AppError::CacheParse(detail) => match lang {
            Lang::Zh => format!("解析缓存数据失败: {}", detail),
            Lang::En => format!("Failed to parse cache data: {}", detail),
        },
        AppError::Io(detail) => match lang {
            Lang::Zh => format!("文件或系统错误: {}", detail),
            Lang::En => format!("File or system error: {}", detail),
        },
        AppError::NoSshUrl => tr(lang, Text::NoSshUrl).to_string(),
        AppError::NoHttpUrl => tr(lang, Text::NoHttpUrl).to_string(),
        AppError::OpenBrowser(detail) => match lang {
            Lang::Zh => format!("打开浏览器失败: {}", detail),
            Lang::En => format!("Failed to open browser: {}", detail),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_is_complete_for_both_languages() {
        for text in ALL_TEXT {
            let zh = text.get(Lang::Zh);
            let en = text.get(Lang::En);
            assert!(!zh.trim().is_empty(), "missing zh for {:?}", text);
            assert!(!en.trim().is_empty(), "missing en for {:?}", text);
        }
    }

    #[test]
    fn dictionary_has_zh_and_en_variants() {
        // A few same-in-both entries exist (URL, Token), so verify that both
        // languages are represented across the dictionary.
        let differing = ALL_TEXT
            .iter()
            .filter(|t| t.get(Lang::Zh) != t.get(Lang::En))
            .count();
        assert!(differing > ALL_TEXT.len() / 2);
    }

    #[test]
    fn error_text_is_localized() {
        let zh = error_text(Lang::Zh, &AppError::AuthFailed);
        let en = error_text(Lang::En, &AppError::AuthFailed);
        assert_ne!(zh, en);
        assert!(zh.contains("认证失败"));
        assert!(en.contains("Authentication failed"));
        assert!(error_text(Lang::En, &AppError::Http(500)).contains("HTTP 500"));
    }
}

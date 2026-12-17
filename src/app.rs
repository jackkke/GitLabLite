use crate::error::AppError;
use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::{GitLabCommit, GitLabProject, TreeNode, sort_nodes};
use crate::i18n::{self, Text};
use crate::preferences::{Lang, ThemeMode};
use crate::service::{self, ConnectOutcome};
use crate::tree::{
    collapse_recursive, collect_leaf_groups, count_nodes, extract_id, find_node,
    find_node_mut, restore_project_children,
};
use crate::ui;
use eframe::egui;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionMode {
    Welcome,
    Connecting,
    Connected,
}

#[derive(Debug, Clone)]
pub enum CommitState {
    Loading,
    Loaded(Vec<GitLabCommit>),
    Error(AppError),
}

#[derive(Debug, Clone)]
pub enum StatusKind {
    Ready,
    CheckingCache,
    RestoringCache,
    VerifyingToken,
    LoadingGroups,
    Refreshing,
    Connected { groups: usize, from_cache: bool },
    Counts { groups: usize, projects: usize },
    LoadingProjects { name: String },
    LoadingLeaf { count: usize },
    BatchDone { ok: usize, fail: usize, groups: usize, projects: usize },
    AllProjectsLoaded,
    LoadFailed(AppError),
    Disconnected,
}

#[derive(Debug, Clone)]
pub enum WelcomeNotice {
    Error(AppError),
    Warning(Text),
    Info(Text),
}

#[derive(Debug, Clone)]
pub enum ToastKind {
    Copied,
    CloneCopied,
    CopyFailed,
    Error(AppError),
    Info(Text),
}

#[derive(Debug, Clone)]
pub struct BatchProgress {
    pub ids: HashSet<u64>,
    pub pending: usize,
    pub ok: usize,
    pub fail: usize,
}

pub enum AppEvent {
    Connected {
        url: String,
        token: String,
        remember: bool,
        result: Result<ConnectOutcome, AppError>,
    },
    ProjectsLoaded {
        group_id: u64,
        result: Result<Vec<GitLabProject>, AppError>,
    },
    CommitsLoaded {
        project_id: u64,
        result: Result<Vec<GitLabCommit>, AppError>,
    },
}

pub struct GitLabLiteApp {
    runtime: tokio::runtime::Runtime,
    tx: UnboundedSender<AppEvent>,
    rx: UnboundedReceiver<AppEvent>,

    pub mode: SessionMode,
    pub url: String,
    pub token: String,
    pub show_token: bool,
    pub remember: bool,
    pub theme_mode: ThemeMode,
    pub lang: Lang,

    pub client: Option<GitLabClient>,
    pub root: Option<TreeNode>,
    pub expanded: HashSet<String>,
    pub selected_key: Option<String>,
    pub search: String,
    pub loaded_projects: HashMap<String, Vec<Value>>,
    pub commits_by_project: HashMap<u64, CommitState>,
    pub commits_raw: HashMap<String, Vec<Value>>,
    pub loading_groups: HashSet<u64>,
    pub batch: Option<BatchProgress>,
    pub status: StatusKind,
    pub from_cache: bool,
    pub welcome_notice: Option<WelcomeNotice>,
    pub toast: Option<(ToastKind, Instant)>,
}

impl GitLabLiteApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = unbounded_channel();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("failed to create tokio runtime");

        let mut url = String::new();
        let mut token = String::new();
        let mut remember = false;
        let mut theme_mode = ThemeMode::Light;
        let system_lang = Lang::detect_system();
        let mut lang = system_lang;
        let mut has_saved = false;

        if let Ok(Some(saved)) = service::load_saved_config() {
            url = saved.url;
            token = saved.token;
            remember = true;
            has_saved = true;
            theme_mode = ThemeMode::from_raw(saved.theme.as_deref());
            lang = Lang::from_raw(saved.language.as_deref(), system_lang);
        }

        let app = Self {
            runtime,
            tx,
            rx,
            mode: if has_saved {
                SessionMode::Connecting
            } else {
                SessionMode::Welcome
            },
            url: url.clone(),
            token: token.clone(),
            show_token: false,
            remember,
            theme_mode,
            lang,
            client: None,
            root: None,
            expanded: HashSet::new(),
            selected_key: None,
            search: String::new(),
            loaded_projects: HashMap::new(),
            commits_by_project: HashMap::new(),
            commits_raw: HashMap::new(),
            loading_groups: HashSet::new(),
            batch: None,
            status: StatusKind::Ready,
            from_cache: false,
            welcome_notice: None,
            toast: None,
        };

        if has_saved {
            app.spawn_connect(&cc.egui_ctx, url, token, true);
        }
        app
    }

    pub fn start_connect(&mut self, ctx: &egui::Context) {
        let url = self.url.trim().to_string();
        let token = self.token.trim().to_string();
        if url.is_empty() || token.is_empty() {
            self.welcome_notice = Some(WelcomeNotice::Error(AppError::EmptyCredentials));
            return;
        }
        self.welcome_notice = None;
        self.mode = SessionMode::Connecting;
        self.status = StatusKind::CheckingCache;
        self.spawn_connect(ctx, url, token, self.remember);
    }

    pub fn handle_create_token(&mut self) {
        let base = self.url.trim().trim_end_matches('/').to_string();
        if base.is_empty() {
            self.welcome_notice = Some(WelcomeNotice::Warning(Text::EnterUrlFirst));
            return;
        }
        let token_url = format!(
            "{}/-/user_settings/personal_access_tokens?name=GitLab%20Browser&scopes=read_api",
            base
        );
        match open::that(&token_url) {
            Ok(()) => {
                self.welcome_notice = Some(WelcomeNotice::Info(Text::TokenPageOpened));
            }
            Err(e) => {
                self.welcome_notice = Some(WelcomeNotice::Error(AppError::OpenBrowser(
                    e.to_string(),
                )));
            }
        }
    }

    fn spawn_connect(&self, ctx: &egui::Context, url: String, token: String, remember: bool) {
        let tx = self.tx.clone();
        let ctx_clone = ctx.clone();
        let task_url = url.clone();
        let task_token = token.clone();
        self.runtime.spawn(async move {
            let result = service::connect_and_load(&task_url, &task_token).await;
            let _ = tx.send(AppEvent::Connected {
                url,
                token,
                remember,
                result,
            });
            ctx_clone.request_repaint();
        });
    }

    fn spawn_load_projects(
        &self,
        ctx: &egui::Context,
        client: GitLabClient,
        group_id: u64,
    ) {
        let tx = self.tx.clone();
        let ctx_clone = ctx.clone();
        self.runtime.spawn(async move {
            let result = service::fetch_group_projects(client, group_id).await;
            let _ = tx.send(AppEvent::ProjectsLoaded { group_id, result });
            ctx_clone.request_repaint();
        });
    }

    fn spawn_load_commits(
        &self,
        ctx: &egui::Context,
        client: GitLabClient,
        project_id: u64,
        branch: String,
    ) {
        let tx = self.tx.clone();
        let ctx_clone = ctx.clone();
        self.runtime.spawn(async move {
            let result = service::fetch_commits(client, project_id, branch, 10).await;
            let _ = tx.send(AppEvent::CommitsLoaded { project_id, result });
            ctx_clone.request_repaint();
        });
    }

    fn pump_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.rx.try_recv() {
            self.handle_event(ctx, event);
        }
    }

    fn handle_event(&mut self, _ctx: &egui::Context, event: AppEvent) {
        match event {
            AppEvent::Connected {
                url,
                token,
                remember,
                result,
            } => {
                self.url = url;
                self.token = token;
                self.remember = remember;
                match result {
                    Ok(outcome) => {
                        let ConnectOutcome {
                            client,
                            root,
                            loaded_projects,
                            commits,
                            from_cache,
                        } = outcome;
                        self.client = Some(client);
                        let mut root = root;
                        if !loaded_projects.is_empty() {
                            restore_project_children(&mut root, &loaded_projects);
                        }
                        let (groups, _) = count_nodes(&root.children);
                        self.root = Some(root);
                        self.loaded_projects = loaded_projects;
                        self.commits_raw = commits;
                        self.commits_by_project.clear();
                        self.expanded.clear();
                        self.selected_key = None;
                        self.search.clear();
                        self.loading_groups.clear();
                        self.batch = None;
                        self.from_cache = from_cache;
                        self.mode = SessionMode::Connected;
                        self.welcome_notice = None;
                        self.status = StatusKind::Connected {
                            groups,
                            from_cache,
                        };
                        let save_result = if remember {
                            service::save_credentials(&self.url, &self.token)
                        } else {
                            service::clear_credentials()
                        };
                        let _ = save_result;
                    }
                    Err(err) => {
                        self.client = None;
                        self.root = None;
                        self.loading_groups.clear();
                        self.batch = None;
                        self.mode = SessionMode::Welcome;
                        self.status = StatusKind::Ready;
                        self.welcome_notice = Some(WelcomeNotice::Error(err));
                    }
                }
            }
            AppEvent::ProjectsLoaded { group_id, result } => {
                self.loading_groups.remove(&group_id);
                let in_batch = self
                    .batch
                    .as_ref()
                    .map(|b| b.ids.contains(&group_id))
                    .unwrap_or(false);

                match result {
                    Ok(projects) => {
                        let values: Vec<Value> = projects
                            .iter()
                            .filter_map(|p| serde_json::to_value(p).ok())
                            .collect();
                        if let Some(root) = self.root.as_mut() {
                            let key = format!("group-{}", group_id);
                            if let Some(group) = find_node_mut(root, &key) {
                                let existing_groups: Vec<TreeNode> = group
                                    .children
                                    .iter()
                                    .filter(|c| c.is_group())
                                    .cloned()
                                    .collect();
                                let project_nodes: Vec<TreeNode> = projects
                                    .iter()
                                    .map(|p| {
                                        let raw =
                                            serde_json::to_value(p).unwrap_or(Value::Null);
                                        TreeNode::project(
                                            p.id,
                                            &p.name,
                                            &p.path_with_namespace,
                                            raw,
                                        )
                                    })
                                    .collect();
                                group.children = existing_groups;
                                group.children.extend(project_nodes);
                                sort_nodes(&mut group.children);
                                group.children_loaded = true;
                            }
                        }
                        self.loaded_projects.insert(group_id.to_string(), values);
                        let counts = self.current_counts();
                        if in_batch {
                            let mut finish = None;
                            if let Some(batch) = self.batch.as_mut() {
                                batch.ids.remove(&group_id);
                                batch.ok += 1;
                                batch.pending = batch.pending.saturating_sub(1);
                                if batch.pending == 0 {
                                    finish = Some((batch.ok, batch.fail));
                                } else {
                                    self.status = StatusKind::LoadingLeaf {
                                        count: batch.pending,
                                    };
                                }
                            }
                            if let Some((ok, fail)) = finish {
                                self.batch = None;
                                self.status = StatusKind::BatchDone {
                                    ok,
                                    fail,
                                    groups: counts.0,
                                    projects: counts.1,
                                };
                            }
                        } else {
                            self.status = StatusKind::Counts {
                                groups: counts.0,
                                projects: counts.1,
                            };
                        }
                        self.persist_cache_async();
                    }
                    Err(err) => {
                        if in_batch {
                            let mut finish = None;
                            if let Some(batch) = self.batch.as_mut() {
                                batch.ids.remove(&group_id);
                                batch.fail += 1;
                                batch.pending = batch.pending.saturating_sub(1);
                                if batch.pending == 0 {
                                    finish = Some((batch.ok, batch.fail));
                                } else {
                                    self.status = StatusKind::LoadingLeaf {
                                        count: batch.pending,
                                    };
                                }
                            }
                            if let Some((ok, fail)) = finish {
                                self.batch = None;
                                let counts = self.current_counts();
                                self.status = StatusKind::BatchDone {
                                    ok,
                                    fail,
                                    groups: counts.0,
                                    projects: counts.1,
                                };
                            }
                        } else {
                            self.status = StatusKind::LoadFailed(err);
                        }
                    }
                }
            }
            AppEvent::CommitsLoaded { project_id, result } => {
                if self.client.is_none() {
                    return;
                }
                match result {
                    Ok(commits) => {
                        let values: Vec<Value> = commits
                            .iter()
                            .filter_map(|c| serde_json::to_value(c).ok())
                            .collect();
                        self.commits_raw.insert(project_id.to_string(), values);
                        self.commits_by_project
                            .insert(project_id, CommitState::Loaded(commits));
                        self.persist_cache_async();
                    }
                    Err(err) => {
                        self.commits_by_project
                            .insert(project_id, CommitState::Error(err));
                    }
                }
            }
        }
    }

    fn current_counts(&self) -> (usize, usize) {
        self.root
            .as_ref()
            .map(|r| count_nodes(&r.children))
            .unwrap_or((0, 0))
    }

    pub fn select_node(&mut self, ctx: &egui::Context, key: String) {
        let node = self
            .root
            .as_ref()
            .and_then(|r| find_node(r, &key))
            .cloned();
        self.selected_key = Some(key);
        if let Some(node) = node {
            if node.is_project() {
                self.ensure_commits(ctx, &node);
            }
        }
    }

    pub fn ensure_commits(&mut self, ctx: &egui::Context, node: &TreeNode) {
        let Some(project_id) = extract_id(&node.key) else {
            return;
        };
        if self.commits_by_project.contains_key(&project_id) {
            return;
        }
        let project = serde_json::from_value::<GitLabProject>(node.raw_data.clone()).ok();
        let branch = project
            .and_then(|p| p.default_branch)
            .map(|b| b.trim().to_string())
            .filter(|b| !b.is_empty());
        let Some(branch) = branch else {
            return;
        };
        let key = project_id.to_string();
        if let Some(raw) = self.commits_raw.get(&key) {
            let commits: Vec<GitLabCommit> = raw
                .iter()
                .filter_map(|v| serde_json::from_value::<GitLabCommit>(v.clone()).ok())
                .collect();
            self.commits_by_project
                .insert(project_id, CommitState::Loaded(commits));
            return;
        }
        let Some(client) = self.client.clone() else {
            return;
        };
        self.commits_by_project
            .insert(project_id, CommitState::Loading);
        self.spawn_load_commits(ctx, client, project_id, branch);
    }

    pub fn toggle_expand(&mut self, ctx: &egui::Context, key: &str) {
        let node = self
            .root
            .as_ref()
            .and_then(|r| find_node(r, key))
            .cloned();
        let Some(node) = node else {
            return;
        };
        if !node.is_group() {
            return;
        }
        if self.expanded.contains(key) {
            if let Some(root) = self.root.as_ref() {
                collapse_recursive(root, key, &mut self.expanded);
            }
        } else {
            self.expanded.insert(key.to_string());
            if !node.children_loaded && self.search.trim().is_empty() {
                if let Some(group_id) = extract_id(key) {
                    self.request_load_group(ctx, group_id, node.label.clone());
                }
            }
        }
    }

    fn request_load_group(&mut self, ctx: &egui::Context, group_id: u64, label: String) {
        if self.loading_groups.contains(&group_id) {
            return;
        }
        let Some(client) = self.client.clone() else {
            return;
        };
        self.loading_groups.insert(group_id);
        if self.batch.is_none() {
            self.status = StatusKind::LoadingProjects { name: label };
        }
        self.spawn_load_projects(ctx, client, group_id);
    }

    pub fn load_all_leaf_projects(&mut self, ctx: &egui::Context, group_key: &str) {
        let node = self
            .root
            .as_ref()
            .and_then(|r| find_node(r, group_key))
            .cloned();
        let Some(node) = node else {
            return;
        };
        let leaves: Vec<(u64, String)> = collect_leaf_groups(&node)
            .into_iter()
            .filter(|n| !n.children_loaded)
            .filter_map(|n| extract_id(&n.key).map(|id| (id, n.label.clone())))
            .filter(|(id, _)| !self.loading_groups.contains(id))
            .collect();
        if leaves.is_empty() {
            self.status = StatusKind::AllProjectsLoaded;
            return;
        }
        let Some(client) = self.client.clone() else {
            return;
        };
        for (group_id, _) in &leaves {
            self.loading_groups.insert(*group_id);
        }
        let count = leaves.len();
        if let Some(batch) = self.batch.as_mut() {
            for (group_id, _) in &leaves {
                batch.ids.insert(*group_id);
            }
            batch.pending += count;
        } else {
            self.batch = Some(BatchProgress {
                ids: leaves.iter().map(|(id, _)| *id).collect(),
                pending: count,
                ok: 0,
                fail: 0,
            });
        }
        self.status = StatusKind::LoadingLeaf { count };
        for (group_id, _) in leaves {
            self.spawn_load_projects(ctx, client.clone(), group_id);
        }
    }

    fn clear_session_data(&mut self) {
        self.client = None;
        self.root = None;
        self.expanded.clear();
        self.selected_key = None;
        self.search.clear();
        self.loaded_projects.clear();
        self.commits_by_project.clear();
        self.commits_raw.clear();
        self.loading_groups.clear();
        self.batch = None;
        self.from_cache = false;
        self.toast = None;
    }

    pub fn refresh(&mut self, ctx: &egui::Context) {
        if self.url.trim().is_empty() || self.token.trim().is_empty() {
            return;
        }
        let _ = service::clear_cache();
        self.clear_session_data();
        self.mode = SessionMode::Connecting;
        self.welcome_notice = None;
        self.status = StatusKind::Refreshing;
        self.spawn_connect(
            ctx,
            self.url.trim().to_string(),
            self.token.trim().to_string(),
            self.remember,
        );
    }

    pub fn disconnect(&mut self) {
        self.clear_session_data();
        self.mode = SessionMode::Welcome;
        self.status = StatusKind::Disconnected;
        self.welcome_notice = None;
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        if self.theme_mode != mode {
            self.theme_mode = mode;
            self.save_preferences();
        }
    }

    pub fn set_lang(&mut self, lang: Lang) {
        if self.lang != lang {
            self.lang = lang;
            self.save_preferences();
        }
    }

    fn save_preferences(&self) {
        let _ = service::save_preferences(self.theme_mode.as_str(), self.lang.as_str());
    }

    fn persist_cache_async(&self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let url = self.url.clone();
        let projects = self.loaded_projects.clone();
        let commits = self.commits_raw.clone();
        self.runtime.spawn_blocking(move || {
            let _ = service::save_cache(&url, &root, &projects, &commits);
        });
    }

    pub fn copy_text(&mut self, ctx: &egui::Context, text: &str, toast: ToastKind) {
        ctx.copy_text(text.to_string());
        self.toast = Some((toast, Instant::now()));
    }

    pub fn error_toast(&mut self, err: AppError) {
        self.toast = Some((ToastKind::Error(err), Instant::now()));
    }

    pub fn open_browser(&mut self, url: &str) {
        if url.is_empty() || url == "-" {
            return;
        }
        if let Err(e) = open::that(url) {
            self.toast = Some((ToastKind::Error(AppError::OpenBrowser(e.to_string())), Instant::now()));
        }
    }

    fn toast_text(&self, lang: Lang, kind: &ToastKind) -> String {
        match kind {
            ToastKind::Copied => i18n::tr(lang, Text::Copied).to_string(),
            ToastKind::CloneCopied => i18n::tr(lang, Text::CloneCommandCopied).to_string(),
            ToastKind::CopyFailed => i18n::tr(lang, Text::CopyFailed).to_string(),
            ToastKind::Error(err) => i18n::error_text(lang, err),
            ToastKind::Info(text) => i18n::tr(lang, *text).to_string(),
        }
    }

    fn render_toast(&mut self, ctx: &egui::Context) {
        let Some((kind, at)) = self.toast.clone() else {
            return;
        };
        let elapsed = at.elapsed();
        let duration = Duration::from_millis(2600);
        if elapsed >= duration {
            self.toast = None;
            return;
        }
        let pal = ui::theme::palette(self.theme_mode, ctx);
        let text = self.toast_text(self.lang, &kind);
        egui::Area::new(egui::Id::new("app_toast"))
            .anchor(egui::Align2::RIGHT_TOP, [-16.0, 56.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(pal.surface)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(text).color(pal.text));
                    });
            });
        ctx.request_repaint_after(duration - elapsed);
    }
}

pub fn status_text(lang: Lang, status: &StatusKind) -> String {
    match status {
        StatusKind::Ready => i18n::tr(lang, Text::ReadyStatus).to_string(),
        StatusKind::CheckingCache => i18n::tr(lang, Text::CheckingCacheStatus).to_string(),
        StatusKind::RestoringCache => i18n::tr(lang, Text::RestoringCacheStatus).to_string(),
        StatusKind::VerifyingToken => i18n::tr(lang, Text::VerifyingTokenStatus).to_string(),
        StatusKind::LoadingGroups => i18n::tr(lang, Text::LoadingGroupsStatus).to_string(),
        StatusKind::Refreshing => i18n::tr(lang, Text::RefreshingStatus).to_string(),
        StatusKind::Connected { groups, from_cache } => {
            i18n::status_connected(lang, *groups, *from_cache)
        }
        StatusKind::Counts { groups, projects } => i18n::status_counts(lang, *groups, *projects),
        StatusKind::LoadingProjects { name } => i18n::status_loading_projects(lang, name),
        StatusKind::LoadingLeaf { count } => i18n::status_loading_leaf(lang, *count),
        StatusKind::BatchDone {
            ok,
            fail,
            groups,
            projects,
        } => i18n::status_batch_done(lang, *ok, *fail, *groups, *projects),
        StatusKind::AllProjectsLoaded => {
            i18n::tr(lang, Text::StatusAllProjectsLoaded).to_string()
        }
        StatusKind::LoadFailed(err) => i18n::status_load_failed(lang, &i18n::error_text(lang, err)),
        StatusKind::Disconnected => i18n::tr(lang, Text::DisconnectedStatus).to_string(),
    }
}

impl eframe::App for GitLabLiteApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.pump_events(ctx);
        ui::theme::apply(ctx, self.theme_mode);
        match self.mode {
            SessionMode::Welcome | SessionMode::Connecting => ui::welcome::show(ctx, self),
            SessionMode::Connected => ui::main_view::show(ctx, self),
        }
        self.render_toast(ctx);
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut db = fontdb::Database::new();
    db.load_system_fonts();

    let preferred = [
        "Microsoft YaHei",
        "微软雅黑",
        "PingFang SC",
        "Hiragino Sans GB",
        "Noto Sans CJK SC",
        "Noto Sans SC",
        "Source Han Sans SC",
        "Source Han Sans CN",
        "WenQuanYi Micro Hei",
        "SimHei",
        "SimSun",
        "Droid Sans Fallback",
    ];

    let mut chosen: Option<(fontdb::ID, u32)> = None;
    'outer: for name in preferred {
        let lower = name.to_lowercase();
        for face in db.faces() {
            if face
                .families
                .iter()
                .any(|(family, _)| family.to_lowercase() == lower)
            {
                chosen = Some((face.id, face.index));
                break 'outer;
            }
        }
    }

    if let Some((id, index)) = chosen {
        let data = db.with_face_data(id, |data, _| data.to_vec());
        if let Some(data) = data {
            let mut font_data = egui::FontData::from_owned(data);
            font_data.index = index;
            fonts
                .font_data
                .insert("cjk".to_string(), Arc::new(font_data));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .push("cjk".to_string());
            }
            ctx.set_fonts(fonts);
        }
    }
}

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_app(mode: SessionMode) -> GitLabLiteApp {
        let (tx, rx) = unbounded_channel();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        GitLabLiteApp {
            runtime,
            tx,
            rx,
            mode,
            url: "http://127.0.0.1:1".to_string(),
            token: "secret".to_string(),
            show_token: false,
            remember: true,
            theme_mode: ThemeMode::Light,
            lang: Lang::En,
            client: None,
            root: None,
            expanded: HashSet::new(),
            selected_key: None,
            search: String::new(),
            loaded_projects: HashMap::new(),
            commits_by_project: HashMap::new(),
            commits_raw: HashMap::new(),
            loading_groups: HashSet::new(),
            batch: None,
            status: StatusKind::CheckingCache,
            from_cache: false,
            welcome_notice: None,
            toast: None,
        }
    }

    #[test]
    fn failed_connect_event_renders_error_on_welcome_screen() {
        let mut app = test_app(SessionMode::Connecting);
        let ctx = egui::Context::default();
        app.handle_event(
            &ctx,
            AppEvent::Connected {
                url: "http://127.0.0.1:1".to_string(),
                token: "secret".to_string(),
                remember: true,
                result: Err(AppError::AuthFailed),
            },
        );
        assert_eq!(app.mode, SessionMode::Welcome);
        assert_eq!(app.url, "http://127.0.0.1:1");
        assert_eq!(app.token, "secret");
        assert!(app.remember);
        assert!(matches!(
            app.welcome_notice,
            Some(WelcomeNotice::Error(AppError::AuthFailed))
        ));

        // The welcome view renders the error state without blocking or panicking.
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            ui::welcome::show(ctx, &mut app);
        });
        assert!(!output.shapes.is_empty());
    }
}

pub fn run() {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("GitLabLite")
        .with_inner_size([1100.0, 700.0])
        .with_min_inner_size([720.0, 480.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    if let Err(err) = eframe::run_native(
        "GitLabLite",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(GitLabLiteApp::new(cc)))
        }),
    ) {
        eprintln!("Failed to start GitLabLite: {err}");
        std::process::exit(1);
    }
}

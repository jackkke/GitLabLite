use super::icons::IconKind;
use super::theme::{self, Palette};
use super::widgets::{card_frame, icon_button, icon_heading, icon_text_button};
use crate::app::{CommitState, GitLabLiteApp, ToastKind};
use crate::error::AppError;
use crate::gitlab::models::TreeNode;
use crate::i18n::{error_text, tr, Text};
use crate::preferences::Lang;
use crate::tree::{extract_id, find_node};
use eframe::egui::{self, CursorIcon, FontId, RichText, Sense, pos2, vec2};
use serde_json::Value;

fn raw_str(raw: &Value, key: &str) -> Option<String> {
    raw.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Format an ISO-8601 timestamp as local `YYYY-MM-DD HH:MM:SS`.
pub fn format_date(raw: Option<&str>) -> String {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return "-".to_string();
    };
    match chrono::DateTime::parse_from_rfc3339(s) {
        Ok(dt) => dt
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string(),
        Err(_) => s.to_string(),
    }
}

pub fn show(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut GitLabLiteApp) {
    let pal = theme::palette(app.theme_mode, ctx);
    let lang = app.lang;

    let node = app
        .root
        .as_ref()
        .and_then(|root| {
            app.selected_key
                .as_ref()
                .and_then(|key| find_node(root, key))
        })
        .cloned();

    let Some(node) = node else {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(tr(lang, Text::SelectHint)).color(pal.weak));
        });
        return;
    };

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                if node.is_group() {
                    group_detail(ctx, ui, app, &node, lang, &pal);
                } else if node.is_project() {
                    project_detail(ctx, ui, app, &node, lang, &pal);
                    ui.add_space(10.0);
                    commits_card(ui, app, &node, lang, &pal);
                }
            });
        });
}

fn field_row(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    app: &mut GitLabLiteApp,
    lang: Lang,
    pal: &Palette,
    label: &str,
    value: &str,
    copyable: bool,
    link: bool,
) {
    ui.horizontal(|ui| {
        ui.add_sized(
            vec2(108.0, 20.0),
            egui::Label::new(RichText::new(label).color(pal.weak)),
        );

        let has_value = !value.is_empty() && value != "-";
        let is_link = link && has_value;
        let text_color = if is_link { pal.accent } else { pal.text };
        let mut rich = RichText::new(value).color(text_color);
        if is_link {
            rich = rich.underline();
        }
        let mut response = ui.add(egui::Label::new(rich).sense(Sense::click()).wrap());
        if is_link {
            response = response.on_hover_cursor(CursorIcon::PointingHand);
        }
        if copyable && has_value {
            response = response.on_hover_text(tr(lang, Text::CopyFieldHint));
        }

        if response.double_clicked() {
            if copyable && has_value {
                app.copy_text(ctx, value, ToastKind::Copied);
            } else if is_link {
                app.open_browser(value);
            }
        } else if response.clicked() && is_link {
            app.open_browser(value);
        }

        if copyable && has_value {
            if icon_button(ui, IconKind::Copy, tr(lang, Text::Copy), pal).clicked() {
                app.copy_text(ctx, value, ToastKind::Copied);
            }
        }
    });
}

fn group_detail(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    app: &mut GitLabLiteApp,
    node: &TreeNode,
    lang: Lang,
    pal: &Palette,
) {
    card_frame(pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        icon_heading(ui, IconKind::Folder, tr(lang, Text::GroupDetails), pal);
        ui.add_space(6.0);

        let raw = &node.raw_data;
        let name = raw_str(raw, "name").unwrap_or_else(|| node.label.clone());
        let full_path = raw_str(raw, "full_path").unwrap_or_else(|| node.full_path.clone());
        let visibility = raw_str(raw, "visibility").unwrap_or_else(|| "-".to_string());
        let web_url = raw_str(raw, "web_url").unwrap_or_else(|| "-".to_string());

        let subgroup_count = node.children.iter().filter(|c| c.is_group()).count();
        let projects_value = if node.children_loaded {
            node.children
                .iter()
                .filter(|c| c.is_project())
                .count()
                .to_string()
        } else {
            tr(lang, Text::ProjectsPending).to_string()
        };

        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldName), &name, false, false);
        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldFullPath), &full_path, true, false);
        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldVisibility), &visibility, false, false);
        field_row(
            ctx,
            ui,
            app,
            lang,
            pal,
            tr(lang, Text::FieldSubgroups),
            &subgroup_count.to_string(),
            false,
            false,
        );
        field_row(
            ctx,
            ui,
            app,
            lang,
            pal,
            tr(lang, Text::FieldProjects),
            &projects_value,
            false,
            false,
        );
        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldWebUrl), &web_url, true, true);
    });
}

fn project_detail(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    app: &mut GitLabLiteApp,
    node: &TreeNode,
    lang: Lang,
    pal: &Palette,
) {
    card_frame(pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        icon_heading(ui, IconKind::Project, tr(lang, Text::ProjectDetails), pal);
        ui.add_space(6.0);

        let raw = &node.raw_data;
        let name = raw_str(raw, "name").unwrap_or_else(|| node.label.clone());
        let full_path =
            raw_str(raw, "path_with_namespace").unwrap_or_else(|| node.full_path.clone());
        let default_branch = raw_str(raw, "default_branch").unwrap_or_else(|| "-".to_string());
        let last_activity = format_date(raw_str(raw, "last_activity_at").as_deref());
        let web_url = raw_str(raw, "web_url").unwrap_or_else(|| "-".to_string());

        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldName), &name, false, false);
        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldFullPath), &full_path, true, false);
        field_row(
            ctx,
            ui,
            app,
            lang,
            pal,
            tr(lang, Text::FieldDefaultBranch),
            &default_branch,
            true,
            false,
        );
        field_row(
            ctx,
            ui,
            app,
            lang,
            pal,
            tr(lang, Text::FieldLastActivity),
            &last_activity,
            false,
            false,
        );
        field_row(ctx, ui, app, lang, pal, tr(lang, Text::FieldWebUrl), &web_url, true, true);

        ui.add_space(8.0);
        let http_url = raw_str(raw, "http_url_to_repo");
        let ssh_url = raw_str(raw, "ssh_url_to_repo");

        ui.horizontal(|ui| {
            if icon_text_button(ui, IconKind::Copy, tr(lang, Text::CopyHttp), pal).clicked() {
                match &http_url {
                    Some(url) => {
                        app.copy_text(ctx, &format!("git clone {}", url), ToastKind::CloneCopied)
                    }
                    None => app.error_toast(AppError::NoHttpUrl),
                }
            }
            if icon_text_button(ui, IconKind::Copy, tr(lang, Text::CopySsh), pal).clicked() {
                match &ssh_url {
                    Some(url) => {
                        app.copy_text(ctx, &format!("git clone {}", url), ToastKind::CloneCopied)
                    }
                    None => app.error_toast(AppError::NoSshUrl),
                }
            }
        });
    });
}

fn commits_card(
    ui: &mut egui::Ui,
    app: &mut GitLabLiteApp,
    node: &TreeNode,
    lang: Lang,
    pal: &Palette,
) {
    card_frame(pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        icon_heading(ui, IconKind::Refresh, tr(lang, Text::RecentCommits), pal);
        ui.add_space(6.0);

        let default_branch = raw_str(&node.raw_data, "default_branch");
        if default_branch.is_none() {
            ui.label(RichText::new(tr(lang, Text::NoDefaultBranch)).color(pal.weak));
            return;
        }

        let Some(project_id) = extract_id(&node.key) else {
            return;
        };
        let state = app.commits_by_project.get(&project_id).cloned();
        match state {
            None | Some(CommitState::Loading) => {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(16.0).color(pal.accent));
                    ui.label(RichText::new(tr(lang, Text::Loading)).color(pal.weak));
                });
            }
            Some(CommitState::Error(err)) => {
                ui.label(RichText::new(error_text(lang, &err)).color(pal.error));
            }
            Some(CommitState::Loaded(commits)) if commits.is_empty() => {
                ui.label(RichText::new(tr(lang, Text::NoCommits)).color(pal.weak));
            }
            Some(CommitState::Loaded(commits)) => {
                for (index, commit) in commits.iter().enumerate() {
                    let url = commit
                        .web_url
                        .clone()
                        .map(|u| u.trim().to_string())
                        .filter(|u| !u.is_empty());
                    let clickable = url.is_some();
                    let width = ui.available_width();
                    let (rect, response) = ui.allocate_exact_size(
                        vec2(width, 50.0),
                        if clickable {
                            Sense::click()
                        } else {
                            Sense::hover()
                        },
                    );
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter().with_clip_rect(rect);
                        if clickable && response.hovered() {
                            painter.rect_filled(
                                rect,
                                egui::CornerRadius::same(3),
                                pal.surface_hover,
                            );
                        }
                        let mut x = rect.left() + 4.0;

                        let sha = painter.layout_no_wrap(
                            commit.short_id.clone(),
                            FontId::monospace(12.0),
                            pal.accent,
                        );
                        let y1 = rect.top() + 14.0;
                        painter.galley(
                            pos2(x, y1 - sha.size().y / 2.0),
                            sha.clone(),
                            pal.accent,
                        );
                        x += sha.size().x + 10.0;

                        let author = painter.layout_no_wrap(
                            commit.author_name.clone(),
                            FontId::proportional(12.0),
                            pal.weak,
                        );
                        painter.galley(
                            pos2(x, y1 - author.size().y / 2.0),
                            author.clone(),
                            pal.weak,
                        );
                        x += author.size().x + 10.0;

                        let date_text = format_date(commit.committed_date.as_deref());
                        let date = painter.layout_no_wrap(
                            date_text,
                            FontId::proportional(12.0),
                            pal.weak,
                        );
                        painter.galley(
                            pos2(x, y1 - date.size().y / 2.0),
                            date.clone(),
                            pal.weak,
                        );

                        let title = painter.layout_no_wrap(
                            commit.title.clone(),
                            FontId::proportional(14.0),
                            pal.text,
                        );
                        painter.galley(
                            pos2(rect.left() + 4.0, rect.top() + 33.0 - title.size().y / 2.0),
                            title,
                            pal.text,
                        );

                        if index + 1 < commits.len() {
                            painter.line_segment(
                                [
                                    pos2(rect.left(), rect.bottom()),
                                    pos2(rect.right(), rect.bottom()),
                                ],
                                egui::Stroke::new(1.0_f32, pal.border),
                            );
                        }
                    }
                    let response = if clickable {
                        response.on_hover_cursor(CursorIcon::PointingHand)
                    } else {
                        response
                    };
                    if response.clicked() {
                        if let Some(url) = &url {
                            app.open_browser(url);
                        }
                    }
                }
            }
        }
    });
}

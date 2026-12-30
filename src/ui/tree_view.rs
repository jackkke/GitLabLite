use super::icons::{draw, IconKind};
use super::theme;
use crate::app::GitLabLiteApp;
use crate::i18n::{tr, Text};
use crate::tree::{extract_id, find_ancestor_keys_of_matches, visible_rows, TreeRow};
use eframe::egui::{self, FontId, Rect, Sense, Shape, Stroke, pos2, vec2};

const ROW_HEIGHT: f32 = 26.0;
const INDENT: f32 = 16.0;

pub fn show(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut GitLabLiteApp) {
    let pal = theme::palette(app.theme_mode, ctx);
    let lang = app.lang;

    // ── Search / filter bar ────────────────────────────────────────
    let mut search_changed = false;
    ui.horizontal(|ui| {
        let clear_width = 78.0;
        let edit_width = (ui.available_width() - clear_width - 6.0).max(80.0);
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.search)
                .hint_text(tr(lang, Text::SearchPlaceholder))
                .desired_width(edit_width),
        );
        if resp.changed() {
            search_changed = true;
        }
        if ui
            .add_enabled(
                !app.search.is_empty(),
                egui::Button::new(tr(lang, Text::ClearSearch)),
            )
            .clicked()
        {
            app.search.clear();
            search_changed = true;
        }
    });

    if search_changed {
        let keyword = app.search.trim().to_string();
        if keyword.is_empty() {
            // Matches previous UI behavior: clearing search collapses all.
            app.expanded.clear();
        } else if let Some(root) = app.root.as_ref() {
            let keys = find_ancestor_keys_of_matches(&root.children, &keyword);
            for key in keys {
                app.expanded.insert(key);
            }
        }
    }

    ui.add_space(4.0);

    let rows: Vec<TreeRow> = match app.root.as_ref() {
        Some(root) => visible_rows(
            root,
            &app.expanded,
            &app.search,
            &app.loading_groups,
            &app.refreshing_projects,
        ),
        None => Vec::new(),
    };

    if rows.is_empty() {
        let msg = if !app.search.trim().is_empty() {
            tr(lang, Text::NoMatches)
        } else {
            tr(lang, Text::EmptyTree)
        };
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new(msg).color(pal.weak));
        });
        return;
    }

    // ── Keyboard navigation ────────────────────────────────────────
    if !ctx.wants_keyboard_input() {
        let (down, up, left, right) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
            )
        });
        let current_idx = app
            .selected_key
            .as_ref()
            .and_then(|key| rows.iter().position(|r| &r.key == key));
        if down {
            let next = match current_idx {
                Some(idx) if idx + 1 < rows.len() => Some(idx + 1),
                None if !rows.is_empty() => Some(0),
                _ => None,
            };
            if let Some(idx) = next {
                app.select_node(ctx, rows[idx].key.clone());
            }
        }
        if up {
            if let Some(idx) = current_idx {
                if idx > 0 {
                    app.select_node(ctx, rows[idx - 1].key.clone());
                }
            }
        }
        if let Some(idx) = current_idx {
            let row = &rows[idx];
            if row.node_type == "group" {
                if left && row.expanded {
                    app.toggle_expand(ctx, &row.key);
                } else if right && !row.expanded {
                    app.toggle_expand(ctx, &row.key);
                }
            }
        }
    }

    // ── Virtualized flat-row tree ──────────────────────────────────
    let mut load_all_key: Option<String> = None;
    let mut refresh_key: Option<String> = None;
    let selected_key = app.selected_key.clone();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show_rows(ui, ROW_HEIGHT, rows.len(), |ui, range| {
            for index in range {
                let row = &rows[index];
                let width = ui.available_width();
                let (rect, response) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::click());

                let is_selected = selected_key.as_deref() == Some(row.key.as_str());
                if ui.is_rect_visible(rect) {
                    let bg = if is_selected {
                        Some(pal.selected)
                    } else if response.hovered() {
                        Some(pal.surface_hover)
                    } else {
                        None
                    };
                    if let Some(bg) = bg {
                        ui.painter()
                            .rect_filled(rect, egui::CornerRadius::same(3), bg);
                    }

                    let painter = ui.painter().with_clip_rect(rect);
                    let x = rect.left() + 6.0 + row.depth as f32 * INDENT;
                    let center_y = rect.center().y;

                    let is_group = row.node_type == "group";
                    let icon_x;

                    if is_group {
                        // Chevron
                        let chevron_center = pos2(x + 6.0, center_y);
                        let color = if is_selected { pal.accent } else { pal.weak };
                        let points = if row.expanded {
                            vec![
                                pos2(chevron_center.x - 4.0, chevron_center.y - 2.0),
                                pos2(chevron_center.x + 4.0, chevron_center.y - 2.0),
                                pos2(chevron_center.x, chevron_center.y + 3.0),
                            ]
                        } else {
                            vec![
                                pos2(chevron_center.x - 2.0, chevron_center.y - 4.0),
                                pos2(chevron_center.x + 3.0, chevron_center.y),
                                pos2(chevron_center.x - 2.0, chevron_center.y + 4.0),
                            ]
                        };
                        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
                        icon_x = x + 16.0;
                    } else {
                        icon_x = x + 16.0;
                    }

                    let icon_rect = Rect::from_center_size(pos2(icon_x + 8.0, center_y), vec2(15.0, 15.0));
                    let icon_kind = if is_group {
                        if row.expanded {
                            IconKind::FolderOpen
                        } else {
                            IconKind::Folder
                        }
                    } else {
                        IconKind::Project
                    };
                    let icon_color = if is_group { pal.accent } else { pal.weak };
                    draw(&painter, icon_rect, icon_kind, icon_color);

                    let text_x = icon_x + 20.0;
                    let text_color = pal.text;
                    let galley = painter.layout_no_wrap(
                        row.label.clone(),
                        FontId::proportional(14.0),
                        text_color,
                    );
                    painter.galley(pos2(text_x, center_y - galley.size().y / 2.0), galley, text_color);

                    if row.loading {
                        let spinner_rect =
                            Rect::from_center_size(pos2(rect.right() - 16.0, center_y), vec2(14.0, 14.0));
                        ui.put(
                            spinner_rect,
                            egui::Spinner::new().size(14.0).color(pal.accent),
                        );
                    }
                }

                // Pointer interactions
                if response.double_clicked() {
                    if row.node_type == "group" {
                        app.toggle_expand(ctx, &row.key);
                    } else {
                        app.select_node(ctx, row.key.clone());
                    }
                } else if response.clicked() {
                    let Some(pointer) = response.interact_pointer_pos() else {
                        app.select_node(ctx, row.key.clone());
                        return;
                    };
                    let chevron_left = rect.left() + 6.0 + row.depth as f32 * INDENT;
                    let chevron_rect = Rect::from_min_max(
                        pos2(chevron_left, rect.top()),
                        pos2(chevron_left + 16.0, rect.bottom()),
                    );
                    if row.node_type == "group" && chevron_rect.contains(pointer) {
                        app.toggle_expand(ctx, &row.key);
                    } else {
                        app.select_node(ctx, row.key.clone());
                    }
                }

                // Context menu (always bound to the original tree node key)
                let row_key = row.key.clone();
                let is_group = row.node_type == "group";
                let is_refreshing = if is_group {
                    row.loading
                } else {
                    extract_id(&row_key)
                        .map(|id| app.refreshing_projects.contains(&id))
                        .unwrap_or(false)
                };
                response.context_menu(|ui| {
                    if is_group {
                        if ui
                            .add_enabled(
                                !is_refreshing,
                                egui::Button::new(tr(lang, Text::RefreshGroup)),
                            )
                            .clicked()
                        {
                            refresh_key = Some(row_key.clone());
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui
                            .add(egui::Button::new(tr(lang, Text::LoadAllProjects)))
                            .clicked()
                        {
                            load_all_key = Some(row_key.clone());
                            ui.close_menu();
                        }
                    } else if ui
                        .add_enabled(
                            !is_refreshing,
                            egui::Button::new(tr(lang, Text::RefreshProject)),
                        )
                        .clicked()
                    {
                        refresh_key = Some(row_key.clone());
                        ui.close_menu();
                    }
                });
            }
        });

    if let Some(key) = load_all_key {
        app.load_all_leaf_projects(ctx, &key);
    }
    if let Some(key) = refresh_key {
        app.refresh_node(ctx, &key);
    }
}

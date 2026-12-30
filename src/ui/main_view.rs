use super::icons::{self, IconKind};
use super::theme;
use super::widgets::{icon_text_button, language_selector};
use crate::app::{self, GitLabLiteApp};
use crate::i18n::{tr, Text};
use eframe::egui::{self, Align, Layout, RichText};

pub fn show(ctx: &egui::Context, app: &mut GitLabLiteApp) {
    let pal = theme::palette(app.theme_mode, ctx);
    let lang = app.lang;
    let mut refresh_requested = false;
    let mut disconnect_requested = false;

    // ── Header ─────────────────────────────────────────────────────
    egui::TopBottomPanel::top("main_header")
        .frame(
            egui::Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(12, 8)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (logo_rect, _) =
                    ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                icons::draw_logo(ui, logo_rect.width(), pal.accent, pal.accent_weak);
                ui.label(RichText::new("GitLabLite").strong().color(pal.text));
                ui.separator();
                ui.add(
                    egui::Label::new(RichText::new(&app.url).color(pal.weak))
                        .truncate(),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_text_button(
                        ui,
                        IconKind::Disconnect,
                        tr(lang, Text::Disconnect),
                        &pal,
                    )
                    .clicked()
                    {
                        disconnect_requested = true;
                    }
                    if icon_text_button(ui, IconKind::Refresh, tr(lang, Text::Refresh), &pal)
                        .on_hover_text(tr(lang, Text::RefreshTooltip))
                        .clicked()
                    {
                        refresh_requested = true;
                    }

                    if let Some(new_lang) = language_selector(ui, lang, &pal) {
                        app.set_lang(new_lang);
                    }
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    icons::draw(ui.painter(), rect, IconKind::Language, pal.weak);

                    if let Some(new_mode) = theme::theme_selector(ui, app.theme_mode, lang) {
                        app.set_theme_mode(new_mode);
                    }
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    icons::draw(ui.painter(), rect, IconKind::Theme, pal.weak);
                });
            });
        });

    // ── Status bar ─────────────────────────────────────────────────
    egui::TopBottomPanel::bottom("main_status")
        .frame(
            egui::Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(12, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let loading = !app.loading_groups.is_empty()
                    || !app.refreshing_projects.is_empty()
                    || app.batch.is_some();
                if loading {
                    ui.add(egui::Spinner::new().size(14.0).color(pal.accent));
                }
                ui.label(
                    RichText::new(app::status_text(lang, &app.status)).color(pal.weak),
                );
            });
        });

    // ── Left tree panel ────────────────────────────────────────────
    egui::SidePanel::left("tree_panel")
        .resizable(true)
        .default_width(340.0)
        .width_range(240.0..=620.0)
        .frame(
            egui::Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::same(10)),
        )
        .show(ctx, |ui| {
            super::tree_view::show(ctx, ui, app);
        });

    // ── Right detail panel ─────────────────────────────────────────
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(pal.bg)
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            super::detail::show(ctx, ui, app);
        });

    if refresh_requested {
        app.refresh(ctx);
    }
    if disconnect_requested {
        app.disconnect();
    }
}

use super::icons::draw_logo;
use super::theme;
use super::widgets::{icon_text_button, language_selector, primary_button};
use crate::app::{GitLabLiteApp, SessionMode, WelcomeNotice};
use crate::i18n::{tr, Text};
use crate::ui::icons::IconKind;
use eframe::egui::{self, Align, Layout, RichText};

pub fn show(ctx: &egui::Context, app: &mut GitLabLiteApp) {
    let pal = theme::palette(app.theme_mode, ctx);
    let connecting = app.mode == SessionMode::Connecting;
    let lang = app.lang;

    egui::TopBottomPanel::top("welcome_top")
        .frame(
            egui::Frame::new()
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(16, 10)),
        )
        .show(ctx, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(new_mode) = theme::theme_selector(ui, app.theme_mode, lang) {
                    app.set_theme_mode(new_mode);
                }
                if let Some(new_lang) = language_selector(ui, lang, &pal) {
                    app.set_lang(new_lang);
                }
            });
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(pal.bg)
                .inner_margin(egui::Margin::symmetric(24, 24)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(36.0);
                    let _ = ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 64.0),
                        Layout::top_down(Align::Center),
                        |ui| draw_logo(ui, 64.0, pal.accent, pal.accent_weak),
                    );
                    ui.add_space(10.0);
                    ui.label(RichText::new("GitLabLite").heading().strong().color(pal.text));
                    ui.add_space(2.0);
                    ui.label(RichText::new(tr(lang, Text::AppTagline)).color(pal.weak));
                    ui.label(RichText::new(tr(lang, Text::WelcomeSubtitle)).color(pal.weak));
                    ui.add_space(22.0);

                    let card_width = 460.0_f32.min(ui.available_width());
                    ui.allocate_ui_with_layout(
                        egui::vec2(card_width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            super::widgets::card_frame(&pal).show(ui, |ui| {
                                ui.set_width(card_width - 24.0);

                                ui.label(RichText::new(tr(lang, Text::UrlLabel)).color(pal.weak));
                                ui.add_space(2.0);
                                ui.add_enabled(
                                    !connecting,
                                    egui::TextEdit::singleline(&mut app.url)
                                        .hint_text(tr(lang, Text::UrlPlaceholder))
                                        .desired_width(f32::INFINITY),
                                );

                                ui.add_space(8.0);
                                ui.label(RichText::new(tr(lang, Text::TokenLabel)).color(pal.weak));
                                ui.add_space(2.0);
                                ui.horizontal(|ui| {
                                    let width = (ui.available_width() - 64.0).max(120.0);
                                    let edit = if app.show_token {
                                        egui::TextEdit::singleline(&mut app.token)
                                            .hint_text(tr(lang, Text::TokenPlaceholder))
                                    } else {
                                        egui::TextEdit::singleline(&mut app.token)
                                            .hint_text(tr(lang, Text::TokenPlaceholder))
                                            .password(true)
                                    };
                                    ui.add_enabled(
                                        !connecting,
                                        edit.desired_width(width),
                                    );
                                    let toggle_label = if app.show_token {
                                        tr(lang, Text::HideToken)
                                    } else {
                                        tr(lang, Text::ShowToken)
                                    };
                                    if ui
                                        .add_enabled(!connecting, egui::Button::new(toggle_label))
                                        .clicked()
                                    {
                                        app.show_token = !app.show_token;
                                    }
                                });

                                ui.add_space(10.0);
                                ui.add_enabled(
                                    !connecting,
                                    egui::Checkbox::new(
                                        &mut app.remember,
                                        tr(lang, Text::RememberConfig),
                                    ),
                                );

                                ui.add_space(6.0);
                                if let Some(notice) = &app.welcome_notice {
                                    let (color, message) = match notice {
                                        WelcomeNotice::Error(err) => (
                                            pal.error,
                                            crate::i18n::error_text(lang, err),
                                        ),
                                        WelcomeNotice::Warning(text) => {
                                            (pal.warn, tr(lang, *text).to_string())
                                        }
                                        WelcomeNotice::Info(text) => {
                                            (pal.success, tr(lang, *text).to_string())
                                        }
                                    };
                                    ui.label(RichText::new(message).color(color));
                                    ui.add_space(6.0);
                                }

                                ui.horizontal(|ui| {
                                    let key_resp = icon_text_button(
                                        ui,
                                        IconKind::Key,
                                        tr(lang, Text::CreateToken),
                                        &pal,
                                    );
                                    if key_resp
                                        .on_hover_text(tr(lang, Text::CreateToken))
                                        .clicked()
                                        && !connecting
                                    {
                                        app.handle_create_token();
                                    }

                                    ui.add_space(4.0);
                                    ui.add_enabled_ui(!connecting, |ui| {
                                        if primary_button(
                                            ui,
                                            tr(lang, Text::Connect),
                                            &pal,
                                            !connecting,
                                        )
                                        .clicked()
                                        {
                                            app.start_connect(ctx);
                                        }
                                    });

                                    if connecting {
                                        ui.add(egui::Spinner::new().size(16.0).color(pal.accent));
                                        ui.label(
                                            RichText::new(tr(lang, Text::Connecting))
                                                .color(pal.weak),
                                        );
                                    }
                                });

                                if connecting {
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(crate::app::status_text(lang, &app.status))
                                            .color(pal.weak),
                                    );
                                }
                            });
                        },
                    );
                    ui.add_space(28.0);
                });
            });
        });
}

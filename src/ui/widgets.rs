use super::icons::{draw, IconKind};
use super::theme::Palette;
use crate::i18n::{tr, Text};
use crate::preferences::Lang;
use eframe::egui::{self, Response, RichText, Ui};

/// Small square icon button with hover background and tooltip.
pub fn icon_button(ui: &mut Ui, kind: IconKind, tooltip: &str, pal: &Palette) -> Response {
    let size = egui::vec2(28.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered();
    if ui.is_rect_visible(rect) {
        if hovered {
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::same(4), pal.surface_hover);
        }
        let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0));
        let color = if hovered { pal.accent } else { pal.text };
        draw(ui.painter(), icon_rect, kind, color);
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Clickable button with a vector icon on the left and a text label on the right.
pub fn icon_text_button(ui: &mut Ui, kind: IconKind, text: &str, pal: &Palette) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), pal.text);
    let desired = egui::vec2(12.0 + 16.0 + 6.0 + galley.size().x + 12.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if response.is_pointer_button_down_on() {
            pal.selected
        } else if response.hovered() {
            pal.surface_hover
        } else {
            pal.surface
        };
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(4), bg);
        let icon_rect =
            egui::Rect::from_center_size(egui::pos2(rect.left() + 20.0, rect.center().y), egui::vec2(16.0, 16.0));
        let icon_color = if response.hovered() { pal.accent } else { pal.text };
        draw(ui.painter(), icon_rect, kind, icon_color);
        let text_pos = egui::pos2(
            rect.left() + 12.0 + 16.0 + 6.0,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(text_pos, galley, pal.text);
    }
    response
}

/// Language selector combo box. Returns `Some(new_lang)` when changed.
pub fn language_selector(ui: &mut Ui, lang: Lang, _pal: &Palette) -> Option<Lang> {
    let mut selected = lang;
    egui::ComboBox::from_id_salt("language_selector")
        .selected_text(format!(
            "{}: {}",
            tr(lang, Text::LanguageLabel),
            match lang {
                Lang::Zh => "中文",
                Lang::En => "English",
            }
        ))
        .width(128.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut selected, Lang::Zh, "中文");
            ui.selectable_value(&mut selected, Lang::En, "English");
        });
    if selected != lang {
        Some(selected)
    } else {
        None
    }
}

/// A small title marker with icon + heading text used in cards.
pub fn icon_heading(ui: &mut Ui, kind: IconKind, text: &str, pal: &Palette) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        draw(ui.painter(), rect, kind, pal.accent);
        ui.label(RichText::new(text).strong().color(pal.text));
    });
}

/// Card frame used for detail panels (subtle border, rounded corners).
pub fn card_frame(pal: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(pal.surface)
        .stroke(egui::Stroke::new(1.0_f32, pal.border))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::same(12))
}

/// Primary action button in the restrained accent color.
pub fn primary_button(ui: &mut Ui, text: &str, pal: &Palette, enabled: bool) -> Response {
    let button = egui::Button::new(RichText::new(text).color(egui::Color32::WHITE))
        .fill(pal.accent)
        .stroke(egui::Stroke::NONE);
    ui.add_enabled(enabled, button)
}

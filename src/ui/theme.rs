use crate::i18n::{tr, Text};
use crate::preferences::{Lang, ThemeMode};
use eframe::egui::{
    self, Color32, Context, Stroke, Theme, ThemePreference, Visuals,
};

/// Minimal neutral palette used across all custom-painted UI.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_weak: Color32,
    pub selected: Color32,
    pub error: Color32,
    pub success: Color32,
    pub warn: Color32,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            bg: Color32::from_rgb(247, 247, 248),
            panel: Color32::from_rgb(255, 255, 255),
            surface: Color32::from_rgb(255, 255, 255),
            surface_hover: Color32::from_rgb(242, 243, 245),
            border: Color32::from_rgb(220, 222, 226),
            text: Color32::from_rgb(31, 35, 40),
            weak: Color32::from_rgb(107, 114, 128),
            accent: Color32::from_rgb(59, 91, 126),
            accent_weak: Color32::from_rgb(232, 237, 245),
            selected: Color32::from_rgb(232, 237, 245),
            error: Color32::from_rgb(180, 45, 45),
            success: Color32::from_rgb(46, 125, 70),
            warn: Color32::from_rgb(161, 108, 20),
        }
    }

    pub fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(27, 28, 31),
            panel: Color32::from_rgb(34, 35, 39),
            surface: Color32::from_rgb(42, 44, 49),
            surface_hover: Color32::from_rgb(52, 55, 61),
            border: Color32::from_rgb(58, 60, 67),
            text: Color32::from_rgb(230, 231, 234),
            weak: Color32::from_rgb(154, 157, 166),
            accent: Color32::from_rgb(124, 156, 196),
            accent_weak: Color32::from_rgb(51, 65, 90),
            selected: Color32::from_rgb(51, 65, 90),
            error: Color32::from_rgb(224, 112, 112),
            success: Color32::from_rgb(116, 190, 140),
            warn: Color32::from_rgb(214, 170, 92),
        }
    }
}

/// Determine whether light or dark visuals are active for the given mode.
pub fn effective_theme(mode: ThemeMode, ctx: &Context) -> Theme {
    match mode {
        ThemeMode::Light => Theme::Light,
        ThemeMode::Dark => Theme::Dark,
        ThemeMode::System => ctx.system_theme().unwrap_or(Theme::Light),
    }
}

pub fn palette_for(theme: Theme) -> Palette {
    match theme {
        Theme::Dark => Palette::dark(),
        Theme::Light => Palette::light(),
    }
}

pub fn palette(mode: ThemeMode, ctx: &Context) -> Palette {
    palette_for(effective_theme(mode, ctx))
}

fn neutral_visuals(theme: Theme) -> Visuals {
    let pal = palette_for(theme);
    let mut visuals = match theme {
        Theme::Dark => Visuals::dark(),
        Theme::Light => Visuals::light(),
    };

    visuals.override_text_color = Some(pal.text);
    visuals.panel_fill = pal.panel;
    visuals.window_fill = pal.panel;
    visuals.extreme_bg_color = pal.bg;
    visuals.faint_bg_color = pal.surface_hover;
    visuals.code_bg_color = pal.surface_hover;
    visuals.hyperlink_color = pal.accent;
    visuals.error_fg_color = pal.error;
    visuals.warn_fg_color = pal.warn;
    visuals.window_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.selection.bg_fill = pal.selected;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.accent);

    let widgets = &mut visuals.widgets;
    // Non-interactive separators / borders
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text);
    // Inactive input / button base
    widgets.inactive.bg_fill = pal.surface;
    widgets.inactive.weak_bg_fill = pal.surface;
    widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text);
    // Hover
    widgets.hovered.bg_fill = pal.surface_hover;
    widgets.hovered.weak_bg_fill = pal.surface_hover;
    widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text);
    // Active / pressed
    widgets.active.bg_fill = pal.selected;
    widgets.active.weak_bg_fill = pal.selected;
    widgets.active.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text);
    // Open (combo boxes etc.)
    widgets.open.bg_fill = pal.surface_hover;
    widgets.open.weak_bg_fill = pal.surface_hover;
    widgets.open.bg_stroke = Stroke::new(1.0_f32, pal.border);
    widgets.open.fg_stroke = Stroke::new(1.0_f32, pal.text);

    visuals
}

/// Apply the selected theme mode to the egui context immediately.
pub fn apply(ctx: &Context, mode: ThemeMode) {
    let preference = match mode {
        ThemeMode::Light => ThemePreference::Light,
        ThemeMode::Dark => ThemePreference::Dark,
        ThemeMode::System => ThemePreference::System,
    };
    ctx.set_theme(preference);
    let theme = effective_theme(mode, ctx);
    let visuals = neutral_visuals(theme);
    ctx.style_mut(|style| {
        style.visuals = visuals;
    });
}

/// Theme selector combo box. Returns `Some(new_mode)` when changed.
pub fn theme_selector(ui: &mut egui::Ui, current: ThemeMode, lang: Lang) -> Option<ThemeMode> {
    let mut selected = current;
    egui::ComboBox::from_id_salt("theme_selector")
        .selected_text(tr(lang, Text::ThemeLabel).to_string() + ": " + crate::i18n::theme_label(lang, current))
        .width(130.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut selected, ThemeMode::Light, crate::i18n::theme_label(lang, ThemeMode::Light));
            ui.selectable_value(&mut selected, ThemeMode::Dark, crate::i18n::theme_label(lang, ThemeMode::Dark));
            ui.selectable_value(&mut selected, ThemeMode::System, crate::i18n::theme_label(lang, ThemeMode::System));
        });
    if selected != current {
        Some(selected)
    } else {
        None
    }
}

pub mod command_form;
pub mod command_list;
pub mod confirmation;
pub mod console;
pub mod history;
pub mod host_key;
pub mod layout;
pub mod server_form;
pub mod server_list;
pub mod taxonomy;
pub mod vault;

use egui::style::{Selection, Visuals, WidgetVisuals, Widgets};
use egui::{Color32, CornerRadius, Frame, RichText, Stroke, Ui, Vec2};

pub const AUTHOR_NAME: &str = "Tio Muhamad Nur";
pub const LINKEDIN_URL: &str = "https://www.linkedin.com/in/tiomuhamadnur/";

pub struct Palette {
    pub canvas: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub info: Color32,
    pub info_soft: Color32,
    pub command: Color32,
    pub command_soft: Color32,
}

pub const P: Palette = Palette {
    canvas: Color32::from_rgb(245, 247, 251),
    surface: Color32::from_rgb(255, 255, 255),
    surface_alt: Color32::from_rgb(248, 250, 253),
    border: Color32::from_rgb(224, 229, 239),
    border_strong: Color32::from_rgb(203, 212, 229),
    text: Color32::from_rgb(17, 24, 39),
    text_muted: Color32::from_rgb(100, 116, 139),
    accent: Color32::from_rgb(37, 99, 235),
    accent_soft: Color32::from_rgb(235, 242, 255),
    danger: Color32::from_rgb(185, 28, 28),
    danger_soft: Color32::from_rgb(254, 242, 242),
    success: Color32::from_rgb(21, 128, 61),
    success_soft: Color32::from_rgb(236, 253, 245),
    warning: Color32::from_rgb(180, 83, 9),
    warning_soft: Color32::from_rgb(255, 251, 235),
    info: Color32::from_rgb(30, 64, 175),
    info_soft: Color32::from_rgb(239, 246, 255),
    command: Color32::from_rgb(67, 56, 202),
    command_soft: Color32::from_rgb(238, 242, 255),
};

pub fn apply_style(ctx: &egui::Context) {
    ctx.set_visuals(Visuals {
        dark_mode: false,
        override_text_color: Some(P.text),
        weak_text_color: Some(P.text_muted),
        window_fill: P.canvas,
        panel_fill: P.canvas,
        faint_bg_color: P.surface_alt,
        extreme_bg_color: P.surface,
        text_edit_bg_color: Some(P.surface),
        hyperlink_color: P.accent,
        widgets: Widgets {
            noninteractive: widget(P.surface, P.text, P.border, CornerRadius::same(6)),
            inactive: widget(P.surface, P.text, P.border_strong, CornerRadius::same(6)),
            hovered: widget(P.accent_soft, P.text, P.accent, CornerRadius::same(6)),
            active: widget(P.accent_soft, P.accent, P.accent, CornerRadius::same(6)),
            open: widget(P.accent_soft, P.accent, P.accent, CornerRadius::same(6)),
        },
        selection: Selection {
            bg_fill: P.accent_soft,
            stroke: Stroke::new(1.0, P.accent),
        },
        ..Default::default()
    });

    ctx.style_mut_of(ctx.theme(), |style| {
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.spacing.window_margin = 16.0.into();
    });
}

fn widget(
    bg_fill: Color32,
    fg: Color32,
    border: Color32,
    corner_radius: CornerRadius,
) -> WidgetVisuals {
    WidgetVisuals {
        bg_fill,
        weak_bg_fill: bg_fill,
        bg_stroke: Stroke::new(1.0, border),
        fg_stroke: Stroke::new(1.0, fg),
        corner_radius,
        expansion: 0.0,
    }
}

pub fn card_frame() -> Frame {
    Frame::default()
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(14.0)
        .shadow(egui::Shadow {
            offset: [0, 1],
            blur: 4,
            spread: 0,
            color: Color32::from_black_alpha(10),
        })
}

pub fn primary_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(Color32::WHITE).strong())
        .fill(P.accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(0.0, 30.0))
}

pub fn secondary_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.text).strong())
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border_strong))
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(0.0, 30.0))
}

pub fn quiet_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.text_muted).size(12.5))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 26.0))
}

pub fn danger_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.danger).strong())
        .fill(P.danger_soft)
        .stroke(Stroke::new(1.0, Color32::from_rgb(252, 165, 165)))
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(0.0, 30.0))
}

pub fn section_header(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(15.0).strong());
        if let Some(subtitle) = subtitle {
            ui.label(RichText::new(subtitle).size(12.0).color(P.text_muted));
        }
    });
    ui.add_space(2.0);
    ui.separator();
    ui.add_space(6.0);
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(fg));
        });
}

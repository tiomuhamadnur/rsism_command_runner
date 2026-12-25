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
    pub table_header: Color32,
    pub row_hover: Color32,
    pub row_selected: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub danger_border: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub info: Color32,
    pub info_soft: Color32,
    pub command: Color32,
    pub command_soft: Color32,
    pub term_bg: Color32,
    pub term_header: Color32,
    pub term_border: Color32,
    pub term_text: Color32,
    pub term_muted: Color32,
}

pub const P: Palette = Palette {
    canvas: Color32::from_rgb(241, 245, 249),        // slate-100
    surface: Color32::from_rgb(255, 255, 255),       // white
    surface_alt: Color32::from_rgb(248, 250, 252),   // slate-50
    table_header: Color32::from_rgb(241, 245, 249),  // slate-100
    row_hover: Color32::from_rgb(241, 245, 249),     // slate-100
    row_selected: Color32::from_rgb(239, 246, 255),  // blue-50
    border: Color32::from_rgb(203, 213, 225),        // slate-300 (crisp clear line!)
    border_strong: Color32::from_rgb(148, 163, 184), // slate-400
    text: Color32::from_rgb(15, 23, 42),             // slate-900
    text_muted: Color32::from_rgb(71, 85, 105),      // slate-600
    accent: Color32::from_rgb(37, 99, 235),          // blue-600
    accent_hover: Color32::from_rgb(29, 78, 216),    // blue-700
    accent_soft: Color32::from_rgb(219, 234, 254),   // blue-100
    danger: Color32::from_rgb(185, 28, 28),          // red-700
    danger_soft: Color32::from_rgb(254, 242, 242),   // red-50
    danger_border: Color32::from_rgb(248, 113, 113), // red-400
    success: Color32::from_rgb(21, 128, 61),         // green-700
    success_soft: Color32::from_rgb(220, 252, 231),  // green-100
    warning: Color32::from_rgb(161, 98, 7),          // amber-700
    warning_soft: Color32::from_rgb(254, 243, 199),  // amber-100
    info: Color32::from_rgb(30, 64, 175),            // blue-800
    info_soft: Color32::from_rgb(219, 234, 254),     // blue-100
    command: Color32::from_rgb(67, 56, 202),         // indigo-700
    command_soft: Color32::from_rgb(224, 231, 255),  // indigo-100
    term_bg: Color32::from_rgb(11, 17, 32),          // deep slate terminal
    term_header: Color32::from_rgb(22, 31, 51),      // slate-850
    term_border: Color32::from_rgb(51, 65, 85),      // slate-700
    term_text: Color32::from_rgb(226, 232, 240),     // slate-200
    term_muted: Color32::from_rgb(100, 116, 139),    // slate-500
};

pub fn apply_style(ctx: &egui::Context) {
    ctx.set_visuals(Visuals {
        dark_mode: false,
        override_text_color: Some(P.text),
        weak_text_color: Some(P.text_muted),
        window_fill: P.surface,
        panel_fill: P.canvas,
        faint_bg_color: P.surface_alt,
        extreme_bg_color: P.surface,
        text_edit_bg_color: Some(P.surface),
        hyperlink_color: P.accent,
        widgets: Widgets {
            noninteractive: widget(P.surface, P.text, P.border, CornerRadius::same(4)),
            inactive: widget(P.surface, P.text, P.border_strong, CornerRadius::same(5)),
            hovered: widget(P.row_hover, P.text, P.accent, CornerRadius::same(5)),
            active: widget(P.accent_soft, P.accent, P.accent, CornerRadius::same(5)),
            open: widget(P.accent_soft, P.accent, P.accent, CornerRadius::same(5)),
        },
        selection: Selection {
            bg_fill: P.accent_soft,
            stroke: Stroke::new(1.0, P.accent),
        },
        ..Default::default()
    });

    ctx.style_mut_of(ctx.theme(), |style| {
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.window_margin = 14.0.into();
        style.spacing.scroll.bar_width = 8.0;
        style.visuals.window_stroke = Stroke::new(1.0, P.border_strong);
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

pub fn panel_frame() -> Frame {
    Frame::default()
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(12.0)
}

pub fn card_frame() -> Frame {
    panel_frame()
}

pub fn table_frame() -> Frame {
    Frame::default()
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(0.0)
}

pub fn modal_frame() -> Frame {
    Frame::default()
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border_strong))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(20.0)
}

pub fn primary_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(Color32::WHITE).strong().size(12.5))
        .fill(P.accent)
        .stroke(Stroke::new(1.0, P.accent_hover))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 29.0))
}

pub fn secondary_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.text).strong().size(12.5))
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border_strong))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 29.0))
}

#[allow(dead_code)]
pub fn quiet_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.text_muted).size(12.0))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, Color32::TRANSPARENT))
        .corner_radius(CornerRadius::same(5))
        .min_size(Vec2::new(0.0, 25.0))
}

pub fn compact_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.text).size(11.5))
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(0.0, 22.0))
}

pub fn danger_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.danger).strong().size(12.5))
        .fill(P.danger_soft)
        .stroke(Stroke::new(1.0, P.danger_border))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 29.0))
}

pub fn compact_danger_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(P.danger).size(11.5))
        .fill(P.danger_soft)
        .stroke(Stroke::new(1.0, P.danger_border))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(0.0, 22.0))
}

pub fn section_header(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(title).size(13.5).strong().color(P.text));
        if let Some(subtitle) = subtitle {
            ui.label(RichText::new(subtitle).size(11.5).color(P.text_muted));
        }
    });
    ui.add_space(3.0);
    h_rule(ui);
    ui.add_space(6.0);
}

pub fn h_rule(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.min.y;
    ui.painter().line_segment(
        [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
        Stroke::new(1.0, P.border),
    );
    ui.add_space(1.0);
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.linear_multiply(0.28)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(fg));
        });
}

pub fn status_dot(ui: &mut Ui, color: Color32, tooltip: &str) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.2, color);
    if !tooltip.is_empty() {
        response.on_hover_text(tooltip);
    }
}

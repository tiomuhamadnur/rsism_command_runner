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
use egui::{Color32, CornerRadius, Frame, RichText, Sense, Stroke, Ui, Vec2, pos2};

pub const APP_NAME: &str = "RSISM Command Runner";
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
    pub term_bar: Color32,
    pub term_border: Color32,
    pub term_text: Color32,
    pub term_muted: Color32,
}

pub const LIGHT: Palette = Palette {
    canvas: Color32::from_rgb(241, 245, 249),
    surface: Color32::from_rgb(255, 255, 255),
    surface_alt: Color32::from_rgb(248, 250, 252),
    table_header: Color32::from_rgb(241, 245, 249),
    row_hover: Color32::from_rgb(241, 245, 249),
    row_selected: Color32::from_rgb(239, 246, 255),
    border: Color32::from_rgb(203, 213, 225),
    border_strong: Color32::from_rgb(148, 163, 184),
    text: Color32::from_rgb(15, 23, 42),
    text_muted: Color32::from_rgb(71, 85, 105),
    accent: Color32::from_rgb(37, 99, 235),
    accent_hover: Color32::from_rgb(29, 78, 216),
    accent_soft: Color32::from_rgb(219, 234, 254),
    danger: Color32::from_rgb(185, 28, 28),
    danger_soft: Color32::from_rgb(254, 242, 242),
    danger_border: Color32::from_rgb(248, 113, 113),
    success: Color32::from_rgb(21, 128, 61),
    success_soft: Color32::from_rgb(220, 252, 231),
    warning: Color32::from_rgb(161, 98, 7),
    warning_soft: Color32::from_rgb(254, 243, 199),
    info: Color32::from_rgb(30, 64, 175),
    info_soft: Color32::from_rgb(219, 234, 254),
    command: Color32::from_rgb(67, 56, 202),
    command_soft: Color32::from_rgb(224, 231, 255),
    term_bg: Color32::from_rgb(11, 17, 32),
    term_header: Color32::from_rgb(22, 31, 51),
    term_bar: Color32::from_rgb(16, 24, 42),
    term_border: Color32::from_rgb(51, 65, 85),
    term_text: Color32::from_rgb(226, 232, 240),
    term_muted: Color32::from_rgb(100, 116, 139),
};

pub const DARK: Palette = Palette {
    canvas: Color32::from_rgb(15, 23, 42),
    surface: Color32::from_rgb(24, 34, 54),
    surface_alt: Color32::from_rgb(19, 28, 46),
    table_header: Color32::from_rgb(30, 41, 59),
    row_hover: Color32::from_rgb(36, 49, 71),
    row_selected: Color32::from_rgb(29, 53, 96),
    border: Color32::from_rgb(51, 65, 85),
    border_strong: Color32::from_rgb(71, 85, 105),
    text: Color32::from_rgb(241, 245, 249),
    text_muted: Color32::from_rgb(148, 163, 184),
    accent: Color32::from_rgb(59, 130, 246),
    accent_hover: Color32::from_rgb(96, 165, 250),
    accent_soft: Color32::from_rgb(30, 58, 138),
    danger: Color32::from_rgb(248, 113, 113),
    danger_soft: Color32::from_rgb(69, 26, 30),
    danger_border: Color32::from_rgb(185, 28, 28),
    success: Color32::from_rgb(74, 222, 128),
    success_soft: Color32::from_rgb(20, 54, 38),
    warning: Color32::from_rgb(251, 191, 36),
    warning_soft: Color32::from_rgb(66, 46, 16),
    info: Color32::from_rgb(147, 197, 253),
    info_soft: Color32::from_rgb(23, 47, 86),
    command: Color32::from_rgb(165, 180, 252),
    command_soft: Color32::from_rgb(40, 39, 86),
    term_bg: Color32::from_rgb(7, 11, 20),
    term_header: Color32::from_rgb(17, 24, 39),
    term_bar: Color32::from_rgb(12, 18, 30),
    term_border: Color32::from_rgb(51, 65, 85),
    term_text: Color32::from_rgb(226, 232, 240),
    term_muted: Color32::from_rgb(100, 116, 139),
};

pub fn palette(dark: bool) -> &'static Palette {
    if dark { &DARK } else { &LIGHT }
}

pub fn p(ctx: &egui::Context) -> &'static Palette {
    palette(ctx.global_style().visuals.dark_mode)
}

pub fn apply_style(ctx: &egui::Context, dark: bool) {
    let pal = palette(dark);
    ctx.set_visuals(Visuals {
        dark_mode: dark,
        override_text_color: Some(pal.text),
        weak_text_color: Some(pal.text_muted),
        window_fill: pal.surface,
        panel_fill: pal.canvas,
        faint_bg_color: pal.surface_alt,
        extreme_bg_color: pal.surface_alt,
        text_edit_bg_color: Some(pal.surface),
        hyperlink_color: pal.accent,
        widgets: Widgets {
            noninteractive: widget(pal.surface, pal.text, pal.border, CornerRadius::same(4)),
            inactive: widget(pal.surface, pal.text, pal.border_strong, CornerRadius::same(5)),
            hovered: widget(pal.row_hover, pal.text, pal.accent, CornerRadius::same(5)),
            active: widget(pal.accent_soft, pal.accent, pal.accent, CornerRadius::same(5)),
            open: widget(pal.accent_soft, pal.accent, pal.accent, CornerRadius::same(5)),
        },
        selection: Selection {
            bg_fill: pal.accent_soft,
            stroke: Stroke::new(1.0, pal.accent),
        },
        ..Default::default()
    });

    ctx.style_mut_of(ctx.theme(), |style| {
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.window_margin = 14.0.into();
        style.spacing.scroll.bar_width = 8.0;
        style.visuals.window_stroke = Stroke::new(1.0, pal.border_strong);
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

pub fn panel_frame(ctx: &egui::Context) -> Frame {
    let pal = p(ctx);
    Frame::default()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(12.0)
}

pub fn card_frame(ctx: &egui::Context) -> Frame {
    panel_frame(ctx)
}

pub fn table_frame(ctx: &egui::Context) -> Frame {
    let pal = p(ctx);
    Frame::default()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(0.0)
}

pub fn modal_frame(ctx: &egui::Context) -> Frame {
    let pal = p(ctx);
    Frame::default()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border_strong))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(20.0)
}

pub fn primary_button(ctx: &egui::Context, text: impl Into<String>) -> egui::Button<'static> {
    let pal = p(ctx);
    egui::Button::new(RichText::new(text.into()).color(Color32::WHITE).strong().size(12.5))
        .fill(pal.accent)
        .stroke(Stroke::new(1.0, pal.accent_hover))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 29.0))
}

pub fn secondary_button(ctx: &egui::Context, text: impl Into<String>) -> egui::Button<'static> {
    let pal = p(ctx);
    egui::Button::new(RichText::new(text.into()).color(pal.text).strong().size(12.5))
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border_strong))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 29.0))
}

pub fn compact_button(ctx: &egui::Context, text: impl Into<String>) -> egui::Button<'static> {
    let pal = p(ctx);
    egui::Button::new(RichText::new(text.into()).color(pal.text).size(11.5))
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(0.0, 22.0))
}

pub fn danger_button(ctx: &egui::Context, text: impl Into<String>) -> egui::Button<'static> {
    let pal = p(ctx);
    egui::Button::new(RichText::new(text.into()).color(pal.danger).strong().size(12.5))
        .fill(pal.danger_soft)
        .stroke(Stroke::new(1.0, pal.danger_border))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 29.0))
}

pub fn compact_danger_button(
    ctx: &egui::Context,
    text: impl Into<String>,
) -> egui::Button<'static> {
    let pal = p(ctx);
    egui::Button::new(RichText::new(text.into()).color(pal.danger).size(11.5))
        .fill(pal.danger_soft)
        .stroke(Stroke::new(1.0, pal.danger_border))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(0.0, 22.0))
}

pub fn section_header(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    let pal = p(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(title).size(13.5).strong().color(pal.text));
        if let Some(subtitle) = subtitle {
            ui.label(RichText::new(subtitle).size(11.5).color(pal.text_muted));
        }
    });
    ui.add_space(3.0);
    h_rule(ui);
    ui.add_space(6.0);
}

pub fn h_rule(ui: &mut Ui) {
    let pal = p(ui.ctx());
    let rect = ui.available_rect_before_wrap();
    let y = rect.min.y;
    ui.painter().line_segment(
        [pos2(rect.min.x, y), pos2(rect.max.x, y)],
        Stroke::new(1.0, pal.border),
    );
    ui.add_space(1.0);
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.linear_multiply(0.32)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(fg));
        });
}

pub fn status_dot(ui: &mut Ui, color: Color32, tooltip: &str) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.2, color);
    if !tooltip.is_empty() {
        response.on_hover_text(tooltip);
    }
}

/// Vector-drawn RSISM app logo mark (rounded blue square, white `>_`, emerald dot).
pub fn draw_logo_mark(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();
    let r = (size * 0.24).round().clamp(4.0, 20.0) as u8;
    painter.rect_filled(rect, CornerRadius::same(r), Color32::from_rgb(37, 99, 235));
    painter.rect_stroke(
        rect,
        CornerRadius::same(r),
        Stroke::new((size * 0.03).max(1.0), Color32::from_rgb(96, 165, 250)),
        egui::StrokeKind::Inside,
    );

    let s = Stroke::new((size * 0.095).max(1.8), Color32::WHITE);
    let c = rect.center();
    let half = size * 0.5;
    // ">"
    painter.line_segment(
        [pos2(c.x - half * 0.48, c.y - half * 0.26), pos2(c.x - half * 0.10, c.y + half * 0.04)],
        s,
    );
    painter.line_segment(
        [pos2(c.x - half * 0.48, c.y + half * 0.34), pos2(c.x - half * 0.10, c.y + half * 0.04)],
        s,
    );
    // "_"
    painter.line_segment(
        [pos2(c.x + half * 0.08, c.y + half * 0.34), pos2(c.x + half * 0.50, c.y + half * 0.34)],
        s,
    );
    // emerald live status dot
    painter.circle_filled(
        pos2(c.x + half * 0.46, c.y - half * 0.40),
        (size * 0.095).max(2.0),
        Color32::from_rgb(52, 211, 153),
    );
}

/// Vector checkmark for table headers (never depends on Unicode font glyphs).
pub fn draw_check_icon(ui: &mut Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let stroke = Stroke::new((size * 0.16).max(1.5), color);
    let w = rect.width();
    let h = rect.height();
    let min = rect.min;
    p.line_segment(
        [pos2(min.x + w * 0.18, min.y + h * 0.54), pos2(min.x + w * 0.42, min.y + h * 0.78)],
        stroke,
    );
    p.line_segment(
        [pos2(min.x + w * 0.42, min.y + h * 0.78), pos2(min.x + w * 0.84, min.y + h * 0.24)],
        stroke,
    );
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum IconKind {
    ArrowUp,
    ArrowDown,
    Close,
    Sun,
    Moon,
    Lock,
}

pub fn paint_icon(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.30;
    let stroke = Stroke::new((r * 0.32).max(1.4), color);
    match kind {
        IconKind::ArrowUp => {
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y + r)], stroke);
            painter.line_segment([pos2(c.x - r * 0.75, c.y - r * 0.15), pos2(c.x, c.y - r)], stroke);
            painter.line_segment([pos2(c.x + r * 0.75, c.y - r * 0.15), pos2(c.x, c.y - r)], stroke);
        }
        IconKind::ArrowDown => {
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y + r)], stroke);
            painter.line_segment([pos2(c.x - r * 0.75, c.y + r * 0.15), pos2(c.x, c.y + r)], stroke);
            painter.line_segment([pos2(c.x + r * 0.75, c.y + r * 0.15), pos2(c.x, c.y + r)], stroke);
        }
        IconKind::Close => {
            let d = r * 0.78;
            painter.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], stroke);
            painter.line_segment([pos2(c.x + d, c.y - d), pos2(c.x - d, c.y + d)], stroke);
        }
        IconKind::Sun => {
            painter.circle_stroke(c, r * 0.52, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let (s, cs) = a.sin_cos();
                painter.line_segment(
                    [
                        pos2(c.x + cs * r * 0.85, c.y + s * r * 0.85),
                        pos2(c.x + cs * r * 1.18, c.y + s * r * 1.18),
                    ],
                    Stroke::new(1.3, color),
                );
            }
        }
        IconKind::Moon => {
            painter.circle_filled(c, r * 0.88, color);
            let bg = painter.ctx().global_style().visuals.widgets.inactive.bg_fill;
            painter.circle_filled(pos2(c.x + r * 0.42, c.y - r * 0.25), r * 0.72, bg);
        }
        IconKind::Lock => {
            let body = egui::Rect::from_center_size(
                pos2(c.x, c.y + r * 0.30),
                Vec2::new(r * 1.45, r * 1.10),
            );
            painter.rect_filled(body, CornerRadius::same(2), color);
            painter.circle_stroke(pos2(c.x, c.y - r * 0.25), r * 0.48, stroke);
        }
    }
}

pub fn icon_button(
    ui: &mut Ui,
    enabled: bool,
    kind: IconKind,
    danger: bool,
    tooltip: &str,
) -> egui::Response {
    let pal = p(ui.ctx());
    let size = Vec2::new(24.0, 22.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && resp.hovered();
    let (bg, border, fg) = if !enabled {
        (pal.surface_alt, pal.border, pal.border_strong)
    } else if danger {
        (
            if hovered { pal.danger_soft } else { pal.surface },
            if hovered { pal.danger } else { pal.danger_border },
            pal.danger,
        )
    } else {
        (
            if hovered { pal.row_hover } else { pal.surface },
            if hovered { pal.accent } else { pal.border },
            if hovered { pal.accent } else { pal.text_muted },
        )
    };
    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, border), egui::StrokeKind::Inside);
    paint_icon(ui.painter(), rect, kind, fg);
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

pub fn theme_toggle_button(ui: &mut Ui, dark_mode: bool) -> egui::Response {
    let pal = p(ui.ctx());
    let size = Vec2::new(29.0, 29.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();
    let bg = if hovered { pal.row_hover } else { pal.surface };
    let border = if hovered { pal.accent } else { pal.border_strong };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let icon = if dark_mode { IconKind::Sun } else { IconKind::Moon };
    let fg = if dark_mode { pal.warning } else { pal.text };
    paint_icon(ui.painter(), rect, icon, fg);
    let tip = if dark_mode {
        "Switch to Light mode"
    } else {
        "Switch to Dark mode"
    };
    resp.on_hover_text(tip)
}

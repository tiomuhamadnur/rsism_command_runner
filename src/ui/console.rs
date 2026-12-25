use crate::application::evidence_service;
use crate::domain::execution::{ConsoleLine, LogLevel};
use crate::state::{AppState, ConfirmationKind, ServerJobState};
use crate::ui::p;
use egui::{Color32, CornerRadius, Frame, Layout, RichText, Stroke};

pub fn show(ui: &mut egui::Ui, state: &mut AppState, total_height: f32) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);

    Frame::NONE
        .fill(pal.term_bg)
        .stroke(Stroke::new(1.0, pal.term_border))
        .corner_radius(CornerRadius::same(8))
        .show(ui, |ui| {
            // Modern terminal header strip
            Frame::NONE
                .fill(pal.term_header)
                .corner_radius(CornerRadius {
                    nw: 8,
                    ne: 8,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(egui::Margin::symmetric(12, 7))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        // Traffic light dots
                        for col in [
                            Color32::from_rgb(239, 68, 68),
                            Color32::from_rgb(245, 158, 11),
                            Color32::from_rgb(34, 197, 94),
                        ] {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 4.5, col);
                        }
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(if state.console_expanded {
                                "TERMINAL (FULLSCREEN)"
                            } else {
                                "TERMINAL"
                            })
                            .font(egui::FontId::monospace(11.5))
                            .strong()
                            .color(pal.term_text),
                        );

                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            let has_output = !state.console_lines.is_empty();

                            if ui
                                .add(term_button(
                                    &ctx,
                                    if state.console_expanded {
                                        "Restore"
                                    } else {
                                        "Fullscreen"
                                    },
                                ))
                                .on_hover_text(if state.console_expanded {
                                    "Exit fullscreen console (Esc)"
                                } else {
                                    "Expand console to fill the window"
                                })
                                .clicked()
                            {
                                state.console_expanded = !state.console_expanded;
                            }
                            if ui
                                .add_enabled(
                                    state.last_execution_id.is_some(),
                                    term_button(&ctx, "Evidence TXT"),
                                )
                                .on_hover_text(
                                    "Export structured evidence from the selected or latest execution",
                                )
                                .clicked()
                            {
                                let export_id = state
                                    .console_server_filter
                                    .as_deref()
                                    .and_then(|sid| {
                                        state
                                            .last_batch_jobs
                                            .iter()
                                            .find(|j| j.server_id == sid)
                                            .and_then(|j| j.execution_id.clone())
                                    })
                                    .or_else(|| state.last_execution_id.clone());
                                if let Some(id) = export_id {
                                    evidence_service::request_evidence_export(state, &id);
                                }
                            }
                            if ui
                                .add_enabled(has_output, term_button(&ctx, "Save Log"))
                                .clicked()
                            {
                                save_console_snapshot(state);
                            }
                            if ui
                                .add_enabled(has_output, term_button(&ctx, "Clear"))
                                .clicked()
                            {
                                state.console_lines.clear();
                                state.last_batch_jobs.clear();
                                state.console_server_filter = None;
                            }
                            if ui
                                .add_enabled(has_output, term_button(&ctx, "Copy"))
                                .clicked()
                            {
                                ui.ctx().copy_text(state.console_as_text());
                                state.log(LogLevel::Info, "Terminal output copied to clipboard.");
                            }
                            ui.add(term_toggle("Errors only", &mut state.console_errors_only));
                            ui.add(term_toggle("Auto-scroll", &mut state.auto_scroll));
                        });
                    });
                });

            // Per-server batch status tabs (only when batch jobs exist)
            let jobs = state
                .active_execution
                .as_ref()
                .map(|a| a.jobs.clone())
                .unwrap_or_else(|| state.last_batch_jobs.clone());

            let chips_h = if !jobs.is_empty() {
                Frame::NONE
                    .fill(pal.term_bar)
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let all_active = state.console_server_filter.is_none();
                            if server_chip(
                                ui,
                                &format!("All ({})", jobs.len()),
                                Color32::from_rgb(147, 197, 253),
                                all_active,
                            )
                            .clicked()
                            {
                                state.console_server_filter = None;
                            }
                            for job in &jobs {
                                let active = state.console_server_filter.as_deref()
                                    == Some(job.server_id.as_str());
                                let (dot_col, text) = match job.state {
                                    ServerJobState::Queued => (
                                        Color32::from_rgb(148, 163, 184),
                                        format!("{}  (queued)", job.server_name),
                                    ),
                                    ServerJobState::Running => (
                                        Color32::from_rgb(96, 165, 250),
                                        format!(
                                            "{}  {}/{}",
                                            job.server_name, job.finished, job.total
                                        ),
                                    ),
                                    ServerJobState::Success => (
                                        Color32::from_rgb(74, 222, 128),
                                        format!("{}  [OK]", job.server_name),
                                    ),
                                    ServerJobState::Partial => (
                                        Color32::from_rgb(251, 191, 36),
                                        format!("{}  [!]", job.server_name),
                                    ),
                                    ServerJobState::Failed => (
                                        Color32::from_rgb(248, 113, 113),
                                        format!("{}  [ERR]", job.server_name),
                                    ),
                                    ServerJobState::Cancelled => (
                                        Color32::from_rgb(251, 191, 36),
                                        format!("{}  [STOP]", job.server_name),
                                    ),
                                };
                                if server_chip(ui, &text, dot_col, active).clicked() {
                                    state.console_server_filter = Some(job.server_id.clone());
                                }
                            }
                        });
                    })
                    .response
                    .rect
                    .height()
            } else {
                0.0
            };

            // Terminal output scroll body
            let body_h = (total_height - 38.0 - chips_h).max(80.0);
            let show_server_tag = state.console_server_filter.is_none() && jobs.len() > 1;
            let lines: Vec<ConsoleLine> = state
                .filtered_console_lines()
                .into_iter()
                .cloned()
                .collect();

            Frame::NONE
                .fill(pal.term_bg)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    egui::ScrollArea::both()
                        .id_salt("terminal_console_scroll")
                        .max_height(body_h)
                        .stick_to_bottom(state.auto_scroll)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if lines.is_empty() {
                                ui.label(
                                    RichText::new("rsism@runner:~$ _  (waiting for execution)")
                                        .font(egui::FontId::monospace(12.0))
                                        .color(pal.term_muted),
                                );
                                return;
                            }
                            for line in &lines {
                                render_line(ui, line, show_server_tag);
                            }
                        });
                });
        });
}

fn render_line(ui: &mut egui::Ui, line: &ConsoleLine, show_server_tag: bool) {
    let font = egui::FontId::monospace(11.8);
    if line.timestamp.is_empty() {
        ui.horizontal(|ui| {
            if show_server_tag && let Some(srv) = &line.server_name {
                ui.label(
                    RichText::new(format!("[{srv}]"))
                        .font(font.clone())
                        .color(Color32::from_rgb(125, 211, 252)),
                );
            }
            ui.label(
                RichText::new(&line.text)
                    .font(font)
                    .color(Color32::from_rgb(71, 85, 105)),
            );
        });
        return;
    }

    let (label_color, text_color) = level_colors(line.level);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(
            RichText::new(&line.timestamp)
                .font(font.clone())
                .color(Color32::from_rgb(100, 116, 139)),
        );
        if show_server_tag && let Some(srv) = &line.server_name {
            ui.label(
                RichText::new(format!("[{srv}]"))
                    .font(font.clone())
                    .strong()
                    .color(Color32::from_rgb(125, 211, 252)),
            );
        }
        ui.label(
            RichText::new(line.level.label())
                .font(font.clone())
                .strong()
                .color(label_color),
        );
        ui.label(RichText::new(&line.text).font(font).color(text_color));
    });
}

fn level_colors(level: LogLevel) -> (Color32, Color32) {
    match level {
        LogLevel::Info => (
            Color32::from_rgb(96, 165, 250),
            Color32::from_rgb(203, 213, 225),
        ),
        LogLevel::Command => (
            Color32::from_rgb(165, 180, 252),
            Color32::from_rgb(224, 231, 255),
        ),
        LogLevel::Stdout => (
            Color32::from_rgb(148, 163, 184),
            Color32::from_rgb(241, 245, 249),
        ),
        LogLevel::Stderr => (
            Color32::from_rgb(248, 113, 113),
            Color32::from_rgb(254, 202, 202),
        ),
        LogLevel::Success => (
            Color32::from_rgb(74, 222, 128),
            Color32::from_rgb(187, 247, 208),
        ),
        LogLevel::Warning => (
            Color32::from_rgb(251, 191, 36),
            Color32::from_rgb(254, 240, 138),
        ),
        LogLevel::Error => (
            Color32::from_rgb(248, 113, 113),
            Color32::from_rgb(254, 226, 226),
        ),
    }
}

fn term_button(ctx: &egui::Context, text: &str) -> egui::Button<'static> {
    let pal = p(ctx);
    egui::Button::new(RichText::new(text.to_string()).size(11.0).color(pal.term_text))
        .fill(Color32::from_rgb(30, 41, 59))
        .stroke(Stroke::new(1.0, Color32::from_rgb(71, 85, 105)))
        .corner_radius(CornerRadius::same(4))
        .min_size(egui::vec2(0.0, 22.0))
}

fn term_toggle<'a>(label: &'a str, value: &'a mut bool) -> impl egui::Widget + 'a {
    move |ui: &mut egui::Ui| {
        let bg = if *value {
            Color32::from_rgb(30, 64, 175)
        } else {
            Color32::from_rgb(30, 41, 59)
        };
        let fg = if *value {
            Color32::WHITE
        } else {
            Color32::from_rgb(148, 163, 184)
        };
        let resp = ui.add(
            egui::Button::new(RichText::new(label).size(11.0).color(fg))
                .fill(bg)
                .stroke(Stroke::new(1.0, Color32::from_rgb(71, 85, 105)))
                .corner_radius(CornerRadius::same(4))
                .min_size(egui::vec2(0.0, 22.0)),
        );
        if resp.clicked() {
            *value = !*value;
        }
        resp
    }
}

/// Server filter chip with a crisp vector-drawn status dot (no Unicode glyph dependency).
fn server_chip(
    ui: &mut egui::Ui,
    text: &str,
    dot_color: Color32,
    active: bool,
) -> egui::Response {
    let bg = if active {
        Color32::from_rgb(30, 58, 138)
    } else {
        Color32::from_rgb(30, 41, 59)
    };
    let border = if active {
        Color32::from_rgb(96, 165, 250)
    } else {
        Color32::from_rgb(51, 65, 85)
    };
    let fg = if active { Color32::WHITE } else { dot_color };

    let resp = Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) =
                    ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.2, dot_color);
                ui.label(RichText::new(text).size(11.0).color(fg));
            });
        })
        .response;
    resp.interact(egui::Sense::click())
}

fn save_console_snapshot(state: &mut AppState) {
    let content = state.console_as_text();
    if content.is_empty() {
        return;
    }
    let default_name = state
        .console_server_filter
        .as_deref()
        .and_then(|sid| state.servers.iter().find(|s| s.id == sid))
        .or_else(|| state.selected_server())
        .map(|s| evidence_service::suggest_evidence_filename(&s.sanitized_file_name()))
        .unwrap_or_else(|| evidence_service::suggest_evidence_filename("BATCH"));
    let folder = evidence_service::evidence_folder();
    let _ = std::fs::create_dir_all(&folder);

    let chosen = rfd::FileDialog::new()
        .add_filter("Text files", &["txt"])
        .set_directory(&folder)
        .set_file_name(default_name)
        .save_file();

    let Some(path) = chosen else {
        return;
    };

    if path.exists() {
        state.confirmation = Some(ConfirmationKind::OverwriteFile {
            path,
            content,
            label: "Console snapshot",
        });
    } else {
        match evidence_service::save_text(&path, &content) {
            Ok(()) => state.log(
                LogLevel::Success,
                format!("Console snapshot saved: {}", path.display()),
            ),
            Err(err) => state.log(LogLevel::Error, format!("Failed to save file: {err}")),
        }
    }
}

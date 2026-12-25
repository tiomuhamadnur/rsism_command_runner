use crate::application::evidence_service;
use crate::domain::execution::{ConsoleLine, LogLevel};
use crate::state::{AppState, ConfirmationKind, ServerJobState};
use crate::ui::P;
use egui::{Color32, CornerRadius, Frame, Layout, RichText, Stroke};

pub fn show(ui: &mut egui::Ui, state: &mut AppState, total_height: f32) {
    Frame::NONE
        .fill(P.term_bg)
        .stroke(Stroke::new(1.0, P.term_border))
        .corner_radius(CornerRadius::same(8))
        .show(ui, |ui| {
            // Modern terminal header strip
            Frame::NONE
                .fill(P.term_header)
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
                            RichText::new("TERMINAL")
                                .font(egui::FontId::monospace(11.5))
                                .strong()
                                .color(P.term_text),
                        );

                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            let has_output = !state.console_lines.is_empty();

                            if ui
                                .add(term_button(if state.console_expanded {
                                    "Perkecil"
                                } else {
                                    "Perbesar"
                                }))
                                .clicked()
                            {
                                state.console_expanded = !state.console_expanded;
                            }
                            if ui
                                .add_enabled(
                                    state.last_execution_id.is_some(),
                                    term_button("Evidence TXT"),
                                )
                                .on_hover_text("Ekspor evidence terstruktur dari eksekusi terpilih/terakhir")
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
                                .add_enabled(has_output, term_button("Simpan Log"))
                                .clicked()
                            {
                                save_console_snapshot(state);
                            }
                            if ui
                                .add_enabled(has_output, term_button("Bersihkan"))
                                .clicked()
                            {
                                state.console_lines.clear();
                                state.last_batch_jobs.clear();
                                state.console_server_filter = None;
                            }
                            if ui
                                .add_enabled(has_output, term_button("Salin"))
                                .clicked()
                            {
                                ui.ctx().copy_text(state.console_as_text());
                                state.log(LogLevel::Info, "Output terminal disalin ke clipboard.");
                            }
                            ui.add(term_toggle("Error saja", &mut state.console_errors_only));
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
                    .fill(Color32::from_rgb(16, 24, 42))
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let all_active = state.console_server_filter.is_none();
                            if ui
                                .add(server_chip(
                                    &format!("Semua ({})", jobs.len()),
                                    Color32::from_rgb(147, 197, 253),
                                    all_active,
                                ))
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
                                        format!("{}  (antre)", job.server_name),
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
                                        format!("{}  ✓", job.server_name),
                                    ),
                                    ServerJobState::Partial => (
                                        Color32::from_rgb(251, 191, 36),
                                        format!("{}  !", job.server_name),
                                    ),
                                    ServerJobState::Failed => (
                                        Color32::from_rgb(248, 113, 113),
                                        format!("{}  ✗", job.server_name),
                                    ),
                                    ServerJobState::Cancelled => (
                                        Color32::from_rgb(251, 191, 36),
                                        format!("{}  ■", job.server_name),
                                    ),
                                };
                                if ui.add(server_chip(&text, dot_col, active)).clicked() {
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
            let body_h = (total_height - 38.0 - chips_h).max(110.0);
            let show_server_tag = state.console_server_filter.is_none() && jobs.len() > 1;
            let lines: Vec<ConsoleLine> = state
                .filtered_console_lines()
                .into_iter()
                .cloned()
                .collect();

            Frame::NONE
                .fill(P.term_bg)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("terminal_console_scroll")
                        .max_height(body_h)
                        .stick_to_bottom(state.auto_scroll)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if lines.is_empty() {
                                ui.label(
                                    RichText::new("rim@runner:~$ _  (menunggu eksekusi)")
                                        .font(egui::FontId::monospace(12.0))
                                        .color(P.term_muted),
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

fn term_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).size(11.0).color(P.term_text))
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

fn server_chip(text: &str, dot_color: Color32, active: bool) -> egui::Button<'static> {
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
    egui::Button::new(
        RichText::new(format!("● {text}"))
            .size(11.0)
            .color(if active { Color32::WHITE } else { dot_color }),
    )
    .fill(bg)
    .stroke(Stroke::new(1.0, border))
    .corner_radius(CornerRadius::same(12))
    .min_size(egui::vec2(0.0, 22.0))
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
                format!("Console snapshot disimpan: {}", path.display()),
            ),
            Err(err) => state.log(LogLevel::Error, format!("Gagal menyimpan file: {err}")),
        }
    }
}

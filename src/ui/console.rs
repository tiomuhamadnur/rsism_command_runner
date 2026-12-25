use crate::application::evidence_service;
use crate::domain::execution::{ConsoleLine, LogLevel};
use crate::state::{AppState, ConfirmationKind};
use crate::ui::{P, card_frame, quiet_button, section_header};
use egui::{Color32, Frame, RichText, Stroke};

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    card_frame().show(ui, |ui| {
        section_header(ui, "Execution Console", None);
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut state.auto_scroll, "Auto-scroll");
            let has_output = !state.console_lines.is_empty();
            if ui.add_enabled(has_output, quiet_button("Copy All")).clicked() {
                ui.ctx().copy_text(state.console_as_text());
                state.log(LogLevel::Info, "Console disalin ke clipboard.");
            }
            if ui.add_enabled(has_output, quiet_button("Clear Console")).clicked() {
                state.console_lines.clear();
            }
            if ui
                .add_enabled(has_output, quiet_button("Save Console TXT"))
                .on_hover_text("Simpan snapshot console sebagai file TXT")
                .clicked()
            {
                save_console_snapshot(state);
            }
            if ui
                .add_enabled(
                    state.last_execution_id.is_some(),
                    quiet_button("Save Evidence TXT"),
                )
                .on_hover_text("Ekspor evidence terstruktur dari eksekusi terakhir")
                .clicked()
                && let Some(id) = state.last_execution_id.clone()
            {
                evidence_service::request_evidence_export(state, &id);
            }
        });
        ui.add_space(4.0);

        let height = (ui.available_height() - 26.0).max(120.0);
        let console_frame = Frame::default()
            .fill(Color32::from_rgb(18, 24, 39))
            .stroke(Stroke::new(1.0, P.border))
            .corner_radius(egui::CornerRadius::same(8));

        console_frame.show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("console_scroll")
                .max_height(height)
                .stick_to_bottom(state.auto_scroll)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for line in &state.console_lines {
                        render_line(ui, line);
                    }
                });
        });
    });
}

fn render_line(ui: &mut egui::Ui, line: &ConsoleLine) {
    let font = egui::FontId::monospace(12.0);
    if line.timestamp.is_empty() {
        ui.label(RichText::new(&line.text).font(font).color(Color32::from_rgb(100, 116, 139)));
        return;
    }
    let (label_color, text_color) = level_colors(line.level);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("[{}]", line.timestamp))
                .font(font.clone())
                .color(Color32::from_rgb(100, 116, 139)),
        );
        ui.label(
            RichText::new(format!("[{}]", line.level.label()))
                .font(font.clone())
                .strong()
                .color(label_color),
        );
        ui.label(RichText::new(&line.text).font(font).color(text_color));
    });
}

fn level_colors(level: LogLevel) -> (Color32, Color32) {
    let light = Color32::from_rgb(226, 232, 240);
    match level {
        LogLevel::Info => (Color32::from_rgb(147, 197, 253), light),
        LogLevel::Command => (Color32::from_rgb(165, 180, 252), Color32::from_rgb(199, 210, 254)),
        LogLevel::Stdout => (Color32::from_rgb(148, 163, 184), light),
        LogLevel::Stderr => (Color32::from_rgb(248, 113, 113), Color32::from_rgb(254, 202, 202)),
        LogLevel::Success => (Color32::from_rgb(74, 222, 128), Color32::from_rgb(187, 247, 208)),
        LogLevel::Warning => (Color32::from_rgb(251, 191, 36), Color32::from_rgb(253, 230, 138)),
        LogLevel::Error => (Color32::from_rgb(252, 165, 165), Color32::from_rgb(254, 226, 226)),
    }
}

fn save_console_snapshot(state: &mut AppState) {
    let content = state.console_as_text();
    if content.is_empty() {
        return;
    }
    let default_name = state
        .selected_server()
        .map(|s| evidence_service::suggest_evidence_filename(&s.sanitized_file_name()))
        .unwrap_or_else(|| evidence_service::suggest_evidence_filename("SERVER"));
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

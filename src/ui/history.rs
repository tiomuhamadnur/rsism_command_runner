use crate::application::{evidence_service, history_service};
use crate::export::txt_exporter::format_timestamp;
use crate::state::AppState;
use crate::ui::{P, badge, quiet_button, secondary_button, section_header};
use egui::{Color32, CornerRadius, Frame, RichText, ScrollArea, Stroke, Vec2};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    if !state.history_open {
        return;
    }
    egui::Window::new("Execution History")
        .collapsible(false)
        .resizable(true)
        .default_size(Vec2::new(940.0, 600.0))
        .min_width(620.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            show_filters(ui, state);
            ui.separator();

            let visible: Vec<_> = history_service::visible_history(state)
                .into_iter()
                .cloned()
                .collect();
            let selected_id = state.history_selected_id.clone();

            ui.columns(2, |columns| {
                let left = &mut columns[0];
                section_header(
                    left,
                    "Daftar Eksekusi",
                    Some(&format!("{} dari {}", visible.len(), state.history_records.len())),
                );
                ScrollArea::vertical()
                    .id_salt("history_list_scroll")
                    .max_height(420.0)
                    .auto_shrink([false, false])
                    .show(left, |ui| {
                        if visible.is_empty() {
                            ui.label(
                                RichText::new("Belum ada execution yang cocok dengan filter.")
                                    .color(P.text_muted),
                            );
                        }
                        for record in &visible {
                            let is_selected = selected_id.as_deref() == Some(record.id.as_str());
                            let (fg, bg) = status_colors(&record.status);
                            let label = format!(
                                "{}\n{}  •  {} command  •  {}",
                                format_timestamp(Some(&record.started_at)),
                                record.server_name_snapshot,
                                record.total_commands,
                                record.status.to_uppercase()
                            );
                            if ui.selectable_label(is_selected, label).clicked() {
                                history_service::select_execution(state, record.id.clone());
                            }
                            ui.horizontal(|ui| {
                                ui.add_space(6.0);
                                badge(ui, &record.status.to_uppercase(), fg, bg);
                                ui.label(
                                    RichText::new(format!(
                                        "OK {} / Fail {} / Skip {}",
                                        record.success_count,
                                        record.failed_count,
                                        record.skipped_count
                                    ))
                                    .size(11.0)
                                    .color(P.text_muted),
                                );
                            });
                            ui.add_space(4.0);
                        }
                    });

                let right = &mut columns[1];
                let selected = selected_id
                    .as_deref()
                    .and_then(|id| visible.iter().find(|r| r.id == id));
                section_header(right, "Detail Execution", None);
                if let Some(record) = selected {
                    show_detail_header(right, state, record);
                    ScrollArea::vertical()
                        .id_salt("history_detail_scroll")
                        .max_height(380.0)
                        .auto_shrink([false, false])
                        .show(right, |ui| {
                            if state.history_items.is_empty() {
                                ui.label(RichText::new("Tidak ada item command.").color(P.text_muted));
                            }
                            for item in &state.history_items {
                                show_item(ui, item);
                            }
                        });
                } else {
                    right.label(
                        RichText::new("Pilih salah satu execution untuk melihat detail output.")
                            .color(P.text_muted),
                    );
                }
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Retention: maksimal {} execution terbaru",
                        history_service::DEFAULT_RETENTION
                    ))
                    .size(11.0)
                    .color(P.text_muted),
                );
                ui.add_space((ui.available_width() - 200.0).max(0.0));
                if ui.add(quiet_button("Prune Sekarang")).clicked() {
                    history_service::prune_now(state);
                }
                if ui.add(secondary_button("Close")).clicked() {
                    history_service::close_history(state);
                }
            });
        });
}

fn show_filters(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Server").strong().size(12.0));
        let options = history_service::server_options(state);
        let mut selected = state.history_filters.server.clone();
        egui::ComboBox::from_id_salt("history_server_filter")
            .selected_text(selected.as_deref().unwrap_or("Semua Server"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut selected, None, "Semua Server");
                for name in &options {
                    ui.selectable_value(&mut selected, Some(name.clone()), name);
                }
            });
        state.history_filters.server = selected;

        ui.add_space(12.0);
        ui.label(RichText::new("Tanggal").strong().size(12.0));
        ui.add(
            egui::TextEdit::singleline(&mut state.history_filters.date)
                .hint_text("YYYY-MM-DD")
                .desired_width(110.0),
        );
        if state.history_filters.is_active() && ui.add(quiet_button("Clear Filter")).clicked() {
            state.history_filters.clear();
        }
        ui.add_space((ui.available_width() - 90.0).max(0.0));
        if ui.add(quiet_button("Refresh")).clicked()
            && let Err(err) = history_service::reload_history(state)
        {
            state.log(
                crate::domain::execution::LogLevel::Error,
                format!("Gagal memuat ulang history: {err}"),
            );
        }
    });
}

fn show_detail_header(
    ui: &mut egui::Ui,
    state: &mut AppState,
    record: &crate::storage::execution_repository::ExecutionRecord,
) {
    Frame::default()
        .fill(P.surface_alt)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(RichText::new(&record.server_name_snapshot).strong().size(14.0));
            ui.label(
                RichText::new(format!(
                    "{}:{}  •  user {}",
                    record.host_snapshot, record.port_snapshot, record.username_snapshot
                ))
                .size(11.5)
                .color(P.text_muted),
            );
            ui.label(
                RichText::new(format!(
                    "Mulai: {}  •  Selesai: {}",
                    format_timestamp(Some(&record.started_at)),
                    format_timestamp(record.finished_at.as_deref())
                ))
                .size(11.5)
                .color(P.text_muted),
            );
            ui.label(
                RichText::new(format!(
                    "Total {}  •  OK {}  •  Gagal {}  •  Skip {}",
                    record.total_commands,
                    record.success_count,
                    record.failed_count,
                    record.skipped_count
                ))
                .size(11.5)
                .color(P.text_muted),
            );
            ui.add_space(4.0);
            let id = record.id.clone();
            if ui
                .add(secondary_button("Re-export Evidence TXT"))
                .clicked()
            {
                evidence_service::request_evidence_export(state, &id);
            }
        });
    ui.add_space(6.0);
}

fn show_item(ui: &mut egui::Ui, item: &crate::storage::execution_repository::ExecutionItemRecord) {
    Frame::default()
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&item.command_name_snapshot).strong().size(12.5));
                let (fg, bg) = status_colors(&item.status);
                badge(ui, &item.status.to_uppercase(), fg, bg);
                ui.label(
                    RichText::new(format!(
                        "{} ms  •  exit {}",
                        item.duration_ms,
                        item.exit_code.map(|c| c.to_string()).unwrap_or_else(|| "-".into())
                    ))
                    .size(11.0)
                    .color(P.text_muted),
                );
            });
            ui.label(
                RichText::new(&item.command_snapshot)
                    .font(egui::FontId::monospace(11.5))
                    .color(P.command),
            );
            if !item.stdout.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new("STDOUT").size(10.5).strong().color(P.text_muted));
                ui.label(
                    RichText::new(&item.stdout)
                        .font(egui::FontId::monospace(11.0))
                        .color(P.text),
                );
            }
            if !item.stderr.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new("STDERR").size(10.5).strong().color(P.danger));
                ui.label(
                    RichText::new(&item.stderr)
                        .font(egui::FontId::monospace(11.0))
                        .color(P.danger),
                );
            }
        });
    ui.add_space(6.0);
}

fn status_colors(status: &str) -> (Color32, Color32) {
    match status.to_ascii_lowercase().as_str() {
        "success" | "completed" => (P.success, P.success_soft),
        "failed" | "error" => (P.danger, P.danger_soft),
        "partial" | "cancelled" | "skipped" | "timeout" => (P.warning, P.warning_soft),
        _ => (P.info, P.info_soft),
    }
}

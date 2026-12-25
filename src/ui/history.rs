use crate::application::{evidence_service, history_service};
use crate::export::txt_exporter::format_timestamp;
use crate::state::AppState;
use crate::ui::{
    P, badge, card_frame, compact_button, h_rule, secondary_button, section_header, table_frame,
};
use egui::{Color32, Frame, Layout, RichText, ScrollArea, Stroke};

pub fn show_tab(ui: &mut egui::Ui, state: &mut AppState) {
    card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("RIWAYAT EKSEKUSI").size(13.5).strong().color(P.text));
            ui.separator();
            show_filters(ui, state);
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(compact_button("Bersihkan Lama")).clicked() {
                    history_service::prune_now(state);
                }
                if ui.add(compact_button("Muat Ulang")).clicked()
                    && let Err(err) = history_service::reload_history(state)
                {
                    state.log(
                        crate::domain::execution::LogLevel::Error,
                        format!("Gagal memuat ulang riwayat: {err}"),
                    );
                }
                ui.label(
                    RichText::new(format!("Maks {} terbaru", history_service::DEFAULT_RETENTION))
                        .size(11.0)
                        .color(P.text_muted),
                );
            });
        });

        ui.add_space(8.0);
        h_rule(ui);
        ui.add_space(8.0);

        let visible: Vec<_> = history_service::visible_history(state)
            .into_iter()
            .cloned()
            .collect();
        let selected_id = state.history_selected_id.clone();
        let compact = ui.available_width() < 780.0;
        let body_h = (ui.available_height() - 10.0).max(200.0);

        if compact {
            show_history_table(ui, state, &visible, selected_id.as_deref(), (body_h * 0.45).max(120.0));
            ui.add_space(8.0);
            show_history_detail(ui, state, &visible, selected_id.as_deref(), (body_h * 0.52).max(120.0));
        } else {
            ui.columns(2, |columns| {
                show_history_table(
                    &mut columns[0],
                    state,
                    &visible,
                    selected_id.as_deref(),
                    body_h,
                );
                show_history_detail(
                    &mut columns[1],
                    state,
                    &visible,
                    selected_id.as_deref(),
                    body_h,
                );
            });
        }
    });
}

fn show_filters(ui: &mut egui::Ui, state: &mut AppState) {
    let options = history_service::server_options(state);
    let mut selected = state.history_filters.server.clone();
    egui::ComboBox::from_id_salt("history_server_filter")
        .selected_text(selected.as_deref().unwrap_or("Semua Server"))
        .width(130.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut selected, None, "Semua Server");
            for name in &options {
                ui.selectable_value(&mut selected, Some(name.clone()), name);
            }
        });
    state.history_filters.server = selected;

    ui.add(
        egui::TextEdit::singleline(&mut state.history_filters.date)
            .hint_text("YYYY-MM-DD")
            .desired_width(105.0),
    );
    if state.history_filters.is_active() && ui.add(compact_button("Reset")).clicked() {
        state.history_filters.clear();
    }
}

fn show_history_table(
    ui: &mut egui::Ui,
    state: &mut AppState,
    visible: &[crate::storage::execution_repository::ExecutionRecord],
    selected_id: Option<&str>,
    height: f32,
) {
    table_frame().show(ui, |ui| {
        Frame::NONE
            .fill(P.table_header)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [135.0, 16.0],
                        egui::Label::new(RichText::new("Waktu").size(11.0).strong().color(P.text_muted)),
                    );
                    ui.add_sized(
                        [100.0, 16.0],
                        egui::Label::new(RichText::new("Server").size(11.0).strong().color(P.text_muted)),
                    );
                    ui.add_sized(
                        [70.0, 16.0],
                        egui::Label::new(RichText::new("Status").size(11.0).strong().color(P.text_muted)),
                    );
                    ui.label(RichText::new("Ringkasan").size(11.0).strong().color(P.text_muted));
                });
            });
        h_rule(ui);

        ScrollArea::vertical()
            .id_salt("history_table_scroll")
            .max_height((height - 30.0).max(80.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if visible.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("Belum ada riwayat yang cocok.")
                                .size(12.0)
                                .color(P.text_muted),
                        );
                    });
                    return;
                }
                for (i, record) in visible.iter().enumerate() {
                    let is_selected = selected_id == Some(record.id.as_str());
                    let bg = if is_selected {
                        P.row_selected
                    } else if i % 2 == 1 {
                        P.surface_alt
                    } else {
                        P.surface
                    };
                    let (fg, bbg) = status_colors(&record.status);
                    let row = Frame::NONE
                        .fill(bg)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let ts = format_timestamp(Some(&record.started_at));
                                let short_ts = if ts.len() >= 19 { &ts[..19] } else { &ts };
                                ui.add_sized(
                                    [135.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(short_ts).size(11.0).monospace().color(P.text),
                                    ),
                                );
                                ui.add_sized(
                                    [100.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(&record.server_name_snapshot)
                                            .size(11.5)
                                            .strong(),
                                    )
                                    .truncate(),
                                );
                                ui.allocate_ui(egui::vec2(70.0, 18.0), |ui| {
                                    badge(ui, &record.status.to_uppercase(), fg, bbg);
                                });
                                ui.label(
                                    RichText::new(format!(
                                        "OK {} / Gagal {} / Skip {}",
                                        record.success_count,
                                        record.failed_count,
                                        record.skipped_count
                                    ))
                                    .size(10.5)
                                    .color(P.text_muted),
                                );
                            });
                        });
                    let resp = ui.interact(
                        row.response.rect,
                        ui.scope_id().with(("hist_row", &record.id)),
                        egui::Sense::click(),
                    );
                    if resp.clicked() {
                        history_service::select_execution(state, record.id.clone());
                    }
                    if i + 1 < visible.len() {
                        h_rule(ui);
                    }
                }
            });
    });
}

fn show_history_detail(
    ui: &mut egui::Ui,
    state: &mut AppState,
    visible: &[crate::storage::execution_repository::ExecutionRecord],
    selected_id: Option<&str>,
    height: f32,
) {
    let selected = selected_id.and_then(|id| visible.iter().find(|r| r.id == id));
    section_header(ui, "Detail Eksekusi", None);
    let Some(record) = selected else {
        ui.label(
            RichText::new("Pilih baris di tabel untuk melihat detail output.")
                .color(P.text_muted),
        );
        return;
    };

    Frame::NONE
        .fill(P.surface_alt)
        .stroke(Stroke::new(1.0, P.border))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(&record.server_name_snapshot).strong().size(14.0));
                    ui.label(
                        RichText::new(format!(
                            "{}@{}:{}",
                            record.username_snapshot, record.host_snapshot, record.port_snapshot
                        ))
                        .size(11.5)
                        .monospace()
                        .color(P.text_muted),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Mulai: {}  |  Selesai: {}",
                            format_timestamp(Some(&record.started_at)),
                            format_timestamp(record.finished_at.as_deref())
                        ))
                        .size(11.0)
                        .color(P.text_muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let id = record.id.clone();
                    if ui.add(secondary_button("Ekspor Evidence TXT")).clicked() {
                        evidence_service::request_evidence_export(state, &id);
                    }
                });
            });
        });

    ui.add_space(6.0);
    ScrollArea::vertical()
        .id_salt("history_detail_scroll")
        .max_height((height - 125.0).max(80.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for item in &state.history_items {
                show_item(ui, item);
            }
        });
}

fn show_item(ui: &mut egui::Ui, item: &crate::storage::execution_repository::ExecutionItemRecord) {
    let (fg, bg) = status_colors(&item.status);
    Frame::NONE
        .fill(P.term_bg)
        .stroke(Stroke::new(1.0, P.term_border))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(&item.command_name_snapshot)
                        .strong()
                        .size(12.0)
                        .color(P.term_text),
                );
                badge(ui, &item.status.to_uppercase(), fg, bg);
                ui.label(
                    RichText::new(format!(
                        "{} ms  |  exit {}",
                        item.duration_ms,
                        item.exit_code
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "-".into())
                    ))
                    .size(11.0)
                    .color(P.term_muted),
                );
            });
            ui.label(
                RichText::new(format!("$ {}", item.command_snapshot))
                    .font(egui::FontId::monospace(11.5))
                    .color(Color32::from_rgb(165, 180, 252)),
            );
            if !item.stdout.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&item.stdout)
                        .font(egui::FontId::monospace(11.0))
                        .color(P.term_text),
                );
            }
            if !item.stderr.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&item.stderr)
                        .font(egui::FontId::monospace(11.0))
                        .color(Color32::from_rgb(254, 202, 202)),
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

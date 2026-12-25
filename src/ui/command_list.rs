use crate::application::{command_service, connection_service, execution_service};
use crate::domain::execution::LogLevel;
use crate::state::AppState;
use crate::ui::{
    P, badge, card_frame, compact_button, compact_danger_button, danger_button, h_rule,
    primary_button, secondary_button, table_frame,
};
use egui::{CornerRadius, Frame, Layout, RichText, Stroke};

pub fn show_action_bar(ui: &mut egui::Ui, state: &mut AppState) {
    let busy = state.is_busy();
    let target_ids = execution_service::target_servers_for_run(state);
    let target_count = target_ids.len();
    let selected_cmd_count = state.selected_commands().len();
    let total_tasks = target_count * selected_cmd_count;

    card_frame().inner_margin(10.0).show(ui, |ui| {
        // Row 1: Quick custom command input (ad-hoc across all selected servers)
        ui.horizontal(|ui| {
            ui.label(RichText::new("$").monospace().strong().size(13.5).color(P.accent));
            let quick_w = (ui.available_width() - 250.0).max(120.0);
            let input_resp = ui.add(
                egui::TextEdit::singleline(&mut state.quick_command)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("Jalankan command cepat ke semua server terpilih (contoh: df -h)")
                    .desired_width(quick_w),
            );
            let enter_run = input_resp.has_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && !state.quick_command.trim().is_empty();

            ui.add(
                egui::TextEdit::singleline(&mut state.quick_timeout)
                    .hint_text("60")
                    .desired_width(40.0),
            )
            .on_hover_text("Timeout (detik)");
            ui.label(RichText::new("s").size(11.5).color(P.text_muted));

            let can_quick = !busy
                && target_count > 0
                && !state.quick_command.trim().is_empty()
                && state.vault.is_unlocked();
            if ui
                .add_enabled(can_quick, secondary_button("Jalankan Cepat"))
                .on_hover_text("Eksekusi langsung command bebas ini di semua server terpilih")
                .clicked()
                || (enter_run && can_quick)
            {
                execution_service::request_quick_run_confirmation(state);
            }
        });

        ui.add_space(6.0);
        h_rule(ui);
        ui.add_space(6.0);

        // Row 2: Batch execution summary + concurrency + primary Run CTA
        ui.horizontal_wrapped(|ui| {
            let summary_text = if target_count == 0 {
                "Pilih minimal 1 server".to_string()
            } else if selected_cmd_count == 0 {
                format!("{target_count} server siap  •  centang command atau isi command cepat")
            } else {
                format!("{selected_cmd_count} command × {target_count} server = {total_tasks} tugas")
            };
            badge(
                ui,
                &summary_text,
                if total_tasks > 0 { P.accent } else { P.text_muted },
                if total_tasks > 0 { P.accent_soft } else { P.surface_alt },
            );

            ui.add_space(6.0);
            ui.label(RichText::new("Paralel:").size(12.0).color(P.text_muted));
            let conc_label = if state.max_concurrency == 0 {
                "Semua".to_string()
            } else {
                format!("{} server", state.max_concurrency)
            };
            egui::ComboBox::from_id_salt("max_concurrency_select")
                .selected_text(conc_label)
                .width(88.0)
                .show_ui(ui, |ui| {
                    for (val, label) in [
                        (1usize, "1 (Urut)"),
                        (2, "2 server"),
                        (3, "3 server"),
                        (5, "5 server"),
                        (10, "10 server"),
                        (0, "Semua"),
                    ] {
                        ui.selectable_value(&mut state.max_concurrency, val, label);
                    }
                });

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if state.active_execution.is_some() {
                    if ui.add(danger_button("Stop Semua")).clicked() {
                        execution_service::cancel_execution(state);
                    }
                } else {
                    let can_run = !busy
                        && target_count > 0
                        && (selected_cmd_count > 0 || !state.quick_command.trim().is_empty())
                        && state.vault.is_unlocked();
                    let label = if target_count > 1 {
                        format!("Jalankan ({target_count} Server)")
                    } else {
                        "Jalankan".to_string()
                    };
                    if ui
                        .add_enabled(can_run, primary_button(label))
                        .on_hover_text("Jalankan command terpilih secara paralel ke semua server terpilih")
                        .clicked()
                    {
                        execution_service::request_run_confirmation(state);
                    }
                }

                let can_test = connection_service::can_test_connection(state);
                if ui
                    .add_enabled(can_test, secondary_button("Test Koneksi"))
                    .on_hover_text("Uji koneksi SSH & verifikasi host key semua server terpilih")
                    .clicked()
                {
                    connection_service::request_test_connection(state);
                }
            });
        });
    });
}

pub fn show_table_card(ui: &mut egui::Ui, state: &mut AppState, max_height: f32) {
    let busy = state.is_busy();
    let compact = ui.available_width() < 760.0;

    card_frame().inner_margin(10.0).show(ui, |ui| {
        // Toolbar & filters (responsive wrap)
        show_filters_toolbar(ui, state, busy, compact);
        ui.add_space(6.0);

        let ordered: Vec<crate::domain::command::Command> =
            state.visible_commands().into_iter().cloned().collect();
        let total_avail = state.server_commands().len();

        table_frame().show(ui, |ui| {
            // Table Header
            Frame::NONE
                .fill(P.table_header)
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [24.0, 16.0],
                            egui::Label::new(RichText::new("✓").size(11.0).strong().color(P.text_muted)),
                        );
                        let avail = ui.available_width();
                        if compact {
                            let cmd_w = (avail - 165.0).max(120.0);
                            ui.add_sized(
                                [cmd_w, 16.0],
                                egui::Label::new(
                                    RichText::new("Nama / Command")
                                        .size(11.0)
                                        .strong()
                                        .color(P.text_muted),
                                ),
                            );
                            ui.add_sized(
                                [48.0, 16.0],
                                egui::Label::new(
                                    RichText::new("Waktu").size(11.0).strong().color(P.text_muted),
                                ),
                            );
                        } else {
                            let action_w = 132.0;
                            let timeout_w = 56.0;
                            let scope_w = 88.0;
                            let cat_w = 130.0;
                            let rest = (avail - action_w - timeout_w - scope_w - cat_w - 32.0).max(180.0);
                            let name_w = (rest * 0.38).max(100.0);
                            let cmd_w = (rest * 0.62).max(120.0);

                            col_header(ui, name_w, "Nama");
                            col_header(ui, cmd_w, "Command");
                            col_header(ui, scope_w, "Scope");
                            col_header(ui, cat_w, "Kategori / Tag");
                            col_header(ui, timeout_w, "Timeout");
                            col_header(ui, action_w, "Aksi");
                        }
                    });
                });
            h_rule(ui);

            egui::ScrollArea::vertical()
                .id_salt("command_table_scroll")
                .max_height((max_height - 62.0).max(80.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if ordered.is_empty() {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if total_avail == 0 {
                                    "Belum ada command. Klik '+ Command' untuk menambahkan."
                                } else {
                                    "Tidak ada command yang cocok dengan filter."
                                })
                                .size(12.0)
                                .color(P.text_muted),
                            );
                        });
                        ui.add_space(20.0);
                        return;
                    }

                    for (idx, item) in ordered.iter().enumerate() {
                        let scope_label = match item.server_id.as_deref() {
                            None => "Global".to_string(),
                            Some(sid) => state
                                .server_name(sid)
                                .unwrap_or("Server")
                                .to_string(),
                        };
                        let is_global = item.server_id.is_none();
                        let cat_name = state
                            .category_name(item.category_id.as_deref())
                            .map(str::to_string);
                        let tag_names: Vec<String> = state
                            .tag_names(&item.tag_ids)
                            .into_iter()
                            .map(str::to_string)
                            .collect();

                        let row_bg = if item.selected {
                            P.row_selected
                        } else if idx % 2 == 1 {
                            P.surface_alt
                        } else {
                            P.surface
                        };

                        let mut selected = item.selected;
                        Frame::NONE
                            .fill(row_bg)
                            .inner_margin(egui::Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let cb = ui.add_enabled(
                                        item.enabled && !busy,
                                        egui::Checkbox::new(&mut selected, ""),
                                    );
                                    if cb.changed() {
                                        command_service::toggle_command(state, &item.id, selected);
                                    }

                                    let avail = ui.available_width();
                                    if compact {
                                        let main_w = (avail - 165.0).max(120.0);
                                        ui.allocate_ui(egui::vec2(main_w, 34.0), |ui| {
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.0;
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(&item.name)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(if item.enabled {
                                                                P.text
                                                            } else {
                                                                P.text_muted
                                                            }),
                                                    );
                                                    badge(
                                                        ui,
                                                        &scope_label,
                                                        if is_global { P.success } else { P.info },
                                                        if is_global {
                                                            P.success_soft
                                                        } else {
                                                            P.info_soft
                                                        },
                                                    );
                                                });
                                                ui.label(
                                                    RichText::new(single_line(&item.command_text))
                                                        .size(11.0)
                                                        .monospace()
                                                        .color(P.text_muted),
                                                );
                                            });
                                        });
                                        ui.add_sized(
                                            [48.0, 20.0],
                                            egui::Label::new(
                                                RichText::new(format!("{}s", item.timeout_seconds))
                                                    .size(11.5)
                                                    .monospace()
                                                    .color(P.text_muted),
                                            ),
                                        );
                                        row_actions(ui, state, &item.id, busy, true);
                                    } else {
                                        let action_w = 132.0;
                                        let timeout_w = 56.0;
                                        let scope_w = 88.0;
                                        let cat_w = 130.0;
                                        let rest = (avail
                                            - action_w
                                            - timeout_w
                                            - scope_w
                                            - cat_w
                                            - 28.0)
                                            .max(180.0);
                                        let name_w = (rest * 0.38).max(100.0);
                                        let cmd_w = (rest * 0.62).max(120.0);

                                        ui.allocate_ui(egui::vec2(name_w, 24.0), |ui| {
                                            ui.horizontal(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&item.name)
                                                            .size(12.5)
                                                            .strong()
                                                            .color(if item.enabled {
                                                                P.text
                                                            } else {
                                                                P.text_muted
                                                            }),
                                                    )
                                                    .truncate(),
                                                )
                                                .on_hover_text(&item.description);
                                                if !item.enabled {
                                                    badge(ui, "Off", P.text_muted, P.surface_alt);
                                                }
                                            });
                                        });

                                        ui.allocate_ui(egui::vec2(cmd_w, 24.0), |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(single_line(&item.command_text))
                                                        .size(11.5)
                                                        .monospace()
                                                        .color(P.command),
                                                )
                                                .truncate(),
                                            )
                                            .on_hover_text(&item.command_text);
                                        });

                                        ui.allocate_ui(egui::vec2(scope_w, 24.0), |ui| {
                                            badge(
                                                ui,
                                                &scope_label,
                                                if is_global { P.success } else { P.info },
                                                if is_global { P.success_soft } else { P.info_soft },
                                            );
                                        });

                                        ui.allocate_ui(egui::vec2(cat_w, 24.0), |ui| {
                                            ui.horizontal(|ui| {
                                                if let Some(cn) = &cat_name {
                                                    badge(ui, cn, P.command, P.command_soft);
                                                } else if let Some(first_tag) = tag_names.first() {
                                                    badge(ui, first_tag, P.info, P.info_soft);
                                                } else {
                                                    ui.label(
                                                        RichText::new("-")
                                                            .size(11.0)
                                                            .color(P.text_muted),
                                                    );
                                                }
                                            });
                                        });

                                        ui.allocate_ui(egui::vec2(timeout_w, 24.0), |ui| {
                                            ui.label(
                                                RichText::new(format!("{}s", item.timeout_seconds))
                                                    .size(11.5)
                                                    .monospace()
                                                    .color(P.text_muted),
                                            );
                                        });

                                        ui.allocate_ui(egui::vec2(action_w, 24.0), |ui| {
                                            row_actions(ui, state, &item.id, busy, false);
                                        });
                                    }
                                });
                            });

                        if idx + 1 < ordered.len() {
                            h_rule(ui);
                        }
                    }
                });
        });

        let _ = CornerRadius::same(0);
        let _ = Stroke::NONE;
    });
}

fn show_filters_toolbar(ui: &mut egui::Ui, state: &mut AppState, busy: bool, compact: bool) {
    let categories: Vec<(String, String)> = state
        .categories
        .iter()
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect();
    let tags: Vec<(String, String)> = state
        .tags
        .iter()
        .map(|t| (t.id.clone(), t.name.clone()))
        .collect();
    let mut cat = state.filters.category_id.clone();
    let mut tag = state.filters.tag_id.clone();
    let mut search = state.filters.search.clone();
    let mut changed = false;
    let filters_active = state.filters.is_active();
    let visible_count = state.visible_commands().len();
    let selected_count = state.selected_commands().len();

    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!busy, primary_button("+ Command"))
            .on_hover_text("Tambah command baru (bisa Global untuk semua server atau khusus 1 server)")
            .clicked()
        {
            command_service::start_create_command(state);
        }

        ui.separator();

        if ui
            .add(
                egui::TextEdit::singleline(&mut search)
                    .hint_text("Cari command...")
                    .desired_width(if compact { 120.0 } else { 170.0 }),
            )
            .changed()
        {
            changed = true;
        }

        egui::ComboBox::from_id_salt("cmd_filter_cat")
            .selected_text(
                state
                    .category_name(cat.as_deref())
                    .unwrap_or("Semua Kategori")
                    .to_string(),
            )
            .width(120.0)
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut cat, None, "Semua Kategori").clicked() {
                    changed = true;
                }
                for (id, name) in &categories {
                    if ui.selectable_value(&mut cat, Some(id.clone()), name).clicked() {
                        changed = true;
                    }
                }
            });

        egui::ComboBox::from_id_salt("cmd_filter_tag")
            .selected_text(
                tag.as_deref()
                    .and_then(|id| tags.iter().find(|(t, _)| t == id).map(|(_, n)| n.as_str()))
                    .unwrap_or("Semua Tag")
                    .to_string(),
            )
            .width(100.0)
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut tag, None, "Semua Tag").clicked() {
                    changed = true;
                }
                for (id, name) in &tags {
                    if ui.selectable_value(&mut tag, Some(id.clone()), name).clicked() {
                        changed = true;
                    }
                }
            });

        if filters_active && ui.add(compact_button("Reset")).clicked() {
            state.filters.clear();
        } else if changed {
            state.filters.category_id = cat;
            state.filters.tag_id = tag;
            state.filters.search = search;
        }

        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!busy && selected_count > 0, compact_button("Kosongkan"))
                .clicked()
            {
                command_service::select_visible(state, false, true);
            }
            if ui
                .add_enabled(!busy && visible_count > 0, compact_button("Pilih Semua"))
                .clicked()
            {
                command_service::select_visible(state, true, false);
            }
        });
    });
}

fn col_header(ui: &mut egui::Ui, width: f32, text: &str) {
    ui.add_sized(
        [width, 16.0],
        egui::Label::new(RichText::new(text).size(11.0).strong().color(P.text_muted)),
    );
}

fn row_actions(ui: &mut egui::Ui, state: &mut AppState, id: &str, busy: bool, tight: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        if ui.add_enabled(!busy, compact_button("Edit")).clicked() {
            command_service::start_edit_command(state, id);
        }
        if !tight {
            if ui
                .add_enabled(!busy, compact_button("↑"))
                .on_hover_text("Naikkan urutan")
                .clicked()
            {
                command_service::move_command(state, id, true);
            }
            if ui
                .add_enabled(!busy, compact_button("↓"))
                .on_hover_text("Turunkan urutan")
                .clicked()
            {
                command_service::move_command(state, id, false);
            }
        }
        if ui
            .add_enabled(!busy, compact_danger_button("×"))
            .on_hover_text("Hapus command")
            .clicked()
        {
            command_service::delete_command(state, id);
            state.log(LogLevel::Info, "Daftar command diperbarui.");
        }
    });
}

fn single_line(s: &str) -> String {
    let mut lines = s.lines();
    let first = lines.next().unwrap_or("");
    if lines.next().is_some() {
        format!("{first} ...")
    } else {
        first.to_string()
    }
}

use crate::application::{command_service, execution_service};
use crate::domain::execution::LogLevel;
use crate::state::AppState;
use crate::ui::{P, badge, card_frame, danger_button, primary_button, quiet_button, section_header};
use egui::{CornerRadius, Frame, RichText, Stroke};

pub fn show(ui: &mut egui::Ui, state: &mut AppState, height: f32) {
    card_frame().show(ui, |ui| {
        let total_selected = state.selected_commands().len();
        let total_for_server = state.server_commands().len();
        ui.horizontal(|ui| {
            section_header(ui, "Commands", None);
            ui.add_space((ui.available_width() - 110.0).max(0.0));
            badge(
                ui,
                &format!("{total_selected}/{total_for_server} selected"),
                if total_selected > 0 { P.accent } else { P.text_muted },
                if total_selected > 0 { P.accent_soft } else { P.surface_alt },
            );
        });

        let busy = state.is_busy();
        let compact = ui.available_width() < 760.0;

        show_filters(ui, state, compact);

        let visible = state.visible_commands();
        let visible_count = visible.len();
        let hidden_selected = total_selected.saturating_sub(
            visible.iter().filter(|c| c.selected && c.enabled).count(),
        );
        let summary = if hidden_selected > 0 {
            format!(
                "Menampilkan {visible_count} dari {total_for_server} command  •  {total_selected} dipilih ({} tersembunyi oleh filter)",
                hidden_selected
            )
        } else {
            format!("Menampilkan {visible_count} dari {total_for_server} command  •  {total_selected} dipilih")
        };
        ui.label(RichText::new(summary).size(11.5).color(P.text_muted));
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !busy && state.selected_server().is_some(),
                    secondary_small("+ Add Command"),
                )
                .clicked()
            {
                command_service::start_create_command(state);
            }
            if ui
                .add_enabled(
                    !busy && visible_count > 0,
                    quiet_button("Select All (Visible)"),
                )
                .on_hover_text("Hanya memilih command yang terlihat setelah filter")
                .clicked()
            {
                command_service::select_visible(state, true, false);
            }
            if ui
                .add_enabled(
                    !busy && visible_count > 0,
                    quiet_button("Deselect All (Visible)"),
                )
                .on_hover_text("Hanya membatalkan pilihan command yang terlihat")
                .clicked()
            {
                command_service::select_visible(state, false, false);
            }
            if ui
                .add_enabled(
                    !busy && total_for_server > 0,
                    quiet_button("Select All (All)"),
                )
                .on_hover_text("Memilih semua command tanpa memedulikan filter")
                .clicked()
            {
                command_service::select_visible(state, true, true);
            }
            if ui
                .add_enabled(!busy, quiet_button("Categories & Tags"))
                .on_hover_text("Kelola category dan tag")
                .clicked()
            {
                state.taxonomy_open = true;
            }

            ui.add_space((ui.available_width() - 150.0).max(0.0));
            if state.active_execution.is_some() {
                if ui.add(danger_button("Stop / Cancel")).clicked() {
                    execution_service::cancel_execution(state);
                }
            } else if ui
                .add_enabled(total_selected > 0 && !busy, primary_button("Run Selected"))
                .on_hover_text(if total_selected == 0 {
                    "Pilih minimal satu command aktif"
                } else {
                    "Jalankan command terpilih secara berurutan"
                })
                .clicked()
            {
                execution_service::request_run_confirmation(state);
            }
        });
        ui.add_space(8.0);

        let ordered: Vec<crate::domain::command::Command> =
            state.visible_commands().into_iter().cloned().collect();

        egui::ScrollArea::vertical()
            .id_salt("command_list_scroll")
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if ordered.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        ui.label(
                            RichText::new(if total_for_server == 0 {
                                "Belum ada command untuk server ini."
                            } else {
                                "Tidak ada command yang cocok dengan filter."
                            })
                            .color(P.text_muted),
                        );
                        ui.add_space(24.0);
                    });
                    return;
                }

                for item in &ordered {
                    let crate::domain::command::Command {
                        id,
                        name,
                        description,
                        command_text,
                        category_id,
                        tag_ids,
                        timeout_seconds: timeout,
                        sort_order,
                        enabled,
                        mut selected,
                        server_id: _,
                    } = item.clone();
                    let card = Frame::default()
                        .fill(if selected { P.accent_soft } else { P.surface_alt })
                        .stroke(Stroke::new(
                            1.0,
                            if selected { P.accent } else { P.border },
                        ))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(9.0);

                    let response = card.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let checkbox = ui.add_enabled(
                                enabled && !busy,
                                egui::Checkbox::new(&mut selected, ""),
                            ).on_hover_text(if enabled {
                                "Pilih command untuk dieksekusi"
                            } else {
                                "Command nonaktif tidak dapat dipilih"
                            });
                            if checkbox.changed() {
                                command_service::toggle_command(state, &id, selected);
                            }
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(&name)
                                            .strong()
                                            .size(13.0)
                                            .color(if enabled { P.text } else { P.text_muted }),
                                    );
                                    if !enabled {
                                        badge(ui, "NONAKTIF", P.text_muted, P.surface);
                                    }
                                    if let Some(cat_name) = state.category_name(category_id.as_deref()) {
                                        badge(ui, cat_name, P.command, P.command_soft);
                                    }
                                    for tag_name in state.tag_names(&tag_ids) {
                                        badge(ui, tag_name, P.info, P.info_soft);
                                    }
                                });
                                if !description.is_empty() {
                                    ui.label(
                                        RichText::new(&description)
                                            .size(11.5)
                                            .color(P.text_muted),
                                    );
                                }
                                ui.label(
                                    RichText::new(&command_text)
                                        .monospace()
                                        .size(11.5)
                                        .color(P.text),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "#{}  •  Timeout {}s",
                                        sort_order + 1,
                                        timeout
                                    ))
                                    .size(10.5)
                                    .color(P.text_muted),
                                );
                            });
                        });

                        if compact {
                            ui.add_space(4.0);
                        } else {
                            ui.add_space((ui.available_width() - 220.0).max(0.0));
                        }
                        ui.horizontal(|ui| {
                            if ui.add_enabled(!busy, quiet_button("Edit")).clicked() {
                                command_service::start_edit_command(state, &id);
                            }
                            if ui
                                .add_enabled(!busy, quiet_button("Up"))
                                .on_hover_text("Pindah urutan naik")
                                .clicked()
                            {
                                command_service::move_command(state, &id, true);
                            }
                            if ui
                                .add_enabled(!busy, quiet_button("Down"))
                                .on_hover_text("Pindah urutan turun")
                                .clicked()
                            {
                                command_service::move_command(state, &id, false);
                            }
                            if ui
                                .add_enabled(!busy, quiet_button("Delete"))
                                .on_hover_text("Hapus command")
                                .clicked()
                            {
                                command_service::delete_command(state, &id);
                                state.log(LogLevel::Info, "Daftar command diperbarui.");
                            }
                        });
                    });

                    let _ = response;
                    ui.add_space(6.0);
                }
            });
    });
}

fn show_filters(ui: &mut egui::Ui, state: &mut AppState, compact: bool) {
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
    let mut cleared = false;
    let filters_active = state.filters.is_active();

    let mut filter_ui = |ui: &mut egui::Ui, changed: &mut bool, cleared: &mut bool| {
        egui::ComboBox::from_label("Category")
            .selected_text(
                state
                    .category_name(cat.as_deref())
                    .unwrap_or("All Categories")
                    .to_string(),
            )
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut cat, None, "All Categories").clicked() {
                    *changed = true;
                }
                for (id, name) in &categories {
                    if ui.selectable_value(&mut cat, Some(id.clone()), name).clicked() {
                        *changed = true;
                    }
                }
            });

        egui::ComboBox::from_label("Tag")
            .selected_text(
                tag.as_deref()
                    .and_then(|id| tags.iter().find(|(t, _)| t == id).map(|(_, n)| n.as_str()))
                    .unwrap_or("All Tags")
                    .to_string(),
            )
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut tag, None, "All Tags").clicked() {
                    *changed = true;
                }
                for (id, name) in &tags {
                    if ui.selectable_value(&mut tag, Some(id.clone()), name).clicked() {
                        *changed = true;
                    }
                }
            });

        ui.label(RichText::new("Search").strong());
        if ui
            .add(
                egui::TextEdit::singleline(&mut search)
                    .hint_text("nama / deskripsi / command")
                    .desired_width(if compact { 140.0 } else { 220.0 }),
            )
            .changed()
        {
            *changed = true;
        }
        if ui.add_enabled(filters_active, quiet_button("Clear Filters")).clicked() {
            *cleared = true;
        }
    };

    if compact {
        ui.vertical(|ui| {
            filter_ui(ui, &mut changed, &mut cleared);
        });
    } else {
        ui.horizontal(|ui| {
            filter_ui(ui, &mut changed, &mut cleared);
        });
    }
    if cleared {
        state.filters.clear();
    } else if changed {
        state.filters.category_id = cat;
        state.filters.tag_id = tag;
        state.filters.search = search;
    }
    ui.add_space(6.0);
}

fn secondary_small(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).color(P.text).strong().size(12.5))
        .fill(P.surface)
        .stroke(Stroke::new(1.0, P.border_strong))
        .corner_radius(CornerRadius::same(7))
        .min_size(egui::vec2(0.0, 28.0))
}

use crate::application::command_service;
use crate::state::AppState;
use crate::ui::{P, h_rule, modal_frame, primary_button, secondary_button};
use egui::{Color32, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(draft) = state.command_draft.clone() else {
        return;
    };
    egui::Modal::new(egui::Id::unique("command_form_modal"))
        .frame(modal_frame())
        .backdrop_color(Color32::from_black_alpha(75))
        .show(ctx, |ui| {
            ui.set_max_width(540.0);
            ui.heading(
                RichText::new(if draft.editing_id.is_some() {
                    "Edit Command"
                } else {
                    "Tambah Command"
                })
                .size(16.0)
                .color(P.text),
            );
            ui.add_space(4.0);
            h_rule(ui);
            ui.add_space(8.0);

            let mut next = draft.clone();
            let mut submit = false;
            let mut cancelled = false;
            let mut cmd_focused = false;
            let servers: Vec<(String, String)> = state
                .servers
                .iter()
                .map(|s| (s.id.clone(), s.name.clone()))
                .collect();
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

            egui::Grid::new("command_form_grid")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Nama *").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut next.name)
                            .hint_text("Contoh: Cek Disk Usage")
                            .desired_width(340.0),
                    );
                    ui.end_row();

                    ui.label("Deskripsi");
                    ui.add(
                        egui::TextEdit::singleline(&mut next.description)
                            .hint_text("Opsional")
                            .desired_width(340.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Command *").strong());
                    let cmd_response = ui.add(
                        egui::TextEdit::multiline(&mut next.command_text)
                            .font(egui::TextStyle::Monospace)
                            .hint_text("df -h")
                            .desired_rows(3)
                            .desired_width(340.0),
                    );
                    cmd_focused = cmd_response.has_focus();
                    ui.end_row();

                    ui.label(RichText::new("Scope Server").strong());
                    let selected_scope = next
                        .server_id
                        .as_deref()
                        .and_then(|id| servers.iter().find(|(sid, _)| sid == id).map(|(_, n)| n.as_str()))
                        .unwrap_or("Global (Semua Server)")
                        .to_string();
                    egui::ComboBox::from_id_salt("command_scope")
                        .selected_text(selected_scope)
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut next.server_id, None, "Global (Semua Server)");
                            for (id, name) in &servers {
                                ui.selectable_value(&mut next.server_id, Some(id.clone()), name);
                            }
                        });
                    ui.end_row();

                    ui.label(RichText::new("Timeout (detik) *").strong());
                    ui.add(egui::TextEdit::singleline(&mut next.timeout_seconds).desired_width(90.0));
                    ui.end_row();

                    ui.label("Kategori");
                    let mut category = next.category_id.clone();
                    let cat_name = state
                        .category_name(category.as_deref())
                        .unwrap_or("Tanpa Kategori")
                        .to_string();
                    egui::ComboBox::from_id_salt("command_category")
                        .selected_text(cat_name)
                        .width(180.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut category, None, "Tanpa Kategori");
                            for (id, name) in &categories {
                                ui.selectable_value(&mut category, Some(id.clone()), name);
                            }
                        });
                    next.category_id = category;
                    ui.end_row();

                    ui.label("Tag");
                    ui.horizontal_wrapped(|ui| {
                        if tags.is_empty() {
                            ui.label(RichText::new("Belum ada tag").color(P.text_muted));
                        }
                        for (id, name) in &tags {
                            let mut selected = next.tag_ids.contains(id);
                            if ui.checkbox(&mut selected, name).changed() {
                                if selected {
                                    if !next.tag_ids.contains(id) {
                                        next.tag_ids.push(id.clone());
                                    }
                                } else {
                                    next.tag_ids.retain(|t| t != id);
                                }
                            }
                        }
                    });
                    ui.end_row();

                    ui.label("Aktif");
                    ui.checkbox(&mut next.enabled, "Dapat dipilih untuk dijalankan");
                    ui.end_row();
                });

            if let Some(error) = &next.error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).color(P.danger).strong());
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("Tip: Tekan Ctrl+Enter untuk simpan saat berada di kolom command.")
                    .size(11.0)
                    .color(P.text_muted),
            );
            ui.add_space(10.0);
            h_rule(ui);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(secondary_button("Batal")).clicked() {
                    cancelled = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(primary_button("Simpan Command")).clicked() {
                        submit = true;
                    }
                });
            });

            let pressed_submit_key = ui.input(|i| {
                i.key_pressed(egui::Key::Enter) && (!cmd_focused || i.modifiers.command)
            });
            if cancelled {
                state.command_draft = None;
            } else if submit || pressed_submit_key {
                state.command_draft = Some(next);
                command_service::save_command_draft(state);
            } else {
                state.command_draft = Some(next);
            }
        });
}

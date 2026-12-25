use crate::application::command_service;
use crate::state::AppState;
use crate::ui::{h_rule, modal_frame, p, primary_button, secondary_button};
use egui::{Color32, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(draft) = state.command_draft.clone() else {
        return;
    };
    let pal = p(ctx);
    egui::Modal::new(egui::Id::unique("command_form_modal"))
        .frame(modal_frame(ctx))
        .backdrop_color(Color32::from_black_alpha(75))
        .show(ctx, |ui| {
            ui.set_max_width(540.0);
            ui.heading(
                RichText::new(if draft.editing_id.is_some() {
                    "Edit Command"
                } else {
                    "Add Command"
                })
                .size(16.0)
                .color(pal.text),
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
                    ui.label(RichText::new("Name *").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut next.name)
                            .hint_text("e.g., Check Disk Usage")
                            .desired_width(340.0),
                    );
                    ui.end_row();

                    ui.label("Description");
                    ui.add(
                        egui::TextEdit::singleline(&mut next.description)
                            .hint_text("Optional")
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

                    ui.label(RichText::new("Server Scope").strong());
                    ui.vertical(|ui| {
                        let mut is_global = next.server_ids.is_empty();
                        if ui
                            .checkbox(&mut is_global, "Global (All Selected Servers)")
                            .changed()
                            && is_global
                        {
                            next.server_ids.clear();
                        }
                        if !servers.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for (id, name) in &servers {
                                    let mut checked = next.server_ids.contains(id);
                                    if ui.checkbox(&mut checked, name).changed() {
                                        if checked {
                                            if !next.server_ids.contains(id) {
                                                next.server_ids.push(id.clone());
                                            }
                                        } else {
                                            next.server_ids.retain(|s| s != id);
                                        }
                                    }
                                }
                            });
                        }
                        if !next.server_ids.is_empty() {
                            ui.label(
                                RichText::new(format!(
                                    "Scoped to {} server(s). Uncheck all to make it Global.",
                                    next.server_ids.len()
                                ))
                                .size(10.5)
                                .color(pal.text_muted),
                            );
                        }
                    });
                    ui.end_row();

                    ui.label(RichText::new("Timeout (seconds) *").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut next.timeout_seconds).desired_width(90.0),
                    );
                    ui.end_row();

                    ui.label("Category");
                    let mut category = next.category_id.clone();
                    let cat_name = state
                        .category_name(category.as_deref())
                        .unwrap_or("No Category")
                        .to_string();
                    egui::ComboBox::from_id_salt("command_category")
                        .selected_text(cat_name)
                        .width(180.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut category, None, "No Category");
                            for (id, name) in &categories {
                                ui.selectable_value(&mut category, Some(id.clone()), name);
                            }
                        });
                    next.category_id = category;
                    ui.end_row();

                    ui.label("Tags");
                    ui.horizontal_wrapped(|ui| {
                        if tags.is_empty() {
                            ui.label(RichText::new("No tags yet").color(pal.text_muted));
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

                    ui.label("Enabled");
                    ui.checkbox(&mut next.enabled, "Selectable for execution");
                    ui.end_row();
                });

            if let Some(error) = &next.error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).color(pal.danger).strong());
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("Tip: Press Ctrl+Enter to save while editing the command field.")
                    .size(11.0)
                    .color(pal.text_muted),
            );
            ui.add_space(10.0);
            h_rule(ui);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(secondary_button(ctx, "Cancel")).clicked() {
                    cancelled = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(primary_button(ctx, "Save Command")).clicked() {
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

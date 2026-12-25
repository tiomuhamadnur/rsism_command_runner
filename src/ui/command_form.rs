use crate::application::command_service;
use crate::state::AppState;
use crate::ui::{P, card_frame, primary_button};
use egui::{Color32, CornerRadius, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(draft) = state.command_draft.clone() else {
        return;
    };
    egui::Modal::new(egui::Id::unique("command_form_modal"))
        .frame(
            card_frame()
                .inner_margin(20.0)
                .fill(Color32::WHITE)
                .corner_radius(CornerRadius::same(12)),
        )
        .backdrop_color(Color32::from_black_alpha(70))
        .show(ctx, |ui| {
            ui.set_max_width(540.0);
            ui.heading(if draft.editing_id.is_some() {
                "Edit Command"
            } else {
                "Add Command"
            });
            ui.separator();
            ui.add_space(4.0);

            let mut next = draft.clone();
            let mut submit = false;
            let mut cancelled = false;
            let mut cmd_focused = false;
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
                            .hint_text("Restart Zabbix Agent")
                            .desired_width(340.0),
                    );
                    ui.end_row();

                    ui.label("Description");
                    ui.add(
                        egui::TextEdit::singleline(&mut next.description)
                            .desired_width(340.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Command *").strong());
                    let cmd_response = ui.add(
                        egui::TextEdit::multiline(&mut next.command_text)
                            .font(egui::TextStyle::Monospace)
                            .hint_text("sudo systemctl restart zabbix-agent")
                            .desired_rows(3)
                            .desired_width(340.0),
                    );
                    cmd_focused = cmd_response.has_focus();
                    ui.end_row();

                    ui.label(RichText::new("Timeout (seconds) *").strong());
                    ui.add(egui::TextEdit::singleline(&mut next.timeout_seconds).desired_width(90.0));
                    ui.end_row();

                    ui.label("Category");
                    let mut category = next.category_id.clone();
                    let cat_name = state
                        .category_name(category.as_deref())
                        .unwrap_or("None")
                        .to_string();
                    egui::ComboBox::from_id_salt("command_category")
                        .selected_text(cat_name)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut category, None, "None");
                            for (id, name) in &categories {
                                ui.selectable_value(&mut category, Some(id.clone()), name);
                            }
                        });
                    next.category_id = category;
                    ui.end_row();

                    ui.label("Tags");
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

                    ui.label("Enabled");
                    ui.checkbox(&mut next.enabled, "");
                    ui.end_row();
                });

            if let Some(error) = &next.error {
                ui.add_space(4.0);
                ui.label(RichText::new(error).color(P.danger).strong());
            }
            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    cancelled = true;
                }
                ui.add_space((ui.available_width() - 110.0).max(0.0));
                if ui.add(primary_button("Save Command")).clicked() {
                    submit = true;
                }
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

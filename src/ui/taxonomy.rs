use crate::application::command_service;
use crate::state::{AppState, TaxonomyDeleteDraft, TaxonomyDeleteKind};
use crate::ui::{P, card_frame, danger_button, quiet_button, primary_button};
use egui::{Color32, CornerRadius, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    if !state.taxonomy_open {
        return;
    }
    egui::Modal::new(egui::Id::unique("taxonomy_modal"))
        .frame(
            card_frame()
                .inner_margin(20.0)
                .fill(Color32::WHITE)
                .corner_radius(CornerRadius::same(12)),
        )
        .backdrop_color(Color32::from_black_alpha(70))
        .show(ctx, |ui| {
            ui.set_max_width(620.0);
            ui.horizontal(|ui| {
                ui.heading("Categories & Tags");
                ui.add_space((ui.available_width() - 90.0).max(0.0));
                if ui.button("Close").clicked() {
                    state.taxonomy_open = false;
                }
            });
            ui.separator();
            ui.label(
                RichText::new("Category dan tag dapat digunakan ulang pada command di server mana pun.")
                    .size(11.5)
                    .color(P.text_muted),
            );
            ui.add_space(6.0);

            if let Some(draft) = state.taxonomy_delete.clone() {
                show_delete_confirmation(ui, state, &draft);
                ui.separator();
            }

            ui.columns(2, |columns| {
                show_categories(&mut columns[0], state);
                show_tags(&mut columns[1], state);
            });
        });
}

fn show_categories(ui: &mut egui::Ui, state: &mut AppState) {
    ui.label(RichText::new("Categories").strong());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.taxonomy_new_category)
                .hint_text("Nama category")
                .desired_width(140.0),
        );
        if ui.add(primary_button("+")).clicked()
            && command_service::add_category(
                state,
                state.taxonomy_new_category.clone(),
                String::new(),
            )
        {
            state.taxonomy_new_category.clear();
        }
    });
    ui.add_space(6.0);

    let categories: Vec<(String, String)> = state
        .categories
        .iter()
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect();
    let draft_key = egui::Id::unique("taxonomy_rename_draft_cat");
    let mut active_draft: Option<(String, String)> = ui.ctx().data(|d| d.get_temp(draft_key));
    let mut rename: Option<(String, String)> = None;

    egui::ScrollArea::vertical()
        .id_salt("category_manage_scroll")
        .max_height(260.0)
        .show(ui, |ui| {
            for (id, name) in categories {
                let usage = command_service::category_usage_count(state, &id);
                let mut draft_name = match &active_draft {
                    Some((edit_id, text)) if edit_id == &id => text.clone(),
                    _ => name.clone(),
                };
                ui.horizontal(|ui| {
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut draft_name)
                            .id_salt(format!("cat_{id}"))
                            .desired_width(120.0)
                            .font(egui::TextStyle::Body),
                    );
                    if response.changed() {
                        active_draft = Some((id.clone(), draft_name.clone()));
                    }
                    let committed = response.lost_focus()
                        || (response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if committed {
                        if draft_name.trim() != name.trim() {
                            rename = Some((id.clone(), draft_name.clone()));
                        }
                        if active_draft.as_ref().is_some_and(|(edit_id, _)| edit_id == &id) {
                            active_draft = None;
                        }
                    }
                    ui.label(RichText::new(format!("{usage}x")).size(10.5).color(P.text_muted));
                    if ui.add(quiet_button("×")).on_hover_text("Hapus category").clicked() {
                        command_service::open_taxonomy_delete(
                            state,
                            TaxonomyDeleteDraft {
                            kind: TaxonomyDeleteKind::Category,
                            id: id.clone(),
                            name: name.clone(),
                            usage_count: usage,
                            replacement_id: None,
                            },
                        );
                    }
                });
            }
        });

    ui.ctx().data_mut(|d| {
        if let Some(draft) = active_draft {
            d.insert_temp(draft_key, draft);
        } else {
            d.remove::<(String, String)>(draft_key);
        }
    });
    if let Some((id, name)) = rename {
        command_service::rename_category(state, &id, name);
    }
}

fn show_tags(ui: &mut egui::Ui, state: &mut AppState) {
    ui.label(RichText::new("Tags").strong());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.taxonomy_new_tag)
                .hint_text("Nama tag")
                .desired_width(140.0),
        );
        if ui.add(primary_button("+")).clicked()
            && command_service::add_tag(state, state.taxonomy_new_tag.clone())
        {
            state.taxonomy_new_tag.clear();
        }
    });
    ui.add_space(6.0);

    let tags: Vec<(String, String)> = state
        .tags
        .iter()
        .map(|t| (t.id.clone(), t.name.clone()))
        .collect();
    let draft_key = egui::Id::unique("taxonomy_rename_draft_tag");
    let mut active_draft: Option<(String, String)> = ui.ctx().data(|d| d.get_temp(draft_key));
    let mut rename: Option<(String, String)> = None;

    egui::ScrollArea::vertical()
        .id_salt("tag_manage_scroll")
        .max_height(260.0)
        .show(ui, |ui| {
            for (id, name) in tags {
                let usage = command_service::tag_usage_count(state, &id);
                let mut draft_name = match &active_draft {
                    Some((edit_id, text)) if edit_id == &id => text.clone(),
                    _ => name.clone(),
                };
                ui.horizontal(|ui| {
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut draft_name)
                            .id_salt(format!("tag_{id}"))
                            .desired_width(120.0)
                            .font(egui::TextStyle::Body),
                    );
                    if response.changed() {
                        active_draft = Some((id.clone(), draft_name.clone()));
                    }
                    let committed = response.lost_focus()
                        || (response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if committed {
                        if draft_name.trim() != name.trim() {
                            rename = Some((id.clone(), draft_name.clone()));
                        }
                        if active_draft.as_ref().is_some_and(|(edit_id, _)| edit_id == &id) {
                            active_draft = None;
                        }
                    }
                    ui.label(RichText::new(format!("{usage}x")).size(10.5).color(P.text_muted));
                    if ui.add(quiet_button("×")).on_hover_text("Hapus tag").clicked() {
                        command_service::open_taxonomy_delete(
                            state,
                            TaxonomyDeleteDraft {
                                kind: TaxonomyDeleteKind::Tag,
                                id: id.clone(),
                                name: name.clone(),
                                usage_count: usage,
                                replacement_id: None,
                            },
                        );
                    }
                });
            }
        });

    ui.ctx().data_mut(|d| {
        if let Some(draft) = active_draft {
            d.insert_temp(draft_key, draft);
        } else {
            d.remove::<(String, String)>(draft_key);
        }
    });
    if let Some((id, name)) = rename {
        command_service::rename_tag(state, &id, name);
    }
}

fn show_delete_confirmation(
    ui: &mut egui::Ui,
    state: &mut AppState,
    draft: &TaxonomyDeleteDraft,
) {
    let label = match draft.kind {
        TaxonomyDeleteKind::Category => "category",
        TaxonomyDeleteKind::Tag => "tag",
    };
    let mut replacement = draft.replacement_id.clone();
    ui.label(
        RichText::new(format!(
            "Hapus {label} '{}' yang digunakan pada {} command?",
            draft.name, draft.usage_count
        ))
        .strong()
        .color(P.warning),
    );
    ui.label(
        RichText::new("Pilih pengganti atau kosongkan relasi secara eksplisit:")
            .size(11.5)
            .color(P.text_muted),
    );

    let options: Vec<(String, String)> = match draft.kind {
        TaxonomyDeleteKind::Category => state
            .categories
            .iter()
            .filter(|c| c.id != draft.id)
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect(),
        TaxonomyDeleteKind::Tag => state
            .tags
            .iter()
            .filter(|t| t.id != draft.id)
            .map(|t| (t.id.clone(), t.name.clone()))
            .collect(),
    };
    let selected_text = replacement
        .as_deref()
        .and_then(|id| options.iter().find(|(o, _)| o == id).map(|(_, n)| n.as_str()))
        .unwrap_or("Kosongkan relasi")
        .to_string();

    egui::ComboBox::from_label("Replacement")
        .selected_text(selected_text)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut replacement, None, "Kosongkan relasi");
            for (id, name) in &options {
                ui.selectable_value(&mut replacement, Some(id.clone()), name);
            }
        });

    ui.horizontal(|ui| {
        if ui.add(quiet_button("Cancel")).clicked() {
            state.taxonomy_delete = None;
        }
        if ui.add(danger_button("Confirm Delete")).clicked() {
            if let Some(active) = state.taxonomy_delete.as_mut() {
                active.replacement_id = replacement;
            }
            command_service::confirm_delete_taxonomy(state);
        }
    });
}

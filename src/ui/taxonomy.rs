use crate::application::command_service;
use crate::state::{AppState, TaxonomyDeleteDraft, TaxonomyDeleteKind};
use crate::ui::{
    card_frame, compact_button, compact_danger_button, danger_button, h_rule, p, primary_button,
    table_frame,
};
use egui::{Frame, RichText, ScrollArea};

pub fn show_tab(ui: &mut egui::Ui, state: &mut AppState) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    card_frame(&ctx).show(ui, |ui| {
        ui.label(
            RichText::new("CATEGORIES & TAGS")
                .size(13.5)
                .strong()
                .color(pal.text),
        );
        ui.label(
            RichText::new("Categories and tags help organize commands for faster filtering.")
                .size(11.5)
                .color(pal.text_muted),
        );
        ui.add_space(6.0);
        h_rule(ui);
        ui.add_space(8.0);

        if let Some(draft) = state.taxonomy_delete.clone() {
            show_delete_confirmation(ui, state, &draft);
            ui.add_space(8.0);
            h_rule(ui);
            ui.add_space(8.0);
        }

        let compact = ui.available_width() < 680.0;
        if compact {
            show_categories(ui, state);
            ui.add_space(12.0);
            show_tags(ui, state);
        } else {
            ui.columns(2, |columns| {
                show_categories(&mut columns[0], state);
                show_tags(&mut columns[1], state);
            });
        }
    });
}

fn show_categories(ui: &mut egui::Ui, state: &mut AppState) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    ui.label(RichText::new("Categories").strong().size(13.0));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let input_w = (ui.available_width() - 95.0).max(120.0);
        ui.add(
            egui::TextEdit::singleline(&mut state.taxonomy_new_category)
                .hint_text("New category name...")
                .desired_width(input_w),
        );
        if ui.add(primary_button(&ctx, "+ Add")).clicked()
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

    table_frame(&ctx).show(ui, |ui| {
        Frame::NONE
            .fill(pal.table_header)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Category Name")
                            .size(11.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Used / Action")
                                .size(11.0)
                                .strong()
                                .color(pal.text_muted),
                        );
                    });
                });
            });
        h_rule(ui);

        ScrollArea::vertical()
            .id_salt("category_manage_scroll")
            .max_height((ui.available_height() - 16.0).max(160.0))
            .show(ui, |ui| {
                for (idx, (id, name)) in categories.iter().enumerate() {
                    let usage = command_service::category_usage_count(state, id);
                    let mut draft_name = match &active_draft {
                        Some((edit_id, text)) if edit_id == id => text.clone(),
                        _ => name.clone(),
                    };
                    Frame::NONE
                        .fill(if idx % 2 == 1 {
                            pal.surface_alt
                        } else {
                            pal.surface
                        })
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let w = (ui.available_width() - 95.0).max(100.0);
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut draft_name)
                                        .id_salt(format!("cat_{id}"))
                                        .desired_width(w),
                                );
                                if response.changed() {
                                    active_draft = Some((id.clone(), draft_name.clone()));
                                }
                                let committed = response.lost_focus()
                                    || (response.has_focus()
                                        && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                                if committed {
                                    if draft_name.trim() != name.trim() {
                                        rename = Some((id.clone(), draft_name.clone()));
                                    }
                                    if active_draft
                                        .as_ref()
                                        .is_some_and(|(edit_id, _)| edit_id == id)
                                    {
                                        active_draft = None;
                                    }
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.add(compact_danger_button(&ctx, "Delete")).clicked() {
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
                                        ui.label(
                                            RichText::new(format!("{usage}x"))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        );
                                    },
                                );
                            });
                        });
                    if idx + 1 < categories.len() {
                        h_rule(ui);
                    }
                }
            });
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
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    ui.label(RichText::new("Tags").strong().size(13.0));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let input_w = (ui.available_width() - 95.0).max(120.0);
        ui.add(
            egui::TextEdit::singleline(&mut state.taxonomy_new_tag)
                .hint_text("New tag name...")
                .desired_width(input_w),
        );
        if ui.add(primary_button(&ctx, "+ Add")).clicked()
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

    table_frame(&ctx).show(ui, |ui| {
        Frame::NONE
            .fill(pal.table_header)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Tag Name")
                            .size(11.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Used / Action")
                                .size(11.0)
                                .strong()
                                .color(pal.text_muted),
                        );
                    });
                });
            });
        h_rule(ui);

        ScrollArea::vertical()
            .id_salt("tag_manage_scroll")
            .max_height((ui.available_height() - 16.0).max(160.0))
            .show(ui, |ui| {
                for (idx, (id, name)) in tags.iter().enumerate() {
                    let usage = command_service::tag_usage_count(state, id);
                    let mut draft_name = match &active_draft {
                        Some((edit_id, text)) if edit_id == id => text.clone(),
                        _ => name.clone(),
                    };
                    Frame::NONE
                        .fill(if idx % 2 == 1 {
                            pal.surface_alt
                        } else {
                            pal.surface
                        })
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let w = (ui.available_width() - 95.0).max(100.0);
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut draft_name)
                                        .id_salt(format!("tag_{id}"))
                                        .desired_width(w),
                                );
                                if response.changed() {
                                    active_draft = Some((id.clone(), draft_name.clone()));
                                }
                                let committed = response.lost_focus()
                                    || (response.has_focus()
                                        && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                                if committed {
                                    if draft_name.trim() != name.trim() {
                                        rename = Some((id.clone(), draft_name.clone()));
                                    }
                                    if active_draft
                                        .as_ref()
                                        .is_some_and(|(edit_id, _)| edit_id == id)
                                    {
                                        active_draft = None;
                                    }
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.add(compact_danger_button(&ctx, "Delete")).clicked() {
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
                                        ui.label(
                                            RichText::new(format!("{usage}x"))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        );
                                    },
                                );
                            });
                        });
                    if idx + 1 < tags.len() {
                        h_rule(ui);
                    }
                }
            });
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
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let label = match draft.kind {
        TaxonomyDeleteKind::Category => "category",
        TaxonomyDeleteKind::Tag => "tag",
    };
    let mut replacement = draft.replacement_id.clone();
    Frame::NONE
        .fill(pal.warning_soft)
        .stroke(egui::Stroke::new(1.0, pal.warning))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "Delete {label} '{}' (used by {} command(s))?",
                    draft.name, draft.usage_count
                ))
                .strong()
                .color(pal.warning),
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
                .unwrap_or("Clear relationship")
                .to_string();

            ui.horizontal_wrapped(|ui| {
                ui.label("Replacement:");
                egui::ComboBox::from_id_salt("taxonomy_replacement")
                    .selected_text(selected_text)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut replacement, None, "Clear relationship");
                        for (id, name) in &options {
                            ui.selectable_value(&mut replacement, Some(id.clone()), name);
                        }
                    });
                if ui.add(compact_button(&ctx, "Cancel")).clicked() {
                    state.taxonomy_delete = None;
                }
                if ui.add(danger_button(&ctx, "Confirm Delete")).clicked() {
                    if let Some(active) = state.taxonomy_delete.as_mut() {
                        active.replacement_id = replacement;
                    }
                    command_service::confirm_delete_taxonomy(state);
                }
            });
        });
}

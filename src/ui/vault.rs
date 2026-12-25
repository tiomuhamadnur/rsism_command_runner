use crate::application::vault_service;
use crate::state::{AppState, VaultState};
use crate::ui::{P, card_frame, primary_button};
use egui::{Color32, CornerRadius, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let focus_id = egui::Id::unique("vault_master_focused");
    if state.vault.is_unlocked() {
        ctx.data_mut(|d| d.remove::<bool>(focus_id));
        return;
    }
    if let VaultState::Error(message) = &state.vault {
        let message = message.clone();
        egui::Modal::new(egui::Id::unique("vault_error_modal"))
            .frame(
                card_frame()
                    .inner_margin(22.0)
                    .fill(Color32::WHITE)
                    .corner_radius(CornerRadius::same(12)),
            )
            .backdrop_color(Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_max_width(440.0);
                ui.heading("Database Tidak Dapat Dibuka");
                ui.separator();
                ui.add_space(8.0);
                ui.label(RichText::new(message).color(P.danger));
                ui.label(
                    RichText::new("Periksa izin folder aplikasi dan pastikan folder data tidak read-only.")
                        .size(11.5)
                        .color(P.text_muted),
                );
            });
        return;
    }
    let is_setup = matches!(state.vault, VaultState::Setup);
    let mut draft = state.vault_draft.clone();
    let mut submit = false;

    egui::Modal::new(egui::Id::unique("vault_modal"))
        .frame(
            card_frame()
                .inner_margin(22.0)
                .fill(Color32::WHITE)
                .corner_radius(CornerRadius::same(12)),
        )
        .backdrop_color(Color32::from_black_alpha(140))
        .show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.heading(if is_setup {
                "Buat Master Password"
            } else {
                "Buka Kunci Credential"
            });
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                RichText::new(if is_setup {
                    "Master password melindungi credential SSH pada database portabel ini. Gunakan password yang kuat dan mudah diingat."
                } else {
                    "Masukkan master password untuk membuka credential store."
                })
                .size(12.0)
                .color(P.text_muted),
            );
            ui.add_space(10.0);

            egui::Grid::new("vault_grid")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Master Password *").strong());
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut draft.master)
                            .password(true)
                            .desired_width(270.0),
                    );
                    let already_focused =
                        ctx.data(|d| d.get_temp::<bool>(focus_id).unwrap_or(false));
                    if !already_focused {
                        response.request_focus();
                        ctx.data_mut(|d| d.insert_temp(focus_id, true));
                    }
                    ui.end_row();
                    if is_setup {
                        ui.label(RichText::new("Konfirmasi *").strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut draft.confirm)
                                .password(true)
                                .desired_width(270.0),
                        );
                        ui.end_row();
                    }
                });

            if let Some(error) = &draft.error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).color(P.danger).strong());
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Master password tidak disimpan dan tidak dapat direset. Jika hilang, credential SSH yang tersimpan tidak dapat dipulihkan; database harus dibuat ulang.",
                )
                .size(11.0)
                .color(P.warning),
            );
            ui.add_space(12.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 140.0).max(0.0));
                if ui
                    .add(primary_button(if is_setup {
                        "Buat & Buka Kunci"
                    } else {
                        "Buka Kunci"
                    }))
                    .clicked()
                {
                    submit = true;
                }
            });

            let pressed_enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if submit || pressed_enter {
                state.vault_draft = draft;
                vault_service::submit_vault_draft(state);
            } else {
                state.vault_draft = draft;
            }
        });
}

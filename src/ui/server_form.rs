use crate::application::{connection_service, server_service, vault_service};
use crate::state::{AppState, ServerFormMode};
use crate::ui::{h_rule, modal_frame, p, primary_button, secondary_button};
use egui::{Color32, Layout, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(draft) = state.server_draft.clone() else {
        return;
    };
    let pal = p(ctx);
    egui::Modal::new(egui::Id::unique("server_form_modal"))
        .frame(modal_frame(ctx))
        .backdrop_color(Color32::from_black_alpha(75))
        .show(ctx, |ui| {
            ui.set_max_width(480.0);
            ui.heading(
                RichText::new(match draft.mode {
                    ServerFormMode::Create => "Add Server",
                    ServerFormMode::Edit => "Edit Server",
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
            let mut revealed = false;

            egui::Grid::new("server_form_grid")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Server Name *").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut next.name)
                            .hint_text("RHEL-01")
                            .desired_width(300.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Host / IP *").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut next.host)
                            .hint_text("10.10.10.101")
                            .desired_width(300.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Port *").strong());
                    ui.add(egui::TextEdit::singleline(&mut next.port).desired_width(90.0));
                    ui.end_row();

                    ui.label(RichText::new("Username *").strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut next.username)
                            .hint_text("admin")
                            .desired_width(300.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("SSH Password").strong());
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut next.password)
                                .password(!next.show_password)
                                .hint_text(if draft.mode == ServerFormMode::Edit {
                                    "Leave blank to keep"
                                } else {
                                    "SSH password"
                                })
                                .desired_width(205.0),
                        );
                        if ui
                            .button(if next.show_password { "Hide" } else { "Show" })
                            .clicked()
                        {
                            next.show_password = !next.show_password;
                        }
                        if draft.mode == ServerFormMode::Edit
                            && state.vault.is_unlocked()
                            && ui
                                .button("From Vault")
                                .on_hover_text("Decrypt saved password for this server")
                                .clicked()
                        {
                            state.server_draft = Some(next.clone());
                            vault_service::reveal_server_password(state);
                            revealed = true;
                        }
                    });
                    ui.end_row();

                    if draft.mode == ServerFormMode::Edit {
                        let hk = connection_service::stored_fingerprint(
                            state,
                            next.host.trim(),
                            next.port.trim().parse::<u16>().unwrap_or(22),
                        )
                        .unwrap_or_else(|| "Not verified yet".to_string());
                        ui.label("Host Key");
                        ui.label(RichText::new(hk).size(11.0).monospace().color(pal.text_muted));
                        ui.end_row();
                    }

                    ui.label(RichText::new("Enabled").strong());
                    ui.checkbox(&mut next.enabled, "Server enabled for execution");
                    ui.end_row();
                });

            if revealed {
                return;
            }

            if let Some(error) = &next.error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).color(pal.danger).strong());
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Passwords are encrypted with AES-256-GCM (Argon2id key derived from master password) and never stored in plaintext.",
                )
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
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(primary_button(ctx, "Save Server")).clicked() {
                        submit = true;
                    }
                });
            });

            let pressed_enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if cancelled {
                state.server_draft = None;
            } else if submit || pressed_enter {
                state.server_draft = Some(next);
                server_service::save_server_draft(state);
            } else {
                state.server_draft = Some(next);
            }
        });
}

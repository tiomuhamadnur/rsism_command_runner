use crate::application::{connection_service, server_service, vault_service};
use crate::security::credential_store;
use crate::state::{AppState, ServerFormMode};
use crate::ui::{P, card_frame, primary_button, secondary_button, section_header};
use egui::{Color32, RichText};

pub fn show(ui: &mut egui::Ui, state: &mut AppState, compact: bool) {
    card_frame().show(ui, |ui| {
        section_header(ui, "Connection Details", state.selected_server().map(|s| s.name.as_str()));
        let Some(server) = state.selected_server() else {
            ui.label(RichText::new("Pilih atau tambahkan server untuk memulai.").color(P.text_muted));
            return;
        };

        let disabled = state.is_busy();
        let can_test = connection_service::can_test_connection(state);
        let host_key_label = connection_service::stored_fingerprint(state, &server.host, server.port)
            .unwrap_or_else(|| "Belum diverifikasi".to_string());
        let credential_label = match state.db.as_ref() {
            Some(conn) => match credential_store::has_credential(conn, &server.id) {
                Ok(true) => "Terenkripsi (AES-256-GCM)",
                Ok(false) => "Belum ada password",
                Err(_) => "Status credential tidak diketahui",
            },
            None => "Database tidak tersedia",
        };
        let (name, host, port, username, enabled) = (
            server.name.clone(),
            server.host.clone(),
            server.port,
            server.username.clone(),
            server.enabled,
        );

        if compact {
            field(ui, "Server Name", &name, false);
            field(ui, "Host / IP", &host, true);
            field(ui, "Port", &port.to_string(), true);
            field(ui, "Username", &username, true);
            field(ui, "Enabled", if enabled { "Yes" } else { "No" }, false);
        } else {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 130.0).max(220.0));
                    egui::Grid::new("server_details_grid")
                        .num_columns(2)
                        .spacing([18.0, 8.0])
                        .show(ui, |ui| {
                            field(ui, "Server Name", &name, false);
                            field(ui, "Host / IP", &host, true);
                            ui.end_row();
                            field(ui, "Port", &port.to_string(), true);
                            field(ui, "Username", &username, true);
                            ui.end_row();
                            field(ui, "Enabled", if enabled { "Yes" } else { "No" }, false);
                            field(ui, "Credential", credential_label, false);
                            ui.end_row();
                            field(ui, "Host Key", &host_key_label, true);
                            ui.end_row();
                        });
                });
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    if ui.add_enabled(!disabled, secondary_button("Edit Server")).clicked() {
                        server_service::start_edit_server(state);
                    }
                    ui.add_space(4.0);
                    if state.vault.is_unlocked()
                        && ui
                            .add_enabled(!disabled, secondary_button("Lihat Password"))
                            .on_hover_text("Dekripsi credential dari vault hanya saat diperlukan")
                            .clicked()
                    {
                        vault_service::reveal_server_password(state);
                    }
                    ui.add_space(4.0);
                    let test_label = if disabled {
                        "Testing..."
                    } else {
                        "Test Connection"
                    };
                    if ui
                        .add_enabled(can_test, secondary_button(test_label))
                        .on_hover_text("Uji koneksi SSH dan verifikasi host key")
                        .clicked()
                    {
                        connection_service::request_test_connection(state);
                    }
                });
            });
        }

        if compact {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(!disabled, secondary_button("Edit Server")).clicked() {
                    server_service::start_edit_server(state);
                }
                let test_label = if disabled {
                    "Testing..."
                } else {
                    "Test Connection"
                };
                if ui
                    .add_enabled(can_test, secondary_button(test_label))
                    .on_hover_text("Uji koneksi SSH dan verifikasi host key")
                    .clicked()
                {
                    connection_service::request_test_connection(state);
                }
            });
        }
    });
}

fn field(ui: &mut egui::Ui, label: &str, value: &str, monospace: bool) {
    ui.label(RichText::new(label).size(11.0).color(P.text_muted));
    ui.label(
        RichText::new(value)
            .size(13.0)
            .color(P.text)
            .monospace_if(monospace),
    );
}

trait MonospaceIf {
    fn monospace_if(self, enabled: bool) -> Self;
}

impl MonospaceIf for RichText {
    fn monospace_if(self, enabled: bool) -> Self {
        if enabled {
            self.monospace()
        } else {
            self
        }
    }
}

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(draft) = state.server_draft.clone() else {
        return;
    };
    egui::Modal::new(egui::Id::unique("server_form_modal"))
        .frame(modal_frame())
        .backdrop_color(Color32::from_black_alpha(70))
        .show(ctx, |ui| {
        ui.set_max_width(460.0);
        ui.heading(match draft.mode {
            ServerFormMode::Create => "Add Server",
            ServerFormMode::Edit => "Edit Server",
        });
        ui.separator();
        ui.add_space(4.0);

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

                ui.label(RichText::new("Password").strong());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut next.password)
                            .password(!next.show_password)
                            .hint_text(if draft.mode == ServerFormMode::Edit {
                                "Kosongkan untuk mempertahankan"
                            } else {
                                "Password SSH"
                            })
                            .desired_width(230.0),
                    );
                    if ui
                        .button(if next.show_password { "Hide" } else { "Show" })
                        .on_hover_text("Hanya mengubah tampilan input")
                        .clicked()
                    {
                        next.show_password = !next.show_password;
                    }
                    if draft.mode == ServerFormMode::Edit
                        && state.vault.is_unlocked()
                        && ui
                            .button("Isi dari Vault")
                            .on_hover_text("Dekripsi password tersimpan untuk server ini")
                            .clicked()
                    {
                        state.server_draft = Some(next.clone());
                        vault_service::reveal_server_password(state);
                        revealed = true;
                    }
                });
                ui.end_row();

                ui.label(RichText::new("Enabled").strong());
                ui.checkbox(&mut next.enabled, "");
                ui.end_row();
            });

        if revealed {
            return;
        }

        if let Some(error) = &next.error {
            ui.add_space(4.0);
            ui.label(RichText::new(error).color(P.danger).strong());
        }
        ui.label(
            RichText::new("Password dienkripsi AES-256-GCM dengan kunci Argon2id dari master password; tidak disimpan plaintext.")
                .size(11.0)
                .color(P.text_muted),
        );

        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                cancelled = true;
            }
            ui.add_space((ui.available_width() - 100.0).max(0.0));
            if ui.add(primary_button("Save Server")).clicked() {
                submit = true;
            }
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

fn modal_frame() -> egui::Frame {
    card_frame()
        .inner_margin(20.0)
        .fill(Color32::WHITE)
        .corner_radius(egui::CornerRadius::same(12))
}

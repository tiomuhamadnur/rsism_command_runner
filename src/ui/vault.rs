use crate::application::vault_service;
use crate::state::{AppState, VaultState};
use crate::ui::{
    APP_NAME, AUTHOR_NAME, LINKEDIN_URL, badge, draw_logo_mark, h_rule, p, primary_button,
    theme_toggle_button,
};
use egui::{CornerRadius, Frame, Layout, RichText, Stroke, Vec2};

pub fn show_screen(ui: &mut egui::Ui, state: &mut AppState) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let focus_id = egui::Id::unique("vault_master_focused");

    egui::Panel::bottom("vault_footer")
        .frame(
            Frame::NONE
                .fill(pal.canvas)
                .inner_margin(egui::Margin::symmetric(14, 10)),
        )
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 20.0),
                    Layout::left_to_right(egui::Align::Center)
                        .with_main_justify(false)
                        .with_main_align(egui::Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        ui.label(
                            RichText::new("Developed by")
                                .size(11.0)
                                .color(pal.text_muted),
                        );
                        ui.add(
                            egui::Hyperlink::from_label_and_url(
                                RichText::new(AUTHOR_NAME).size(11.0).strong(),
                                LINKEDIN_URL,
                            )
                            .open_in_new_tab(true),
                        );
                    },
                );
            });
        });

    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(pal.canvas))
        .show(ui, |ui| {
            // Subtle top-right theme toggle on lock/setup screen
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                ui.label(
                    RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .size(11.0)
                        .color(pal.text_muted),
                );
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(14.0);
                    if theme_toggle_button(ui, state.dark_mode).clicked() {
                        state.toggle_theme();
                    }
                });
            });

            // Scrollable container so the card never clips on shorter screens
            let avail_h = ui.available_height();
            let card_w = (ui.available_width() - 32.0).clamp(320.0, 420.0);
            let approx_card_h = if matches!(state.vault, VaultState::Setup) {
                500.0
            } else {
                390.0
            };
            let top_pad = ((avail_h - approx_card_h) * 0.42).max(8.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(top_pad);

                    ui.vertical_centered(|ui| {
                        Frame::NONE
                            .fill(pal.surface)
                            .stroke(Stroke::new(1.0, pal.border))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(egui::Margin::symmetric(28, 28))
                            .show(ui, |ui| {
                                ui.set_width(card_w - 56.0);

                        let error_msg = match &state.vault {
                            VaultState::Error(message) => Some(message.clone()),
                            _ => None,
                        };
                        if let Some(message) = error_msg {
                            show_error_card(ui, &message);
                            return;
                        }

                        let is_setup = matches!(state.vault, VaultState::Setup);

                        // Brand header
                        ui.vertical_centered(|ui| {
                            draw_logo_mark(ui, 52.0);
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new(APP_NAME)
                                    .size(20.0)
                                    .strong()
                                    .color(pal.text),
                            );
                            ui.add_space(4.0);
                            if is_setup {
                                badge(ui, "FIRST-TIME SETUP", pal.accent, pal.accent_soft);
                            } else {
                                badge(ui, "VAULT LOCKED", pal.warning, pal.warning_soft);
                            }
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(if is_setup {
                                    "Create a master password to encrypt your SSH credentials locally."
                                } else {
                                    "Enter your master password to unlock saved SSH credentials."
                                })
                                .size(12.5)
                                .color(pal.text_muted),
                            );
                        });

                        ui.add_space(18.0);
                        h_rule(ui);
                        ui.add_space(16.0);

                        let mut draft = state.vault_draft.clone();
                        let mut submit = false;
                        let field_w = ui.available_width();

                        // Master Password field
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Master Password").size(12.0).strong().color(pal.text));
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                let label = if draft.show_password { "Hide" } else { "Show" };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(label).size(11.0).color(pal.accent),
                                        )
                                        .fill(egui::Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                    )
                                    .clicked()
                                {
                                    draft.show_password = !draft.show_password;
                                }
                            });
                        });
                        ui.add_space(3.0);
                        let master_resp = ui.add_sized(
                            [field_w, 34.0],
                            egui::TextEdit::singleline(&mut draft.master)
                                .password(!draft.show_password)
                                .hint_text(if is_setup {
                                    "Minimum 8 characters"
                                } else {
                                    "Enter master password"
                                }),
                        );
                        let already_focused =
                            ctx.data(|d| d.get_temp::<bool>(focus_id).unwrap_or(false));
                        if !already_focused {
                            master_resp.request_focus();
                            ctx.data_mut(|d| d.insert_temp(focus_id, true));
                        }

                        if is_setup {
                            ui.add_space(4.0);
                            let len_ok = draft.master.len() >= 8;
                            let len_text = if draft.master.is_empty() {
                                "At least 8 characters required"
                            } else if len_ok {
                                "Length OK"
                            } else {
                                "Too short (minimum 8 characters)"
                            };
                            let len_color = if draft.master.is_empty() {
                                pal.text_muted
                            } else if len_ok {
                                pal.success
                            } else {
                                pal.warning
                            };
                            ui.label(RichText::new(len_text).size(11.0).color(len_color));

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new("Confirm Password")
                                    .size(12.0)
                                    .strong()
                                    .color(pal.text),
                            );
                            ui.add_space(3.0);
                            ui.add_sized(
                                [field_w, 34.0],
                                egui::TextEdit::singleline(&mut draft.confirm)
                                    .password(!draft.show_password)
                                    .hint_text("Re-enter master password"),
                            );
                            if !draft.confirm.is_empty() {
                                ui.add_space(3.0);
                                if draft.master == draft.confirm {
                                    ui.label(
                                        RichText::new("Passwords match")
                                            .size(11.0)
                                            .color(pal.success),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("Passwords do not match")
                                            .size(11.0)
                                            .color(pal.danger),
                                    );
                                }
                            }
                        }

                        if let Some(error) = &draft.error {
                            ui.add_space(10.0);
                            Frame::NONE
                                .fill(pal.danger_soft)
                                .stroke(Stroke::new(1.0, pal.danger_border))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(error)
                                            .size(12.0)
                                            .strong()
                                            .color(pal.danger),
                                    );
                                });
                        }

                        ui.add_space(16.0);
                        let cta_label = if is_setup {
                            "Create Vault & Continue"
                        } else {
                            "Unlock Vault"
                        };
                        if ui
                            .add_sized([field_w, 36.0], primary_button(&ctx, cta_label))
                            .clicked()
                        {
                            submit = true;
                        }

                        ui.add_space(14.0);
                        Frame::NONE
                            .fill(pal.surface_alt)
                            .stroke(Stroke::new(1.0, pal.border))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(
                                        "Encrypted with AES-256-GCM + Argon2id. The master password is never stored and cannot be recovered if lost.",
                                    )
                                    .size(10.8)
                                    .color(pal.text_muted),
                                );
                            });

                        let pressed_enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if submit || pressed_enter {
                            state.vault_draft = draft;
                            vault_service::submit_vault_draft(state);
                        } else {
                            state.vault_draft = draft;
                        }
                    });
                });
            });
        });
}

fn show_error_card(ui: &mut egui::Ui, message: &str) {
    let pal = p(ui.ctx());
    ui.vertical_centered(|ui| {
        draw_logo_mark(ui, 44.0);
        ui.add_space(10.0);
        ui.label(
            RichText::new("Database Could Not Be Opened")
                .size(17.0)
                .strong()
                .color(pal.text),
        );
        ui.add_space(8.0);
        Frame::NONE
            .fill(pal.danger_soft)
            .stroke(Stroke::new(1.0, pal.danger_border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.label(RichText::new(message).size(12.0).color(pal.danger));
            });
        ui.add_space(8.0);
        ui.label(
            RichText::new("Check folder permissions and ensure the data folder is writable.")
                .size(11.5)
                .color(pal.text_muted),
        );
    });
}

pub fn show_change_password_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(mut draft) = state.change_password_draft.clone() else {
        return;
    };
    let pal = p(ctx);
    egui::Modal::new(egui::Id::unique("change_master_pw_modal"))
        .frame(crate::ui::modal_frame(ctx))
        .backdrop_color(egui::Color32::from_black_alpha(80))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(
                RichText::new("Change Master Password")
                    .size(16.0)
                    .color(pal.text),
            );
            ui.add_space(4.0);
            h_rule(ui);
            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "All saved SSH credentials will be automatically re-encrypted with your new master password.",
                )
                .size(11.5)
                .color(pal.text_muted),
            );
            ui.add_space(10.0);

            let field_w = ui.available_width();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Current Password").size(12.0).strong());
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if draft.show_passwords { "Hide" } else { "Show" };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(lbl).size(11.0).color(pal.accent))
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        draft.show_passwords = !draft.show_passwords;
                    }
                });
            });
            ui.add_sized(
                [field_w, 32.0],
                egui::TextEdit::singleline(&mut draft.current)
                    .password(!draft.show_passwords)
                    .hint_text("Enter current master password"),
            );

            ui.add_space(8.0);
            ui.label(RichText::new("New Password").size(12.0).strong());
            ui.add_sized(
                [field_w, 32.0],
                egui::TextEdit::singleline(&mut draft.new_password)
                    .password(!draft.show_passwords)
                    .hint_text("Minimum 8 characters"),
            );

            ui.add_space(8.0);
            ui.label(RichText::new("Confirm New Password").size(12.0).strong());
            ui.add_sized(
                [field_w, 32.0],
                egui::TextEdit::singleline(&mut draft.confirm)
                    .password(!draft.show_passwords)
                    .hint_text("Re-enter new master password"),
            );

            if let Some(error) = &draft.error {
                ui.add_space(8.0);
                ui.label(RichText::new(error).size(12.0).strong().color(pal.danger));
            }

            ui.add_space(12.0);
            h_rule(ui);
            ui.add_space(8.0);

            let mut cancelled = false;
            let mut submit = false;
            ui.horizontal(|ui| {
                if ui.add(crate::ui::secondary_button(ctx, "Cancel")).clicked() {
                    cancelled = true;
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(primary_button(ctx, "Update Password")).clicked() {
                        submit = true;
                    }
                });
            });

            if cancelled {
                state.change_password_draft = None;
            } else if submit {
                state.change_password_draft = Some(draft);
                vault_service::submit_change_password(state);
            } else {
                state.change_password_draft = Some(draft);
            }
        });
}

pub fn show_reset_database_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(mut draft) = state.reset_db_draft.clone() else {
        return;
    };
    let pal = p(ctx);
    egui::Modal::new(egui::Id::unique("reset_database_modal"))
        .frame(crate::ui::modal_frame(ctx))
        .backdrop_color(egui::Color32::from_black_alpha(90))
        .show(ctx, |ui| {
            ui.set_width(410.0);
            ui.heading(RichText::new("Reset All Data").size(16.0).color(pal.danger));
            ui.add_space(4.0);
            h_rule(ui);
            ui.add_space(10.0);

            Frame::NONE
                .fill(pal.danger_soft)
                .stroke(Stroke::new(1.0, pal.danger_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(
                            "This permanently deletes ALL servers, saved SSH passwords, commands, categories, tags, host keys, execution history, and your master password. The app will return to a completely empty first-time setup.",
                        )
                        .size(12.0)
                        .color(pal.danger),
                    );
                });

            ui.add_space(10.0);
            ui.label(
                RichText::new("Type RESET (uppercase) to confirm:")
                    .size(12.0)
                    .strong(),
            );
            ui.add_space(3.0);
            ui.add_sized(
                [ui.available_width(), 32.0],
                egui::TextEdit::singleline(&mut draft.confirm_text).hint_text("RESET"),
            );

            if let Some(error) = &draft.error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).size(12.0).strong().color(pal.danger));
            }

            ui.add_space(12.0);
            h_rule(ui);
            ui.add_space(8.0);

            let confirmed = draft.confirm_text.trim() == "RESET";
            let mut cancelled = false;
            let mut submit = false;
            ui.horizontal(|ui| {
                if ui.add(crate::ui::secondary_button(ctx, "Cancel")).clicked() {
                    cancelled = true;
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(confirmed, crate::ui::danger_button(ctx, "Reset All Data"))
                        .clicked()
                    {
                        submit = true;
                    }
                });
            });

            if cancelled {
                state.reset_db_draft = None;
            } else if submit {
                state.reset_db_draft = Some(draft);
                vault_service::submit_reset_database(state);
            } else {
                state.reset_db_draft = Some(draft);
            }
        });
}

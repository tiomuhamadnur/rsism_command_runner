use crate::application::{connection_service, server_service};
use crate::domain::server::ConnectionStatus;
use crate::security::credential_store;
use crate::state::AppState;
use crate::ui::{
    badge, compact_button, compact_danger_button, draw_check_icon, h_rule, p, primary_button,
    status_dot, table_frame,
};
use egui::{CornerRadius, Frame, Layout, RichText, Stroke};

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let busy = state.is_busy();
    let checked_count = state.selected_servers().len();
    let total_count = state.servers.len();

    // Header
    ui.horizontal(|ui| {
        ui.label(RichText::new("SERVERS").size(12.0).strong().color(pal.text));
        badge(
            ui,
            &format!("{checked_count}/{total_count}"),
            if checked_count > 0 {
                pal.accent
            } else {
                pal.text_muted
            },
            if checked_count > 0 {
                pal.accent_soft
            } else {
                pal.surface_alt
            },
        );
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!busy, primary_button(&ctx, "+ Server"))
                .on_hover_text("Add a new SSH server configuration")
                .clicked()
            {
                server_service::start_create_server(state);
            }
        });
    });

    ui.add_space(6.0);
    // Search
    ui.add(
        egui::TextEdit::singleline(&mut state.server_search)
            .hint_text("Search name / IP / user...")
            .desired_width(ui.available_width()),
    );

    ui.add_space(5.0);
    // Bulk select row
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !busy && !state.servers.is_empty(),
                compact_button(&ctx, "Select All"),
            )
            .clicked()
        {
            server_service::set_visible_servers_checked(state, true);
        }
        if ui
            .add_enabled(!busy && checked_count > 0, compact_button(&ctx, "Clear"))
            .clicked()
        {
            server_service::set_visible_servers_checked(state, false);
        }
        let can_test = connection_service::can_test_connection(state);
        if ui
            .add_enabled(can_test, compact_button(&ctx, "Test"))
            .on_hover_text("Test SSH connection & host key for selected server(s)")
            .clicked()
        {
            connection_service::request_test_connection(state);
        }
    });

    ui.add_space(6.0);

    // Table inside bordered frame
    let footer_reserve = 78.0;
    let table_h = (ui.available_height() - footer_reserve).max(120.0);
    let visible: Vec<crate::domain::server::Server> =
        state.visible_servers().into_iter().cloned().collect();
    let focused_id = state.selected_server_id.clone();

    table_frame(&ctx).show(ui, |ui| {
        // Table Header
        Frame::NONE
            .fill(pal.table_header)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    draw_check_icon(ui, 13.0, pal.text_muted);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Server / Host")
                            .size(11.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Status")
                                .size(11.0)
                                .strong()
                                .color(pal.text_muted),
                        );
                    });
                });
            });
        h_rule(ui);

        egui::ScrollArea::vertical()
            .id_salt("server_table_scroll")
            .max_height((table_h - 28.0).max(80.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if visible.is_empty() {
                    ui.add_space(16.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(if state.servers.is_empty() {
                                "No servers yet."
                            } else {
                                "No matching servers."
                            })
                            .size(12.0)
                            .color(pal.text_muted),
                        );
                    });
                    ui.add_space(16.0);
                    return;
                }

                for (idx, server) in visible.iter().enumerate() {
                    let is_focused = focused_id.as_deref() == Some(server.id.as_str());
                    let bg = if server.selected {
                        pal.row_selected
                    } else if is_focused {
                        pal.surface_alt
                    } else {
                        pal.surface
                    };

                    let row_frame = Frame::NONE
                        .fill(bg)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut checked = server.selected;
                                let cb = ui.add_enabled(
                                    server.enabled && !busy,
                                    egui::Checkbox::new(&mut checked, ""),
                                );
                                if cb.changed() {
                                    server_service::toggle_server_checked(
                                        state,
                                        &server.id,
                                        checked,
                                    );
                                }

                                // Text/host region handles focus click without overlapping the checkbox
                                let text_resp = ui
                                    .vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&server.name)
                                                    .size(12.5)
                                                    .strong()
                                                    .color(if server.enabled {
                                                        if server.selected {
                                                            pal.accent
                                                        } else {
                                                            pal.text
                                                        }
                                                    } else {
                                                        pal.text_muted
                                                    }),
                                            );
                                            if !server.enabled {
                                                ui.label(
                                                    RichText::new("Off")
                                                        .size(10.0)
                                                        .color(pal.text_muted),
                                                );
                                            }
                                        });
                                        ui.label(
                                            RichText::new(format!(
                                                "{}@{}:{}",
                                                server.username, server.host, server.port
                                            ))
                                            .size(10.5)
                                            .monospace()
                                            .color(pal.text_muted),
                                        );
                                    })
                                    .response;

                                let click_resp = ui.interact(
                                    text_resp.rect,
                                    ui.scope_id().with(("srv_row_focus", &server.id)),
                                    egui::Sense::click(),
                                );
                                if click_resp.clicked() && !busy {
                                    server_service::select_server(state, server.id.clone());
                                }

                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (dot_color, tip) = match server.connection_status {
                                        ConnectionStatus::Online => (pal.success, "Online"),
                                        ConnectionStatus::Offline => (pal.danger, "Offline"),
                                        ConnectionStatus::Error => (pal.warning, "Error"),
                                        ConnectionStatus::Unknown => {
                                            (pal.border_strong, "Not tested yet")
                                        }
                                    };
                                    status_dot(ui, dot_color, tip);
                                });
                            });
                        });

                    if row_frame.response.hovered() && !server.selected {
                        ui.painter().rect_stroke(
                            row_frame.response.rect,
                            CornerRadius::same(0),
                            Stroke::new(1.0, pal.accent.linear_multiply(0.45)),
                            egui::StrokeKind::Inside,
                        );
                    }

                    if idx + 1 < visible.len() {
                        h_rule(ui);
                    }
                }
            });
    });

    ui.add_space(6.0);
    // Compact selected server inspector + actions
    Frame::NONE
        .fill(pal.surface_alt)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(8.0)
        .show(ui, |ui| {
            let Some(active) = state.selected_server().cloned() else {
                ui.label(
                    RichText::new("Select a server to view actions.")
                        .size(11.0)
                        .color(pal.text_muted),
                );
                return;
            };
            let has_pw = state
                .db
                .as_ref()
                .and_then(|conn| credential_store::has_credential(conn, &active.id).ok())
                .unwrap_or(false);
            let has_hk =
                connection_service::stored_fingerprint(state, &active.host, active.port).is_some();

            ui.horizontal(|ui| {
                ui.label(RichText::new(&active.name).strong().size(12.0));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let color_hk = if has_hk { pal.success } else { pal.warning };
                    let color_pw = if has_pw { pal.success } else { pal.danger };
                    status_dot(
                        ui,
                        color_hk,
                        if has_hk {
                            "Host key verified"
                        } else {
                            "Host key not verified"
                        },
                    );
                    ui.label(RichText::new("HK").size(10.0).color(pal.text_muted));
                    status_dot(
                        ui,
                        color_pw,
                        if has_pw {
                            "Password saved"
                        } else {
                            "Password not set"
                        },
                    );
                    ui.label(RichText::new("PW").size(10.0).color(pal.text_muted));
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy, compact_button(&ctx, "Edit")).clicked() {
                    server_service::start_edit_server(state);
                }
                if ui
                    .add_enabled(!busy && state.vault.is_unlocked(), compact_button(&ctx, "Test"))
                    .on_hover_text("Test connection for this server only")
                    .clicked()
                {
                    connection_service::request_test_servers(state, std::slice::from_ref(&active.id));
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!busy, compact_danger_button(&ctx, "Delete"))
                        .on_hover_text("Delete this server and its server-specific commands")
                        .clicked()
                    {
                        server_service::request_delete_server(state);
                    }
                });
            });
        });
}

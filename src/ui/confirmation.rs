use crate::application::{evidence_service, execution_service, server_service};
use crate::state::{AppState, ConfirmationKind};
use crate::ui::{
    badge, danger_button, h_rule, modal_frame, p, primary_button, secondary_button, table_frame,
};
use egui::{Color32, Frame, Layout, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(confirmation) = state.confirmation.clone() else {
        return;
    };
    egui::Modal::new(egui::Id::unique("confirmation_modal"))
        .frame(modal_frame(ctx))
        .backdrop_color(Color32::from_black_alpha(85))
        .show(ctx, |ui| {
            ui.set_max_width(560.0);
            match &confirmation {
                ConfirmationKind::Run {
                    server_ids,
                    command_ids,
                    ad_hoc_command,
                } => {
                    show_run_confirmation(
                        ui,
                        state,
                        server_ids,
                        command_ids,
                        ad_hoc_command.as_ref(),
                    );
                }
                ConfirmationKind::DeleteServer { server_id } => {
                    show_delete_server_confirmation(ui, state, server_id);
                }
                ConfirmationKind::OverwriteFile {
                    path,
                    content,
                    label,
                } => {
                    show_overwrite_confirmation(ui, state, path, content, label);
                }
            }
        });
}

fn show_run_confirmation(
    ui: &mut egui::Ui,
    state: &mut AppState,
    server_ids: &[String],
    command_ids: &[String],
    ad_hoc_command: Option<&(String, u64)>,
) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let servers: Vec<_> = server_ids
        .iter()
        .filter_map(|id| state.servers.iter().find(|s| s.id == *id))
        .collect();
    if servers.is_empty() {
        state.confirmation = None;
        return;
    }

    let cmd_names: Vec<(String, String)> = {
        let mut out: Vec<(String, String)> = command_ids
            .iter()
            .filter_map(|id| state.commands.iter().find(|c| c.id == *id))
            .map(|c| (c.name.clone(), c.command_text.clone()))
            .collect();
        if let Some((text, timeout)) = ad_hoc_command {
            out.push((format!("Custom ({timeout}s)"), text.clone()));
        }
        out
    };

    let eff = execution_service::effective_concurrency(state.max_concurrency, servers.len());

    ui.heading(
        RichText::new("Confirm Multi-Server Execution")
            .size(16.0)
            .color(pal.text),
    );
    ui.add_space(4.0);
    h_rule(ui);
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        badge(
            ui,
            &format!("{} target server(s)", servers.len()),
            pal.accent,
            pal.accent_soft,
        );
        badge(
            ui,
            &format!("{} command(s)", cmd_names.len()),
            pal.command,
            pal.command_soft,
        );
        badge(ui, &format!("Max parallel: {eff}"), pal.info, pal.info_soft);
    });
    ui.add_space(8.0);

    ui.label(RichText::new("Target servers:").strong().size(12.0));
    table_frame(&ctx).show(ui, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("confirm_servers_scroll")
            .max_height(130.0)
            .show(ui, |ui| {
                for (i, srv) in servers.iter().enumerate() {
                    Frame::NONE
                        .fill(if i % 2 == 1 {
                            pal.surface_alt
                        } else {
                            pal.surface
                        })
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&srv.name).strong().size(12.0));
                                ui.label(
                                    RichText::new(format!("{}@{}", srv.username, srv.address()))
                                        .size(11.0)
                                        .monospace()
                                        .color(pal.text_muted),
                                );
                            });
                        });
                    if i + 1 < servers.len() {
                        h_rule(ui);
                    }
                }
            });
    });

    ui.add_space(8.0);
    ui.label(
        RichText::new("Commands to execute (sequentially per server):")
            .strong()
            .size(12.0),
    );
    table_frame(&ctx).show(ui, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("confirm_cmds_scroll")
            .max_height(130.0)
            .show(ui, |ui| {
                for (i, (name, cmd)) in cmd_names.iter().enumerate() {
                    Frame::NONE
                        .fill(if i % 2 == 1 {
                            pal.surface_alt
                        } else {
                            pal.surface
                        })
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{}. {name}", i + 1))
                                        .strong()
                                        .size(12.0),
                                );
                                ui.label(
                                    RichText::new(cmd)
                                        .size(11.0)
                                        .monospace()
                                        .color(pal.command),
                                );
                            });
                        });
                    if i + 1 < cmd_names.len() {
                        h_rule(ui);
                    }
                }
            });
    });

    ui.add_space(8.0);
    ui.label(
        RichText::new(
            "WARNING: Commands run directly via SSH. Within each server, the queue stops on error (stop-on-failure).",
        )
        .size(11.0)
        .color(pal.warning)
        .strong(),
    );

    ui.add_space(10.0);
    h_rule(ui);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.add(secondary_button(&ctx, "Cancel")).clicked() {
            state.confirmation = None;
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(primary_button(&ctx, "Confirm & Run")).clicked() {
                let s_ids = server_ids.to_vec();
                let c_ids = command_ids.to_vec();
                let ad_hoc = ad_hoc_command.cloned();
                state.confirmation = None;
                execution_service::start_execution(state, &s_ids, &c_ids, ad_hoc);
            }
        });
    });
}

fn show_delete_server_confirmation(ui: &mut egui::Ui, state: &mut AppState, server_id: &str) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let Some(server) = state.servers.iter().find(|s| s.id == server_id) else {
        state.confirmation = None;
        return;
    };
    let command_count = state
        .commands
        .iter()
        .filter(|c| c.server_ids.len() == 1 && c.server_ids[0] == server_id)
        .count();

    ui.heading(RichText::new("Delete Server").size(16.0).color(pal.text));
    ui.add_space(4.0);
    h_rule(ui);
    ui.add_space(8.0);
    ui.label(format!(
        "Delete server '{}' along with {command_count} server-specific command(s)? Global commands and execution history will be preserved.",
        server.name
    ));
    ui.add_space(12.0);
    h_rule(ui);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.add(secondary_button(&ctx, "Cancel")).clicked() {
            state.confirmation = None;
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(danger_button(&ctx, "Delete Server")).clicked() {
                state.confirmation = None;
                server_service::delete_server(state, server_id);
            }
        });
    });
}

fn show_overwrite_confirmation(
    ui: &mut egui::Ui,
    state: &mut AppState,
    path: &std::path::Path,
    content: &str,
    label: &str,
) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    ui.heading(RichText::new("File Already Exists").size(16.0).color(pal.text));
    ui.add_space(4.0);
    h_rule(ui);
    ui.add_space(8.0);
    ui.label("Overwrite the following file?");
    ui.label(
        RichText::new(path.display().to_string())
            .monospace()
            .size(12.0),
    );
    ui.add_space(12.0);
    h_rule(ui);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.add(secondary_button(&ctx, "Cancel")).clicked() {
            state.confirmation = None;
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(danger_button(&ctx, "Overwrite")).clicked() {
                state.confirmation = None;
                match evidence_service::save_text(path, content) {
                    Ok(()) => state.log(
                        crate::domain::execution::LogLevel::Success,
                        format!("{label} saved: {}", path.display()),
                    ),
                    Err(err) => state.log(
                        crate::domain::execution::LogLevel::Error,
                        format!("Failed to save file: {err}"),
                    ),
                }
            }
        });
    });
}

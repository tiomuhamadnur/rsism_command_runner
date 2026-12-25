use crate::application::{execution_service, evidence_service, server_service};
use crate::state::{AppState, ConfirmationKind};
use crate::ui::{P, card_frame, danger_button, primary_button, secondary_button};
use egui::{Color32, CornerRadius, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(confirmation) = state.confirmation.clone() else {
        return;
    };
    egui::Modal::new(egui::Id::unique("confirmation_modal"))
        .frame(
            card_frame()
                .inner_margin(20.0)
                .fill(Color32::WHITE)
                .corner_radius(CornerRadius::same(12)),
        )
        .backdrop_color(Color32::from_black_alpha(80))
        .show(ctx, |ui| {
            ui.set_max_width(520.0);
            match &confirmation {
            ConfirmationKind::Run {
                server_id,
                command_ids,
            } => {
                show_run_confirmation(ui, state, server_id, command_ids);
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
    server_id: &str,
    command_ids: &[String],
) {
    let Some(server) = state.servers.iter().find(|s| s.id == server_id) else {
        state.confirmation = None;
        return;
    };
    let names: Vec<String> = state
        .commands
        .iter()
        .filter(|c| command_ids.contains(&c.id))
        .map(|c| c.name.clone())
        .collect();

    ui.heading("Confirm Execution");
    ui.separator();
    ui.add_space(4.0);
    egui::Grid::new("confirm_run_grid")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            ui.label("Server");
            ui.label(RichText::new(&server.name).strong());
            ui.end_row();
            ui.label("Host & Port");
            ui.label(RichText::new(server.address()).monospace());
            ui.end_row();
            ui.label("Username");
            ui.label(RichText::new(&server.username).monospace());
            ui.end_row();
            ui.label("Commands");
            ui.label(RichText::new(format!("{} command terpilih", names.len())).strong());
            ui.end_row();
        });
    ui.add_space(8.0);
    ui.label(RichText::new("Command yang akan dijalankan:").strong());
    for (index, name) in names.iter().enumerate() {
        ui.label(
            RichText::new(format!("{}. {}", index + 1, name))
                .size(12.5)
                .color(P.text),
        );
    }
    ui.add_space(8.0);
    ui.label(
        RichText::new("PERINGATAN: Command akan dijalankan pada server tujuan melalui SSH. Pastikan command aman dan sudah diverifikasi.")
            .size(11.5)
            .color(P.warning)
            .strong(),
    );
    ui.add_space(12.0);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.add(secondary_button("Cancel")).clicked() {
            state.confirmation = None;
        }
        ui.add_space((ui.available_width() - 150.0).max(0.0));
        if ui.add(primary_button("Confirm and Run")).clicked() {
            state.confirmation = None;
            execution_service::start_execution(state, server_id, command_ids);
        }
    });
}

fn show_delete_server_confirmation(
    ui: &mut egui::Ui,
    state: &mut AppState,
    server_id: &str,
) {
    let Some(server) = state.servers.iter().find(|s| s.id == server_id) else {
        state.confirmation = None;
        return;
    };
    let command_count = state
        .commands
        .iter()
        .filter(|c| c.server_id == server_id)
        .count();

    ui.heading("Delete Server");
    ui.separator();
    ui.label(format!(
        "Hapus server '{}' beserta {} command terkait? Riwayat eksekusi tidak terpengaruh.",
        server.name, command_count
    ));
    ui.add_space(12.0);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.add(secondary_button("Cancel")).clicked() {
            state.confirmation = None;
        }
        ui.add_space((ui.available_width() - 110.0).max(0.0));
        if ui.add(danger_button("Delete Server")).clicked() {
            state.confirmation = None;
            server_service::delete_server(state, server_id);
        }
    });
}

fn show_overwrite_confirmation(
    ui: &mut egui::Ui,
    state: &mut AppState,
    path: &std::path::Path,
    content: &str,
    label: &str,
) {
    ui.heading("File Sudah Ada");
    ui.separator();
    ui.label("Timpa file berikut?");
    ui.label(RichText::new(path.display().to_string()).monospace().size(12.0));
    ui.add_space(12.0);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.add(secondary_button("Cancel")).clicked() {
            state.confirmation = None;
        }
        ui.add_space((ui.available_width() - 110.0).max(0.0));
        if ui.add(danger_button("Overwrite")).clicked() {
            state.confirmation = None;
            match evidence_service::save_text(path, content) {
                Ok(()) => state.log(
                    crate::domain::execution::LogLevel::Success,
                    format!("{label} disimpan: {}", path.display()),
                ),
                Err(err) => state.log(
                    crate::domain::execution::LogLevel::Error,
                    format!("Gagal menyimpan file: {err}"),
                ),
            }
        }
    });
}

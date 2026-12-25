use crate::application::server_service;
use crate::domain::server::ConnectionStatus;
use crate::state::AppState;
use crate::ui::{P, badge, danger_button, quiet_button, secondary_button};
use egui::{CornerRadius, Frame, RichText, Stroke};

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("SERVERS").size(12.0).strong().color(P.text_muted));
        ui.add_space((ui.available_width() - 88.0).max(0.0));
        ui.label(RichText::new(format!("{}", state.servers.len())).size(11.0).color(P.text_muted));
    });
    ui.add_space(6.0);

    if ui.add_sized([ui.available_width(), 30.0], secondary_button("+ Add Server"))
        .on_hover_text("Tambah konfigurasi server baru")
        .clicked()
    {
        server_service::start_create_server(state);
    }
    ui.add_space(8.0);

    let busy = state.is_busy();
    let servers = state.servers.clone();
    egui::ScrollArea::vertical()
        .id_salt("server_list_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for server in &servers {
                let selected = state.selected_server_id.as_deref() == Some(server.id.as_str());
                let fill = if selected { P.accent_soft } else { P.surface_alt };
                let stroke = if selected {
                    Stroke::new(1.0, P.accent)
                } else {
                    Stroke::new(1.0, P.border)
                };
                let response = Frame::default()
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&server.name)
                                    .strong()
                                    .color(if selected { P.accent } else { P.text }),
                            );
                            if !server.enabled {
                                ui.label(RichText::new("Nonaktif").size(10.0).color(P.text_muted));
                            }
                        });
                        ui.label(
                            RichText::new(format!("{}:{}", server.host, server.port))
                                .size(11.5)
                                .monospace()
                                .color(P.text_muted),
                        );
                        ui.add_space(3.0);
                        let (fg, bg) = match server.connection_status {
                            ConnectionStatus::Unknown => (P.text_muted, P.surface),
                            ConnectionStatus::Online => (P.success, P.success_soft),
                            ConnectionStatus::Offline => (P.danger, P.danger_soft),
                            ConnectionStatus::Error => (P.warning, P.warning_soft),
                        };
                        badge(ui, &format!("Status: {}", server.connection_status), fg, bg);
                    })
                    .response;

                if response.clicked() && !busy {
                    server_service::select_server(state, server.id.clone());
                }
                ui.add_space(6.0);
            }
        });

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let can_edit = state.selected_server().is_some() && !busy;
        if ui.add_enabled(can_edit, quiet_button("Edit")).clicked() {
            server_service::start_edit_server(state);
        }
        if ui
            .add_enabled(can_edit, danger_button("Delete"))
            .on_hover_text("Hapus server beserta command terkait")
            .clicked()
        {
            server_service::request_delete_server(state);
        }
    });
    ui.add_space(4.0);
    // Test Connection ada di panel Connection Details (Phase 4).
}

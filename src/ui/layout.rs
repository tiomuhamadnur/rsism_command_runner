use crate::application::vault_service;
use crate::state::{AppState, AppStatus, VaultState};
use crate::ui::{AUTHOR_NAME, LINKEDIN_URL, P, badge, command_list, console, secondary_button, server_form, server_list};
use egui::{Color32, CornerRadius, Frame, Panel, RichText, Stroke};

pub fn show(state: &mut AppState, ui: &mut egui::Ui) {
    let available_width = ui.ctx().viewport_rect().width();
    let sidebar_width = if available_width < 700.0 { 200.0 } else { 250.0 };

    Panel::top("app_header")
        .exact_size(60.0)
        .frame(
            Frame::default()
                .fill(P.surface)
                .stroke(Stroke::new(1.0, P.border))
                .inner_margin(egui::Margin::symmetric(16, 8)),
        )
        .show(ui, |ui| {
            show_header(state, ui);
        });

    Panel::bottom("app_footer")
        .exact_size(36.0)
        .frame(
            Frame::default()
                .fill(P.surface)
                .stroke(Stroke::new(1.0, P.border))
                .inner_margin(egui::Margin::symmetric(16, 6)),
        )
        .show(ui, |ui| {
            show_footer(state, ui);
        });

    Panel::left("server_sidebar")
        .resizable(true)
        .min_size(190.0)
        .max_size(320.0)
        .default_size(sidebar_width)
        .frame(
            Frame::default()
                .fill(P.surface)
                .stroke(Stroke::NONE)
                .inner_margin(14.0),
        )
        .show(ui, |ui| {
            server_list::show(ui, state);
        });

    egui::CentralPanel::default()
        .frame(Frame::default().fill(P.canvas).inner_margin(14.0))
        .show(ui, |ui| {
            let compact = ui.available_width() < 680.0;
            let command_height = (ui.available_height() * 0.42).clamp(175.0, 360.0);
            ui.vertical(|ui| {
                server_form::show(ui, state, compact);
                ui.add_space(12.0);
                command_list::show(ui, state, command_height);
                ui.add_space(12.0);
                console::show(ui, state);
            });
        });
}

fn show_header(state: &mut AppState, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        Frame::NONE
            .fill(P.accent)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.label(RichText::new("RIM").color(Color32::WHITE).strong().size(13.0));
            });
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.label(RichText::new("RIM Command Runner").strong().size(16.0));
            ui.label(
                RichText::new(format!(
                    "Versi {}  •  Portable SSH Command Runner",
                    env!("CARGO_PKG_VERSION")
                ))
                .size(11.0)
                .color(P.text_muted),
            );
        });

        ui.add_space((ui.available_width() - 410.0).max(0.0));
        if ui
            .add(secondary_button("History"))
            .on_hover_text("Lihat riwayat eksekusi dan ekspor ulang evidence")
            .clicked()
        {
            crate::application::history_service::open_history(state);
        }
        ui.add_space(8.0);
        let (vault_label, fg, bg) = match state.vault {
            VaultState::Setup => ("Vault: Setup", P.warning, P.warning_soft),
            VaultState::Locked => ("Vault: Locked", P.danger, P.danger_soft),
            VaultState::Unlocked(_) => ("Vault: Unlocked", P.success, P.success_soft),
            VaultState::Error(_) => ("Vault: Error", P.danger, P.danger_soft),
        };
        badge(ui, vault_label, fg, bg);
        ui.add_space(8.0);
        if state.vault.is_unlocked() && ui.add(secondary_button("Lock")).clicked() {
            vault_service::lock_vault(state);
        }
        ui.add_space(8.0);
        let (fg, bg) = status_colors(state.status);
        badge(ui, &state.status.to_string(), fg, bg);
    });
}

fn show_footer(state: &AppState, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} server  •  {} command dipilih",
                state.servers.len(),
                state.selected_commands().len()
            ))
            .size(11.5)
            .color(P.text_muted),
        );
        if let Some(active) = &state.active_execution {
            ui.label(
                RichText::new(format!(
                    "•  {} {}/{}",
                    active.server_label, active.finished, active.total
                ))
                .size(11.5)
                .color(P.accent),
            );
        }
        ui.add_space((ui.available_width() - 210.0).max(0.0));
        ui.label(RichText::new("Developed by").size(11.5).color(P.text_muted));
        let link = ui
            .add(
                egui::Hyperlink::from_label_and_url(
                    RichText::new(AUTHOR_NAME).size(11.5).strong(),
                    LINKEDIN_URL,
                )
                .open_in_new_tab(true),
            )
            .on_hover_text(format!("Buka LinkedIn: {LINKEDIN_URL}"));
        if link.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    });
}

pub fn status_colors(status: AppStatus) -> (Color32, Color32) {
    match status {
        AppStatus::Ready => (P.info, P.info_soft),
        AppStatus::Connecting | AppStatus::Authenticating | AppStatus::Running => {
            (P.accent, P.accent_soft)
        }
        AppStatus::Cancelling | AppStatus::Partial => (P.warning, P.warning_soft),
        AppStatus::Completed => (P.success, P.success_soft),
        AppStatus::Failed => (P.danger, P.danger_soft),
    }
}

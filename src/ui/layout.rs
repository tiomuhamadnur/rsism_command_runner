use crate::application::{history_service, vault_service};
use crate::state::{AppState, AppStatus, AppTab, VaultState};
use crate::ui::{
    AUTHOR_NAME, LINKEDIN_URL, P, badge, command_list, console, history, secondary_button,
    server_list, taxonomy,
};
use egui::{Color32, CornerRadius, Frame, Layout, Panel, RichText, Stroke};

pub fn show(state: &mut AppState, ui: &mut egui::Ui) {
    let vw = ui.ctx().viewport_rect().width();
    let sidebar_width = if vw < 900.0 {
        220.0
    } else if vw < 1200.0 {
        265.0
    } else {
        295.0
    };

    Panel::top("app_header")
        .frame(
            Frame::default()
                .fill(P.surface)
                .stroke(Stroke::new(1.0, P.border))
                .inner_margin(egui::Margin::symmetric(14, 8)),
        )
        .show(ui, |ui| {
            show_header(state, ui);
        });

    Panel::bottom("app_footer")
        .frame(
            Frame::default()
                .fill(P.surface)
                .stroke(Stroke::new(1.0, P.border))
                .inner_margin(egui::Margin::symmetric(14, 5)),
        )
        .show(ui, |ui| {
            show_footer(state, ui);
        });

    if state.tab == AppTab::Run {
        Panel::left("server_sidebar")
            .resizable(true)
            .min_size(200.0)
            .max_size(380.0)
            .default_size(sidebar_width)
            .frame(
                Frame::default()
                    .fill(P.surface)
                    .stroke(Stroke::new(1.0, P.border))
                    .inner_margin(10.0),
            )
            .show(ui, |ui| {
                server_list::show(ui, state);
            });
    }

    egui::CentralPanel::default()
        .frame(Frame::default().fill(P.canvas).inner_margin(12.0))
        .show(ui, |ui| match state.tab {
            AppTab::Run => show_run_workspace(ui, state),
            AppTab::History => history::show_tab(ui, state),
            AppTab::Taxonomy => taxonomy::show_tab(ui, state),
        });
}

fn show_header(state: &mut AppState, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        // Left: Brand + Tabs
        Frame::NONE
            .fill(P.accent)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.label(RichText::new("RIM").color(Color32::WHITE).strong().size(12.5));
            });
        ui.label(RichText::new("Command Runner").strong().size(15.0).color(P.text));
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);

        nav_tab(ui, state, AppTab::Run, "Eksekusi");
        if nav_tab(ui, state, AppTab::History, "Riwayat") {
            let _ = history_service::reload_history(state);
        }
        nav_tab(ui, state, AppTab::Taxonomy, "Kategori & Tag");

        // Right: Vault & App Status
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let (fg, bg) = status_colors(state.status);
            badge(ui, &status_label_id(state.status), fg, bg);

            if state.vault.is_unlocked()
                && ui
                    .add(secondary_button("Kunci Vault"))
                    .on_hover_text("Kunci kembali credential store")
                    .clicked()
            {
                vault_service::lock_vault(state);
            }

            let (vault_label, vfg, vbg) = match state.vault {
                VaultState::Setup => ("Vault: Setup", P.warning, P.warning_soft),
                VaultState::Locked => ("Vault: Terkunci", P.danger, P.danger_soft),
                VaultState::Unlocked(_) => ("Vault: Aktif", P.success, P.success_soft),
                VaultState::Error(_) => ("Vault: Error", P.danger, P.danger_soft),
            };
            badge(ui, vault_label, vfg, vbg);
        });
    });
}

fn nav_tab(ui: &mut egui::Ui, state: &mut AppState, tab: AppTab, label: &str) -> bool {
    let active = state.tab == tab;
    let btn = egui::Button::new(
        RichText::new(label)
            .size(12.5)
            .strong()
            .color(if active { P.accent } else { P.text_muted }),
    )
    .fill(if active { P.row_selected } else { Color32::TRANSPARENT })
    .stroke(if active {
        Stroke::new(1.0, P.accent)
    } else {
        Stroke::new(1.0, Color32::TRANSPARENT)
    })
    .corner_radius(CornerRadius::same(5))
    .min_size(egui::vec2(0.0, 27.0));
    if ui.add(btn).clicked() {
        state.tab = tab;
        return true;
    }
    false
}

fn show_run_workspace(ui: &mut egui::Ui, state: &mut AppState) {
    let total_h = ui.available_height();
    if state.console_expanded {
        command_list::show_action_bar(ui, state);
        ui.add_space(8.0);
        console::show(ui, state, (ui.available_height() - 2.0).max(200.0));
        return;
    }

    let cmd_table_h = (total_h * 0.40).clamp(130.0, 320.0);
    command_list::show_action_bar(ui, state);
    ui.add_space(8.0);
    command_list::show_table_card(ui, state, cmd_table_h);
    ui.add_space(8.0);
    let term_h = (ui.available_height() - 2.0).max(160.0);
    console::show(ui, state, term_h);
}

fn show_footer(state: &AppState, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        let srv_sel = state.selected_servers().len();
        let srv_total = state.servers.len();
        let cmd_sel = state.selected_commands().len();
        ui.label(
            RichText::new(format!(
                "{srv_sel}/{srv_total} server dipilih  |  {cmd_sel} command dipilih"
            ))
            .size(11.0)
            .color(P.text_muted),
        );
        if let Some(active) = &state.active_execution {
            ui.label(
                RichText::new(format!(
                    "|  Progres: {}/{} server ({}/{} tugas)",
                    active.done_servers(),
                    active.total_servers(),
                    active.finished,
                    active.total
                ))
                .size(11.0)
                .strong()
                .color(P.accent),
            );
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let link = ui
                .add(
                    egui::Hyperlink::from_label_and_url(
                        RichText::new(AUTHOR_NAME).size(11.0).strong(),
                        LINKEDIN_URL,
                    )
                    .open_in_new_tab(true),
                )
                .on_hover_text(format!("Buka LinkedIn: {LINKEDIN_URL}"));
            if link.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.label(RichText::new("Dikembangkan oleh").size(11.0).color(P.text_muted));
            ui.label(
                RichText::new(format!("v{}  •", env!("CARGO_PKG_VERSION")))
                    .size(11.0)
                    .color(P.text_muted),
            );
        });
    });
}

pub fn status_label_id(status: AppStatus) -> String {
    match status {
        AppStatus::Ready => "Siap".to_string(),
        AppStatus::Connecting => "Menghubungkan...".to_string(),
        AppStatus::Authenticating => "Autentikasi...".to_string(),
        AppStatus::Running => "Berjalan...".to_string(),
        AppStatus::Cancelling => "Membatalkan...".to_string(),
        AppStatus::Completed => "Selesai".to_string(),
        AppStatus::Partial => "Sebagian".to_string(),
        AppStatus::Failed => "Gagal".to_string(),
    }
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

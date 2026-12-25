use crate::application::{history_service, vault_service};
use crate::state::{AppState, AppStatus, AppTab, VaultState};
use crate::ui::{
    APP_NAME, AUTHOR_NAME, LINKEDIN_URL, badge, command_list, console, draw_logo_mark, history, p,
    secondary_button, server_list, taxonomy, theme_toggle_button,
};
use egui::{Color32, CornerRadius, CursorIcon, Frame, Layout, Panel, RichText, Sense, Stroke};

pub fn show(state: &mut AppState, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let vw = ctx.viewport_rect().width();
    let sidebar_width = if vw < 900.0 {
        220.0
    } else if vw < 1200.0 {
        265.0
    } else {
        295.0
    };

    let console_fullscreen = state.tab == AppTab::Run && state.console_expanded;

    if !console_fullscreen {
        Panel::top("app_header")
            .frame(
                Frame::default()
                    .fill(pal.surface)
                    .stroke(Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ui, |ui| {
                show_header(state, ui);
            });

        Panel::bottom("app_footer")
            .frame(
                Frame::default()
                    .fill(pal.surface)
                    .stroke(Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(14, 5)),
            )
            .show(ui, |ui| {
                show_footer(state, ui);
            });

        if state.tab == AppTab::Run {
            Panel::left("server_sidebar")
                .resizable(true)
                .min_size(200.0)
                .max_size(400.0)
                .default_size(sidebar_width)
                .frame(
                    Frame::default()
                        .fill(pal.surface)
                        .stroke(Stroke::new(1.0, pal.border))
                        .inner_margin(10.0),
                )
                .show(ui, |ui| {
                    server_list::show(ui, state);
                });
        }
    }

    egui::CentralPanel::default()
        .frame(
            Frame::default()
                .fill(if console_fullscreen {
                    pal.term_bg
                } else {
                    pal.canvas
                })
                .inner_margin(if console_fullscreen { 6.0 } else { 12.0 }),
        )
        .show(ui, |ui| match state.tab {
            AppTab::Run => show_run_workspace(ui, state),
            AppTab::History => history::show_tab(ui, state),
            AppTab::Taxonomy => taxonomy::show_tab(ui, state),
        });
}

fn show_header(state: &mut AppState, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    ui.horizontal_wrapped(|ui| {
        // Left: Brand + Tabs
        draw_logo_mark(ui, 26.0);
        ui.add_space(2.0);
        ui.label(RichText::new(APP_NAME).strong().size(14.5).color(pal.text));
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);

        nav_tab(ui, state, AppTab::Run, "Execute");
        if nav_tab(ui, state, AppTab::History, "History") {
            let _ = history_service::reload_history(state);
        }
        nav_tab(ui, state, AppTab::Taxonomy, "Categories & Tags");

        // Right: Theme toggle, Vault & App Status
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if theme_toggle_button(ui, state.dark_mode).clicked() {
                state.toggle_theme();
            }

            let (fg, bg) = status_colors(&ctx, state.status);
            badge(ui, &status_label(state.status), fg, bg);

            if state.vault.is_unlocked()
                && ui
                    .add(secondary_button(&ctx, "Lock Vault"))
                    .on_hover_text("Lock the credential store again")
                    .clicked()
            {
                vault_service::lock_vault(state);
            }

            if state.vault.is_unlocked()
                && ui
                    .add(secondary_button(&ctx, "Change Password"))
                    .on_hover_text("Change master password and re-encrypt saved SSH credentials")
                    .clicked()
            {
                vault_service::open_change_password(state);
            }

            if ui
                .add_enabled(!state.is_busy(), crate::ui::danger_button(&ctx, "Reset DB"))
                .on_hover_text("Delete all database data and start fresh")
                .clicked()
            {
                vault_service::open_reset_database(state);
            }

            let (vault_label, vfg, vbg) = match state.vault {
                VaultState::Setup => ("Vault: Setup", pal.warning, pal.warning_soft),
                VaultState::Locked => ("Vault: Locked", pal.danger, pal.danger_soft),
                VaultState::Unlocked(_) => ("Vault: Unlocked", pal.success, pal.success_soft),
                VaultState::Error(_) => ("Vault: Error", pal.danger, pal.danger_soft),
            };
            badge(ui, vault_label, vfg, vbg);
        });
    });
}

fn nav_tab(ui: &mut egui::Ui, state: &mut AppState, tab: AppTab, label: &str) -> bool {
    let pal = p(ui.ctx());
    let active = state.tab == tab;
    let btn = egui::Button::new(
        RichText::new(label)
            .size(12.5)
            .strong()
            .color(if active { pal.accent } else { pal.text_muted }),
    )
    .fill(if active {
        pal.row_selected
    } else {
        Color32::TRANSPARENT
    })
    .stroke(if active {
        Stroke::new(1.0, pal.accent)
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
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);

    if state.console_expanded {
        let full_h = (ui.available_height() - 2.0).max(200.0);
        console::show(ui, state, full_h);
        return;
    }

    command_list::show_action_bar(ui, state);
    ui.add_space(6.0);

    // Draggable vertical splitter between command table and terminal console
    let splitter_h = 10.0;
    let total_split_h = (ui.available_height() - splitter_h - 4.0).max(220.0);
    let ratio_id = egui::Id::unique("run_workspace_cmd_ratio");
    let mut cmd_ratio = ctx
        .data(|d| d.get_temp::<f32>(ratio_id))
        .unwrap_or(0.42)
        .clamp(0.18, 0.78);

    let min_cmd_h = 110.0;
    let min_term_h = 110.0;
    let cmd_table_h = (total_split_h * cmd_ratio)
        .clamp(min_cmd_h, (total_split_h - min_term_h).max(min_cmd_h));

    command_list::show_table_card(ui, state, cmd_table_h);

    // Resize handle bar
    let (handle_rect, handle_resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), splitter_h), Sense::drag());
    if handle_resp.hovered() || handle_resp.dragged() {
        ctx.set_cursor_icon(CursorIcon::ResizeVertical);
    }
    if handle_resp.dragged() {
        let delta_y = handle_resp.drag_delta().y;
        let new_cmd_h = (cmd_table_h + delta_y)
            .clamp(min_cmd_h, (total_split_h - min_term_h).max(min_cmd_h));
        cmd_ratio = (new_cmd_h / total_split_h).clamp(0.15, 0.85);
        ctx.data_mut(|d| d.insert_temp(ratio_id, cmd_ratio));
    }

    // Subtle grip pill in the center of the splitter
    let pill_color = if handle_resp.dragged() {
        pal.accent
    } else if handle_resp.hovered() {
        pal.border_strong
    } else {
        pal.border
    };
    let pill_rect = egui::Rect::from_center_size(handle_rect.center(), egui::vec2(48.0, 3.0));
    ui.painter()
        .rect_filled(pill_rect, CornerRadius::same(2), pill_color);

    let term_h = (ui.available_height() - 2.0).max(min_term_h);
    console::show(ui, state, term_h);
}

fn show_footer(state: &AppState, ui: &mut egui::Ui) {
    let pal = p(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        let srv_sel = state.selected_servers().len();
        let srv_total = state.servers.len();
        let cmd_sel = state.selected_commands().len();
        ui.label(
            RichText::new(format!(
                "{srv_sel}/{srv_total} server(s) selected  |  {cmd_sel} command(s) selected"
            ))
            .size(11.0)
            .color(pal.text_muted),
        );
        if let Some(active) = &state.active_execution {
            ui.label(
                RichText::new(format!(
                    "|  Progress: {}/{} server(s) ({}/{} tasks)",
                    active.done_servers(),
                    active.total_servers(),
                    active.finished,
                    active.total
                ))
                .size(11.0)
                .strong()
                .color(pal.accent),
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
                .on_hover_text(format!("Open LinkedIn: {LINKEDIN_URL}"));
            if link.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.label(RichText::new("Developed by").size(11.0).color(pal.text_muted));
            ui.label(
                RichText::new(format!("v{}  |", env!("CARGO_PKG_VERSION")))
                    .size(11.0)
                    .color(pal.text_muted),
            );
        });
    });
}

pub fn status_label(status: AppStatus) -> String {
    match status {
        AppStatus::Ready => "Ready".to_string(),
        AppStatus::Connecting => "Connecting...".to_string(),
        AppStatus::Authenticating => "Authenticating...".to_string(),
        AppStatus::Running => "Running...".to_string(),
        AppStatus::Cancelling => "Cancelling...".to_string(),
        AppStatus::Completed => "Completed".to_string(),
        AppStatus::Partial => "Partial".to_string(),
        AppStatus::Failed => "Failed".to_string(),
    }
}

pub fn status_colors(ctx: &egui::Context, status: AppStatus) -> (Color32, Color32) {
    let pal = p(ctx);
    match status {
        AppStatus::Ready => (pal.info, pal.info_soft),
        AppStatus::Connecting | AppStatus::Authenticating | AppStatus::Running => {
            (pal.accent, pal.accent_soft)
        }
        AppStatus::Cancelling | AppStatus::Partial => (pal.warning, pal.warning_soft),
        AppStatus::Completed => (pal.success, pal.success_soft),
        AppStatus::Failed => (pal.danger, pal.danger_soft),
    }
}

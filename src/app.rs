use crate::application::{connection_service, execution_service, history_service};
use crate::state::{AppState, AppStatus};
use egui::Key;

pub struct RimApp {
    state: AppState,
}

impl RimApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let state = match AppState::open_and_load() {
            Ok(state) => state,
            Err(err) => {
                tracing::error!("Failed to open database: {err}");
                let mut state = AppState::new();
                state.vault =
                    crate::state::VaultState::Error(format!("Failed to open database: {err}"));
                state.log(
                    crate::domain::execution::LogLevel::Error,
                    format!("Failed to open database: {err}"),
                );
                state
            }
        };
        crate::ui::apply_style(&cc.egui_ctx, state.dark_mode);
        Self { state }
    }

    fn handle_escape(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.key_pressed(Key::Escape)) {
            return;
        }
        if self.state.host_key_prompt.is_some() {
            connection_service::reject_host_key(&mut self.state);
        } else if self.state.reset_db_draft.is_some() {
            self.state.reset_db_draft = None;
        } else if self.state.change_password_draft.is_some() {
            self.state.change_password_draft = None;
        } else if self.state.confirmation.is_some() {
            self.state.confirmation = None;
        } else if self.state.server_draft.is_some() {
            self.state.server_draft = None;
        } else if self.state.command_draft.is_some() {
            self.state.command_draft = None;
        } else if self.state.taxonomy_delete.is_some() {
            self.state.taxonomy_delete = None;
        } else if self.state.taxonomy_open {
            self.state.taxonomy_open = false;
        } else if self.state.history_open {
            history_service::close_history(&mut self.state);
        } else if self.state.console_expanded {
            self.state.console_expanded = false;
        } else if self.state.tab != crate::state::AppTab::Run {
            self.state.tab = crate::state::AppTab::Run;
        }
    }
}

impl eframe::App for RimApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        execution_service::drain_events(&mut self.state);
        connection_service::drain_results(&mut self.state);
        self.handle_escape(ctx);
        if matches!(
            self.state.status,
            AppStatus::Running | AppStatus::Cancelling | AppStatus::Connecting | AppStatus::Authenticating
        ) || self.state.test_receiver.is_some()
        {
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        crate::ui::apply_style(&ctx, self.state.dark_mode);
        if !self.state.vault.is_unlocked() {
            crate::ui::vault::show_screen(ui, &mut self.state);
            return;
        }
        crate::ui::layout::show(&mut self.state, ui);
        crate::ui::server_form::show_modal(&ctx, &mut self.state);
        crate::ui::command_form::show_modal(&ctx, &mut self.state);
        crate::ui::confirmation::show_modal(&ctx, &mut self.state);
        crate::ui::host_key::show_modal(&ctx, &mut self.state);
        crate::ui::vault::show_change_password_modal(&ctx, &mut self.state);
        crate::ui::vault::show_reset_database_modal(&ctx, &mut self.state);
    }
}

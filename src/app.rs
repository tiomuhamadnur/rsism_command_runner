use crate::state::AppState;

pub struct RimApp {
    state: AppState,
}

impl RimApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            state: AppState::new(),
        }
    }
}

impl eframe::App for RimApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("RIM Command Runner");
        ui.label(format!("Status: {}", self.state.status));
    }
}

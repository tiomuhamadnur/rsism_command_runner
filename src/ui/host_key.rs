use crate::application::connection_service;
use crate::state::AppState;
use crate::ui::{danger_button, h_rule, modal_frame, p, primary_button, secondary_button};
use egui::{Color32, Layout, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(prompt) = state.host_key_prompt.clone() else {
        return;
    };
    let pal = p(ctx);
    let mismatch = prompt.expected_fingerprint.is_some();
    let title = if mismatch {
        "Host Key Changed"
    } else {
        "Verify Host Key"
    };

    egui::Modal::new(egui::Id::unique("host_key_modal"))
        .frame(modal_frame(ctx))
        .backdrop_color(Color32::from_black_alpha(80))
        .show(ctx, |ui| {
            ui.set_max_width(540.0);
            ui.heading(RichText::new(title).size(16.0).color(pal.text));
            ui.add_space(4.0);
            h_rule(ui);
            ui.add_space(8.0);
            ui.label(RichText::new(format!(
                "Server: {} ({}:{})",
                prompt.server_label, prompt.host, prompt.port
            )));
            ui.add_space(6.0);

            if let Some(expected) = &prompt.expected_fingerprint {
                ui.label(
                    RichText::new(
                        "WARNING: The host key fingerprint differs from the stored value. The connection is blocked until you decide.",
                    )
                    .color(pal.danger)
                    .strong(),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Stored fingerprint:")
                        .size(11.0)
                        .color(pal.text_muted),
                );
                ui.label(RichText::new(expected).monospace().color(pal.danger));
            } else {
                ui.label(
                    RichText::new(
                        "This host key has not been verified yet. The application will not accept or save it without your confirmation.",
                    )
                    .color(pal.warning),
                );
            }

            ui.add_space(6.0);
            ui.label(
                RichText::new("Server fingerprint:")
                    .size(11.0)
                    .color(pal.text_muted),
            );
            ui.label(RichText::new(&prompt.info.fingerprint).monospace().strong());
            ui.label(
                RichText::new(format!("Algorithm: {}", prompt.info.algorithm))
                    .size(11.0)
                    .color(pal.text_muted),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Compare this fingerprint against the official fingerprint from your server administrator before accepting.",
                )
                .size(11.0)
                .color(pal.text_muted),
            );

            ui.add_space(10.0);
            h_rule(ui);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(secondary_button(ctx, "Reject")).clicked() {
                    connection_service::reject_host_key(state);
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if mismatch {
                        "Replace & Retest"
                    } else {
                        "Accept & Test Connection"
                    };
                    let button = if mismatch {
                        danger_button(ctx, label)
                    } else {
                        primary_button(ctx, label)
                    };
                    if ui.add(button).clicked() {
                        connection_service::accept_host_key(state);
                    }
                });
            });
        });
}

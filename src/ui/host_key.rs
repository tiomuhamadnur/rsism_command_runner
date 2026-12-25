use crate::application::connection_service;
use crate::state::AppState;
use crate::ui::{P, card_frame, danger_button, primary_button, secondary_button};
use egui::{Color32, RichText};

pub fn show_modal(ctx: &egui::Context, state: &mut AppState) {
    let Some(prompt) = state.host_key_prompt.clone() else {
        return;
    };
    let mismatch = prompt.expected_fingerprint.is_some();
    let title = if mismatch {
        "Host Key Berubah"
    } else {
        "Verifikasi Host Key"
    };

    egui::Modal::new(egui::Id::unique("host_key_modal"))
        .frame(
            card_frame()
                .inner_margin(20.0)
                .fill(Color32::WHITE)
                .corner_radius(egui::CornerRadius::same(12)),
        )
        .backdrop_color(Color32::from_black_alpha(70))
        .show(ctx, |ui| {
            ui.set_max_width(540.0);
            ui.heading(title);
            ui.separator();
            ui.add_space(4.0);
            ui.label(RichText::new(format!(
                "Server: {} ({}:{})",
                prompt.server_label, prompt.host, prompt.port
            )));
            ui.add_space(6.0);

            if let Some(expected) = &prompt.expected_fingerprint {
                ui.label(
                    RichText::new(
                        "PERINGATAN: Fingerprint host key berbeda dari yang tersimpan. Koneksi ditolak sampai Anda mengambil keputusan.",
                    )
                    .color(P.danger)
                    .strong(),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("Fingerprint tersimpan:").size(11.0).color(P.text_muted));
                ui.label(RichText::new(expected).monospace().color(P.danger));
            } else {
                ui.label(
                    RichText::new(
                        "Host key belum pernah diverifikasi untuk server ini. Aplikasi tidak akan menerima atau menyimpannya tanpa konfirmasi Anda.",
                    )
                    .color(P.warning),
                );
            }

            ui.add_space(6.0);
            ui.label(RichText::new("Fingerprint dari server:").size(11.0).color(P.text_muted));
            ui.label(RichText::new(&prompt.info.fingerprint).monospace().strong());
            ui.label(
                RichText::new(format!("Algoritma: {}", prompt.info.algorithm))
                    .size(11.0)
                    .color(P.text_muted),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Bandingkan fingerprint ini dengan fingerprint resmi dari administrator server sebelum menerima.",
                )
                .size(11.0)
                .color(P.text_muted),
            );

            ui.add_space(12.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add(secondary_button("Tolak")).clicked() {
                    connection_service::reject_host_key(state);
                }
                ui.add_space((ui.available_width() - 220.0).max(0.0));
                let label = if mismatch {
                    "Ganti & Uji Ulang"
                } else {
                    "Terima & Uji Koneksi"
                };
                let button = if mismatch {
                    danger_button(label)
                } else {
                    primary_button(label)
                };
                if ui.add(button).clicked() {
                    connection_service::accept_host_key(state);
                }
            });
        });
}

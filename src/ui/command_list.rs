use crate::application::{command_service, connection_service, execution_service};
use crate::domain::command::Command;
use crate::domain::execution::LogLevel;
use crate::state::AppState;
use crate::ui::{
    IconKind, badge, card_frame, compact_button, danger_button, draw_check_icon, h_rule,
    icon_button, p, primary_button, secondary_button, table_frame,
};
use egui::{Color32, Frame, Layout, RichText};

pub fn show_action_bar(ui: &mut egui::Ui, state: &mut AppState) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let busy = state.is_busy();
    let target_ids = execution_service::target_servers_for_run(state);
    let target_count = target_ids.len();
    let selected_cmd_count = state.selected_commands().len();
    let total_tasks = state.total_selected_tasks();

    card_frame(&ctx).inner_margin(10.0).show(ui, |ui| {
        // Row 1: Quick custom command input (ad-hoc across all selected servers)
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("$")
                    .monospace()
                    .strong()
                    .size(13.5)
                    .color(pal.accent),
            );
            let quick_w = (ui.available_width() - 220.0).max(120.0);
            let input_resp = ui.add(
                egui::TextEdit::singleline(&mut state.quick_command)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("Run a quick command on all selected servers (e.g., df -h)")
                    .desired_width(quick_w),
            );
            let enter_run = input_resp.has_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && !state.quick_command.trim().is_empty();

            ui.add(
                egui::TextEdit::singleline(&mut state.quick_timeout)
                    .hint_text("60")
                    .desired_width(40.0),
            )
            .on_hover_text("Timeout (seconds)");
            ui.label(RichText::new("s").size(11.5).color(pal.text_muted));

            let can_quick = !busy
                && target_count > 0
                && !state.quick_command.trim().is_empty()
                && state.vault.is_unlocked();
            if ui
                .add_enabled(can_quick, secondary_button(&ctx, "Quick Run"))
                .on_hover_text("Execute this ad-hoc command on all selected servers")
                .clicked()
                || (enter_run && can_quick)
            {
                execution_service::request_quick_run_confirmation(state);
            }
        });

        ui.add_space(6.0);
        h_rule(ui);
        ui.add_space(6.0);

        // Row 2: Batch execution summary + concurrency + primary Run CTA
        ui.horizontal_wrapped(|ui| {
            let summary_text = if target_count == 0 {
                "Select at least 1 server on the left".to_string()
            } else if selected_cmd_count == 0 {
                format!("{target_count} server(s) selected  |  check commands or enter a quick command")
            } else {
                format!("{selected_cmd_count} command(s) x {target_count} server(s) = {total_tasks} task(s)")
            };
            badge(
                ui,
                &summary_text,
                if total_tasks > 0 {
                    pal.accent
                } else {
                    pal.text_muted
                },
                if total_tasks > 0 {
                    pal.accent_soft
                } else {
                    pal.surface_alt
                },
            );

            ui.add_space(6.0);
            ui.label(RichText::new("Parallel:").size(12.0).color(pal.text_muted));
            let conc_label = if state.max_concurrency == 0 {
                "All".to_string()
            } else {
                format!("{} server(s)", state.max_concurrency)
            };
            egui::ComboBox::from_id_salt("max_concurrency_select")
                .selected_text(conc_label)
                .width(96.0)
                .show_ui(ui, |ui| {
                    for (val, label) in [
                        (1usize, "1 (Sequential)"),
                        (2, "2 servers"),
                        (3, "3 servers"),
                        (5, "5 servers"),
                        (10, "10 servers"),
                        (0, "All"),
                    ] {
                        ui.selectable_value(&mut state.max_concurrency, val, label);
                    }
                });

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if state.active_execution.is_some() {
                    if ui.add(danger_button(&ctx, "Stop All")).clicked() {
                        execution_service::cancel_execution(state);
                    }
                } else {
                    let can_run = !busy
                        && target_count > 0
                        && (selected_cmd_count > 0 || !state.quick_command.trim().is_empty())
                        && state.vault.is_unlocked();
                    let label = if target_count > 1 {
                        format!("Run ({target_count} Servers)")
                    } else {
                        "Run".to_string()
                    };
                    if ui
                        .add_enabled(can_run, primary_button(&ctx, label))
                        .on_hover_text("Run selected commands in parallel across all selected servers")
                        .clicked()
                    {
                        execution_service::request_run_confirmation(state);
                    }
                }

                let can_test = connection_service::can_test_connection(state);
                if ui
                    .add_enabled(can_test, secondary_button(&ctx, "Test Connection"))
                    .on_hover_text("Test SSH connection & verify host keys for selected servers")
                    .clicked()
                {
                    connection_service::request_test_connection(state);
                }
            });
        });
    });
}

pub fn show_table_card(ui: &mut egui::Ui, state: &mut AppState, max_height: f32) {
    let ctx = ui.ctx().clone();
    let pal = p(&ctx);
    let busy = state.is_busy();
    let compact = ui.available_width() < 760.0;

    card_frame(&ctx).inner_margin(10.0).show(ui, |ui| {
        // Toolbar & filters (responsive wrap)
        show_filters_toolbar(ui, state, busy, compact);
        ui.add_space(6.0);

        let checked_servers: Vec<(String, String)> = state
            .selected_servers()
            .into_iter()
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        let ordered: Vec<Command> = state.visible_commands().into_iter().cloned().collect();

        table_frame(&ctx).show(ui, |ui| {
            // Table Header
            Frame::NONE
                .fill(pal.table_header)
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(egui::vec2(24.0, 16.0), |ui| {
                            draw_check_icon(ui, 13.0, pal.text_muted);
                        });
                        let avail = ui.available_width();
                        if compact {
                            let cmd_w = (avail - 165.0).max(120.0);
                            col_header(ui, cmd_w, "Name / Command");
                            col_header(ui, 48.0, "Time");
                        } else {
                            let action_w = 136.0;
                            let timeout_w = 56.0;
                            let scope_w = 110.0;
                            let cat_w = 120.0;
                            let rest = (avail - action_w - timeout_w - scope_w - cat_w - 32.0).max(180.0);
                            let name_w = (rest * 0.38).max(100.0);
                            let cmd_w = (rest * 0.62).max(120.0);

                            col_header(ui, name_w, "Name");
                            col_header(ui, cmd_w, "Command");
                            col_header(ui, scope_w, "Scope");
                            col_header(ui, cat_w, "Category / Tag");
                            col_header(ui, timeout_w, "Timeout");
                            col_header(ui, action_w, "Actions");
                        }
                    });
                });
            h_rule(ui);

            egui::ScrollArea::vertical()
                .id_salt("command_table_scroll")
                .max_height((max_height - 62.0).max(60.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if checked_servers.is_empty() {
                        ui.add_space(24.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Select one or more servers on the left to view matching commands.")
                                    .size(12.5)
                                    .color(pal.text_muted),
                            );
                        });
                        ui.add_space(24.0);
                        return;
                    }

                    if ordered.is_empty() {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if state.commands.is_empty() {
                                    "No commands yet. Click '+ Command' to add one."
                                } else {
                                    "No commands match the selected server(s) or filter."
                                })
                                .size(12.0)
                                .color(pal.text_muted),
                            );
                        });
                        ui.add_space(20.0);
                        return;
                    }

                    // Group 1: Global commands (empty server_ids)
                    let global_cmds: Vec<&Command> = ordered
                        .iter()
                        .filter(|c| c.server_ids.is_empty())
                        .collect();
                    if !global_cmds.is_empty() {
                        group_header(
                            ui,
                            "Global (All Selected Servers)",
                            global_cmds.len(),
                            pal.success,
                            pal.success_soft,
                        );
                        for (idx, item) in global_cmds.iter().enumerate() {
                            render_command_row(
                                ui,
                                state,
                                item,
                                crate::state::GLOBAL_SCOPE_KEY,
                                "Global",
                                true,
                                idx,
                                busy,
                                compact,
                            );
                            if idx + 1 < global_cmds.len() {
                                h_rule(ui);
                            }
                        }
                    }

                    // Group 2+: One group per checked server that has scoped commands
                    // (Multi-server commands appear under each checked server they belong to,
                    // with independent per-server checklist selection.)
                    for (srv_id, srv_name) in &checked_servers {
                        let srv_cmds: Vec<&Command> = ordered
                            .iter()
                            .filter(|c| c.server_ids.iter().any(|id| id == srv_id))
                            .collect();
                        if srv_cmds.is_empty() {
                            continue;
                        }
                        group_header(
                            ui,
                            srv_name,
                            srv_cmds.len(),
                            pal.info,
                            pal.info_soft,
                        );
                        for (idx, item) in srv_cmds.iter().enumerate() {
                            let scope_label = if item.server_ids.len() > 1 {
                                format!("{} servers", item.server_ids.len())
                            } else {
                                srv_name.clone()
                            };
                            render_command_row(
                                ui,
                                state,
                                item,
                                srv_id,
                                &scope_label,
                                false,
                                idx,
                                busy,
                                compact,
                            );
                            if idx + 1 < srv_cmds.len() {
                                h_rule(ui);
                            }
                        }
                    }
                });
        });
    });
}

fn group_header(ui: &mut egui::Ui, label: &str, count: usize, fg: Color32, bg: Color32) {
    let pal = p(ui.ctx());
    Frame::NONE
        .fill(pal.surface_alt)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                badge(ui, label, fg, bg);
                ui.label(
                    RichText::new(format!("{count} command(s)"))
                        .size(10.5)
                        .color(pal.text_muted),
                );
            });
        });
    h_rule(ui);
}

#[allow(clippy::too_many_arguments)]
fn render_command_row(
    ui: &mut egui::Ui,
    state: &mut AppState,
    item: &Command,
    scope_key: &str,
    scope_label: &str,
    is_global: bool,
    idx: usize,
    busy: bool,
    compact: bool,
) {
    let pal = p(ui.ctx());
    let cat_name = state
        .category_name(item.category_id.as_deref())
        .map(str::to_string);
    let tag_names: Vec<String> = state
        .tag_names(&item.tag_ids)
        .into_iter()
        .map(str::to_string)
        .collect();
    let scope_tooltip = if is_global {
        "Global (runs on all selected servers)".to_string()
    } else {
        item.server_ids
            .iter()
            .filter_map(|id| state.server_name(id))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let mut selected = state.is_command_slot_selected(scope_key, &item.id) || item.selected;
    let row_bg = if selected {
        pal.row_selected
    } else if idx % 2 == 1 {
        pal.surface_alt
    } else {
        pal.surface
    };

    Frame::NONE
        .fill(row_bg)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let cb = ui.add_enabled(
                    item.enabled && !busy,
                    egui::Checkbox::new(&mut selected, ""),
                );
                if cb.changed() {
                    command_service::toggle_command_slot(state, scope_key, &item.id, selected);
                }

                let avail = ui.available_width();
                if compact {
                    let main_w = (avail - 165.0).max(120.0);
                    ui.allocate_ui(egui::vec2(main_w, 34.0), |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&item.name)
                                        .size(12.0)
                                        .strong()
                                        .color(if item.enabled {
                                            pal.text
                                        } else {
                                            pal.text_muted
                                        }),
                                );
                                badge(
                                    ui,
                                    scope_label,
                                    if is_global { pal.success } else { pal.info },
                                    if is_global {
                                        pal.success_soft
                                    } else {
                                        pal.info_soft
                                    },
                                );
                            });
                            ui.label(
                                RichText::new(single_line(&item.command_text))
                                    .size(11.0)
                                    .monospace()
                                    .color(pal.text_muted),
                            );
                        });
                    });
                    ui.add_sized(
                        [48.0, 20.0],
                        egui::Label::new(
                            RichText::new(format!("{}s", item.timeout_seconds))
                                .size(11.5)
                                .monospace()
                                .color(pal.text_muted),
                        ),
                    );
                    row_actions(ui, state, &item.id, busy, true);
                } else {
                    let action_w = 136.0;
                    let timeout_w = 56.0;
                    let scope_w = 110.0;
                    let cat_w = 120.0;
                    let rest = (avail - action_w - timeout_w - scope_w - cat_w - 28.0).max(180.0);
                    let name_w = (rest * 0.38).max(100.0);
                    let cmd_w = (rest * 0.62).max(120.0);

                    ui.allocate_ui(egui::vec2(name_w, 24.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&item.name)
                                        .size(12.5)
                                        .strong()
                                        .color(if item.enabled {
                                            pal.text
                                        } else {
                                            pal.text_muted
                                        }),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&item.description);
                            if !item.enabled {
                                badge(ui, "Off", pal.text_muted, pal.surface_alt);
                            }
                        });
                    });

                    ui.allocate_ui(egui::vec2(cmd_w, 24.0), |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(single_line(&item.command_text))
                                    .size(11.5)
                                    .monospace()
                                    .color(pal.command),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&item.command_text);
                    });

                    ui.allocate_ui(egui::vec2(scope_w, 24.0), |ui| {
                        let resp = ui.horizontal(|ui| {
                            badge(
                                ui,
                                scope_label,
                                if is_global { pal.success } else { pal.info },
                                if is_global {
                                    pal.success_soft
                                } else {
                                    pal.info_soft
                                },
                            );
                        });
                        resp.response.on_hover_text(scope_tooltip);
                    });

                    ui.allocate_ui(egui::vec2(cat_w, 24.0), |ui| {
                        ui.horizontal(|ui| {
                            if let Some(cn) = &cat_name {
                                badge(ui, cn, pal.command, pal.command_soft);
                            } else if let Some(first_tag) = tag_names.first() {
                                badge(ui, first_tag, pal.info, pal.info_soft);
                            } else {
                                ui.label(RichText::new("-").size(11.0).color(pal.text_muted));
                            }
                        });
                    });

                    ui.allocate_ui(egui::vec2(timeout_w, 24.0), |ui| {
                        ui.label(
                            RichText::new(format!("{}s", item.timeout_seconds))
                                .size(11.5)
                                .monospace()
                                .color(pal.text_muted),
                        );
                    });

                    ui.allocate_ui(egui::vec2(action_w, 24.0), |ui| {
                        row_actions(ui, state, &item.id, busy, false);
                    });
                }
            });
        });
}

fn show_filters_toolbar(ui: &mut egui::Ui, state: &mut AppState, busy: bool, compact: bool) {
    let ctx = ui.ctx().clone();
    let categories: Vec<(String, String)> = state
        .categories
        .iter()
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect();
    let tags: Vec<(String, String)> = state
        .tags
        .iter()
        .map(|t| (t.id.clone(), t.name.clone()))
        .collect();
    let mut cat = state.filters.category_id.clone();
    let mut tag = state.filters.tag_id.clone();
    let mut search = state.filters.search.clone();
    let mut changed = false;
    let filters_active = state.filters.is_active();
    let visible_count = state.visible_commands().len();
    let selected_count = state.selected_commands().len();

    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!busy, primary_button(&ctx, "+ Command"))
            .on_hover_text("Add a new command (Global or scoped to one or more servers)")
            .clicked()
        {
            command_service::start_create_command(state);
        }

        ui.separator();

        if ui
            .add(
                egui::TextEdit::singleline(&mut search)
                    .hint_text("Search commands...")
                    .desired_width(if compact { 120.0 } else { 170.0 }),
            )
            .changed()
        {
            changed = true;
        }

        egui::ComboBox::from_id_salt("cmd_filter_cat")
            .selected_text(
                state
                    .category_name(cat.as_deref())
                    .unwrap_or("All Categories")
                    .to_string(),
            )
            .width(125.0)
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut cat, None, "All Categories").clicked() {
                    changed = true;
                }
                for (id, name) in &categories {
                    if ui.selectable_value(&mut cat, Some(id.clone()), name).clicked() {
                        changed = true;
                    }
                }
            });

        egui::ComboBox::from_id_salt("cmd_filter_tag")
            .selected_text(
                tag.as_deref()
                    .and_then(|id| tags.iter().find(|(t, _)| t == id).map(|(_, n)| n.as_str()))
                    .unwrap_or("All Tags")
                    .to_string(),
            )
            .width(100.0)
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut tag, None, "All Tags").clicked() {
                    changed = true;
                }
                for (id, name) in &tags {
                    if ui.selectable_value(&mut tag, Some(id.clone()), name).clicked() {
                        changed = true;
                    }
                }
            });

        if filters_active && ui.add(compact_button(&ctx, "Reset")).clicked() {
            state.filters.clear();
        } else if changed {
            state.filters.category_id = cat;
            state.filters.tag_id = tag;
            state.filters.search = search;
        }

        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!busy && selected_count > 0, compact_button(&ctx, "Clear"))
                .clicked()
            {
                command_service::select_visible(state, false, true);
            }
            if ui
                .add_enabled(!busy && visible_count > 0, compact_button(&ctx, "Select All"))
                .clicked()
            {
                command_service::select_visible(state, true, false);
            }
        });
    });
}

fn col_header(ui: &mut egui::Ui, width: f32, text: &str) {
    let pal = p(ui.ctx());
    ui.add_sized(
        [width, 16.0],
        egui::Label::new(RichText::new(text).size(11.0).strong().color(pal.text_muted)),
    );
}

fn row_actions(ui: &mut egui::Ui, state: &mut AppState, id: &str, busy: bool, tight: bool) {
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        if ui.add_enabled(!busy, compact_button(&ctx, "Edit")).clicked() {
            command_service::start_edit_command(state, id);
        }
        if !tight {
            if icon_button(ui, !busy, IconKind::ArrowUp, false, "Move up").clicked() {
                command_service::move_command(state, id, true);
            }
            if icon_button(ui, !busy, IconKind::ArrowDown, false, "Move down").clicked() {
                command_service::move_command(state, id, false);
            }
        }
        if icon_button(ui, !busy, IconKind::Close, true, "Delete command").clicked() {
            command_service::delete_command(state, id);
            state.log(LogLevel::Info, "Command list updated.");
        }
    });
}

fn single_line(s: &str) -> String {
    let mut lines = s.lines();
    let first = lines.next().unwrap_or("");
    if lines.next().is_some() {
        format!("{first} ...")
    } else {
        first.to_string()
    }
}

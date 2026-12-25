use crate::domain::execution::{
    ExecutionEvent, ExecutionOutcome, ExecutionStatus, LogLevel, separator, sub_separator,
};
use crate::ssh::{client, host_key};
use crate::state::{
    ActiveExecution, AppState, AppStatus, ConfirmationKind, ServerJobProgress, ServerJobState,
};
use crate::storage::{database, execution_repository};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ExecutionTarget {
    pub server_id: String,
    pub server_name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
}

#[derive(Debug, Clone)]
pub struct CommandSnapshot {
    pub command_id: String,
    pub name: String,
    pub command_text: String,
    pub timeout_seconds: u64,
}

pub struct ServerBatchJob {
    pub target: ExecutionTarget,
    pub commands: Vec<CommandSnapshot>,
    pub expected_fingerprint: String,
    pub password: String,
}

impl Drop for ServerBatchJob {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.password.zeroize();
    }
}

pub fn target_servers_for_run(state: &AppState) -> Vec<String> {
    state
        .selected_servers()
        .into_iter()
        .map(|s| s.id.clone())
        .collect()
}

pub fn request_run_confirmation(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    let server_ids = target_servers_for_run(state);
    if server_ids.is_empty() {
        state.log(LogLevel::Warning, "Pilih minimal satu server aktif.");
        return;
    }
    let command_ids: Vec<String> = state
        .selected_commands()
        .into_iter()
        .map(|c| c.id.clone())
        .collect();
    if !command_ids.is_empty() {
        state.confirmation = Some(ConfirmationKind::Run {
            server_ids,
            command_ids,
            ad_hoc_command: None,
        });
        return;
    }
    let quick = state.quick_command.trim().to_string();
    if !quick.is_empty() {
        let timeout = state.quick_timeout.trim().parse::<u64>().unwrap_or(60).max(1);
        state.confirmation = Some(ConfirmationKind::Run {
            server_ids,
            command_ids: Vec::new(),
            ad_hoc_command: Some((quick, timeout)),
        });
    }
}

pub fn request_quick_run_confirmation(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    let server_ids = target_servers_for_run(state);
    if server_ids.is_empty() {
        state.log(LogLevel::Warning, "Pilih minimal satu server aktif.");
        return;
    }
    let quick = state.quick_command.trim().to_string();
    if quick.is_empty() {
        state.log(LogLevel::Warning, "Isi command cepat terlebih dahulu.");
        return;
    }
    let timeout = state.quick_timeout.trim().parse::<u64>().unwrap_or(60).max(1);
    state.confirmation = Some(ConfirmationKind::Run {
        server_ids,
        command_ids: Vec::new(),
        ad_hoc_command: Some((quick, timeout)),
    });
}

pub fn start_execution(
    state: &mut AppState,
    server_ids: &[String],
    command_ids: &[String],
    ad_hoc_command: Option<(String, u64)>,
) {
    if state.is_busy() {
        return;
    }
    if state.db.is_none() {
        state.log(LogLevel::Error, "Database tidak tersedia.");
        return;
    }

    let mut ready_jobs: Vec<ServerBatchJob> = Vec::new();
    let mut progress_list: Vec<ServerJobProgress> = Vec::new();
    let mut total_tasks = 0usize;

    for server_id in server_ids {
        let Some(server) = state.servers.iter().find(|s| s.id == *server_id).cloned() else {
            continue;
        };
        if !server.enabled {
            state.log_for_server(
                LogLevel::Warning,
                server.id.clone(),
                server.name.clone(),
                "Server nonaktif dilewati.",
            );
            continue;
        }

        let per_server_cmd_ids = state.command_ids_for_server(&server.id);
        let mut snapshots: Vec<CommandSnapshot> = state
            .commands
            .iter()
            .filter(|c| {
                c.enabled
                    && command_ids.contains(&c.id)
                    && per_server_cmd_ids.contains(&c.id)
                    && c.applies_to_server(&server.id)
            })
            .map(|c| CommandSnapshot {
                command_id: c.id.clone(),
                name: c.name.clone(),
                command_text: c.command_text.clone(),
                timeout_seconds: c.timeout_seconds,
            })
            .collect();
        snapshots.sort_by_key(|s| {
            command_ids
                .iter()
                .position(|id| id == &s.command_id)
                .unwrap_or(usize::MAX)
        });

        if let Some((cmd_text, timeout)) = &ad_hoc_command {
            snapshots.push(CommandSnapshot {
                command_id: "quick-custom".to_string(),
                name: "Custom Command".to_string(),
                command_text: cmd_text.clone(),
                timeout_seconds: (*timeout).max(1),
            });
        }

        if snapshots.is_empty() {
            state.log_for_server(
                LogLevel::Warning,
                server.id.clone(),
                server.name.clone(),
                "Tidak ada command yang berlaku untuk server ini.",
            );
            continue;
        }

        let password = match state.decrypt_server_password(&server.id) {
            Ok(Some(password)) => password,
            Ok(None) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    format!(
                        "Password SSH belum disimpan untuk {}. Jalankan Edit Server untuk mengisi.",
                        server.name
                    ),
                );
                continue;
            }
            Err(err) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    err.user_message(),
                );
                continue;
            }
        };

        let conn = state.db.as_ref().expect("database tersedia");
        let expected = match host_key::get(conn, &server.host, server.port) {
            Ok(Some(info)) => info.fingerprint,
            Ok(None) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    format!(
                        "Host key {}:{} belum diverifikasi. Jalankan Test Connection dulu.",
                        server.host, server.port
                    ),
                );
                continue;
            }
            Err(err) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    err.user_message(),
                );
                continue;
            }
        };

        total_tasks += snapshots.len();
        progress_list.push(ServerJobProgress {
            server_id: server.id.clone(),
            server_name: server.name.clone(),
            address: server.address(),
            state: ServerJobState::Queued,
            total: snapshots.len(),
            finished: 0,
            execution_id: None,
        });
        ready_jobs.push(ServerBatchJob {
            target: ExecutionTarget {
                server_id: server.id.clone(),
                server_name: server.name.clone(),
                host: server.host.clone(),
                port: server.port,
                username: server.username.clone(),
            },
            commands: snapshots,
            expected_fingerprint: expected,
            password,
        });
    }

    if ready_jobs.is_empty() {
        return;
    }

    let batch_id = Uuid::new_v4().to_string();
    let max_concurrency = state.max_concurrency;
    let cancel = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<ExecutionEvent>();
    let server_label = if progress_list.len() == 1 {
        progress_list[0].server_name.clone()
    } else {
        format!("{} server", progress_list.len())
    };

    state.console_server_filter = None;
    state.status = AppStatus::Running;
    state.last_batch_jobs = progress_list.clone();
    state.active_execution = Some(ActiveExecution {
        batch_id: batch_id.clone(),
        server_label,
        total: total_tasks,
        finished: 0,
        max_concurrency,
        jobs: progress_list,
        cancel: Arc::clone(&cancel),
        receiver: rx,
    });

    let effective = effective_concurrency(max_concurrency, ready_jobs.len());
    state.log(
        LogLevel::Info,
        format!(
            "Memulai batch {} server ({} tugas, paralel maks {}).",
            ready_jobs.len(),
            total_tasks,
            effective
        ),
    );

    spawn_batch_workers(ready_jobs, batch_id, max_concurrency, cancel, tx, None);
}

pub fn effective_concurrency(max_concurrency: usize, job_count: usize) -> usize {
    if job_count == 0 {
        return 1;
    }
    if max_concurrency == 0 {
        job_count
    } else {
        max_concurrency.min(job_count).max(1)
    }
}

pub fn spawn_batch_workers(
    jobs: Vec<ServerBatchJob>,
    batch_id: String,
    max_concurrency: usize,
    cancel: Arc<AtomicBool>,
    tx: mpsc::Sender<ExecutionEvent>,
    history_db: Option<PathBuf>,
) {
    let workers = effective_concurrency(max_concurrency, jobs.len());
    let queue = Arc::new(Mutex::new(VecDeque::from(jobs)));

    for _ in 0..workers {
        let queue = Arc::clone(&queue);
        let cancel = Arc::clone(&cancel);
        let tx = tx.clone();
        let batch_id = batch_id.clone();
        let history_db = history_db.clone();
        let _ = thread::spawn(move || {
            loop {
                let job = match queue.lock() {
                    Ok(mut q) => q.pop_front(),
                    Err(_) => break,
                };
                let Some(job) = job else {
                    break;
                };
                let execution_id = Uuid::new_v4().to_string();
                run_real_execution(
                    job.target.clone(),
                    job.commands.clone(),
                    execution_id,
                    Some(batch_id.clone()),
                    job.expected_fingerprint.clone(),
                    job.password.clone(),
                    Arc::clone(&cancel),
                    tx.clone(),
                    history_db.clone(),
                );
            }
        });
    }
    drop(tx);
}

pub fn cancel_execution(state: &mut AppState) {
    if let Some(active) = &state.active_execution {
        active.cancel.store(true, Ordering::SeqCst);
        state.status = AppStatus::Cancelling;
        state.log(
            LogLevel::Warning,
            "Pembatalan batch diminta; menunggu command yang sedang berjalan berhenti...",
        );
    }
}

pub fn drain_events(state: &mut AppState) {
    let Some(mut active) = state.active_execution.take() else {
        return;
    };

    loop {
        match active.receiver.try_recv() {
            Ok(event) => {
                let srv_id = event.server_id.clone();
                let srv_name = event.server_name.clone();

                if let Some(job) = active.jobs.iter_mut().find(|j| j.server_id == srv_id)
                    && matches!(job.state, ServerJobState::Queued)
                {
                    job.state = ServerJobState::Running;
                }

                if let Some(status) = event.final_status {
                    if let Some(id) = event.execution_id.clone() {
                        state.last_execution_id = Some(id.clone());
                        if let Some(job) = active.jobs.iter_mut().find(|j| j.server_id == srv_id) {
                            job.execution_id = Some(id);
                        }
                    }
                    if let Some(job) = active.jobs.iter_mut().find(|j| j.server_id == srv_id) {
                        job.state = match status {
                            ExecutionStatus::Success => ServerJobState::Success,
                            ExecutionStatus::Partial => ServerJobState::Partial,
                            ExecutionStatus::Cancelled => ServerJobState::Cancelled,
                            ExecutionStatus::Failed | ExecutionStatus::Running => {
                                ServerJobState::Failed
                            }
                        };
                    }
                    continue;
                }

                if let Some(outcome) = event.outcome {
                    active.finished += 1;
                    if let Some(job) = active.jobs.iter_mut().find(|j| j.server_id == srv_id) {
                        job.finished += 1;
                    }
                    state.push_separator_for_server(srv_id.clone(), srv_name.clone());
                    state.log_for_server(LogLevel::Info, srv_id.clone(), srv_name.clone(), "[RESULT]");
                    state.log_for_server(
                        LogLevel::Info,
                        srv_id.clone(),
                        srv_name.clone(),
                        format!(
                            "Exit Code : {}",
                            event
                                .exit_code
                                .map(|code| code.to_string())
                                .unwrap_or_else(|| "unknown".to_string())
                        ),
                    );
                    state.log_for_server(
                        LogLevel::Info,
                        srv_id.clone(),
                        srv_name.clone(),
                        format!("Duration  : {:.2} seconds", event.duration_ms as f64 / 1000.0),
                    );
                    state.log_for_server(
                        match outcome {
                            ExecutionOutcome::Success | ExecutionOutcome::Simulated => {
                                LogLevel::Success
                            }
                            ExecutionOutcome::Failed | ExecutionOutcome::Unknown => LogLevel::Error,
                            _ => LogLevel::Warning,
                        },
                        srv_id,
                        srv_name,
                        format!("Status    : {outcome}"),
                    );
                } else {
                    state.log_for_server(event.level, srv_id, srv_name, event.text);
                }
            }
            Err(mpsc::TryRecvError::Empty) => {
                state.last_batch_jobs = active.jobs.clone();
                state.active_execution = Some(active);
                break;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                for job in &mut active.jobs {
                    if !job.state.is_done() {
                        job.state = ServerJobState::Failed;
                    }
                }
                let ok_count = active
                    .jobs
                    .iter()
                    .filter(|j| j.state == ServerJobState::Success)
                    .count();
                let fail_count = active
                    .jobs
                    .iter()
                    .filter(|j| j.state == ServerJobState::Failed)
                    .count();
                let total_servers = active.jobs.len();

                state.status = if total_servers > 0 && ok_count == total_servers {
                    AppStatus::Completed
                } else if total_servers > 0 && fail_count == total_servers {
                    AppStatus::Failed
                } else {
                    AppStatus::Partial
                };
                state.last_batch_jobs = active.jobs.clone();
                break;
            }
        }
    }
}

fn classify_run(run: &client::CommandRunResult) -> (ExecutionOutcome, &'static str, bool) {
    if run.cancelled {
        (ExecutionOutcome::Cancelled, "cancelled", true)
    } else if run.timed_out {
        (ExecutionOutcome::Timeout, "timeout", true)
    } else if run.connection_lost {
        (ExecutionOutcome::Unknown, "unknown", true)
    } else if run.exit_code == Some(0) {
        (ExecutionOutcome::Success, "success", false)
    } else if run.exit_code.is_some() {
        (ExecutionOutcome::Failed, "failed", true)
    } else {
        (ExecutionOutcome::Unknown, "unknown", true)
    }
}

fn send_line(
    tx: &mpsc::Sender<ExecutionEvent>,
    server_id: &str,
    server_name: &str,
    level: LogLevel,
    text: impl Into<String>,
) {
    let _ = tx.send(ExecutionEvent::line(server_id, server_name, level, text));
}

fn push_buffered_lines(
    buf: &mut String,
    chunk: &str,
    sender: &mpsc::Sender<ExecutionEvent>,
    server_id: &str,
    server_name: &str,
    level: LogLevel,
) {
    let normalized = chunk.replace("\r\n", "\n").replace('\r', "\n");
    buf.push_str(&normalized);
    while let Some(pos) = buf.find('\n') {
        let line: String = buf.drain(..=pos).collect();
        let line = line.trim_end_matches('\n').to_string();
        let _ = sender.send(ExecutionEvent::line(server_id, server_name, level, line));
    }
}

fn flush_buffered_line(
    buf: &mut String,
    sender: &mpsc::Sender<ExecutionEvent>,
    server_id: &str,
    server_name: &str,
    level: LogLevel,
) {
    if !buf.is_empty() {
        let line = std::mem::take(buf);
        let _ = sender.send(ExecutionEvent::line(server_id, server_name, level, line));
    }
}

#[allow(clippy::too_many_arguments)]
fn run_real_execution(
    target: ExecutionTarget,
    commands: Vec<CommandSnapshot>,
    execution_id: String,
    batch_id: Option<String>,
    expected_fingerprint: String,
    password: String,
    cancel: Arc<AtomicBool>,
    tx: mpsc::Sender<ExecutionEvent>,
    history_db: Option<PathBuf>,
) {
    let total = commands.len();
    let started_at = database::now_iso();
    let sid = target.server_id.as_str();
    let sname = target.server_name.as_str();

    send_line(&tx, sid, sname, LogLevel::Info, separator());
    send_line(
        &tx,
        sid,
        sname,
        LogLevel::Info,
        format!("SERVER: {} | {}:{}", target.server_name, target.host, target.port),
    );
    send_line(
        &tx,
        sid,
        sname,
        LogLevel::Info,
        format!("USERNAME: {} | EXECUTION ID: {}", target.username, execution_id),
    );
    send_line(&tx, sid, sname, LogLevel::Info, separator());

    let mut items: Vec<execution_repository::ExecutionItemRecord> = Vec::new();
    let mut success_count = 0usize;
    let mut failed_count = 0usize;
    let mut skipped_count = 0usize;
    let mut overall = "success";
    let mut stop_queue = false;
    let mut stop_reason = "";
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();

    for (index, command) in commands.iter().enumerate() {
        if stop_queue || cancel.load(Ordering::SeqCst) {
            skipped_count += 1;
            let cmd_id = if command.command_id == "quick-custom" {
                None
            } else {
                Some(command.command_id.clone())
            };
            items.push(execution_repository::ExecutionItemRecord {
                id: Uuid::new_v4().to_string(),
                execution_id: execution_id.clone(),
                command_id: cmd_id,
                command_name_snapshot: command.name.clone(),
                command_snapshot: command.command_text.clone(),
                started_at: None,
                finished_at: None,
                duration_ms: 0,
                exit_code: None,
                stdout: String::new(),
                stderr: String::new(),
                status: "skipped".into(),
            });
            let _ = tx.send(ExecutionEvent::finished(
                sid,
                sname,
                ExecutionOutcome::Skipped,
                None,
                0,
            ));
            continue;
        }

        let cmd_started = database::now_iso();
        let started = Instant::now();
        send_line(&tx, sid, sname, LogLevel::Info, String::new());
        send_line(
            &tx,
            sid,
            sname,
            LogLevel::Command,
            format!("[COMMAND {:02}/{:02}] {}", index + 1, total, command.name),
        );
        send_line(&tx, sid, sname, LogLevel::Info, sub_separator());
        send_line(&tx, sid, sname, LogLevel::Command, format!("$ {}", command.command_text));
        send_line(&tx, sid, sname, LogLevel::Info, String::new());
        send_line(&tx, sid, sname, LogLevel::Info, "[STDOUT]");

        let tx_out = tx.clone();
        let tx_err = tx.clone();
        let sid_cb = target.server_id.clone();
        let sname_cb = target.server_name.clone();
        let sid_err = target.server_id.clone();
        let sname_err = target.server_name.clone();
        let out_buf = Arc::new(Mutex::new(String::new()));
        let err_buf = Arc::new(Mutex::new(String::new()));
        let out_buf_cb = Arc::clone(&out_buf);
        let err_buf_cb = Arc::clone(&err_buf);
        let ssh_conn = client::SshConnection {
            host: target.host.clone(),
            port: target.port,
            username: target.username.clone(),
            password: password.clone(),
            expected_fingerprint: expected_fingerprint.clone(),
        };
        let result = match &runtime {
            Ok(rt) => rt.block_on(client::execute_command(
                &ssh_conn,
                &command.command_text,
                Duration::from_secs(command.timeout_seconds.max(1)),
                cancel.clone(),
                move |chunk, is_err| {
                    if is_err {
                        if let Ok(mut buf) = err_buf_cb.lock() {
                            push_buffered_lines(
                                &mut buf,
                                chunk,
                                &tx_err,
                                &sid_err,
                                &sname_err,
                                LogLevel::Stderr,
                            );
                        }
                    } else if let Ok(mut buf) = out_buf_cb.lock() {
                        push_buffered_lines(
                            &mut buf,
                            chunk,
                            &tx_out,
                            &sid_cb,
                            &sname_cb,
                            LogLevel::Stdout,
                        );
                    }
                },
            )),
            Err(err) => Err(crate::domain::errors::AppError::Ssh(format!(
                "Gagal menyiapkan runtime SSH: {err}"
            ))),
        };
        if let Ok(mut buf) = out_buf.lock() {
            flush_buffered_line(&mut buf, &tx, sid, sname, LogLevel::Stdout);
        }
        if let Ok(mut buf) = err_buf.lock() {
            flush_buffered_line(&mut buf, &tx, sid, sname, LogLevel::Stderr);
        }

        let cmd_id = if command.command_id == "quick-custom" {
            None
        } else {
            Some(command.command_id.clone())
        };
        let duration_ms = started.elapsed().as_millis() as u64;
        let finished_at = Some(database::now_iso());
        match result {
            Ok(run) => {
                if run.stdout.trim().is_empty() {
                    send_line(&tx, sid, sname, LogLevel::Stdout, "<empty>");
                }
                send_line(&tx, sid, sname, LogLevel::Info, "[STDERR]");
                if run.stderr.trim().is_empty() {
                    send_line(&tx, sid, sname, LogLevel::Stdout, "<empty>");
                }

                let (outcome, status, should_stop) = classify_run(&run);

                match outcome {
                    ExecutionOutcome::Success => success_count += 1,
                    ExecutionOutcome::Failed => failed_count += 1,
                    _ => {}
                }
                if should_stop {
                    stop_queue = true;
                    overall = if outcome == ExecutionOutcome::Cancelled {
                        "cancelled"
                    } else {
                        "partial"
                    };
                    stop_reason = "Stop-on-failure: antrean dihentikan.";
                }

                items.push(execution_repository::ExecutionItemRecord {
                    id: Uuid::new_v4().to_string(),
                    execution_id: execution_id.clone(),
                    command_id: cmd_id,
                    command_name_snapshot: command.name.clone(),
                    command_snapshot: command.command_text.clone(),
                    started_at: Some(cmd_started),
                    finished_at,
                    duration_ms,
                    exit_code: run.exit_code,
                    stdout: run.stdout,
                    stderr: run.stderr,
                    status: status.into(),
                });
                let _ = tx.send(ExecutionEvent::finished(
                    sid,
                    sname,
                    outcome,
                    run.exit_code,
                    duration_ms,
                ));
            }
            Err(err) => {
                send_line(&tx, sid, sname, LogLevel::Info, "[STDERR]");
                send_line(&tx, sid, sname, LogLevel::Error, err.user_message());
                failed_count += 1;
                stop_queue = true;
                overall = "failed";
                stop_reason = "Koneksi/eksekusi gagal; antrean dihentikan.";
                items.push(execution_repository::ExecutionItemRecord {
                    id: Uuid::new_v4().to_string(),
                    execution_id: execution_id.clone(),
                    command_id: cmd_id,
                    command_name_snapshot: command.name.clone(),
                    command_snapshot: command.command_text.clone(),
                    started_at: Some(cmd_started),
                    finished_at,
                    duration_ms,
                    exit_code: None,
                    stdout: String::new(),
                    stderr: err.user_message(),
                    status: "failed".into(),
                });
                let _ = tx.send(ExecutionEvent::finished(
                    sid,
                    sname,
                    ExecutionOutcome::Failed,
                    None,
                    duration_ms,
                ));
            }
        }
    }

    if cancel.load(Ordering::SeqCst) && overall != "cancelled" {
        overall = "cancelled";
    }
    if overall == "success" && failed_count == 0 && skipped_count == 0 {
        overall = "success";
    } else if overall == "success" {
        overall = "partial";
    }

    let finished_at = database::now_iso();
    let record = execution_repository::ExecutionRecord {
        id: execution_id.clone(),
        batch_id,
        server_id: Some(target.server_id.clone()),
        server_name_snapshot: target.server_name.clone(),
        host_snapshot: target.host.clone(),
        port_snapshot: target.port,
        username_snapshot: target.username.clone(),
        started_at,
        finished_at: Some(finished_at),
        status: overall.to_string(),
        total_commands: total,
        success_count,
        failed_count,
        skipped_count,
    };
    let db_result = match &history_db {
        Some(path) => database::open_connection_at(path),
        None => database::open_existing_database(),
    };
    let saved = match db_result {
        Ok(conn) => match execution_repository::save_execution(&conn, &record, &items) {
            Ok(()) => true,
            Err(err) => {
                send_line(
                    &tx,
                    sid,
                    sname,
                    LogLevel::Error,
                    format!("Gagal menyimpan history eksekusi: {}", err.user_message()),
                );
                false
            }
        },
        Err(err) => {
            send_line(
                &tx,
                sid,
                sname,
                LogLevel::Error,
                format!("Gagal membuka database untuk history: {}", err.user_message()),
            );
            false
        }
    };
    if !saved {
        send_line(
            &tx,
            sid,
            sname,
            LogLevel::Error,
            "STATUS AKHIR: FAILED (history/evidence tidak tersimpan)",
        );
    }

    send_line(&tx, sid, sname, LogLevel::Info, separator());
    send_line(&tx, sid, sname, LogLevel::Info, "EXECUTION SUMMARY");
    send_line(&tx, sid, sname, LogLevel::Info, format!("Total   : {total}"));
    send_line(&tx, sid, sname, LogLevel::Success, format!("Success : {success_count}"));
    send_line(&tx, sid, sname, LogLevel::Error, format!("Failed  : {failed_count}"));
    send_line(&tx, sid, sname, LogLevel::Warning, format!("Skipped : {skipped_count}"));
    send_line(&tx, sid, sname, LogLevel::Info, separator());
    if !stop_reason.is_empty() && (failed_count > 0 || skipped_count > 0) {
        send_line(&tx, sid, sname, LogLevel::Warning, stop_reason);
    }
    send_line(
        &tx,
        sid,
        sname,
        LogLevel::Info,
        format!("STATUS AKHIR: {}", overall.to_uppercase()),
    );
    let final_status = if !saved {
        ExecutionStatus::Failed
    } else {
        match overall {
            "success" => ExecutionStatus::Success,
            "partial" => ExecutionStatus::Partial,
            "cancelled" => ExecutionStatus::Cancelled,
            "failed" => ExecutionStatus::Failed,
            _ => ExecutionStatus::Partial,
        }
    };
    let final_execution_id = if saved { Some(execution_id) } else { None };
    let _ = tx.send(ExecutionEvent::final_status(
        sid,
        sname,
        final_status,
        final_execution_id,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::evidence_service::suggest_evidence_filename;
    use crate::storage::execution_repository::ExecutionRecord;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::RecvTimeoutError;

    struct TestRun {
        dir: PathBuf,
        db_path: PathBuf,
        port: u16,
        expected: String,
    }

    fn setup_run() -> TestRun {
        let (port, expected) = client::test_support::spawn_exec_ssh_server_dedicated();
        let dir = std::env::temp_dir().join(format!("rim exec {}", Uuid::new_v4()));
        let conn = database::open_database_at(&dir).unwrap();
        let mut server = crate::domain::server::Server::new(
            "RHEL-TEST".into(),
            "127.0.0.1".into(),
            port,
            "ops".into(),
            String::new(),
        );
        server.id = "srv-test".into();
        crate::storage::server_repository::upsert(&conn, &server, None, None).unwrap();
        drop(conn);
        let db_path = dir.join("data").join("rim-runner.db");
        TestRun {
            dir,
            db_path,
            port,
            expected,
        }
    }

    impl TestRun {
        fn target(&self) -> ExecutionTarget {
            ExecutionTarget {
                server_id: "srv-test".into(),
                server_name: "RHEL-TEST".into(),
                host: "127.0.0.1".into(),
                port: self.port,
                username: "ops".into(),
            }
        }

        fn spawn(
            &self,
            commands: Vec<(&str, u64)>,
            cancel: Arc<AtomicBool>,
        ) -> (mpsc::Receiver<ExecutionEvent>, thread::JoinHandle<()>) {
            let snapshots = commands
                .into_iter()
                .enumerate()
                .map(|(i, (text, timeout))| CommandSnapshot {
                    command_id: format!("cmd-{i}"),
                    name: text.into(),
                    command_text: text.into(),
                    timeout_seconds: timeout,
                })
                .collect();
            let execution_id = Uuid::new_v4().to_string();
            let (tx, rx) = mpsc::channel();
            let target = self.target();
            let expected = self.expected.clone();
            let db_path = self.db_path.clone();
            let worker = thread::spawn(move || {
                run_real_execution(
                    target,
                    snapshots,
                    execution_id,
                    Some("batch-test".into()),
                    expected,
                    "secret".into(),
                    cancel,
                    tx,
                    Some(db_path),
                )
            });
            (rx, worker)
        }

        fn cleanup(&self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn outcomes(events: &[ExecutionEvent]) -> Vec<(ExecutionOutcome, Option<i32>)> {
        events
            .iter()
            .filter_map(|e| e.outcome.map(|o| (o, e.exit_code)))
            .collect()
    }

    fn lines(events: &[ExecutionEvent]) -> Vec<(LogLevel, &str)> {
        events
            .iter()
            .filter(|e| e.outcome.is_none() && e.final_status.is_none())
            .map(|e| (e.level, e.text.as_str()))
            .collect()
    }

    fn final_status(events: &[ExecutionEvent]) -> ExecutionStatus {
        events.iter().find_map(|e| e.final_status).unwrap()
    }

    fn history_for(
        db_path: &Path,
        id: &str,
    ) -> (ExecutionRecord, Vec<execution_repository::ExecutionItemRecord>) {
        let conn = database::open_connection_at(db_path).unwrap();
        let record = execution_repository::list_executions(&conn)
            .unwrap()
            .into_iter()
            .find(|r| r.id == id)
            .unwrap();
        let items = execution_repository::list_items(&conn, id).unwrap();
        (record, items)
    }

    #[test]
    fn request_run_requires_selection() {
        let mut state = AppState::new();
        request_run_confirmation(&mut state);
        assert!(state.confirmation.is_none());
        state.servers[0].selected = true;
        request_run_confirmation(&mut state);
        assert!(state.confirmation.is_none());
        let id = state.server_commands()[0].id.clone();
        crate::application::command_service::toggle_command(&mut state, &id, true);
        request_run_confirmation(&mut state);
        assert!(matches!(state.confirmation, Some(ConfirmationKind::Run { .. })));
    }

    #[test]
    fn effective_concurrency_bounds_properly() {
        assert_eq!(effective_concurrency(0, 8), 8);
        assert_eq!(effective_concurrency(5, 3), 3);
        assert_eq!(effective_concurrency(2, 6), 2);
        assert_eq!(effective_concurrency(5, 0), 1);
    }

    #[test]
    fn filename_suggestion_is_sanitized() {
        let name = suggest_evidence_filename("RHEL/01:prod");
        assert!(name.starts_with("RIM_EVIDENCE_RHEL_01_prod_"));
        assert!(name.ends_with(".txt"));
    }

    #[test]
    fn buffered_lines_reassemble_split_packets() {
        let (tx, rx) = mpsc::channel();
        let mut buf = String::new();
        push_buffered_lines(&mut buf, "baris ", &tx, "s1", "RHEL-01", LogLevel::Stdout);
        assert!(rx.try_recv().is_err());
        push_buffered_lines(
            &mut buf,
            "satu\r\nbaris dua",
            &tx,
            "s1",
            "RHEL-01",
            LogLevel::Stdout,
        );
        assert_eq!(rx.try_recv().unwrap().text, "baris satu");
        assert!(rx.try_recv().is_err());
        flush_buffered_line(&mut buf, &tx, "s1", "RHEL-01", LogLevel::Stdout);
        assert_eq!(rx.try_recv().unwrap().text, "baris dua");
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn stop_on_failure_classification_stops_queue_only_on_non_success() {
        let base = client::CommandRunResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: Some(0),
            timed_out: false,
            cancelled: false,
            connection_lost: false,
        };
        assert_eq!(
            classify_run(&base),
            (ExecutionOutcome::Success, "success", false)
        );

        let failed = client::CommandRunResult {
            exit_code: Some(7),
            ..base.clone()
        };
        assert_eq!(
            classify_run(&failed),
            (ExecutionOutcome::Failed, "failed", true)
        );

        let timed_out = client::CommandRunResult {
            exit_code: None,
            timed_out: true,
            ..base.clone()
        };
        assert_eq!(
            classify_run(&timed_out),
            (ExecutionOutcome::Timeout, "timeout", true)
        );

        let cancelled = client::CommandRunResult {
            exit_code: None,
            cancelled: true,
            ..base.clone()
        };
        assert_eq!(
            classify_run(&cancelled),
            (ExecutionOutcome::Cancelled, "cancelled", true)
        );

        let lost = client::CommandRunResult {
            exit_code: None,
            connection_lost: true,
            ..base.clone()
        };
        assert_eq!(
            classify_run(&lost),
            (ExecutionOutcome::Unknown, "unknown", true)
        );

        let no_status = client::CommandRunResult {
            exit_code: None,
            ..base
        };
        assert_eq!(
            classify_run(&no_status),
            (ExecutionOutcome::Unknown, "unknown", true)
        );
    }

    #[tokio::test]
    async fn parallel_batch_runs_multiple_servers_and_persists_shared_batch_id() {
        let run = setup_run();
        let make_job = |id: &str, name: &str, cmd: &str| ServerBatchJob {
            target: ExecutionTarget {
                server_id: id.into(),
                server_name: name.into(),
                host: "127.0.0.1".into(),
                port: run.port,
                username: "ops".into(),
            },
            commands: vec![CommandSnapshot {
                command_id: "c1".into(),
                name: cmd.into(),
                command_text: cmd.into(),
                timeout_seconds: 5,
            }],
            expected_fingerprint: run.expected.clone(),
            password: "secret".into(),
        };

        let (tx, rx) = mpsc::channel();
        spawn_batch_workers(
            vec![
                make_job("s1", "RHEL-01", "ok"),
                make_job("s2", "RHEL-02", "fail"),
                make_job("s3", "RHEL-03", "ok"),
            ],
            "batch-multi-1".into(),
            3,
            Arc::new(AtomicBool::new(false)),
            tx,
            Some(run.db_path.clone()),
        );
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        let finals: Vec<(&str, ExecutionStatus)> = events
            .iter()
            .filter_map(|e| e.final_status.map(|s| (e.server_id.as_str(), s)))
            .collect();
        assert_eq!(finals.len(), 3);
        assert!(finals.contains(&("s1", ExecutionStatus::Success)));
        assert!(finals.contains(&("s2", ExecutionStatus::Partial)));
        assert!(finals.contains(&("s3", ExecutionStatus::Success)));

        let conn = database::open_connection_at(&run.db_path).unwrap();
        let records = execution_repository::list_executions(&conn).unwrap();
        assert_eq!(records.len(), 3);
        assert!(records.iter().all(|r| r.batch_id.as_deref() == Some("batch-multi-1")));
        run.cleanup();
    }

    #[tokio::test]
    async fn successful_command_reports_output_exit_code_duration_and_history() {
        let run = setup_run();
        let (rx, worker) = run.spawn(vec![("ok", 5)], Arc::new(AtomicBool::new(false)));
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        worker.join().unwrap();
        let final_id = events
            .iter()
            .find_map(|e| e.execution_id.clone())
            .expect("execution id");
        let lines = lines(&events);

        assert_eq!(final_status(&events), ExecutionStatus::Success);
        assert_eq!(
            outcomes(&events),
            vec![(ExecutionOutcome::Success, Some(0))]
        );
        assert!(lines
            .iter()
            .any(|(lvl, t)| *lvl == LogLevel::Command && t.contains("[COMMAND 01/01] ok")));
        assert!(lines
            .iter()
            .any(|(lvl, t)| *lvl == LogLevel::Stdout && t.contains("baris 2 ✓")));
        assert!(events.iter().any(|e| {
            e.outcome == Some(ExecutionOutcome::Success)
                && e.exit_code == Some(0)
                && e.duration_ms > 0
        }));

        let (record, items) = history_for(&run.db_path, &final_id);
        assert_eq!(record.status, "success");
        assert_eq!(record.total_commands, 1);
        assert_eq!(record.success_count, 1);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].status, "success");
        assert_eq!(items[0].stdout, "baris 1\nbaris 2 ✓\n");
        assert_eq!(items[0].exit_code, Some(0));
        run.cleanup();
    }

    #[tokio::test]
    async fn non_zero_exit_preserves_stderr_and_skips_remaining_queue() {
        let run = setup_run();
        let (rx, worker) = run.spawn(
            vec![("fail", 5), ("ok", 5)],
            Arc::new(AtomicBool::new(false)),
        );
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        worker.join().unwrap();
        let final_id = events.iter().find_map(|e| e.execution_id.clone()).unwrap();
        let lines = lines(&events);

        assert_eq!(final_status(&events), ExecutionStatus::Partial);
        assert_eq!(
            outcomes(&events),
            vec![
                (ExecutionOutcome::Failed, Some(7)),
                (ExecutionOutcome::Skipped, None),
            ]
        );
        assert!(lines
            .iter()
            .any(|(lvl, t)| *lvl == LogLevel::Stderr && *t == "boom"));

        let (record, items) = history_for(&run.db_path, &final_id);
        assert_eq!(record.status, "partial");
        assert_eq!(record.failed_count, 1);
        assert_eq!(record.skipped_count, 1);
        assert_eq!(items[0].stderr, "boom\n");
        assert_eq!(items[0].status, "failed");
        assert_eq!(items[1].status, "skipped");
        run.cleanup();
    }

    #[tokio::test]
    async fn stdout_and_stderr_are_both_kept_when_exit_code_is_zero() {
        let run = setup_run();
        let (rx, worker) = run.spawn(vec![("mixed", 5)], Arc::new(AtomicBool::new(false)));
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        worker.join().unwrap();
        assert_eq!(final_status(&events), ExecutionStatus::Success);
        let final_id = events.iter().find_map(|e| e.execution_id.clone()).unwrap();
        let lines = lines(&events);
        assert!(lines
            .iter()
            .any(|(lvl, t)| *lvl == LogLevel::Stdout && *t == "stdout saat sukses"));
        assert!(lines
            .iter()
            .any(|(lvl, t)| *lvl == LogLevel::Stderr && *t == "stderr saat sukses"));

        let (_, items) = history_for(&run.db_path, &final_id);
        assert_eq!(items[0].exit_code, Some(0));
        assert_eq!(items[0].stdout, "stdout saat sukses\n");
        assert_eq!(items[0].stderr, "stderr saat sukses\n");
        run.cleanup();
    }

    #[tokio::test]
    async fn command_without_output_marks_empty_and_succeeds() {
        let run = setup_run();
        let (rx, worker) = run.spawn(vec![("empty", 5)], Arc::new(AtomicBool::new(false)));
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        worker.join().unwrap();
        assert_eq!(final_status(&events), ExecutionStatus::Success);
        assert_eq!(
            outcomes(&events),
            vec![(ExecutionOutcome::Success, Some(0))]
        );
        let lines = lines(&events);
        assert_eq!(lines.iter().filter(|(_, t)| *t == "<empty>").count(), 2);
        run.cleanup();
    }

    #[tokio::test]
    async fn long_running_command_streams_chunks_before_finishing() {
        let run = setup_run();
        let (rx, worker) = run.spawn(vec![("long", 10)], Arc::new(AtomicBool::new(false)));
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        worker.join().unwrap();
        assert_eq!(final_status(&events), ExecutionStatus::Success);
        let positions: Vec<(usize, &str)> = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                if e.level == LogLevel::Stdout
                    && ["awal ✓", "tengah", "akhir"].contains(&e.text.as_str())
                {
                    Some((i, e.text.as_str()))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(positions.len(), 3);
        assert!(positions[0].0 < positions[1].0 && positions[1].0 < positions[2].0);
        let finished_at = events.iter().position(|e| e.outcome.is_some()).unwrap();
        assert!(positions[2].0 < finished_at);
        assert!(events
            .iter()
            .any(|e| e.outcome == Some(ExecutionOutcome::Success) && e.duration_ms >= 200));
        run.cleanup();
    }

    #[tokio::test]
    async fn timeout_stops_queue_and_skips_remaining() {
        let run = setup_run();
        let (rx, worker) = run.spawn(
            vec![("slow", 1), ("ok", 5)],
            Arc::new(AtomicBool::new(false)),
        );
        let events: Vec<ExecutionEvent> = rx.iter().collect();
        worker.join().unwrap();
        assert_eq!(final_status(&events), ExecutionStatus::Partial);
        assert_eq!(
            outcomes(&events),
            vec![
                (ExecutionOutcome::Timeout, None),
                (ExecutionOutcome::Skipped, None)
            ]
        );
        let lines = lines(&events);
        assert!(lines
            .iter()
            .any(|(lvl, t)| *lvl == LogLevel::Warning && t.contains("Stop-on-failure")));
        let final_id = events.iter().find_map(|e| e.execution_id.clone()).unwrap();
        let (record, items) = history_for(&run.db_path, &final_id);
        assert_eq!(record.status, "partial");
        assert_eq!(items[0].status, "timeout");
        assert_eq!(items[1].status, "skipped");
        run.cleanup();
    }

    #[tokio::test]
    async fn cancellation_marks_running_cancelled_and_pending_skipped() {
        let run = setup_run();
        let cancel = Arc::new(AtomicBool::new(false));
        let (rx, worker) = run.spawn(
            vec![("slow", 10), ("ok", 5), ("empty", 5)],
            Arc::clone(&cancel),
        );
        let mut events = Vec::new();
        loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(event) => {
                    let started = event.level == LogLevel::Command
                        && event.text.contains("[COMMAND 01/03]");
                    events.push(event);
                    if started {
                        cancel.store(true, Ordering::SeqCst);
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => panic!("command tidak mulai dalam batas waktu"),
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("worker berhenti sebelum command mulai")
                }
            }
        }
        for event in rx {
            events.push(event);
        }
        worker.join().unwrap();
        assert_eq!(final_status(&events), ExecutionStatus::Cancelled);
        assert_eq!(
            outcomes(&events),
            vec![
                (ExecutionOutcome::Cancelled, None),
                (ExecutionOutcome::Skipped, None),
                (ExecutionOutcome::Skipped, None),
            ]
        );
        let final_id = events.iter().find_map(|e| e.execution_id.clone()).unwrap();
        let (record, items) = history_for(&run.db_path, &final_id);
        assert_eq!(record.status, "cancelled");
        assert_eq!(record.skipped_count, 2);
        assert_eq!(items[0].status, "cancelled");
        let conn = database::open_connection_at(&run.db_path).unwrap();
        let integrity: String = conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        run.cleanup();
    }

    #[tokio::test]
    async fn closing_receiver_during_execution_keeps_history_consistent() {
        let run = setup_run();
        let (rx, worker) = run.spawn(
            vec![("long", 10), ("ok", 5)],
            Arc::new(AtomicBool::new(false)),
        );
        drop(rx);
        worker.join().unwrap();
        let conn = database::open_connection_at(&run.db_path).unwrap();
        let records = execution_repository::list_executions(&conn).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].status, "success");
        assert_eq!(records[0].total_commands, 2);
        assert_eq!(
            execution_repository::list_items(&conn, &records[0].id)
                .unwrap()
                .len(),
            2
        );
        let integrity: String = conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        run.cleanup();
    }
}

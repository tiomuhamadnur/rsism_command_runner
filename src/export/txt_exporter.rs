use crate::storage::execution_repository::{ExecutionItemRecord, ExecutionRecord};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

const SEPARATOR: &str = "============================================================";

pub fn separator() -> &'static str {
    SEPARATOR
}

pub fn format_timestamp(raw: Option<&str>) -> String {
    let Some(raw) = raw else {
        return "-".to_string();
    };
    let Ok(parsed) = OffsetDateTime::parse(raw, &Rfc3339) else {
        return raw.to_string();
    };
    let local = parsed
        .to_offset(
            OffsetDateTime::now_local()
                .unwrap_or_else(|_| OffsetDateTime::now_utc())
                .offset(),
        );
    let fmt = time::macros::format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second] [offset_hour sign:mandatory]:[offset_minute]"
    );
    local.format(fmt).unwrap_or_else(|_| raw.to_string())
}

fn status_label(status: &str) -> String {
    match status {
        "success" => "SUCCESS".to_string(),
        "partial" => "PARTIAL".to_string(),
        "failed" => "FAILED".to_string(),
        "cancelled" => "CANCELLED".to_string(),
        "timeout" => "TIMEOUT".to_string(),
        "skipped" => "SKIPPED".to_string(),
        "unknown" => "UNKNOWN".to_string(),
        other => other.to_uppercase(),
    }
}

fn seconds_label(duration_ms: u64) -> String {
    format!("{:.2} seconds", duration_ms as f64 / 1000.0)
}

pub fn render_evidence(record: &ExecutionRecord, items: &[ExecutionItemRecord]) -> String {
    let mut out = String::new();
    let sep = separator();

    out.push_str(&format!("{sep}\n"));
    out.push_str("RIM COMMAND RUNNER - EXECUTION EVIDENCE\n");
    out.push_str(&format!("{sep}\n"));
    out.push_str(&format!("Application Version : {APP_VERSION}\n"));
    out.push_str(&format!("Execution ID        : {}\n", record.id));
    out.push_str(&format!("Server Name         : {}\n", record.server_name_snapshot));
    out.push_str(&format!("Host                : {}\n", record.host_snapshot));
    out.push_str(&format!("Port                : {}\n", record.port_snapshot));
    out.push_str(&format!("Username            : {}\n", record.username_snapshot));
    out.push_str(&format!("Started At          : {}\n", format_timestamp(Some(&record.started_at))));
    out.push_str(&format!("Finished At         : {}\n", format_timestamp(record.finished_at.as_deref())));
    out.push_str(&format!("Overall Status      : {}\n", status_label(&record.status)));
    out.push('\n');

    let total = items.len();
    for (index, item) in items.iter().enumerate() {
        out.push_str(&format!("{sep}\n"));
        out.push_str(&format!(
            "[COMMAND {:02}/{:02}] {}\n",
            index + 1,
            total,
            item.command_name_snapshot
        ));
        out.push_str(&format!("{sep}\n"));
        out.push_str("Command:\n");
        out.push_str(&format!("{}\n\n", item.command_snapshot));
        out.push_str("[STDOUT]\n");
        if item.stdout.is_empty() {
            out.push_str("<empty>\n");
        } else {
            out.push_str(&item.stdout);
            if !item.stdout.ends_with('\n') {
                out.push('\n');
            }
        }
        out.push('\n');
        out.push_str("[STDERR]\n");
        if item.stderr.is_empty() {
            out.push_str("<empty>\n");
        } else {
            out.push_str(&item.stderr);
            if !item.stderr.ends_with('\n') {
                out.push('\n');
            }
        }
        out.push('\n');
        out.push_str(&format!(
            "Exit Code : {}\n",
            item.exit_code
                .map(|code| code.to_string())
                .unwrap_or_else(|| "unknown".to_string())
        ));
        out.push_str(&format!("Duration  : {}\n", seconds_label(item.duration_ms)));
        out.push_str(&format!("Status    : {}\n\n", status_label(&item.status)));
    }

    let mut failed = 0usize;
    let mut timed_out = 0usize;
    let mut cancelled = 0usize;
    let mut unknown = 0usize;
    for item in items {
        match item.status.as_str() {
            "failed" => failed += 1,
            "timeout" => timed_out += 1,
            "cancelled" => cancelled += 1,
            "unknown" => unknown += 1,
            _ => {}
        }
    }
    let failed_display = if items.is_empty() {
        record.failed_count
    } else {
        failed
    };

    out.push_str(&format!("{sep}\n"));
    out.push_str("EXECUTION SUMMARY\n");
    out.push_str(&format!("{sep}\n"));
    out.push_str(&format!("Total Commands   : {}\n", record.total_commands));
    out.push_str(&format!("Successful       : {}\n", record.success_count));
    out.push_str(&format!("Failed           : {failed_display}\n"));
    out.push_str(&format!("Timed Out        : {timed_out}\n"));
    out.push_str(&format!("Skipped          : {}\n", record.skipped_count));
    out.push_str(&format!("Unknown          : {unknown}\n"));
    if cancelled > 0 {
        out.push_str(&format!("Cancelled        : {cancelled}\n"));
    }
    out.push_str(&format!("{sep}\n"));
    out.push_str("END OF EVIDENCE\n");
    out.push_str(&format!("{sep}\n"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_record(status: &str) -> ExecutionRecord {
        ExecutionRecord {
            id: "exec-123".into(),
            batch_id: None,
            server_id: Some("server-1".into()),
            server_name_snapshot: "RHEL-01".into(),
            host_snapshot: "10.10.10.101".into(),
            port_snapshot: 22,
            username_snapshot: "admin".into(),
            started_at: "2026-12-24T14:05:30Z".into(),
            finished_at: Some("2026-12-24T14:05:32Z".into()),
            status: status.into(),
            total_commands: 2,
            success_count: 1,
            failed_count: 1,
            skipped_count: 0,
        }
    }

    fn sample_items() -> Vec<ExecutionItemRecord> {
        vec![
            ExecutionItemRecord {
                id: "item-1".into(),
                execution_id: "exec-123".into(),
                command_id: Some("cmd-1".into()),
                command_name_snapshot: "Restart Zabbix Agent".into(),
                command_snapshot: "sudo systemctl restart zabbix-agent".into(),
                started_at: Some("2026-12-24T14:05:30Z".into()),
                finished_at: Some("2026-12-24T14:05:31Z".into()),
                duration_ms: 1250,
                exit_code: Some(0),
                stdout: "line 1\nline 2\n".into(),
                stderr: String::new(),
                status: "success".into(),
            },
            ExecutionItemRecord {
                id: "item-2".into(),
                execution_id: "exec-123".into(),
                command_id: Some("cmd-2".into()),
                command_name_snapshot: "Check Service".into(),
                command_snapshot: "systemctl is-active zabbix-agent".into(),
                started_at: Some("2026-12-24T14:05:31Z".into()),
                finished_at: Some("2026-12-24T14:05:32Z".into()),
                duration_ms: 200,
                exit_code: Some(3),
                stdout: String::new(),
                stderr: "inactive\n".into(),
                status: "failed".into(),
            },
        ]
    }

    #[test]
    fn evidence_contains_structured_fields_and_no_credentials() {
        let text = render_evidence(&sample_record("partial"), &sample_items());
        assert!(text.contains("RIM COMMAND RUNNER - EXECUTION EVIDENCE"));
        assert!(text.contains("Execution ID        : exec-123"));
        assert!(text.contains("Server Name         : RHEL-01"));
        assert!(text.contains("Host                : 10.10.10.101"));
        assert!(text.contains("Port                : 22"));
        assert!(text.contains("Username            : admin"));
        assert!(text.contains("Overall Status      : PARTIAL"));
        assert!(text.contains("[COMMAND 01/02] Restart Zabbix Agent"));
        assert!(text.contains("sudo systemctl restart zabbix-agent"));
        assert!(text.contains("line 1\nline 2"));
        assert!(text.contains("Exit Code : 3"));
        assert!(text.contains("Duration  : 1.25 seconds"));
        assert!(text.contains("Status    : SUCCESS"));
        assert!(text.contains("Status    : FAILED"));
        assert!(text.contains("Total Commands   : 2"));
        assert!(text.contains("Successful       : 1"));
        assert!(text.contains("Failed           : 1"));
        assert!(text.contains("END OF EVIDENCE"));
        assert!(!text.to_lowercase().contains("password"));
        assert!(!text.to_lowercase().contains("credential"));
    }

    #[test]
    fn evidence_preserves_utf8_and_multiline_output() {
        let mut items = sample_items();
        items[0].stdout = "Aktif: zabbix-agent ✓\n baris dua\n".into();
        let text = render_evidence(&sample_record("success"), &items);
        assert!(text.contains("Aktif: zabbix-agent ✓"));
        assert!(text.contains("baris dua"));
        assert!(text.contains("[STDOUT]"));
        assert!(text.contains("[STDERR]"));
    }

    #[test]
    fn evidence_reports_actual_partial_failed_and_cancelled_status() {
        for status in ["partial", "failed", "cancelled"] {
            let text = render_evidence(&sample_record(status), &sample_items());
            assert!(text.contains(&format!("Overall Status      : {}", status.to_uppercase())));
        }
        let mut items = sample_items();
        items[1].status = "timeout".into();
        let text = render_evidence(&sample_record("failed"), &items);
        assert!(text.contains("Timed Out        : 1"));
        assert!(text.contains("Status    : TIMEOUT"));

        items[1].status = "cancelled".into();
        let text = render_evidence(&sample_record("cancelled"), &items);
        assert!(text.contains("Cancelled        : 1"));
    }
}

use crate::domain::errors::{AppError, AppResult};
use crate::ssh::host_key::{self, HostKeyInfo};
use russh::client::{self, AuthResult, Config, Handler};
use russh::keys::PublicKeyOrCertificate;
use russh::{Disconnect, Error as RusshError};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub const AUTH_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostKeyInspection {
    pub info: HostKeyInfo,
    pub mismatch: Option<String>,
}

struct KeyHandler {
    expected_fingerprint: Option<String>,
    observed: Arc<Mutex<Option<HostKeyInfo>>>,
}

impl Handler for KeyHandler {
    type Error = RusshError;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let info = host_key::from_public_key(server_public_key);
        if let Ok(mut guard) = self.observed.lock() {
            *guard = Some(info.clone());
        }
        let accepted = match &self.expected_fingerprint {
            Some(expected) => expected == &info.fingerprint,
            None => false,
        };
        Ok(accepted)
    }
}

fn observed_key(observed: &Arc<Mutex<Option<HostKeyInfo>>>) -> AppResult<HostKeyInfo> {
    observed
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
        .ok_or_else(|| {
            AppError::Ssh("Tidak dapat membaca host key dari server SSH.".to_string())
        })
}

fn connect_error(host: &str, port: u16, err: RusshError) -> AppError {
    let text = err.to_string();
    let lower = text.to_lowercase();
    if lower.contains("refused") || lower.contains("unreachable") || lower.contains("not found") {
        AppError::Ssh(format!(
            "Server {host}:{port} tidak dapat dijangkau ({text})."
        ))
    } else if lower.contains("host key") || lower.contains("server key") {
        AppError::Ssh(format!("Verifikasi host key gagal untuk {host}:{port}: {text}"))
    } else {
        AppError::Ssh(format!("Gagal terhubung ke {host}:{port}: {text}"))
    }
}

pub async fn read_host_key(
    host: &str,
    port: u16,
    expected_fingerprint: Option<&str>,
) -> AppResult<HostKeyInspection> {
    read_host_key_with_timeout(host, port, expected_fingerprint, CONNECT_TIMEOUT).await
}

pub async fn read_host_key_with_timeout(
    host: &str,
    port: u16,
    expected_fingerprint: Option<&str>,
    timeout: Duration,
) -> AppResult<HostKeyInspection> {
    let observed = Arc::new(Mutex::new(None));
    let handler = KeyHandler {
        expected_fingerprint: None,
        observed: observed.clone(),
    };
    let config = Arc::new(Config::default());
    let result = tokio::time::timeout(
        timeout,
        client::connect(config, (host, port), handler),
    )
    .await;

    match result {
        Ok(Ok(handle)) => {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "key inspection", "en")
                .await;
        }
        Ok(Err(err)) => {
            if observed_key(&observed).is_err() {
                return Err(connect_error(host, port, err));
            }
        }
        Err(_) => {
            return Err(AppError::Ssh(format!(
                "Connection timeout ke {host}:{port} (>{} detik).",
                timeout.as_secs()
            )));
        }
    }

    let info = observed_key(&observed)?;
    let mismatch = match expected_fingerprint {
        Some(expected) if expected != info.fingerprint => Some(expected.to_string()),
        _ => None,
    };
    Ok(HostKeyInspection { info, mismatch })
}

async fn connect_authenticated(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    expected_fingerprint: &str,
) -> AppResult<(client::Handle<KeyHandler>, HostKeyInfo)> {
    let observed = Arc::new(Mutex::new(None));
    let handler = KeyHandler {
        expected_fingerprint: Some(expected_fingerprint.to_string()),
        observed: observed.clone(),
    };
    let config = Arc::new(Config::default());
    let mut handle = match tokio::time::timeout(
        CONNECT_TIMEOUT,
        client::connect(config, (host, port), handler),
    )
    .await
    {
        Ok(Ok(handle)) => handle,
        Ok(Err(err)) => {
            if let Ok(info) = observed_key(&observed)
                && info.fingerprint != expected_fingerprint
            {
                return Err(AppError::Ssh(format!(
                    "Host key berubah untuk {host}:{port}. Diharapkan {expected_fingerprint}, diterima {}. Koneksi ditolak.",
                    info.fingerprint
                )));
            }
            return Err(connect_error(host, port, err));
        }
        Err(_) => {
            return Err(AppError::Ssh(format!(
                "Connection timeout ke {host}:{port} (>{} detik).",
                CONNECT_TIMEOUT.as_secs()
            )));
        }
    };

    let info = observed_key(&observed)?;
    match tokio::time::timeout(
        AUTH_TIMEOUT,
        handle.authenticate_password(username, password),
    )
    .await
    {
        Ok(Ok(AuthResult::Success)) => {}
        Ok(Ok(AuthResult::Failure { .. })) => {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "auth failed", "en")
                .await;
            return Err(AppError::Ssh(format!(
                "Autentikasi password gagal untuk {username}@{host}:{port}."
            )));
        }
        Ok(Err(err)) => {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "auth error", "en")
                .await;
            return Err(AppError::Ssh(format!(
                "Autentikasi gagal untuk {username}@{host}:{port}: {err}"
            )));
        }
        Err(_) => {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "auth timeout", "en")
                .await;
            return Err(AppError::Ssh(format!(
                "Authentication timeout untuk {username}@{host}:{port} (>{} detik).",
                AUTH_TIMEOUT.as_secs()
            )));
        }
    }
    Ok((handle, info))
}

pub async fn test_connection(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    expected_fingerprint: &str,
) -> AppResult<HostKeyInfo> {
    let (handle, info) = connect_authenticated(host, port, username, password, expected_fingerprint).await?;
    let session = match tokio::time::timeout(AUTH_TIMEOUT, handle.channel_open_session()).await {
        Ok(Ok(channel)) => channel,
        Ok(Err(err)) => {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "session failed", "en")
                .await;
            return Err(AppError::Ssh(format!(
                "Gagal membuka SSH session untuk {username}@{host}:{port}: {err}"
            )));
        }
        Err(_) => {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "session timeout", "en")
                .await;
            return Err(AppError::Ssh(format!(
                "Timeout membuka SSH session untuk {username}@{host}:{port}."
            )));
        }
    };
    let _ = session.close().await;
    let _ = handle
        .disconnect(Disconnect::ByApplication, "test complete", "en")
        .await;
    Ok(info)
}

#[derive(Clone)]
pub struct SshConnection {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub expected_fingerprint: String,
}

impl std::fmt::Debug for SshConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SshConnection")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("expected_fingerprint", &self.expected_fingerprint)
            .finish()
    }
}

impl Drop for SshConnection {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.password.zeroize();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRunResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub cancelled: bool,
    pub connection_lost: bool,
}

pub async fn execute_command(
    conn: &SshConnection,
    command: &str,
    timeout: Duration,
    cancel: Arc<AtomicBool>,
    on_chunk: impl Fn(&str, bool) + Send + 'static,
) -> AppResult<CommandRunResult> {
    let SshConnection { host, port, username, password, expected_fingerprint } = conn;
    let (handle, _info) = connect_authenticated(host, *port, username, password, expected_fingerprint).await?;
    let mut channel = match tokio::time::timeout(AUTH_TIMEOUT, handle.channel_open_session()).await {
        Ok(Ok(channel)) => channel,
        Ok(Err(err)) => {
            let _ = handle.disconnect(Disconnect::ByApplication, "session failed", "en").await;
            return Err(AppError::Ssh(format!("Gagal membuka SSH session untuk {username}@{host}:{port}: {err}")));
        }
        Err(_) => {
            let _ = handle.disconnect(Disconnect::ByApplication, "session timeout", "en").await;
            return Err(AppError::Ssh(format!("Timeout membuka SSH session untuk {username}@{host}:{port}.")));
        }
    };

    if let Err(err) = channel.exec(true, command.as_bytes().to_vec()).await {
        let _ = channel.close().await;
        let _ = handle.disconnect(Disconnect::ByApplication, "exec failed", "en").await;
        return Err(AppError::Ssh(format!("Gagal menjalankan command: {err}")));
    }

    let started = std::time::Instant::now();
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut stdout_truncated = false;
    let mut stderr_truncated = false;
    let mut exit_code = None;
    let mut timed_out = false;
    let mut cancelled = false;
    let mut connection_lost = false;
    let mut saw_eof = false;
    const MAX_CAPTURE: usize = 256 * 1024;

    loop {
        if cancel.load(std::sync::atomic::Ordering::SeqCst) {
            cancelled = true;
            let _ = channel.close().await;
            break;
        }
        if started.elapsed() >= timeout {
            timed_out = true;
            let _ = channel.close().await;
            break;
        }
        let remaining = timeout.saturating_sub(started.elapsed());
        let wait = tokio::time::timeout(std::cmp::min(remaining, Duration::from_millis(200)), channel.wait()).await;
        match wait {
            Ok(Some(russh::ChannelMsg::Data { data })) => {
                let chunk = String::from_utf8_lossy(&data).to_string();
                if !chunk.is_empty() {
                    on_chunk(&chunk, false);
                    if append_capped(&mut stdout, &chunk, MAX_CAPTURE) {
                        stdout_truncated = true;
                    }
                }
            }
            Ok(Some(russh::ChannelMsg::ExtendedData { data, ext })) => {
                let chunk = String::from_utf8_lossy(&data).to_string();
                if ext == 1 && !chunk.is_empty() {
                    on_chunk(&chunk, true);
                    if append_capped(&mut stderr, &chunk, MAX_CAPTURE) {
                        stderr_truncated = true;
                    }
                }
            }
            Ok(Some(russh::ChannelMsg::ExitStatus { exit_status })) => {
                exit_code = Some(exit_status as i32);
                if saw_eof {
                    break;
                }
            }
            Ok(Some(russh::ChannelMsg::Eof)) => {
                saw_eof = true;
                if exit_code.is_some() {
                    break;
                }
            }
            Ok(Some(russh::ChannelMsg::Close)) => {
                break;
            }
            Ok(Some(_)) => {}
            Ok(None) => {
                if exit_code.is_none() && !cancelled && !timed_out {
                    connection_lost = true;
                }
                break;
            }
            Err(_) => {
                // poll tick, continue loop to check cancel/timeout
            }
        }
    }

    let _ = handle.disconnect(Disconnect::ByApplication, "command done", "en").await;
    if stdout_truncated { stdout.push_str("\n...[output truncated]..."); }
    if stderr_truncated { stderr.push_str("\n...[output truncated]..."); }
    Ok(CommandRunResult { stdout, stderr, exit_code, timed_out, cancelled, connection_lost })
}

fn append_capped(buf: &mut String, chunk: &str, max_bytes: usize) -> bool {
    if buf.len() >= max_bytes {
        return true;
    }
    let remaining = max_bytes - buf.len();
    if chunk.len() <= remaining {
        buf.push_str(chunk);
        return false;
    }
    let mut end = remaining;
    while end > 0 && !chunk.is_char_boundary(end) {
        end -= 1;
    }
    buf.push_str(&chunk[..end]);
    true
}

pub fn validate_connection_input(host: &str, port: u16, username: &str) -> AppResult<()> {
    if host.trim().is_empty() {
        return Err(AppError::Ssh("Host / IP wajib diisi.".to_string()));
    }
    if port == 0 {
        return Err(AppError::Ssh("Port SSH tidak valid.".to_string()));
    }
    if username.trim().is_empty() {
        return Err(AppError::Ssh("Username wajib diisi.".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn validate_connection_input_rejects_empty_host_and_username() {
        assert!(validate_connection_input("", 22, "ops").is_err());
        assert!(validate_connection_input("10.10.10.1", 0, "ops").is_err());
        assert!(validate_connection_input("10.10.10.1", 22, "").is_err());
        assert!(validate_connection_input("10.10.10.1", 2222, "ops").is_ok());
    }

    #[test]
    fn timeout_constants_are_bounded() {
        assert_eq!(CONNECT_TIMEOUT.as_secs(), 10);
        assert_eq!(AUTH_TIMEOUT.as_secs(), 10);
    }

    #[test]
    fn append_capped_respects_utf8_char_boundaries() {
        let mut buf = String::from("ab");
        assert!(append_capped(&mut buf, "✓xyz", 4));
        assert_eq!(buf, "ab");

        let mut buf2 = String::from("a");
        assert!(append_capped(&mut buf2, "é✓", 4));
        assert_eq!(buf2, "aé");
    }

    #[tokio::test]
    async fn unreachable_port_produces_clean_error() {
        let err = read_host_key("127.0.0.1", 1, None).await.err().unwrap();
        let text = err.user_message();
        assert!(text.contains("127.0.0.1:1"));
        assert!(!text.contains("password"));
    }

    struct LocalSshHandler;

    impl russh::server::Handler for LocalSshHandler {
        type Error = RusshError;

        async fn auth_password(
            &mut self,
            user: &str,
            password: &str,
        ) -> Result<russh::server::Auth, Self::Error> {
            if user == "ops" && password == "secret" {
                Ok(russh::server::Auth::Accept)
            } else {
                Ok(russh::server::Auth::reject())
            }
        }

        async fn channel_open_session(
            &mut self,
            _channel: russh::Channel<russh::server::Msg>,
            reply: russh::server::ChannelOpenHandle,
            _session: &mut russh::server::Session,
        ) -> Result<(), Self::Error> {
            reply.accept().await;
            Ok(())
        }
    }

    struct DropSessionHandler;

    impl russh::server::Handler for DropSessionHandler {
        type Error = RusshError;

        async fn auth_password(
            &mut self,
            _user: &str,
            _password: &str,
        ) -> Result<russh::server::Auth, Self::Error> {
            Ok(russh::server::Auth::Accept)
        }
    }

    fn spawn_local_ssh_server(
        drop_session: bool,
    ) -> (u16, String, tokio::task::JoinHandle<()>) {
        use russh::keys::PrivateKey;
        use russh::keys::ssh_key::private::{Ed25519Keypair, KeypairData};

        let keypair = Ed25519Keypair::from_seed(&[42u8; 32]);
        let private = PrivateKey::new(KeypairData::Ed25519(keypair), "").unwrap();
        let expected = host_key::from_public_key(&PublicKeyOrCertificate::from(
            private.public_key().clone(),
        ))
        .fingerprint;

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();

        let handle = tokio::spawn(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            let mut config = russh::server::Config::default();
            config.keys = vec![private];
            config.auth_rejection_time = Duration::from_millis(10);
            let config = Arc::new(config);
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    break;
                };
                let config = config.clone();
                tokio::spawn(async move {
                    if drop_session {
                        let session =
                            russh::server::run_stream(config, stream, DropSessionHandler).await;
                        if let Ok(session) = session {
                            let _ = session.await;
                        }
                    } else {
                        let session =
                            russh::server::run_stream(config, stream, LocalSshHandler).await;
                        if let Ok(session) = session {
                            let _ = session.await;
                        }
                    }
                });
            }
        });
        (port, expected, handle)
    }

    #[tokio::test]
    async fn local_ssh_server_host_key_and_password_auth() {
        let (port, expected, server) = spawn_local_ssh_server(false);
        assert_ne!(port, 22);

        let inspection = read_host_key("127.0.0.1", port, None).await.unwrap();
        assert_eq!(inspection.info.fingerprint, expected);
        assert_eq!(inspection.info.algorithm, "ssh-ed25519");
        assert_eq!(inspection.mismatch, None);

        let ok = test_connection("127.0.0.1", port, "ops", "secret", &expected)
            .await
            .unwrap();
        assert_eq!(ok.fingerprint, expected);

        let by_hostname = test_connection("localhost", port, "ops", "secret", &expected)
            .await
            .unwrap();
        assert_eq!(by_hostname.fingerprint, expected);

        let bad_pass = test_connection("127.0.0.1", port, "ops", "WRONG_PASSWORD_XYZ", &expected)
            .await
            .err()
            .unwrap()
            .user_message();
        assert!(bad_pass.contains("Autentikasi password gagal"));
        assert!(!bad_pass.contains("WRONG_PASSWORD_XYZ"));

        let wrong_key = test_connection("127.0.0.1", port, "ops", "secret", "SHA256:WRONG")
            .await
            .err()
            .unwrap()
            .user_message();
        assert!(wrong_key.contains("Host key berubah"));
        assert!(wrong_key.contains(&expected));

        let mismatch = read_host_key("127.0.0.1", port, Some("SHA256:WRONG"))
            .await
            .unwrap();
        assert_eq!(mismatch.mismatch, Some("SHA256:WRONG".to_string()));
        assert_eq!(mismatch.info.fingerprint, expected);

        server.abort();
    }

    #[tokio::test]
    async fn silent_server_respects_connection_timeout() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let _hold = stream;
                    tokio::time::sleep(Duration::from_secs(2)).await;
                });
            }
        });

        let started = std::time::Instant::now();
        let err = read_host_key_with_timeout(
            "127.0.0.1",
            port,
            None,
            Duration::from_millis(300),
        )
        .await
        .err()
        .unwrap()
        .user_message();
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(err.contains("Connection timeout"));
        assert!(err.contains(&port.to_string()));
        assert!(!err.contains("password"));
        server.abort();
    }

    #[tokio::test]
    async fn dropped_session_reports_error_without_success() {
        let (port, expected, server) = spawn_local_ssh_server(true);
        let err = test_connection("127.0.0.1", port, "ops", "secret", &expected)
            .await
            .err()
            .unwrap()
            .user_message();
        assert!(err.contains("Gagal membuka SSH session"));
        assert!(!err.contains("berhasil"));
        server.abort();
    }

    use super::test_support::spawn_exec_ssh_server;

    #[tokio::test]
    async fn execute_command_streams_stdout_stderr_and_exit_codes() {
        let (port, expected, server) = spawn_exec_ssh_server();
        let conn = SshConnection {
            host: "127.0.0.1".into(),
            port,
            username: "ops".into(),
            password: "secret".into(),
            expected_fingerprint: expected.clone(),
        };

        let chunks = Arc::new(Mutex::new(Vec::<(String, bool)>::new()));
        let chunks_out = Arc::clone(&chunks);
        let ok = execute_command(
            &conn,
            "ok",
            Duration::from_secs(5),
            Arc::new(AtomicBool::new(false)),
            move |chunk, is_err| chunks_out.lock().unwrap().push((chunk.to_string(), is_err)),
        )
        .await
        .unwrap();
        assert_eq!(ok.exit_code, Some(0));
        assert_eq!(ok.stdout, "baris 1\nbaris 2 ✓\n");
        assert!(ok.stderr.is_empty());
        assert!(!ok.timed_out && !ok.cancelled && !ok.connection_lost);
        assert!(chunks.lock().unwrap().iter().any(|(c, e)| c.contains("✓") && !e));

        let fail = execute_command(
            &conn,
            "fail",
            Duration::from_secs(5),
            Arc::new(AtomicBool::new(false)),
            |_, _| {},
        )
        .await
        .unwrap();
        assert_eq!(fail.exit_code, Some(7));
        assert_eq!(fail.stderr, "boom\n");
        assert!(fail.stdout.is_empty());
        server.abort();
    }

    #[tokio::test]
    async fn execute_command_respects_timeout_and_cancellation() {
        let (port, expected, server) = spawn_exec_ssh_server();
        let conn = SshConnection {
            host: "127.0.0.1".into(),
            port,
            username: "ops".into(),
            password: "secret".into(),
            expected_fingerprint: expected,
        };

        let timed = execute_command(
            &conn,
            "slow",
            Duration::from_millis(600),
            Arc::new(AtomicBool::new(false)),
            |_, _| {},
        )
        .await
        .unwrap();
        assert!(timed.timed_out);
        assert_eq!(timed.exit_code, None);

        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_flag = Arc::clone(&cancel);
        let handle = tokio::spawn(async move {
            execute_command(&conn, "slow", Duration::from_secs(10), cancel_flag, |_, _| {}).await
        });
        tokio::time::sleep(Duration::from_millis(200)).await;
        cancel.store(true, Ordering::SeqCst);
        let cancelled = handle.await.unwrap().unwrap();
        assert!(cancelled.cancelled);
        assert_eq!(cancelled.exit_code, None);
        server.abort();
    }
}

#[cfg(test)]
pub mod test_support {
    use super::*;
    use russh::keys::PrivateKey;
    use russh::keys::ssh_encoding::bytes::Bytes;
    use russh::keys::ssh_key::private::{Ed25519Keypair, KeypairData};

    struct ExecHandler;

    impl russh::server::Handler for ExecHandler {
        type Error = RusshError;

        async fn auth_password(
            &mut self,
            user: &str,
            password: &str,
        ) -> Result<russh::server::Auth, Self::Error> {
            if user == "ops" && password == "secret" {
                Ok(russh::server::Auth::Accept)
            } else {
                Ok(russh::server::Auth::reject())
            }
        }

        async fn channel_open_session(
            &mut self,
            _channel: russh::Channel<russh::server::Msg>,
            reply: russh::server::ChannelOpenHandle,
            _session: &mut russh::server::Session,
        ) -> Result<(), Self::Error> {
            reply.accept().await;
            Ok(())
        }

        async fn exec_request(
            &mut self,
            channel: russh::ChannelId,
            data: &[u8],
            session: &mut russh::server::Session,
        ) -> Result<(), Self::Error> {
            let cmd = String::from_utf8_lossy(data).to_string();
            session.channel_success(channel)?;
            match cmd.as_str() {
                "ok" => {
                    session.data(
                        channel,
                        Bytes::from_static("baris 1\nbaris 2 ✓\n".as_bytes()),
                    )?;
                    session.exit_status_request(channel, 0)?;
                }
                "fail" => {
                    session.extended_data(channel, 1, Bytes::from_static(b"boom\n"))?;
                    session.exit_status_request(channel, 7)?;
                }
                "mixed" => {
                    session.data(channel, Bytes::from_static(b"stdout saat sukses\n"))?;
                    session.extended_data(channel, 1, Bytes::from_static(b"stderr saat sukses\n"))?;
                    session.exit_status_request(channel, 0)?;
                }
                "empty" => {
                    session.exit_status_request(channel, 0)?;
                }
                "long" => {
                    let chunks = ["awal ✓\n", "tengah\n", "akhir\n"];
                    for chunk in chunks {
                        tokio::time::sleep(Duration::from_millis(80)).await;
                        session.data(channel, Bytes::from_static(chunk.as_bytes()))?;
                    }
                    session.exit_status_request(channel, 0)?;
                }
                "slow" => {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    session.exit_status_request(channel, 0)?;
                }
                _ => {
                    session.exit_status_request(channel, 127)?;
                }
            }
            let _ = session.close(channel);
            Ok(())
        }
    }

    pub fn spawn_exec_ssh_server() -> (u16, String, tokio::task::JoinHandle<()>) {
        let keypair = Ed25519Keypair::from_seed(&[77u8; 32]);
        let private = PrivateKey::new(KeypairData::Ed25519(keypair), "").unwrap();
        let expected = host_key::from_public_key(&PublicKeyOrCertificate::from(
            private.public_key().clone(),
        ))
        .fingerprint;

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();

        let handle = tokio::spawn(async move {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            let mut config = russh::server::Config::default();
            config.keys = vec![private];
            config.auth_rejection_time = Duration::from_millis(10);
            let config = Arc::new(config);
            while let Ok((stream, _)) = listener.accept().await {
                let config = config.clone();
                tokio::spawn(async move {
                    if let Ok(session) = russh::server::run_stream(config, stream, ExecHandler).await
                    {
                        let _ = session.await;
                    }
                });
            }
        });
        (port, expected, handle)
    }

    pub fn spawn_exec_ssh_server_dedicated() -> (u16, String) {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async move {
                let (port, expected, server) = spawn_exec_ssh_server();
                tx.send((port, expected)).unwrap();
                let _ = server.await;
            });
        });
        rx.recv().unwrap()
    }
}

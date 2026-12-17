use crate::models::{Server, ServerInput};
use ssh2::Session;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SshEndpoint {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub auth_type: String,
    pub private_key: Option<String>,
    pub passphrase: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SshTarget {
    pub target: SshEndpoint,
    pub bastion: Option<SshEndpoint>,
}

impl From<&Server> for SshTarget {
    fn from(s: &Server) -> Self {
        let bastion = s
            .bastion_host
            .as_deref()
            .filter(|h| !h.trim().is_empty())
            .map(|host| SshEndpoint {
                host: host.trim().to_string(),
                port: s.bastion_port.unwrap_or(22) as u16,
                username: s.bastion_username.clone().unwrap_or_default(),
                password: s.bastion_password.clone().unwrap_or_default(),
                auth_type: s
                    .bastion_auth_type
                    .clone()
                    .unwrap_or_else(|| "password".to_string()),
                private_key: s.bastion_private_key.clone(),
                passphrase: s.bastion_passphrase.clone(),
            });
        Self {
            target: SshEndpoint {
                host: s.host.clone(),
                port: s.port as u16,
                username: s.username.clone(),
                password: s.password.clone(),
                auth_type: s.auth_type.clone(),
                private_key: s.private_key.clone(),
                passphrase: s.passphrase.clone(),
            },
            bastion,
        }
    }
}

impl From<&ServerInput> for SshTarget {
    fn from(s: &ServerInput) -> Self {
        let bastion = s
            .bastion_host
            .as_deref()
            .filter(|h| !h.trim().is_empty())
            .map(|host| SshEndpoint {
                host: host.trim().to_string(),
                port: s.bastion_port.unwrap_or(22) as u16,
                username: s.bastion_username.clone().unwrap_or_default(),
                password: s.bastion_password.clone().unwrap_or_default(),
                auth_type: s
                    .bastion_auth_type
                    .clone()
                    .unwrap_or_else(|| "password".to_string()),
                private_key: s.bastion_private_key.clone(),
                passphrase: s.bastion_passphrase.clone(),
            });
        Self {
            target: SshEndpoint {
                host: s.host.clone(),
                port: s.port as u16,
                username: s.username.clone(),
                password: s.password.clone(),
                auth_type: s
                    .auth_type
                    .clone()
                    .unwrap_or_else(|| "password".to_string()),
                private_key: s.private_key.clone(),
                passphrase: s.passphrase.clone(),
            },
            bastion,
        }
    }
}

struct BastionTunnel {
    local_port: u16,
    stop: Arc<AtomicBool>,
    _bastion_sess: Session,
    _relay: Option<JoinHandle<()>>,
}

impl Drop for BastionTunnel {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub struct SshClient {
    sess: Session,
    _tunnel: Option<BastionTunnel>,
}

impl SshClient {
    pub fn connect(target: &SshTarget, timeout_sec: u64) -> Result<Self, String> {
        if let Some(bastion) = &target.bastion {
            let bastion_sess = connect_endpoint(bastion, timeout_sec)
                .map_err(|e| format!("跳板机连接失败: {e}"))?;
            let channel = bastion_sess
                .channel_direct_tcpip(&target.target.host, target.target.port, None)
                .map_err(|e| format!("跳板机端口转发失败: {e}"))?;

            let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
            let local_port = listener.local_addr().map_err(|e| e.to_string())?.port();
            let stop = Arc::new(AtomicBool::new(false));
            let stop_flag = stop.clone();

            let relay = std::thread::spawn(move || {
                if let Ok((stream, _)) = listener.accept() {
                    pump_tunnel(stream, channel, stop_flag);
                }
            });

            let mut forwarded = target.target.clone();
            forwarded.host = "127.0.0.1".to_string();
            forwarded.port = local_port;
            let sess = connect_endpoint(&forwarded, timeout_sec)?;

            Ok(Self {
                sess,
                _tunnel: Some(BastionTunnel {
                    local_port,
                    stop,
                    _bastion_sess: bastion_sess,
                    _relay: Some(relay),
                }),
            })
        } else {
            let sess = connect_endpoint(&target.target, timeout_sec)?;
            Ok(Self {
                sess,
                _tunnel: None,
            })
        }
    }

    pub fn exec(&self, command: &str) -> Result<String, String> {
        let mut channel = self.sess.channel_session().map_err(|e| e.to_string())?;
        channel
            .exec(command)
            .map_err(|e| format!("执行命令失败: {e}"))?;

        let mut stdout = String::new();
        channel.read_to_string(&mut stdout).ok();
        let mut stderr = String::new();
        channel.stderr().read_to_string(&mut stderr).ok();
        channel.wait_close().ok();

        if stdout.is_empty() && !stderr.is_empty() {
            Ok(stderr)
        } else if !stderr.is_empty() {
            Ok(format!("{stdout}\n{stderr}"))
        } else {
            Ok(stdout)
        }
    }

    pub fn test(&self) -> Result<String, String> {
        let out = self.exec("echo ops-ai-ok")?;
        if out.contains("ops-ai-ok") {
            Ok("连接成功".to_string())
        } else {
            Err(format!("连接异常: {out}"))
        }
    }

    pub fn detect_os(&self) -> Result<String, String> {
        let cmd = r#"if [ -f /etc/os-release ]; then . /etc/os-release && echo "${PRETTY_NAME:-$NAME}"; else uname -sr; fi"#;
        let out = self.exec(cmd)?;
        let os = out.lines().next().unwrap_or("").trim().to_string();
        if os.is_empty() {
            Err("未能识别操作系统".to_string())
        } else {
            Ok(os)
        }
    }

    pub fn tail_file(&self, path: &str, lines: usize) -> Result<String, String> {
        let esc = shell_escape(path);
        // Supports a concrete file or a directory (picks the newest file inside).
        let cmd = format!(
            r#"p={esc}; if [ -f "$p" ]; then tail -n {lines} "$p"; elif [ -d "$p" ]; then f=$(ls -t "$p"/* 2>/dev/null | head -1); if [ -n "$f" ] && [ -f "$f" ]; then echo "==> $f"; tail -n {lines} "$f"; else echo "目录 $p 下未找到日志文件"; ls -la "$p" 2>/dev/null; fi; else echo "路径不存在: $p"; fi"#
        );
        self.exec(&cmd)
    }
}

fn connect_endpoint(ep: &SshEndpoint, timeout_sec: u64) -> Result<Session, String> {
    let addr = format!("{}:{}", ep.host, ep.port);
    let tcp = TcpStream::connect(&addr).map_err(|e| format!("连接失败 {addr}: {e}"))?;
    tcp.set_read_timeout(Some(Duration::from_secs(timeout_sec)))
        .map_err(|e| e.to_string())?;
    tcp.set_write_timeout(Some(Duration::from_secs(timeout_sec)))
        .map_err(|e| e.to_string())?;

    let mut sess = Session::new().map_err(|e| e.to_string())?;
    sess.set_tcp_stream(tcp);
    sess.handshake().map_err(|e| format!("SSH 握手失败: {e}"))?;

    if ep.auth_type == "key" {
        let key_val = ep
            .private_key
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "请选择或填写 SSH 私钥".to_string())?;
        let pass = ep.passphrase.as_deref().filter(|s| !s.is_empty());
        if key_val.starts_with("-----BEGIN") {
            sess.userauth_pubkey_memory(&ep.username, None, key_val, pass)
                .map_err(|e| format!("SSH 私钥认证失败: {e}"))?;
        } else {
            let expanded = expand_tilde(key_val);
            sess.userauth_pubkey_file(&ep.username, None, &expanded, pass)
                .map_err(|e| format!("SSH 私钥文件认证失败: {e}"))?;
        }
    } else {
        sess.userauth_password(&ep.username, &ep.password)
            .map_err(|e| format!("SSH 认证失败: {e}"))?;
    }

    if !sess.authenticated() {
        return Err("SSH 认证未通过".to_string());
    }
    Ok(sess)
}

fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(path)
}

fn pump_tunnel(mut stream: TcpStream, mut channel: ssh2::Channel, stop: Arc<AtomicBool>) {
    let _ = stream.set_nonblocking(true);
    let mut s_buf = [0u8; 8192];
    let mut c_buf = [0u8; 8192];
    while !stop.load(Ordering::Relaxed) {
        let mut progressed = false;
        match stream.read(&mut s_buf) {
            Ok(0) => break,
            Ok(n) => {
                if channel.write_all(&s_buf[..n]).is_err() {
                    break;
                }
                let _ = channel.flush();
                progressed = true;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(_) => break,
        }
        match channel.read(&mut c_buf) {
            Ok(0) => break,
            Ok(n) => {
                if stream.write_all(&c_buf[..n]).is_err() {
                    break;
                }
                progressed = true;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(_) => break,
        }
        if !progressed {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

pub fn ssh_exec_target(target: &SshTarget, command: &str, timeout_sec: u64) -> Result<String, String> {
    let client = SshClient::connect(target, timeout_sec)?;
    client.exec(command)
}

pub fn ssh_test_target_with_os(
    target: &SshTarget,
    timeout_sec: u64,
) -> Result<(String, String), String> {
    let client = SshClient::connect(target, timeout_sec)?;
    let msg = client.test()?;
    let os = client.detect_os().unwrap_or_else(|_| "未知".to_string());
    Ok((msg, os))
}

pub fn ssh_exec(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    command: &str,
    timeout_sec: u64,
) -> Result<String, String> {
    let target = SshTarget {
        target: SshEndpoint {
            host: host.to_string(),
            port,
            username: username.to_string(),
            password: password.to_string(),
            auth_type: "password".to_string(),
            private_key: None,
            passphrase: None,
        },
        bastion: None,
    };
    ssh_exec_target(&target, command, timeout_sec)
}

pub fn ssh_test_with_os(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    timeout_sec: u64,
) -> Result<(String, String), String> {
    let target = SshTarget {
        target: SshEndpoint {
            host: host.to_string(),
            port,
            username: username.to_string(),
            password: password.to_string(),
            auth_type: "password".to_string(),
            private_key: None,
            passphrase: None,
        },
        bastion: None,
    };
    ssh_test_target_with_os(&target, timeout_sec)
}

fn shell_escape(path: &str) -> String {
    format!("'{}'", path.replace('\'', "'\\''"))
}

pub fn truncate_output(text: &str, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        return (text.to_string(), false);
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    (
        format!("{}...\n[truncated]", &text[..end]),
        true,
    )
}

/// Truncates keeping the tail of the output (ideal for logs and stack traces).
pub fn truncate_tail(text: &str, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        return (text.to_string(), false);
    }
    let mut start = text.len().saturating_sub(max_bytes);
    while start < text.len() && !text.is_char_boundary(start) {
        start += 1;
    }
    (
        format!("[...truncated earlier output...]\n{}", &text[start..]),
        true,
    )
}

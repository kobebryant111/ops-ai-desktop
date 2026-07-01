use ssh2::Session;
use std::io::Read;
use std::net::TcpStream;
use std::time::Duration;

pub fn ssh_exec(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    command: &str,
    timeout_sec: u64,
) -> Result<String, String> {
    let addr = format!("{}:{}", host, port);
    let tcp = TcpStream::connect(&addr).map_err(|e| format!("连接失败 {}: {}", addr, e))?;
    tcp.set_read_timeout(Some(Duration::from_secs(timeout_sec)))
        .map_err(|e| e.to_string())?;
    tcp.set_write_timeout(Some(Duration::from_secs(timeout_sec)))
        .map_err(|e| e.to_string())?;

    let mut sess = Session::new().map_err(|e| e.to_string())?;
    sess.set_tcp_stream(tcp);
    sess.handshake().map_err(|e| format!("SSH 握手失败: {}", e))?;
    sess.userauth_password(username, password)
        .map_err(|e| format!("SSH 认证失败: {}", e))?;
    if !sess.authenticated() {
        return Err("SSH 认证未通过".to_string());
    }

    let mut channel = sess.channel_session().map_err(|e| e.to_string())?;
    channel.exec(command).map_err(|e| format!("执行命令失败: {}", e))?;

    let mut stdout = String::new();
    channel.read_to_string(&mut stdout).ok();
    let mut stderr = String::new();
    channel.stderr().read_to_string(&mut stderr).ok();
    channel.wait_close().ok();

    if stdout.is_empty() && !stderr.is_empty() {
        Ok(stderr)
    } else if !stderr.is_empty() {
        Ok(format!("{}\n{}", stdout, stderr))
    } else {
        Ok(stdout)
    }
}

pub fn ssh_test(host: &str, port: u16, username: &str, password: &str, timeout_sec: u64) -> Result<String, String> {
    let out = ssh_exec(host, port, username, password, "echo ops-ai-ok", timeout_sec)?;
    if out.contains("ops-ai-ok") {
        Ok("连接成功".to_string())
    } else {
        Err(format!("连接异常: {}", out))
    }
}

pub fn ssh_detect_os(host: &str, port: u16, username: &str, password: &str, timeout_sec: u64) -> Result<String, String> {
    let cmd = r#"if [ -f /etc/os-release ]; then . /etc/os-release && echo "${PRETTY_NAME:-$NAME}"; else uname -sr; fi"#;
    let out = ssh_exec(host, port, username, password, cmd, timeout_sec)?;
    let os = out.lines().next().unwrap_or("").trim().to_string();
    if os.is_empty() {
        Err("未能识别操作系统".to_string())
    } else {
        Ok(os)
    }
}

pub fn ssh_test_with_os(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    timeout_sec: u64,
) -> Result<(String, String), String> {
    let msg = ssh_test(host, port, username, password, timeout_sec)?;
    let os = ssh_detect_os(host, port, username, password, timeout_sec).unwrap_or_else(|_| "未知".to_string());
    Ok((msg, os))
}

pub fn ssh_tail_file(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    path: &str,
    lines: usize,
    timeout_sec: u64,
) -> Result<String, String> {
    let esc = shell_escape(path);
    // Supports a concrete file or a directory (picks the newest file inside).
    let cmd = format!(
        r#"p={esc}; if [ -f "$p" ]; then tail -n {lines} "$p"; elif [ -d "$p" ]; then f=$(ls -t "$p"/* 2>/dev/null | head -1); if [ -n "$f" ] && [ -f "$f" ]; then echo "==> $f"; tail -n {lines} "$f"; else echo "目录 $p 下未找到日志文件"; ls -la "$p" 2>/dev/null; fi; else echo "路径不存在: $p"; fi"#
    );
    ssh_exec(host, port, username, password, &cmd, timeout_sec)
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

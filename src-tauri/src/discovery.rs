use crate::models::{DiscoveredResource, ResourceInput, ResourceProbeResult, Server};
use crate::ssh;

const DISCOVER_SCRIPT: &str = r#"echo '---OPS-AI-DISCOVER---'
discover_jvm() {
  if command -v jps >/dev/null 2>&1; then
    jps -l 2>/dev/null | while read -r pid main; do
      case "$pid" in ''|[!0-9]*) continue ;; esac
      case "$main" in sun.tools.jps.Jps|jdk.jcmd*|*JpsMain*) continue ;; esac
      name=$(basename "$main" 2>/dev/null)
      case "$name" in .|''|*'{'*) name=$(echo "$main" | awk -F. '{print $NF}') ;; esac
      port=$(ss -tlnp 2>/dev/null | grep "pid=${pid}," | head -1 | sed -n 's/.*:\([0-9][0-9]*\) .*/\1/p')
      echo "java|${pid}|${name}|${port}|${main}"
    done
    return
  fi
  ps -eo pid=,comm=,args= 2>/dev/null | while read -r pid comm args; do
    case "$comm" in java|javaw) ;; *) continue ;; esac
    case "$args" in
      *-jar*|*.jar|*catalina*|*spring-boot*|*org.apache.catalina*|*org.springframework*)
        ;;
      *) continue ;;
    esac
    name=$(echo "$args" | sed -n 's/.*-jar \([^ ]*\).*/\1/p' | xargs basename 2>/dev/null)
    if [ -z "$name" ] || [ "$name" = "." ]; then
      name=$(echo "$args" | awk '{for(i=NF;i>=1;i--) if($i !~ /^-/) {n=$i; break}} END{split(n,a,"."); print a[length(a)]}')
    fi
    port=$(ss -tlnp 2>/dev/null | grep "pid=${pid}," | head -1 | sed -n 's/.*:\([0-9][0-9]*\) .*/\1/p')
    echo "java|${pid}|${name}|${port}|${args}"
  done
}
discover_jvm
discover_mysql() {
  for port in 3306 3307 13306; do
    if ss -tln 2>/dev/null | grep -q ":${port} " || netstat -tln 2>/dev/null | grep -q ":${port} "; then
      ver=$(mysql --version 2>/dev/null | head -1 | sed 's/^mysql  *//;s/ .*//')
      [ -z "$ver" ] && ver=$(mysqld --version 2>/dev/null | awk '{print $3}' | tr -d ',')
      [ -z "$ver" ] && ver="unknown"
      echo "mysql||mysql|${port}|MySQL ${ver}|${ver}"
    fi
  done
}
discover_mysql
discover_redis() {
  seen=""
  for port in 6379 6380 6381; do
    if ss -tln 2>/dev/null | grep -q ":${port} " || netstat -tln 2>/dev/null | grep -q ":${port} "; then
      ver=$(redis-cli -p ${port} INFO server 2>/dev/null | grep '^redis_version:' | cut -d: -f2 | tr -d '\r')
      [ -z "$ver" ] && ver="unknown"
      echo "redis||redis|${port}|Redis ${ver}|${ver}"
      seen="${seen} ${port}"
    fi
  done
  ss -tlnp 2>/dev/null | grep -i redis | while read -r line; do
    port=$(echo "$line" | sed -n 's/.*:\([0-9][0-9]*\) .*/\1/p' | head -1)
    case " ${seen} " in *" ${port} "*) continue ;; esac
    [ -z "$port" ] && continue
    ver=$(redis-cli -p ${port} INFO server 2>/dev/null | grep '^redis_version:' | cut -d: -f2 | tr -d '\r')
    [ -z "$ver" ] && ver="unknown"
    echo "redis||redis|${port}|Redis ${ver}|${ver}"
  done
}
discover_redis
check_port() {
  typ=$1; port=$2; name=$3
  if ss -tln 2>/dev/null | grep -q ":${port} " || netstat -tln 2>/dev/null | grep -q ":${port} "; then
    echo "${typ}||${name}|${port}|port ${port} listening|"
  fi
}
check_port oracle 1521 oracle
if pgrep -x nginx >/dev/null 2>&1; then
  nport=$(ss -tln 2>/dev/null | grep -E ':(80|443|8080) ' | head -1 | sed -n 's/.*:\([0-9][0-9]*\) .*/\1/p')
  [ -z "$nport" ] && nport=80
  echo "nginx||nginx|${nport}|nginx master process"
fi
echo '---OPS-AI-END---'
"#;

pub fn discover_resources(
    server: &Server,
    timeout_sec: u64,
) -> Result<Vec<DiscoveredResource>, String> {
    let out = ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        DISCOVER_SCRIPT,
        timeout_sec.max(15),
    )?;

    let mut items = Vec::new();
    let mut in_block = false;
    for line in out.lines() {
        let line = line.trim();
        if line == "---OPS-AI-DISCOVER---" {
            in_block = true;
            continue;
        }
        if line == "---OPS-AI-END---" {
            break;
        }
        if !in_block || line.is_empty() {
            continue;
        }
        if let Some(item) = parse_discover_line(line) {
            if is_valid_discovery(&item) {
                items.push(item);
            }
        }
    }
    Ok(items)
}

fn is_valid_discovery(item: &DiscoveredResource) -> bool {
    let name_lc = item.name.to_lowercase();
    let detail_lc = item.detail.as_deref().unwrap_or("").to_lowercase();

    let noise = [
        "{print",
        "grep",
        "ops-ai-discover",
        "while read",
        "bash -c",
        "discover_jvm",
        "check_port",
    ];
    if noise.iter().any(|n| name_lc.contains(n) || detail_lc.contains(n)) {
        return false;
    }

    if item.r#type == "java" {
        if name_lc.is_empty() || name_lc == "java" {
            return false;
        }
        if detail_lc.contains("grep") || detail_lc.contains("awk ") {
            return false;
        }
    }

    true
}

fn parse_discover_line(line: &str) -> Option<DiscoveredResource> {
    let parts: Vec<&str> = line.splitn(6, '|').collect();
    if parts.len() < 4 {
        return None;
    }
    let typ = parts[0].trim().to_lowercase();
    if !["java", "redis", "mysql", "nginx", "oracle", "process"].contains(&typ.as_str()) {
        return None;
    }
    let pid_str = parts[1].trim();
    let pid = if pid_str.is_empty() {
        None
    } else {
        pid_str.parse().ok()
    };
    let name = parts[2].trim();
    let name = if name.is_empty() {
        typ.clone()
    } else {
        name.to_string()
    };
    let port: Option<i64> = parts[3].trim().parse().ok().filter(|p| *p > 0 && *p <= 65535);
    let detail = parts.get(4).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let version = parts
        .get(5)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "unknown");

    let id = if let Some(p) = port {
        format!("{}:{}:{}", typ, p, name)
    } else if let Some(p) = pid {
        format!("{}:pid{}:{}", typ, p, name)
    } else {
        format!("{}:{}", typ, name)
    };

    Some(DiscoveredResource {
        id,
        r#type: typ,
        name,
        port,
        pid,
        detail,
        version,
    })
}

pub fn probe_resource(
    server: &Server,
    input: &ResourceInput,
    timeout_sec: u64,
) -> ResourceProbeResult {
    let port = input.port.unwrap_or(default_port(&input.r#type)) as u16;
    let result = match input.r#type.as_str() {
        "java" | "process" | "other" => probe_port_on_server(server, port, timeout_sec),
        "redis" => probe_redis(server, port, input, timeout_sec),
        "mysql" => probe_mysql(server, port, input, timeout_sec),
        "nginx" => probe_nginx(server, port, timeout_sec),
        "oracle" => probe_port_on_server(server, port, timeout_sec),
        _ => probe_port_on_server(server, port, timeout_sec),
    };
    match result {
        Ok(r) => r,
        Err(e) => ResourceProbeResult {
            ok: false,
            message: e,
            version: None,
            username: None,
        },
    }
}

fn default_port(typ: &str) -> i64 {
    match typ {
        "redis" => 6379,
        "mysql" => 3306,
        "nginx" => 80,
        "oracle" => 1521,
        _ => 8080,
    }
}

fn probe_port_on_server(server: &Server, port: u16, timeout_sec: u64) -> Result<ResourceProbeResult, String> {
    let cmd = format!(
        "if ss -tln 2>/dev/null | grep -q ':{} '; then echo OK; elif timeout 2 bash -c 'echo >/dev/tcp/127.0.0.1/{}' 2>/dev/null; then echo OK; else echo FAIL; fi",
        port, port
    );
    let out = ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        &cmd,
        timeout_sec,
    )?;
    if out.contains("OK") {
        Ok(ResourceProbeResult {
            ok: true,
            message: format!("端口 {} 在本机监听/可连通", port),
            version: None,
            username: None,
        })
    } else {
        Err(format!("端口 {} 在本机不可达", port))
    }
}

fn redis_version(server: &Server, port: u16, password: &str, timeout_sec: u64) -> Option<String> {
    let auth = if password.is_empty() {
        String::new()
    } else {
        format!(" -a '{}' ", password.replace('\'', "'\\''"))
    };
    let cmd = format!(
        "redis-cli -p {}{} INFO server 2>/dev/null | grep '^redis_version:' | cut -d: -f2 | tr -d '\\r'",
        port, auth
    );
    ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        &cmd,
        timeout_sec,
    )
    .ok()
    .map(|s| s.trim().to_string())
    .filter(|s| !s.is_empty())
}

fn mysql_version(server: &Server, port: u16, user: &str, password: &str, timeout_sec: u64) -> Option<String> {
    if !password.is_empty() {
        let cmd = format!(
            "mysql -h127.0.0.1 -P{} -u'{}' -p'{}' -Nse 'SELECT VERSION()' 2>/dev/null",
            port,
            user.replace('\'', "'\\''"),
            password.replace('\'', "'\\''")
        );
        if let Ok(v) = ssh::ssh_exec(
            &server.host,
            server.port as u16,
            &server.username,
            &server.password,
            &cmd,
            timeout_sec,
        ) {
            let v = v.trim().to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    let cmd = "mysql --version 2>/dev/null | head -1 | sed 's/^mysql  *//;s/ .*//'; mysqld --version 2>/dev/null | awk '{print $3}' | tr -d ','";
    ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        cmd,
        timeout_sec,
    )
    .ok()
    .and_then(|s| s.lines().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()))
}

fn probe_redis(server: &Server, port: u16, input: &ResourceInput, timeout_sec: u64) -> Result<ResourceProbeResult, String> {
    let cfg: serde_json::Value = serde_json::from_str(input.config_json.as_deref().unwrap_or("{}")).unwrap_or_default();
    let password = cfg.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let auth = if password.is_empty() {
        String::new()
    } else {
        format!(" -a '{}' ", password.replace('\'', "'\\''"))
    };
    let cmd = format!(
        "redis-cli -h 127.0.0.1 -p {}{} ping 2>/dev/null || redis-cli -h 127.0.0.1 -p {} ping 2>/dev/null",
        port, auth, port
    );
    let out = ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        &cmd,
        timeout_sec,
    )?;
    let version = redis_version(server, port, password, timeout_sec);
    if out.to_uppercase().contains("PONG") {
        Ok(ResourceProbeResult {
            ok: true,
            message: format!(
                "Redis :{} 响应 PONG{}",
                port,
                version.as_ref().map(|v| format!(" · v{}", v)).unwrap_or_default()
            ),
            version,
            username: None,
        })
    } else {
        probe_port_on_server(server, port, timeout_sec)
    }
}

fn probe_mysql(server: &Server, port: u16, input: &ResourceInput, timeout_sec: u64) -> Result<ResourceProbeResult, String> {
    let cfg: serde_json::Value = serde_json::from_str(input.config_json.as_deref().unwrap_or("{}")).unwrap_or_default();
    let user = cfg.get("username").and_then(|v| v.as_str()).unwrap_or("root");
    let password = cfg.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let version = mysql_version(server, port, user, password, timeout_sec);
    if password.is_empty() {
        let cmd = format!(
            "mysqladmin -h127.0.0.1 -P{} -u{} ping 2>/dev/null || echo 'need-password'",
            port, user
        );
        let out = ssh::ssh_exec(
            &server.host,
            server.port as u16,
            &server.username,
            &server.password,
            &cmd,
            timeout_sec,
        )?;
        if out.contains("alive") {
            return Ok(ResourceProbeResult {
                ok: true,
                message: format!(
                    "MySQL :{} 存活 · 用户 {}{}",
                    port,
                    user,
                    version.as_ref().map(|v| format!(" · v{}", v)).unwrap_or_default()
                ),
                version,
                username: Some(user.to_string()),
            });
        }
        if let Ok(r) = probe_port_on_server(server, port, timeout_sec) {
            let ver_suffix = version.as_ref().map(|v| format!(" · v{}", v)).unwrap_or_default();
            return Ok(ResourceProbeResult {
                version,
                username: Some(user.to_string()),
                message: format!("{}{}", r.message, ver_suffix),
                ok: r.ok,
            });
        }
        return Err(format!("MySQL :{} 不可达", port));
    }
    let cmd = format!(
        "mysql -h127.0.0.1 -P{} -u'{}' -p'{}' -e 'SELECT 1' 2>/dev/null | tail -1",
        port,
        user.replace('\'', "'\\''"),
        password.replace('\'', "'\\''")
    );
    let out = ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        &cmd,
        timeout_sec,
    )?;
    if out.trim() == "1" {
        Ok(ResourceProbeResult {
            ok: true,
            message: format!(
                "MySQL :{} 连接成功 · 用户 {}{}",
                port,
                user,
                version.as_ref().map(|v| format!(" · v{}", v)).unwrap_or_default()
            ),
            version,
            username: Some(user.to_string()),
        })
    } else {
        Err(format!("MySQL 连接失败: {}", out.lines().last().unwrap_or("未知错误")))
    }
}

fn probe_nginx(server: &Server, port: u16, timeout_sec: u64) -> Result<ResourceProbeResult, String> {
    let cmd = format!(
        "curl -s -o /dev/null -w '%{{http_code}}' --connect-timeout 3 http://127.0.0.1:{}/ 2>/dev/null || echo FAIL",
        port
    );
    let out = ssh::ssh_exec(
        &server.host,
        server.port as u16,
        &server.username,
        &server.password,
        &cmd,
        timeout_sec,
    )?;
    let code = out.trim();
    if code.chars().all(|c| c.is_ascii_digit()) && code != "000" {
        Ok(ResourceProbeResult {
            ok: true,
            message: format!("Nginx :{} HTTP {}", port, code),
            version: None,
            username: None,
        })
    } else {
        probe_port_on_server(server, port, timeout_sec)
    }
}

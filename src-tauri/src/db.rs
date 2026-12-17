use crate::crypto::{decrypt_secret, encrypt_secret};
use crate::models::*;
use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::PathBuf;
use uuid::Uuid;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS servers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  host TEXT NOT NULL,
  port INTEGER NOT NULL DEFAULT 22,
  username TEXT NOT NULL,
  password TEXT NOT NULL,
  env TEXT NOT NULL,
  os_type TEXT,
  tags TEXT,
  remark TEXT,
  last_probe_status TEXT,
  last_probe_at TEXT,
  last_probe_message TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS resources (
  id TEXT PRIMARY KEY,
  server_id TEXT NOT NULL,
  type TEXT NOT NULL,
  name TEXT NOT NULL,
  port INTEGER,
  config_json TEXT,
  remark TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  last_probe_status TEXT,
  last_probe_at TEXT,
  last_probe_message TEXT,
  FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS diagnosis_sessions (
  id TEXT PRIMARY KEY,
  server_id TEXT NOT NULL,
  resource_id TEXT,
  scenario_id TEXT NOT NULL,
  user_note TEXT,
  status TEXT NOT NULL,
  evidence_json TEXT,
  report_markdown TEXT,
  chat_history_json TEXT,
  error_message TEXT,
  created_at TEXT NOT NULL,
  finished_at TEXT,
  FOREIGN KEY (server_id) REFERENCES servers(id)
);

CREATE TABLE IF NOT EXISTS reports (
  id TEXT PRIMARY KEY,
  type TEXT NOT NULL,
  ref_id TEXT NOT NULL,
  title TEXT NOT NULL,
  summary TEXT,
  risk_level TEXT,
  health_status TEXT,
  markdown TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_scenarios (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  category TEXT NOT NULL DEFAULT 'server',
  plan_markdown TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_resources_server ON resources(server_id);
CREATE INDEX IF NOT EXISTS idx_diagnosis_created ON diagnosis_sessions(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_reports_created ON reports(created_at DESC);
"#;

pub fn db_path(app_data_dir: &PathBuf) -> PathBuf {
    app_data_dir.join("ops_ai.db")
}

pub fn init_db(path: &PathBuf) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path).context("open sqlite")?;
    conn.execute_batch(SCHEMA)?;
    migrate(&conn)?;
    Ok(conn)
}

fn ensure_columns(conn: &Connection, table: &str, defs: &[(&str, &str)]) -> Result<()> {
    let cols: Vec<String> = conn
        .prepare(&format!("PRAGMA table_info({table})"))?
        .query_map([], |row| row.get(1))?
        .collect::<Result<Vec<_>, _>>()?;
    for (col, ty) in defs {
        if !cols.iter().any(|c| c == col) {
            conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {col} {ty}"), [])?;
        }
    }
    Ok(())
}

fn migrate(conn: &Connection) -> Result<()> {
    ensure_columns(
        conn,
        "resources",
        &[
            ("last_probe_status", "TEXT"),
            ("last_probe_at", "TEXT"),
            ("last_probe_message", "TEXT"),
        ],
    )?;
    ensure_columns(
        conn,
        "servers",
        &[
            ("auth_type", "TEXT NOT NULL DEFAULT 'password'"),
            ("private_key", "TEXT"),
            ("passphrase", "TEXT"),
            ("bastion_host", "TEXT"),
            ("bastion_port", "INTEGER"),
            ("bastion_username", "TEXT"),
            ("bastion_password", "TEXT"),
            ("bastion_auth_type", "TEXT"),
            ("bastion_private_key", "TEXT"),
            ("bastion_passphrase", "TEXT"),
            ("system_name", "TEXT"),
        ],
    )?;
    ensure_columns(
        conn,
        "reports",
        &[("risk_level", "TEXT"), ("health_status", "TEXT")],
    )?;
    backfill_reports(conn)?;
    refresh_report_summaries(conn)?;
    Ok(())
}

fn backfill_reports(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare(
        "SELECT d.id FROM diagnosis_sessions d
         LEFT JOIN reports r ON r.ref_id = d.id
         WHERE r.id IS NULL
           AND d.report_markdown IS NOT NULL
           AND length(trim(d.report_markdown)) > 0
           AND d.status IN ('success', 'partial')",
    )?;
    let ids: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for id in ids {
        if let Some(session) = get_diagnosis_session(conn, &id)? {
            let label = match session.scenario_id.as_str() {
                "health_server" => "服务器健康检查",
                "health_java" => "Java 应用健康检查",
                other => other,
            };
            let _ = save_report_from_diagnosis(conn, &session, label);
        }
    }
    Ok(())
}

fn refresh_report_summaries(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("SELECT id, markdown FROM reports")?;
    let rows: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    for (id, markdown) in rows {
        let summary = crate::llm::extract_report_summary(&markdown);
        let (risk, health) = crate::llm::extract_report_meta(&markdown);
        conn.execute(
            "UPDATE reports SET summary = ?1, risk_level = COALESCE(risk_level, ?2), health_status = COALESCE(health_status, ?3) WHERE id = ?4",
            params![summary, risk, health, id],
        )?;
    }
    Ok(())
}

pub fn now_iso() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn get_settings(conn: &Connection) -> Result<Settings> {
    let mut settings = Settings::default();
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        match k.as_str() {
            "ai_enabled" => settings.ai_enabled = v == "true",
            "ai_base_url" => settings.ai_base_url = v,
            "ai_api_key" => settings.ai_api_key = decrypt_secret(&v),
            "ai_model" => settings.ai_model = v,
            "ai_timeout_ms" => settings.ai_timeout_ms = v.parse().unwrap_or(120_000),
            "ssh_default_port" => settings.ssh_default_port = v.parse().unwrap_or(22),
            "ssh_connect_timeout_sec" => settings.ssh_connect_timeout_sec = v.parse().unwrap_or(10),
            "evidence_max_step_bytes" => settings.evidence_max_step_bytes = v.parse().unwrap_or(8192),
            "evidence_max_total_bytes" => settings.evidence_max_total_bytes = v.parse().unwrap_or(32768),
            _ => {}
        }
    }
    Ok(settings)
}

pub fn save_settings(conn: &Connection, settings: &Settings) -> Result<()> {
    let pairs = [
        ("ai_enabled", settings.ai_enabled.to_string()),
        ("ai_base_url", settings.ai_base_url.clone()),
        ("ai_api_key", encrypt_secret(&settings.ai_api_key)),
        ("ai_model", settings.ai_model.clone()),
        ("ai_timeout_ms", settings.ai_timeout_ms.to_string()),
        ("ssh_default_port", settings.ssh_default_port.to_string()),
        ("ssh_connect_timeout_sec", settings.ssh_connect_timeout_sec.to_string()),
        (
            "evidence_max_step_bytes",
            settings.evidence_max_step_bytes.to_string(),
        ),
        (
            "evidence_max_total_bytes",
            settings.evidence_max_total_bytes.to_string(),
        ),
    ];
    for (k, v) in pairs {
        conn.execute(
            "INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![k, v],
        )?;
    }
    Ok(())
}

fn decrypt_opt(v: Option<String>) -> Option<String> {
    v.map(|s| decrypt_secret(&s))
}

fn encrypt_opt(v: Option<&str>) -> Option<String> {
    v.map(encrypt_secret)
}

fn map_server(row: &rusqlite::Row<'_>) -> rusqlite::Result<Server> {
    let raw_password: String = row.get("password")?;
    let auth_type: Option<String> = row.get("auth_type").ok();
    Ok(Server {
        id: row.get("id")?,
        name: row.get("name")?,
        host: row.get("host")?,
        port: row.get("port")?,
        username: row.get("username")?,
        password: decrypt_secret(&raw_password),
        auth_type: auth_type.unwrap_or_else(|| "password".to_string()),
        private_key: decrypt_opt(row.get("private_key").ok().flatten()),
        passphrase: decrypt_opt(row.get("passphrase").ok().flatten()),
        bastion_host: row.get("bastion_host").ok().flatten(),
        bastion_port: row.get("bastion_port").ok().flatten(),
        bastion_username: row.get("bastion_username").ok().flatten(),
        bastion_password: decrypt_opt(row.get("bastion_password").ok().flatten()),
        bastion_auth_type: row.get("bastion_auth_type").ok().flatten(),
        bastion_private_key: decrypt_opt(row.get("bastion_private_key").ok().flatten()),
        bastion_passphrase: decrypt_opt(row.get("bastion_passphrase").ok().flatten()),
        env: row.get("env")?,
        system_name: row.get("system_name").ok().flatten(),
        os_type: row.get("os_type")?,
        tags: row.get("tags")?,
        remark: row.get("remark")?,
        last_probe_status: row.get("last_probe_status")?,
        last_probe_at: row.get("last_probe_at")?,
        last_probe_message: row.get("last_probe_message")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

pub fn list_servers(conn: &Connection, env: Option<&str>, keyword: Option<&str>) -> Result<Vec<Server>> {
    let mut sql = String::from("SELECT * FROM servers WHERE 1=1");
    let mut args: Vec<String> = vec![];
    if let Some(e) = env {
        if !e.is_empty() && e != "all" {
            sql.push_str(" AND env = ?");
            args.push(e.to_string());
        }
    }
    if let Some(k) = keyword {
        if !k.is_empty() {
            sql.push_str(" AND (name LIKE ? OR host LIKE ?)");
            let like = format!("%{}%", k);
            args.push(like.clone());
            args.push(like);
        }
    }
    sql.push_str(" ORDER BY updated_at DESC");
    let mut stmt = conn.prepare(&sql)?;
    let servers = stmt
        .query_map(rusqlite::params_from_iter(args.iter()), map_server)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(servers)
}

pub fn get_server(conn: &Connection, id: &str) -> Result<Option<Server>> {
    let mut stmt = conn.prepare("SELECT * FROM servers WHERE id = ?1")?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        return Ok(Some(map_server(&row)?));
    }
    Ok(None)
}

pub fn create_server(conn: &Connection, input: &ServerInput) -> Result<Server> {
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let auth_type = input.auth_type.as_deref().unwrap_or("password");
    let system_name = input
        .system_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    conn.execute(
        "INSERT INTO servers (id,name,host,port,username,password,auth_type,private_key,passphrase,bastion_host,bastion_port,bastion_username,bastion_password,bastion_auth_type,bastion_private_key,bastion_passphrase,env,system_name,os_type,tags,remark,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
        params![
            id,
            input.name,
            input.host,
            input.port,
            input.username,
            encrypt_secret(&input.password),
            auth_type,
            encrypt_opt(input.private_key.as_deref()),
            encrypt_opt(input.passphrase.as_deref()),
            input.bastion_host,
            input.bastion_port,
            input.bastion_username,
            encrypt_opt(input.bastion_password.as_deref()),
            input.bastion_auth_type,
            encrypt_opt(input.bastion_private_key.as_deref()),
            encrypt_opt(input.bastion_passphrase.as_deref()),
            input.env,
            system_name,
            input.os_type,
            input.tags,
            input.remark,
            now,
            now
        ],
    )?;
    get_server(conn, &id)?.context("server not found after insert")
}

pub fn update_server(conn: &Connection, id: &str, input: &ServerInput) -> Result<Server> {
    let now = now_iso();
    let existing = get_server(conn, id)?.context("server not found")?;
    let os_type = match input.os_type.as_deref() {
        Some(s) if !s.trim().is_empty() => input.os_type.clone(),
        _ => existing.os_type,
    };
    let auth_type = input.auth_type.as_deref().unwrap_or("password");
    let system_name = input
        .system_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    conn.execute(
        "UPDATE servers SET name=?1,host=?2,port=?3,username=?4,password=?5,auth_type=?6,private_key=?7,passphrase=?8,bastion_host=?9,bastion_port=?10,bastion_username=?11,bastion_password=?12,bastion_auth_type=?13,bastion_private_key=?14,bastion_passphrase=?15,env=?16,system_name=?17,os_type=?18,tags=?19,remark=?20,updated_at=?21 WHERE id=?22",
        params![
            input.name,
            input.host,
            input.port,
            input.username,
            encrypt_secret(&input.password),
            auth_type,
            encrypt_opt(input.private_key.as_deref()),
            encrypt_opt(input.passphrase.as_deref()),
            input.bastion_host,
            input.bastion_port,
            input.bastion_username,
            encrypt_opt(input.bastion_password.as_deref()),
            input.bastion_auth_type,
            encrypt_opt(input.bastion_private_key.as_deref()),
            encrypt_opt(input.bastion_passphrase.as_deref()),
            input.env,
            system_name,
            os_type,
            input.tags,
            input.remark,
            now,
            id
        ],
    )?;
    get_server(conn, id)?.context("server not found")
}

pub fn delete_server(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM resources WHERE server_id = ?1", params![id])?;
    conn.execute("DELETE FROM servers WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn update_server_probe(
    conn: &Connection,
    id: &str,
    ok: bool,
    message: &str,
    os_type: Option<&str>,
) -> Result<()> {
    let status = if ok { "success" } else { "failed" };
    let now = now_iso();
    if let Some(os) = os_type {
        conn.execute(
            "UPDATE servers SET last_probe_status=?1,last_probe_at=?2,last_probe_message=?3,os_type=?4,updated_at=?5 WHERE id=?6",
            params![status, now, message, os, now, id],
        )?;
    } else {
        conn.execute(
            "UPDATE servers SET last_probe_status=?1,last_probe_at=?2,last_probe_message=?3 WHERE id=?4",
            params![status, now, message, id],
        )?;
    }
    Ok(())
}

fn map_resource(row: &rusqlite::Row<'_>) -> rusqlite::Result<Resource> {
    Ok(Resource {
        id: row.get(0)?,
        server_id: row.get(1)?,
        r#type: row.get(2)?,
        name: row.get(3)?,
        port: row.get(4)?,
        config_json: row.get(5)?,
        remark: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
        last_probe_status: row.get(9)?,
        last_probe_at: row.get(10)?,
        last_probe_message: row.get(11)?,
    })
}

const RESOURCE_COLUMNS: &str =
    "id, server_id, type, name, port, config_json, remark, created_at, updated_at, last_probe_status, last_probe_at, last_probe_message";

pub fn list_resources(conn: &Connection, server_id: Option<&str>) -> Result<Vec<Resource>> {
    let mut sql = format!("SELECT {RESOURCE_COLUMNS} FROM resources WHERE 1=1");
    if let Some(sid) = server_id {
        sql.push_str(" AND server_id = ?1");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![sid], map_resource)?.collect::<Result<Vec<_>, _>>()?;
        return Ok(rows);
    }
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map_resource)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn create_resource(conn: &Connection, input: &ResourceInput) -> Result<Resource> {
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    conn.execute(
        "INSERT INTO resources (id,server_id,type,name,port,config_json,remark,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            id,
            input.server_id,
            input.r#type,
            input.name,
            input.port,
            input.config_json,
            input.remark,
            now,
            now
        ],
    )?;
    Ok(get_resource(conn, &id)?.context("resource missing")?)
}

pub fn get_resource(conn: &Connection, id: &str) -> Result<Option<Resource>> {
    let sql = format!("SELECT {RESOURCE_COLUMNS} FROM resources WHERE id = ?1");
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        return Ok(Some(map_resource(&row)?));
    }
    Ok(None)
}

pub fn update_resource(conn: &Connection, id: &str, input: &ResourceInput) -> Result<Resource> {
    let now = now_iso();
    conn.execute(
        "UPDATE resources SET server_id=?1,type=?2,name=?3,port=?4,config_json=?5,remark=?6,updated_at=?7 WHERE id=?8",
        params![
            input.server_id,
            input.r#type,
            input.name,
            input.port,
            input.config_json,
            input.remark,
            now,
            id
        ],
    )?;
    Ok(get_resource(conn, id)?.context("resource missing")?)
}

pub fn delete_resource(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM resources WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn update_resource_probe(
    conn: &Connection,
    id: &str,
    ok: bool,
    message: &str,
) -> Result<()> {
    let status = if ok { "success" } else { "failed" };
    conn.execute(
        "UPDATE resources SET last_probe_status=?1, last_probe_at=?2, last_probe_message=?3 WHERE id=?4",
        params![status, now_iso(), message, id],
    )?;
    Ok(())
}

pub fn get_dashboard_overview(conn: &Connection) -> Result<DashboardOverview> {
    let stats = get_dashboard_stats(conn)?;
    let settings = get_settings(conn)?;
    let ai_configured = settings.ai_enabled
        && !settings.ai_base_url.trim().is_empty()
        && !settings.ai_api_key.trim().is_empty();
    let servers = list_server_cards(conn, None, None)?;
    let recent_reports: Vec<ReportSummary> = list_reports(conn, None)?
        .into_iter()
        .take(4)
        .collect();
    let recent_activities = list_diagnosis_activities(conn, 6)?;
    let alerts = build_dashboard_alerts(conn, &servers, &recent_reports, &recent_activities, ai_configured, stats.server_count);
    Ok(DashboardOverview {
        stats,
        ai_configured,
        alerts,
        servers,
        recent_reports,
        recent_activities,
    })
}

fn build_dashboard_alerts(
    _conn: &Connection,
    servers: &[ServerCard],
    recent_reports: &[ReportSummary],
    recent_activities: &[DiagnosisActivity],
    ai_configured: bool,
    server_count: i64,
) -> Vec<DashboardAlert> {
    let mut alerts = Vec::new();

    if server_count == 0 {
        alerts.push(DashboardAlert {
            id: "setup-servers".into(),
            severity: "info".into(),
            title: "开始纳管你的第一台服务器".into(),
            message: "录入 SSH 连接信息后，即可一键 AI 诊断与故障分析。".into(),
            action_tab: "servers".into(),
            action_label: "添加服务器".into(),
            server_id: None,
            resource_id: None,
            report_id: None,
            diagnosis_id: None,
        });
    }

    if !ai_configured {
        alerts.push(DashboardAlert {
            id: "setup-ai".into(),
            severity: "warning".into(),
            title: "AI 能力尚未就绪".into(),
            message: "配置 API 地址与 Key 后，诊断结果将自动生成分析报告与概要。".into(),
            action_tab: "settings".into(),
            action_label: "去配置 AI".into(),
            server_id: None,
            resource_id: None,
            report_id: None,
            diagnosis_id: None,
        });
    }

    for server in servers {
        if server.last_probe_status.as_deref() != Some("success") {
            let offline = server.last_probe_status.as_deref() == Some("failed");
            alerts.push(DashboardAlert {
                id: format!("server-{}", server.id),
                severity: if offline { "critical".into() } else { "warning".into() },
                title: format!("{} · SSH {}", server.name, if offline { "不可达" } else { "待探测" }),
                message: format!(
                    "{} ({}) — 建议立即检查连通性或发起健康诊断。",
                    server.host, server.env.to_uppercase()
                ),
                action_tab: "diagnosis".into(),
                action_label: "健康诊断".into(),
                server_id: Some(server.id.clone()),
                resource_id: None,
                report_id: None,
                diagnosis_id: None,
            });
        }
    }

    for activity in recent_activities.iter().filter(|a| a.status == "failed").take(2) {
        alerts.push(DashboardAlert {
            id: format!("diagnosis-{}", activity.id),
            severity: "warning".into(),
            title: format!("{} · 诊断失败", activity.scenario_name),
            message: format!(
                "{} · {} — 可重新采集证据并生成报告。",
                activity.server_name, activity.created_at
            ),
            action_tab: if activity.is_health { "diagnosis".into() } else { "fault_analysis".into() },
            action_label: "重新分析".into(),
            server_id: Some(activity.server_id.clone()),
            resource_id: None,
            report_id: activity.report_id.clone(),
            diagnosis_id: Some(activity.id.clone()),
        });
    }

    let risk_needles = [
        "oom", "内存", "磁盘", "异常", "失败", "风险", "告警", "killed", "离线", "不可用", "不足",
        "full gc", "响应慢", "死锁", "崩溃",
    ];
    for report in recent_reports {
        let haystack = format!(
            "{} {}",
            report.title.to_lowercase(),
            report.summary.as_deref().unwrap_or("").to_lowercase()
        );
        if risk_needles.iter().any(|n| haystack.contains(n)) {
            alerts.push(DashboardAlert {
                id: format!("report-{}", report.id),
                severity: "critical".into(),
                title: format!("发现风险 · {}", report.title),
                message: report
                    .summary
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "查看完整报告了解详情与处置建议。".into()),
                action_tab: "reports".into(),
                action_label: "查看报告".into(),
                server_id: None,
                resource_id: None,
                report_id: Some(report.id.clone()),
                diagnosis_id: None,
            });
        }
    }

    alerts.sort_by(|a, b| severity_rank(&a.severity).cmp(&severity_rank(&b.severity)));
    alerts.truncate(6);
    alerts
}

fn severity_rank(severity: &str) -> u8 {
    match severity {
        "critical" => 0,
        "warning" => 1,
        _ => 2,
    }
}

fn list_diagnosis_activities(conn: &Connection, limit: i64) -> Result<Vec<DiagnosisActivity>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.scenario_id, d.server_id, d.status, d.created_at, s.name, r.id
         FROM diagnosis_sessions d
         JOIN servers s ON s.id = d.server_id
         LEFT JOIN reports r ON r.ref_id = d.id
         ORDER BY d.created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt
        .query_map(params![limit], |row| {
            let scenario_id: String = row.get(1)?;
            Ok(DiagnosisActivity {
                id: row.get(0)?,
                scenario_id: scenario_id.clone(),
                scenario_name: crate::scenarios::scenario_name(&scenario_id).to_string(),
                server_id: row.get(2)?,
                server_name: row.get(5)?,
                status: row.get(3)?,
                is_health: scenario_id.starts_with("health_"),
                report_id: row.get(6)?,
                created_at: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_dashboard_stats(conn: &Connection) -> Result<DashboardStats> {
    let server_count: i64 = conn.query_row("SELECT COUNT(*) FROM servers", [], |r| r.get(0))?;
    let resource_count: i64 = conn.query_row("SELECT COUNT(*) FROM resources", [], |r| r.get(0))?;
    let middleware_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM resources WHERE type IN ('redis','mysql','nginx')",
        [],
        |r| r.get(0),
    )?;
    let diagnosis_count_7d: i64 = conn.query_row(
        "SELECT COUNT(*) FROM diagnosis_sessions WHERE datetime(created_at) >= datetime('now','-7 day')",
        [],
        |r| r.get(0),
    )?;
    Ok(DashboardStats {
        server_count,
        resource_count,
        middleware_count,
        diagnosis_count_7d,
    })
}

pub fn list_server_cards(conn: &Connection, env: Option<&str>, keyword: Option<&str>) -> Result<Vec<ServerCard>> {
    let servers = list_servers(conn, env, keyword)?;
    let mut cards = vec![];
    for s in servers {
        let resources = list_resources(conn, Some(&s.id))?;
        let mut type_map = std::collections::HashMap::new();
        for r in &resources {
            *type_map.entry(r.r#type.clone()).or_insert(0i64) += 1;
        }
        let resource_summary = type_map
            .into_iter()
            .map(|(t, c)| ResourceSummary { r#type: t, count: c })
            .collect();
        cards.push(ServerCard {
            id: s.id,
            name: s.name,
            host: s.host,
            env: s.env,
            system_name: s.system_name,
            os_type: s.os_type,
            resource_count: resources.len() as i64,
            resource_summary,
            last_probe_status: s.last_probe_status,
            last_probe_at: s.last_probe_at,
        });
    }
    Ok(cards)
}

pub fn list_recent_diagnosis(conn: &Connection, limit: i64) -> Result<Vec<DiagnosisSummary>> {
    let activities = list_diagnosis_activities(conn, limit)?;
    Ok(activities
        .into_iter()
        .map(|a| DiagnosisSummary {
            id: a.id,
            title: format!("{} · {}", a.scenario_name, a.server_name),
            status: a.status,
            created_at: a.created_at,
        })
        .collect())
}

pub fn insert_diagnosis_session(
    conn: &Connection,
    id: &str,
    server_id: &str,
    resource_id: Option<&str>,
    scenario_id: &str,
    user_note: Option<&str>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO diagnosis_sessions (id,server_id,resource_id,scenario_id,user_note,status,created_at)
         VALUES (?1,?2,?3,?4,?5,'pending',?6)",
        params![id, server_id, resource_id, scenario_id, user_note, now_iso()],
    )?;
    Ok(())
}

pub fn update_diagnosis_session(
    conn: &Connection,
    id: &str,
    status: &str,
    evidence_json: Option<&str>,
    report_markdown: Option<&str>,
    chat_history_json: Option<&str>,
    error_message: Option<&str>,
    finished: bool,
) -> Result<()> {
    let finished_at = if finished { Some(now_iso()) } else { None };
    conn.execute(
        "UPDATE diagnosis_sessions SET status=?1,evidence_json=?2,report_markdown=?3,chat_history_json=?4,error_message=?5,finished_at=?6 WHERE id=?7",
        params![status, evidence_json, report_markdown, chat_history_json, error_message, finished_at, id],
    )?;
    Ok(())
}

pub fn get_diagnosis_session(conn: &Connection, id: &str) -> Result<Option<DiagnosisResult>> {
    let mut stmt = conn.prepare("SELECT * FROM diagnosis_sessions WHERE id = ?1")?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        return Ok(Some(DiagnosisResult {
            id: row.get(0)?,
            server_id: row.get(1)?,
            resource_id: row.get(2)?,
            scenario_id: row.get(3)?,
            user_note: row.get(4)?,
            status: row.get(5)?,
            evidence_json: row.get(6)?,
            report_markdown: row.get(7)?,
            chat_history_json: row.get(8)?,
            error_message: row.get(9)?,
            created_at: row.get(10)?,
            finished_at: row.get(11)?,
        }));
    }
    Ok(None)
}

fn diagnosis_report_title(conn: &Connection, diagnosis: &DiagnosisResult, scenario_label: &str) -> String {
    let server_label = get_server(conn, &diagnosis.server_id)
        .ok()
        .flatten()
        .map(|s| s.name)
        .unwrap_or_else(|| diagnosis.server_id.clone());
    format!("{scenario_label} · {server_label}")
}

pub fn save_report_from_diagnosis(
    conn: &Connection,
    diagnosis: &DiagnosisResult,
    scenario_label: &str,
) -> Result<String> {
    let markdown = diagnosis.report_markdown.clone().unwrap_or_default();
    if markdown.trim().is_empty() {
        return Err(anyhow::anyhow!("报告内容为空，无法保存"));
    }
    let title = diagnosis_report_title(conn, diagnosis, scenario_label);
    let summary = crate::llm::extract_report_summary(&markdown);
    let (risk_level, health_status) = crate::llm::extract_report_meta(&markdown);
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM reports WHERE ref_id = ?1 LIMIT 1",
            params![diagnosis.id],
            |row| row.get(0),
        )
        .ok();
    if let Some(id) = existing {
        conn.execute(
            "UPDATE reports SET title=?1, summary=?2, risk_level=?3, health_status=?4, markdown=?5, created_at=?6 WHERE id=?7",
            params![title, summary, risk_level, health_status, markdown, now_iso(), id],
        )?;
        return Ok(id);
    }
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO reports (id,type,ref_id,title,summary,risk_level,health_status,markdown,created_at) VALUES (?1,'diagnosis',?2,?3,?4,?5,?6,?7,?8)",
        params![id, diagnosis.id, title, summary, risk_level, health_status, markdown, now_iso()],
    )?;
    Ok(id)
}

pub fn save_batch_report(
    conn: &Connection,
    title: &str,
    summary: &str,
    risk_level: Option<&str>,
    health_status: Option<&str>,
    markdown: &str,
) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    let ref_id = format!("batch_{}", Uuid::new_v4().simple());
    conn.execute(
        "INSERT INTO reports (id,type,ref_id,title,summary,risk_level,health_status,markdown,created_at) VALUES (?1,'batch_inspection',?2,?3,?4,?5,?6,?7,?8)",
        params![id, ref_id, title, summary, risk_level, health_status, markdown, now_iso()],
    )?;
    Ok(id)
}

pub fn list_reports(conn: &Connection, keyword: Option<&str>) -> Result<Vec<ReportSummary>> {
    let mut sql = String::from(
        "SELECT r.id, r.type, r.title, r.summary, r.created_at, d.scenario_id, r.risk_level, r.health_status
         FROM reports r
         LEFT JOIN diagnosis_sessions d ON r.ref_id = d.id
         WHERE 1=1",
    );
    if let Some(k) = keyword {
        if !k.is_empty() {
            sql.push_str(&format!(" AND r.title LIKE '%{}%'", k.replace('\'', "''")));
        }
    }
    sql.push_str(" ORDER BY r.created_at DESC");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map([], |row| {
            Ok(ReportSummary {
                id: row.get(0)?,
                r#type: row.get(1)?,
                title: row.get(2)?,
                summary: row.get(3)?,
                created_at: row.get(4)?,
                scenario_id: row.get(5)?,
                risk_level: row.get(6)?,
                health_status: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_report(conn: &Connection, id: &str) -> Result<Option<ReportDetail>> {
    let mut stmt = conn.prepare("SELECT id,type,ref_id,title,summary,markdown,created_at,risk_level,health_status FROM reports WHERE id = ?1")?;
    let mut rows = stmt.query(params![id])?;
    if let Some(row) = rows.next()? {
        let ref_id: String = row.get(2)?;
        let session = get_diagnosis_session(conn, &ref_id)?;
        return Ok(Some(ReportDetail {
            id: row.get(0)?,
            r#type: row.get(1)?,
            ref_id,
            title: row.get(3)?,
            summary: row.get(4)?,
            markdown: row.get(5)?,
            created_at: row.get(6)?,
            risk_level: row.get(7)?,
            health_status: row.get(8)?,
            scenario_id: session.as_ref().map(|d| d.scenario_id.clone()),
            evidence_json: session.and_then(|d| d.evidence_json),
        }));
    }
    Ok(None)
}

pub fn delete_report(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM reports WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn list_custom_scenarios(conn: &Connection) -> Result<Vec<CustomScenario>> {
    let mut stmt = conn.prepare(
        "SELECT id,name,description,category,plan_markdown,created_at,updated_at FROM custom_scenarios ORDER BY updated_at DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(CustomScenario {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                category: row.get(3)?,
                plan_markdown: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn create_custom_scenario(conn: &Connection, input: &CustomScenarioInput) -> Result<CustomScenario> {
    let id = format!("tpl_{}", Uuid::new_v4().simple());
    let now = now_iso();
    let desc = input.description.as_deref().unwrap_or("");
    conn.execute(
        "INSERT INTO custom_scenarios (id,name,description,category,plan_markdown,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![id, input.name, desc, input.category, input.plan_markdown, now, now],
    )?;
    Ok(CustomScenario {
        id,
        name: input.name.clone(),
        description: desc.to_string(),
        category: input.category.clone(),
        plan_markdown: input.plan_markdown.clone(),
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn delete_custom_scenario(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM custom_scenarios WHERE id = ?1", params![id])?;
    Ok(())
}

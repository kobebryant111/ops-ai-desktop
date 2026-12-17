use crate::collect_guard::validate_collect_steps;
use crate::db;
use crate::llm;
use crate::models::*;
use crate::scenarios::{self, config_get};
use crate::ssh::{truncate_output, truncate_tail, SshClient, SshTarget};
use crate::state::AppState;
use serde::Serialize;
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Serialize)]
struct ProgressEventPayload {
    diagnosis_id: String,
    status: String,
    steps: Vec<StepProgress>,
}

#[derive(Clone, Serialize)]
struct ChunkEventPayload {
    diagnosis_id: String,
    chunk: String,
    full_text: String,
}

fn emit_progress(app: Option<&AppHandle>, state: &Arc<AppState>, diagnosis_id: &str) {
    if let Some(app) = app {
        let p = state.get_progress(diagnosis_id);
        let _ = app.emit(
            "diagnosis:progress",
            ProgressEventPayload {
                diagnosis_id: diagnosis_id.to_string(),
                status: p.status,
                steps: p.steps,
            },
        );
    }
}

pub fn run_collect_evidence_async(
    app: Option<AppHandle>,
    state: Arc<AppState>,
    diagnosis_id: String,
    server_id: String,
    resource_id: Option<String>,
    scenario_id: String,
    _user_note: Option<String>,
    steps: Vec<CollectStepInput>,
) {
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = run_collect_evidence(
            app.as_ref(),
            &state,
            &diagnosis_id,
            &server_id,
            resource_id.as_deref(),
            &scenario_id,
            &steps,
        ) {
            if e == "诊断已取消" {
                emit_progress(app.as_ref(), &state, &diagnosis_id);
                return;
            }
            log::error!("evidence collection failed: {}", e);
            let conn = state.db.lock().expect("db lock");
            let _ = db::update_diagnosis_session(
                &conn,
                &diagnosis_id,
                "failed",
                None,
                None,
                None,
                Some(&e),
                true,
            );
            state.set_status(&diagnosis_id, "failed", None);
            emit_progress(app.as_ref(), &state, &diagnosis_id);
        }
        state.clear_cancelled(&diagnosis_id);
    });
}

pub fn run_analyze_diagnosis_async(
    app: Option<AppHandle>,
    state: Arc<AppState>,
    diagnosis_id: String,
    auto_save_report: bool,
) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = run_analyze_diagnosis(app.as_ref(), &state, &diagnosis_id, auto_save_report).await {
            if e == "诊断已取消" {
                emit_progress(app.as_ref(), &state, &diagnosis_id);
                return;
            }
            log::error!("diagnosis analysis failed: {}", e);
            let conn = state.db.lock().expect("db lock");
            let _ = db::update_diagnosis_session(
                &conn,
                &diagnosis_id,
                "failed",
                None,
                None,
                None,
                Some(&e),
                true,
            );
            state.set_status(&diagnosis_id, "failed", None);
            emit_progress(app.as_ref(), &state, &diagnosis_id);
        }
        state.clear_cancelled(&diagnosis_id);
    });
}

fn run_collect_evidence(
    app: Option<&AppHandle>,
    state: &Arc<AppState>,
    diagnosis_id: &str,
    server_id: &str,
    resource_id: Option<&str>,
    scenario_id: &str,
    steps: &[CollectStepInput],
) -> Result<(), String> {
    validate_collect_steps(steps)?;
    state.set_status(diagnosis_id, "connecting", None);
    emit_progress(app, state, diagnosis_id);

    let (server, resource, settings) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let server = db::get_server(&conn, server_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "服务器不存在".to_string())?;
        let resource = if let Some(rid) = resource_id {
            db::get_resource(&conn, rid).map_err(|e| e.to_string())?
        } else {
            None
        };
        let settings = db::get_settings(&conn).map_err(|e| e.to_string())?;
        (server, resource, settings)
    };

    let timeout = settings.ssh_connect_timeout_sec.max(30);
    let client = SshClient::connect(&SshTarget::from(&server), timeout)?;
    let java_pid = resolve_java_pid(&client, resource.as_ref());

    state.set_status(diagnosis_id, "collecting", Some(vec![]));
    emit_progress(app, state, diagnosis_id);

    let mut evidence_steps: Vec<EvidenceStep> = vec![];
    let mut progress_steps: Vec<StepProgress> = vec![];

    for step in steps {
        if state.is_cancelled(diagnosis_id) {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            let _ = db::update_diagnosis_session(
                &conn,
                diagnosis_id,
                "cancelled",
                None,
                None,
                None,
                Some("用户已取消诊断"),
                true,
            );
            state.set_status(diagnosis_id, "cancelled", Some(progress_steps));
            return Err("诊断已取消".to_string());
        }
        let start = Instant::now();
        state.push_step(diagnosis_id, &step.id, &step.title, "running");
        emit_progress(app, state, diagnosis_id);

        let result = execute_step_input(&client, resource.as_ref(), java_pid.as_deref(), step, &settings);
        let duration_ms = start.elapsed().as_millis() as i64;

        match result {
            Ok((output, truncated)) => {
                evidence_steps.push(EvidenceStep {
                    id: step.id.clone(),
                    title: step.title.clone(),
                    status: "success".to_string(),
                    duration_ms,
                    output: Some(output),
                    error: None,
                    truncated: Some(truncated),
                });
                progress_steps.push(StepProgress {
                    id: step.id.clone(),
                    title: step.title.clone(),
                    status: "success".to_string(),
                    duration_ms,
                    error: None,
                });
                state.update_step(diagnosis_id, &step.id, "success", duration_ms, None);
                emit_progress(app, state, diagnosis_id);
            }
            Err(err) => {
                evidence_steps.push(EvidenceStep {
                    id: step.id.clone(),
                    title: step.title.clone(),
                    status: "failed".to_string(),
                    duration_ms,
                    output: None,
                    error: Some(err.clone()),
                    truncated: None,
                });
                progress_steps.push(StepProgress {
                    id: step.id.clone(),
                    title: step.title.clone(),
                    status: "failed".to_string(),
                    duration_ms,
                    error: Some(err.clone()),
                });
                state.update_step(diagnosis_id, &step.id, "failed", duration_ms, Some(err));
                emit_progress(app, state, diagnosis_id);
            }
        }
    }

    let success_count = evidence_steps.iter().filter(|s| s.status == "success").count();
    if success_count == 0 {
        return Err("所有采集步骤均失败，无法进入 AI 分析".to_string());
    }

    let bundle = EvidenceBundle {
        diagnosis_id: diagnosis_id.to_string(),
        scenario_id: scenario_id.to_string(),
        target: EvidenceTarget {
            server_name: server.name.clone(),
            host: server.host.clone(),
            env: server.env.clone(),
            resource_name: resource.as_ref().map(|r| r.name.clone()),
            resource_type: resource.as_ref().map(|r| r.r#type.clone()),
        },
        collected_at: db::now_iso(),
        steps: evidence_steps,
    };
    let evidence_json = serde_json::to_string(&bundle).map_err(|e| e.to_string())?;

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_diagnosis_session(
        &conn,
        diagnosis_id,
        "evidence_ready",
        Some(&evidence_json),
        None,
        None,
        None,
        true,
    )
    .map_err(|e| e.to_string())?;

    state.set_status(diagnosis_id, "evidence_ready", Some(progress_steps));
    emit_progress(app, state, diagnosis_id);
    Ok(())
}

async fn run_analyze_diagnosis(
    app: Option<&AppHandle>,
    state: &Arc<AppState>,
    diagnosis_id: &str,
    auto_save_report: bool,
) -> Result<(), String> {
    if state.is_cancelled(diagnosis_id) {
        return Err("诊断已取消".to_string());
    }
    state.set_status(diagnosis_id, "analyzing", None);
    emit_progress(app, state, diagnosis_id);

    let (session, server, resource, settings, evidence_json) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let session = db::get_diagnosis_session(&conn, diagnosis_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "诊断不存在".to_string())?;
        if session.status != "evidence_ready" {
            return Err("请先完成证据采集".to_string());
        }
        let evidence_json = session
            .evidence_json
            .clone()
            .ok_or_else(|| "缺少采集证据".to_string())?;
        let server = db::get_server(&conn, &session.server_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "服务器不存在".to_string())?;
        let resource = if let Some(rid) = session.resource_id.as_deref() {
            db::get_resource(&conn, rid).map_err(|e| e.to_string())?
        } else {
            None
        };
        let settings = db::get_settings(&conn).map_err(|e| e.to_string())?;
        (session, server, resource, settings, evidence_json)
    };

    let bundle: EvidenceBundle = serde_json::from_str(&evidence_json).map_err(|e| e.to_string())?;
    let evidence_text = format_evidence_for_llm(&bundle, settings.evidence_max_total_bytes);

    let resource_line = match &resource {
        Some(r) => format!("应用: {} ({}, port {:?})", r.name, r.r#type, r.port),
        None => "应用: 无（仅主机）".to_string(),
    };
    let is_health = session.scenario_id.starts_with("health_");
    let prompt = if is_health {
        llm::build_health_report_prompt(
            scenarios::scenario_name(&session.scenario_id),
            &server.name,
            &server.host,
            &server.env,
            &resource_line,
            session.user_note.as_deref().unwrap_or(""),
            &evidence_text,
        )
    } else {
        llm::build_fault_analysis_prompt(
            scenarios::scenario_name(&session.scenario_id),
            &server.name,
            &server.host,
            &server.env,
            &resource_line,
            session.user_note.as_deref().unwrap_or(""),
            &evidence_text,
        )
    };

    let system_prompt = if is_health {
        llm::HEALTH_CHECK_SYSTEM_PROMPT
    } else {
        llm::FAULT_ANALYSIS_SYSTEM_PROMPT
    };

    let mut acc = String::new();
    let report = llm::chat_completion_stream_with_system(&settings, system_prompt, &prompt, |chunk| {
        acc.push_str(chunk);
        let cleaned = llm::clean_llm_output(&acc);
        if let Some(app_handle) = app {
            if !cleaned.is_empty() {
                let _ = app_handle.emit(
                    "diagnosis:chunk",
                    ChunkEventPayload {
                        diagnosis_id: diagnosis_id.to_string(),
                        chunk: chunk.to_string(),
                        full_text: cleaned,
                    },
                );
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    if state.is_cancelled(diagnosis_id) {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let _ = db::update_diagnosis_session(
            &conn,
            diagnosis_id,
            "cancelled",
            Some(&evidence_json),
            None,
            None,
            Some("用户已取消诊断"),
            true,
        );
        state.set_status(diagnosis_id, "cancelled", None);
        return Err("诊断已取消".to_string());
    }

    let success_count = bundle.steps.iter().filter(|s| s.status == "success").count();
    let final_status = if success_count == bundle.steps.len() {
        "success"
    } else {
        "partial"
    };

    let progress = state.get_progress(diagnosis_id).steps;

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_diagnosis_session(
        &conn,
        diagnosis_id,
        final_status,
        Some(&evidence_json),
        Some(&report),
        Some("[]"),
        None,
        true,
    )
    .map_err(|e| e.to_string())?;

    if auto_save_report {
        let updated = db::get_diagnosis_session(&conn, diagnosis_id).map_err(|e| e.to_string())?;
        if let Some(session) = updated {
            let label = scenarios::scenario_name(&session.scenario_id);
            if let Err(e) = db::save_report_from_diagnosis(&conn, &session, label) {
                log::warn!("auto save report failed: {}", e);
            }
        }
    }

    state.set_status(diagnosis_id, final_status, Some(progress));
    emit_progress(app, state, diagnosis_id);
    Ok(())
}

fn tail_config_label(config_key: &str) -> &str {
    match config_key {
        "gc_log_path" => "GC 日志目录",
        "log_path" => "应用日志目录",
        _ => config_key,
    }
}

fn resolve_java_pid(client: &SshClient, resource: Option<&Resource>) -> Option<String> {
    let r = resource?;
    if r.r#type != "java" {
        return None;
    }
    if let Some(port) = r.port {
        let cmd = format!(
            "ss -tlnp 2>/dev/null | grep ':{port} ' | sed -n 's/.*pid=\\([0-9]*\\).*/\\1/p' | head -1"
        );
        if let Ok(out) = client.exec(&cmd) {
            let pid = out.trim().to_string();
            if !pid.is_empty() && pid.chars().all(|c| c.is_ascii_digit()) {
                return Some(pid);
            }
        }
    }
    let escaped_name = r.name.replace('\'', "'\\''");
    let cmd = format!("pgrep -f '{escaped_name}' 2>/dev/null | head -1");
    if let Ok(out) = client.exec(&cmd) {
        let pid = out.trim().to_string();
        if !pid.is_empty() && pid.chars().all(|c| c.is_ascii_digit()) {
            return Some(pid);
        }
    }
    None
}

fn execute_step_input(
    client: &SshClient,
    resource: Option<&Resource>,
    java_pid: Option<&str>,
    step: &CollectStepInput,
    settings: &Settings,
) -> Result<(String, bool), String> {
    match step.kind.as_str() {
        "preset" | "exec" => {
            let mut out = String::new();
            for cmd in &step.commands {
                let mut effective_cmd = if let Some(pid) = java_pid {
                    cmd.replace("$(pgrep -f java | head -1)", pid)
                } else {
                    cmd.clone()
                };
                if let Some(r) = resource {
                    let port_str = r
                        .port
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| match r.r#type.as_str() {
                            "mysql" => "3306".to_string(),
                            "redis" => "6379".to_string(),
                            "nginx" => "80".to_string(),
                            _ => "8080".to_string(),
                        });
                    let db_user = config_get(r.config_json.as_deref(), "username")
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "root".to_string());
                    let db_pass = config_get(r.config_json.as_deref(), "password").unwrap_or_default();
                    effective_cmd = effective_cmd
                        .replace("{{PORT}}", &port_str)
                        .replace("{{USER}}", &db_user);
                    if !db_pass.is_empty() {
                        let esc_pass = db_pass.replace('\'', "'\\''");
                        if r.r#type == "mysql" && effective_cmd.contains("mysql") {
                            effective_cmd = format!("MYSQL_PWD='{esc_pass}' {effective_cmd}");
                        } else if r.r#type == "redis" && effective_cmd.contains("redis-cli") {
                            effective_cmd = format!("REDISCLI_AUTH='{esc_pass}' {effective_cmd}");
                        }
                    }
                }
                let mut part = client.exec(&effective_cmd)?;
                if (effective_cmd.contains("jstat") || effective_cmd.contains("jstack"))
                    && (part.contains("Permission denied")
                        || part.contains("well-known file is not secure")
                        || part.contains("Unable to open socket file"))
                {
                    part.push_str("\n[提示] 目标 Java 进程可能属于其他系统用户，请使用与进程同属主的 SSH 用户或配置免密权限。");
                }
                out.push_str(&format!("$ {}\n{}\n\n", effective_cmd, part));
            }
            let (t, truncated) = truncate_output(&out, settings.evidence_max_step_bytes);
            Ok((t, truncated))
        }
        "tail" => {
            let config_key = step
                .tail_config_key
                .as_deref()
                .filter(|p| !p.is_empty())
                .ok_or_else(|| format!("未配置 {}，跳过", step.title))?;
            let path = resource
                .and_then(|r| config_get(r.config_json.as_deref(), config_key))
                .filter(|p| !p.is_empty())
                .ok_or_else(|| format!("未配置 {}，跳过", tail_config_label(config_key)))?;
            let lines = step.tail_lines.unwrap_or(300);
            let out = client.tail_file(&path, lines)?;
            let (t, truncated) = truncate_tail(&out, settings.evidence_max_step_bytes);
            Ok((t, truncated))
        }
        other => Err(format!("未知步骤类型: {other}")),
    }
}

fn format_evidence_for_llm(bundle: &EvidenceBundle, max_total: usize) -> String {
    if bundle.steps.is_empty() {
        return String::new();
    }
    let sections: Vec<String> = bundle
        .steps
        .iter()
        .map(|step| match (&step.output, &step.error) {
            (Some(o), _) => format!("### {}\n{}\n", step.title, o),
            (_, Some(e)) => format!("### {}\n[FAILED] {}\n", step.title, e),
            _ => format!("### {}\n[EMPTY]\n", step.title),
        })
        .collect();

    let total_len: usize = sections.iter().map(|s| s.len()).sum();
    if total_len <= max_total {
        return sections.join("");
    }

    // Fair per-step budget so late steps are never silently dropped.
    let per_step_budget = (max_total / bundle.steps.len()).max(512);
    let mut text = String::new();
    for (step, full_section) in bundle.steps.iter().zip(sections.iter()) {
        if text.len() >= max_total {
            break;
        }
        let remaining = max_total - text.len();
        let budget = per_step_budget.min(remaining);
        if full_section.len() <= budget {
            text.push_str(full_section);
        } else if let Some(output) = &step.output {
            let header = format!("### {}\n", step.title);
            let output_budget = budget.saturating_sub(header.len() + 40);
            let (clipped, _) = truncate_tail(output, output_budget);
            text.push_str(&format!("{header}{clipped}\n"));
        } else {
            let (clipped, _) = truncate_output(full_section, budget);
            text.push_str(&clipped);
            text.push('\n');
        }
    }
    text
}

pub async fn diagnosis_chat(
    state: &Arc<AppState>,
    settings: &Settings,
    diagnosis_id: &str,
    message: &str,
) -> Result<String, String> {
    let (session, mut history, system, pairs) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let session = db::get_diagnosis_session(&conn, diagnosis_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "诊断不存在".to_string())?;
        let mut history: Vec<ChatMessage> = session
            .chat_history_json
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        history.push(ChatMessage {
            role: "user".to_string(),
            content: message.to_string(),
        });

        let report_md = session.report_markdown.clone().unwrap_or_default();
        let base_system = if session.scenario_id.starts_with("health_") {
            llm::HEALTH_CHECK_SYSTEM_PROMPT
        } else {
            llm::FAULT_ANALYSIS_SYSTEM_PROMPT
        };
        let evidence_excerpt = session
            .evidence_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<EvidenceBundle>(raw).ok())
            .map(|bundle| format_evidence_for_llm(&bundle, settings.evidence_max_total_bytes / 2))
            .unwrap_or_default();

        let system = if evidence_excerpt.is_empty() {
            format!("{}\n\n原始报告:\n{}", base_system, report_md)
        } else {
            format!(
                "{}\n\n原始报告:\n{}\n\n原始采集证据:\n{}",
                base_system, report_md, evidence_excerpt
            )
        };
        let pairs: Vec<(String, String)> = history
            .iter()
            .map(|m| (m.role.clone(), m.content.clone()))
            .collect();
        (session, history, system, pairs)
    };

    let reply = llm::chat_with_history(settings, &system, &pairs)
        .await
        .map_err(|e| e.to_string())?;

    history.push(ChatMessage {
        role: "assistant".to_string(),
        content: reply.clone(),
    });
    let chat_json = serde_json::to_string(&history).map_err(|e| e.to_string())?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_diagnosis_session(
        &conn,
        diagnosis_id,
        &session.status,
        session.evidence_json.as_deref(),
        session.report_markdown.as_deref(),
        Some(&chat_json),
        session.error_message.as_deref(),
        false,
    )
    .map_err(|e| e.to_string())?;
    Ok(reply)
}

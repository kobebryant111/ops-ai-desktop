use crate::collect_guard::validate_collect_steps;
use crate::db;
use crate::llm;
use crate::models::*;
use crate::scenarios::{self, config_get};
use crate::ssh::{self, truncate_output};
use crate::state::AppState;
use rusqlite::Connection;
use std::sync::Arc;
use std::time::Instant;

pub fn run_collect_evidence_async(
    state: Arc<AppState>,
    diagnosis_id: String,
    server_id: String,
    resource_id: Option<String>,
    scenario_id: String,
    _user_note: Option<String>,
    steps: Vec<CollectStepInput>,
) {
    std::thread::spawn(move || {
        if let Err(e) = run_collect_evidence(
            &state,
            &diagnosis_id,
            &server_id,
            resource_id.as_deref(),
            &scenario_id,
            &steps,
        ) {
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
        }
    });
}

pub fn run_analyze_diagnosis_async(state: Arc<AppState>, diagnosis_id: String) {
    std::thread::spawn(move || {
        if let Err(e) = run_analyze_diagnosis(&state, &diagnosis_id) {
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
        }
    });
}

fn run_collect_evidence(
    state: &Arc<AppState>,
    diagnosis_id: &str,
    server_id: &str,
    resource_id: Option<&str>,
    scenario_id: &str,
    steps: &[CollectStepInput],
) -> Result<(), String> {
    validate_collect_steps(steps)?;
    state.set_status(diagnosis_id, "connecting", None);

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

    state.set_status(diagnosis_id, "collecting", Some(vec![]));

    let mut evidence_steps: Vec<EvidenceStep> = vec![];
    let mut progress_steps: Vec<StepProgress> = vec![];

    for step in steps {
        let start = Instant::now();
        state.push_step(diagnosis_id, &step.id, &step.title, "running");

        let result = execute_step_input(&server, resource.as_ref(), step, &settings);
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
    Ok(())
}

fn run_analyze_diagnosis(state: &Arc<AppState>, diagnosis_id: &str) -> Result<(), String> {
    state.set_status(diagnosis_id, "analyzing", None);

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

    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let report = rt
        .block_on(llm::chat_completion_with_system(&settings, system_prompt, &prompt))
        .map_err(|e| e.to_string())?;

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

    let updated = db::get_diagnosis_session(&conn, diagnosis_id).map_err(|e| e.to_string())?;
    if let Some(session) = updated {
        let label = scenarios::scenario_name(&session.scenario_id);
        if let Err(e) = db::save_report_from_diagnosis(&conn, &session, label) {
            log::warn!("auto save report failed: {}", e);
        }
    }

    state.set_status(diagnosis_id, final_status, Some(progress));
    Ok(())
}

fn tail_config_label(config_key: &str) -> &str {
    match config_key {
        "gc_log_path" => "GC 日志目录",
        "log_path" => "应用日志目录",
        _ => config_key,
    }
}

fn execute_step_input(
    server: &Server,
    resource: Option<&Resource>,
    step: &CollectStepInput,
    settings: &Settings,
) -> Result<(String, bool), String> {
    let timeout = settings.ssh_connect_timeout_sec.max(30);
    match step.kind.as_str() {
        "preset" | "exec" => {
            let mut out = String::new();
            for cmd in &step.commands {
                let part = ssh::ssh_exec(
                    &server.host,
                    server.port as u16,
                    &server.username,
                    &server.password,
                    cmd,
                    timeout,
                )?;
                out.push_str(&format!("$ {}\n{}\n\n", cmd, part));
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
            let out = ssh::ssh_tail_file(
                &server.host,
                server.port as u16,
                &server.username,
                &server.password,
                &path,
                lines,
                timeout,
            )?;
            let (t, truncated) = truncate_output(&out, settings.evidence_max_step_bytes);
            Ok((t, truncated))
        }
        other => Err(format!("未知步骤类型: {other}")),
    }
}

fn format_evidence_for_llm(bundle: &EvidenceBundle, max_total: usize) -> String {
    let mut text = String::new();
    for step in &bundle.steps {
        let section = match (&step.output, &step.error) {
            (Some(o), _) => format!("### {}\n{}\n", step.title, o),
            (_, Some(e)) => format!("### {}\n[FAILED] {}\n", step.title, e),
            _ => format!("### {}\n[EMPTY]\n", step.title),
        };
        if text.len() + section.len() > max_total {
            text.push_str("\n[evidence truncated for LLM]\n");
            break;
        }
        text.push_str(&section);
    }
    text
}

pub fn diagnosis_chat(
    conn: &Connection,
    settings: &Settings,
    diagnosis_id: &str,
    message: &str,
) -> Result<String, String> {
    let session = db::get_diagnosis_session(conn, diagnosis_id)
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
    let system = format!("{}\n\n原始报告:\n{}", llm::SYSTEM_PROMPT, report_md);
    let pairs: Vec<(String, String)> = history
        .iter()
        .map(|m| (m.role.clone(), m.content.clone()))
        .collect();
    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let reply = rt
        .block_on(llm::chat_with_history(settings, &system, &pairs))
        .map_err(|e| e.to_string())?;
    history.push(ChatMessage {
        role: "assistant".to_string(),
        content: reply.clone(),
    });
    let chat_json = serde_json::to_string(&history).map_err(|e| e.to_string())?;
    db::update_diagnosis_session(
        conn,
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

use crate::db;
use crate::diagnosis_runner::{diagnosis_chat, run_analyze_diagnosis_async, run_collect_evidence_async};
use crate::llm;
use crate::models::*;
use crate::scenarios::{default_steps_for_scenario, get_scenario_plan, list_scenarios, parse_plan_markdown};
use crate::ssh;
use crate::state::AppState;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> Result<Settings, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_settings(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(state: State<'_, Arc<AppState>>, settings: Settings) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::save_settings(&conn, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_ai_connection(
    state: State<'_, Arc<AppState>>,
    settings: Option<Settings>,
) -> Result<OkMessage, String> {
    let settings = if let Some(s) = settings {
        s
    } else {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::get_settings(&conn).map_err(|e| e.to_string())?
    };
    match llm::test_ai_connection(&settings).await {
        Ok(msg) => Ok(OkMessage {
            ok: true,
            message: truncate_msg(&msg, 200),
        }),
        Err(e) => Ok(OkMessage { ok: false, message: e }),
    }
}

#[tauri::command]
pub fn list_servers(
    state: State<'_, Arc<AppState>>,
    env: Option<String>,
    keyword: Option<String>,
) -> Result<Vec<Server>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_servers(&conn, env.as_deref(), keyword.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_server(state: State<'_, Arc<AppState>>, id: String) -> Result<Server, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_server(&conn, &id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "服务器不存在".to_string())
}

#[tauri::command]
pub fn create_server(state: State<'_, Arc<AppState>>, input: ServerInput) -> Result<Server, String> {
    validate_server(&input)?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::create_server(&conn, &input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_server(
    state: State<'_, Arc<AppState>>,
    id: String,
    input: ServerInput,
) -> Result<Server, String> {
    validate_server(&input)?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_server(&conn, &id, &input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_server(state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_server(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn test_server_connection(state: State<'_, Arc<AppState>>, id: String) -> Result<OkMessage, String> {
    let (server, settings) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let server = db::get_server(&conn, &id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "服务器不存在".to_string())?;
        let settings = db::get_settings(&conn).map_err(|e| e.to_string())?;
        (server, settings)
    };
    let target = ssh::SshTarget::from(&server);
    match ssh::ssh_test_target_with_os(&target, settings.ssh_connect_timeout_sec) {
        Ok((msg, os)) => {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            db::update_server_probe(&conn, &id, true, &msg, Some(&os)).ok();
            Ok(OkMessage {
                ok: true,
                message: format!("{} · {}", msg, os),
            })
        }
        Err(e) => {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            db::update_server_probe(&conn, &id, false, &e, None).ok();
            Ok(OkMessage { ok: false, message: e })
        }
    }
}

#[tauri::command]
pub fn probe_server_credentials(
    state: State<'_, Arc<AppState>>,
    input: ServerInput,
) -> Result<ProbeResult, String> {
    validate_server(&input)?;
    let settings = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::get_settings(&conn).map_err(|e| e.to_string())?
    };
    let target = ssh::SshTarget::from(&input);
    match ssh::ssh_test_target_with_os(&target, settings.ssh_connect_timeout_sec) {
        Ok((msg, os)) => Ok(ProbeResult {
            ok: true,
            message: msg,
            os_type: Some(os),
        }),
        Err(e) => Ok(ProbeResult {
            ok: false,
            message: e,
            os_type: None,
        }),
    }
}

#[tauri::command]
pub fn list_resources(
    state: State<'_, Arc<AppState>>,
    server_id: Option<String>,
) -> Result<Vec<Resource>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_resources(&conn, server_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_resource(state: State<'_, Arc<AppState>>, input: ResourceInput) -> Result<Resource, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::create_resource(&conn, &input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_resource(
    state: State<'_, Arc<AppState>>,
    id: String,
    input: ResourceInput,
) -> Result<Resource, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_resource(&conn, &id, &input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_resource(state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_resource(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn discover_server_resources(
    state: State<'_, Arc<AppState>>,
    server_id: String,
) -> Result<DiscoverResourcesResponse, String> {
    let (server, settings) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let server = db::get_server(&conn, &server_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "服务器不存在".to_string())?;
        let settings = db::get_settings(&conn).map_err(|e| e.to_string())?;
        (server, settings)
    };
    let items = crate::discovery::discover_resources(&server, settings.ssh_connect_timeout_sec)?;
    Ok(DiscoverResourcesResponse { items })
}

#[tauri::command]
pub fn probe_resource_config(
    state: State<'_, Arc<AppState>>,
    server_id: String,
    input: ResourceInput,
    resource_id: Option<String>,
) -> Result<ResourceProbeResult, String> {
    if input.name.trim().is_empty() {
        return Err("资源名称不能为空".to_string());
    }
    let (server, settings) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let server = db::get_server(&conn, &server_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "服务器不存在".to_string())?;
        let settings = db::get_settings(&conn).map_err(|e| e.to_string())?;
        (server, settings)
    };
    let result = crate::discovery::probe_resource(
        &server,
        &input,
        settings.ssh_connect_timeout_sec,
    );
    if let Some(rid) = resource_id {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::update_resource_probe(&conn, &rid, result.ok, &result.message).map_err(|e| e.to_string())?;
    }
    Ok(result)
}

#[tauri::command]
pub fn get_dashboard_stats(state: State<'_, Arc<AppState>>) -> Result<DashboardStats, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_dashboard_stats(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_dashboard_overview(state: State<'_, Arc<AppState>>) -> Result<DashboardOverview, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_dashboard_overview(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_server_cards(
    state: State<'_, Arc<AppState>>,
    env: Option<String>,
    keyword: Option<String>,
) -> Result<Vec<ServerCard>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_server_cards(&conn, env.as_deref(), keyword.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_recent_diagnosis(
    state: State<'_, Arc<AppState>>,
    limit: Option<i64>,
) -> Result<Vec<DiagnosisSummary>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_recent_diagnosis(&conn, limit.unwrap_or(5)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_scenarios_cmd(category: Option<String>, resource_type: Option<String>) -> Result<Vec<Scenario>, String> {
    if let Some(cat) = category.filter(|c| !c.is_empty()) {
        return Ok(list_scenarios(Some(&cat)));
    }
    Ok(list_scenarios(resource_type.as_deref()))
}

#[tauri::command]
pub fn get_scenario_plan_cmd(scenario_id: String) -> Result<ScenarioPlanResponse, String> {
    get_scenario_plan(&scenario_id)
}

#[tauri::command]
pub fn list_custom_scenarios(state: State<'_, Arc<AppState>>) -> Result<Vec<CustomScenario>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_custom_scenarios(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_custom_scenario(
    state: State<'_, Arc<AppState>>,
    input: CustomScenarioInput,
) -> Result<CustomScenario, String> {
    if input.name.trim().is_empty() {
        return Err("模板名称不能为空".to_string());
    }
    parse_plan_markdown(&input.plan_markdown)?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::create_custom_scenario(&conn, &input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_custom_scenario(state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_custom_scenario(&conn, &id).map_err(|e| e.to_string())
}

#[derive(serde::Deserialize)]
pub struct CollectEvidenceParams {
    pub server_id: String,
    pub resource_id: Option<String>,
    pub scenario_id: String,
    pub user_note: Option<String>,
    pub plan_markdown: Option<String>,
}

#[tauri::command]
pub fn collect_diagnosis_evidence(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
    params: CollectEvidenceParams,
) -> Result<StartDiagnosisResponse, String> {
    let steps = if let Some(md) = params.plan_markdown.as_deref().filter(|s| !s.trim().is_empty()) {
        parse_plan_markdown(md)?
    } else {
        default_steps_for_scenario(&params.scenario_id)
    };

    let diagnosis_id = Uuid::new_v4().to_string();
    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::get_server(&conn, &params.server_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "服务器不存在".to_string())?;
        db::insert_diagnosis_session(
            &conn,
            &diagnosis_id,
            &params.server_id,
            params.resource_id.as_deref(),
            &params.scenario_id,
            params.user_note.as_deref(),
        )
        .map_err(|e| e.to_string())?;
    }
    state.set_status(&diagnosis_id, "pending", Some(vec![]));
    run_collect_evidence_async(
        Some(app),
        state.inner().clone(),
        diagnosis_id.clone(),
        params.server_id,
        params.resource_id,
        params.scenario_id,
        params.user_note,
        steps,
    );
    Ok(StartDiagnosisResponse { diagnosis_id })
}

#[tauri::command]
pub fn analyze_diagnosis(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
    diagnosis_id: String,
) -> Result<OkMessage, String> {
    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let session = db::get_diagnosis_session(&conn, &diagnosis_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "诊断不存在".to_string())?;
        if session.status != "evidence_ready" {
            return Err("请先完成证据采集".to_string());
        }
    }
    run_analyze_diagnosis_async(Some(app), state.inner().clone(), diagnosis_id.clone());
    Ok(OkMessage {
        ok: true,
        message: "AI 分析已开始".to_string(),
    })
}

#[derive(serde::Deserialize)]
pub struct StartDiagnosisParams {
    pub server_id: String,
    pub resource_id: Option<String>,
    pub scenario_id: String,
    pub user_note: Option<String>,
    pub plan_markdown: Option<String>,
}

#[tauri::command]
pub fn start_diagnosis(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
    params: StartDiagnosisParams,
) -> Result<StartDiagnosisResponse, String> {
    collect_diagnosis_evidence(
        app,
        state,
        CollectEvidenceParams {
            server_id: params.server_id,
            resource_id: params.resource_id,
            scenario_id: params.scenario_id,
            user_note: params.user_note,
            plan_markdown: params.plan_markdown,
        },
    )
}

#[tauri::command]
pub fn cancel_diagnosis(
    state: State<'_, Arc<AppState>>,
    diagnosis_id: String,
) -> Result<(), String> {
    state.mark_cancelled(&diagnosis_id);
    state.set_status(&diagnosis_id, "cancelled", None);
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let _ = db::update_diagnosis_session(
        &conn,
        &diagnosis_id,
        "cancelled",
        None,
        None,
        None,
        Some("用户已取消诊断"),
        true,
    );
    Ok(())
}

#[tauri::command]
pub fn get_diagnosis_status(
    state: State<'_, Arc<AppState>>,
    diagnosis_id: String,
) -> Result<DiagnosisStatusResponse, String> {
    let progress = state.get_progress(&diagnosis_id);
    if progress.status != "unknown" {
        return Ok(progress);
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    if let Some(session) = db::get_diagnosis_session(&conn, &diagnosis_id).map_err(|e| e.to_string())? {
        return Ok(DiagnosisStatusResponse {
            status: session.status,
            steps: vec![],
        });
    }
    Err("诊断不存在".to_string())
}

#[tauri::command]
pub fn get_diagnosis_result(
    state: State<'_, Arc<AppState>>,
    diagnosis_id: String,
) -> Result<DiagnosisResult, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_diagnosis_session(&conn, &diagnosis_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "诊断不存在".to_string())
}

#[tauri::command]
pub async fn diagnosis_chat_cmd(
    state: State<'_, Arc<AppState>>,
    diagnosis_id: String,
    message: String,
) -> Result<ChatResponse, String> {
    let settings = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::get_settings(&conn).map_err(|e| e.to_string())?
    };
    let reply = diagnosis_chat(state.inner(), &settings, &diagnosis_id, &message).await?;
    Ok(ChatResponse { reply })
}

#[tauri::command]
pub fn save_diagnosis_report(
    state: State<'_, Arc<AppState>>,
    diagnosis_id: String,
) -> Result<SaveReportResponse, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let session = db::get_diagnosis_session(&conn, &diagnosis_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "诊断不存在".to_string())?;
    let scenario_label = crate::scenarios::scenario_name(&session.scenario_id);
    let report_id = db::save_report_from_diagnosis(&conn, &session, scenario_label)
        .map_err(|e| e.to_string())?;
    Ok(SaveReportResponse { report_id })
}

#[tauri::command]
pub fn list_reports(
    state: State<'_, Arc<AppState>>,
    keyword: Option<String>,
) -> Result<Vec<ReportSummary>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_reports(&conn, keyword.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_report(state: State<'_, Arc<AppState>>, id: String) -> Result<ReportDetail, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_report(&conn, &id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "报告不存在".to_string())
}

#[tauri::command]
pub fn delete_report(state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_report(&conn, &id).map_err(|e| e.to_string())
}

fn validate_server(input: &ServerInput) -> Result<(), String> {
    if input.name.trim().is_empty() || input.host.trim().is_empty() || input.username.trim().is_empty() {
        return Err("名称、主机、用户名不能为空".to_string());
    }
    if input.port < 1 || input.port > 65535 {
        return Err("端口无效".to_string());
    }
    if input.auth_type.as_deref() == Some("key")
        && input.private_key.as_deref().map(str::trim).unwrap_or("").is_empty()
    {
        return Err("私钥认证模式下，私钥不能为空".to_string());
    }
    if let Some(bh) = input.bastion_host.as_deref().filter(|s| !s.trim().is_empty()) {
        let _ = bh;
        if input.bastion_username.as_deref().map(str::trim).unwrap_or("").is_empty() {
            return Err("配置跳板机时，跳板机用户名不能为空".to_string());
        }
        let bp = input.bastion_port.unwrap_or(22);
        if bp < 1 || bp > 65535 {
            return Err("跳板机端口无效".to_string());
        }
    }
    if !["sit", "uat", "prod"].contains(&input.env.as_str()) {
        return Err("环境必须是 sit/uat/prod".to_string());
    }
    Ok(())
}

fn truncate_msg(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max])
    }
}

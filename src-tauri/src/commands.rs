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
    auto_save_report: Option<bool>,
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
    run_analyze_diagnosis_async(
        Some(app),
        state.inner().clone(),
        diagnosis_id.clone(),
        auto_save_report.unwrap_or(true),
    );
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

#[derive(serde::Deserialize)]
pub struct BatchReportItemInput {
    pub server_name: String,
    pub host: String,
    pub env: String,
    pub label: String,
    pub status: String,
    pub health_status: Option<String>,
    pub risk_level: Option<String>,
    pub summary: Option<String>,
    pub markdown: Option<String>,
    pub error: Option<String>,
}

fn severity_rank(item: &BatchReportItemInput) -> u8 {
    if item.status == "failed" {
        return 1;
    }
    match item.health_status.as_deref() {
        Some("abnormal") => 0,
        Some("subhealthy") => 2,
        Some("healthy") => 4,
        _ => 3,
    }
}

fn health_cn(h: Option<&str>) -> &str {
    match h {
        Some("abnormal") => "异常",
        Some("subhealthy") => "亚健康",
        Some("healthy") => "健康",
        _ => "—",
    }
}

fn risk_cn(r: Option<&str>) -> &str {
    match r {
        Some("high") => "高风险",
        Some("medium") => "中风险",
        Some("low") => "低风险",
        _ => "—",
    }
}

fn extract_issue_excerpt(md: &str) -> String {
    let lines: Vec<&str> = md.lines().collect();
    let mut capture = false;
    let mut buf = Vec::new();
    for line in &lines {
        let t = line.trim();
        if t.starts_with("## ") || t.starts_with("# ") {
            if t.contains("异常") || t.contains("关注") || t.contains("建议") || t.contains("问题") {
                capture = true;
                continue;
            } else if capture {
                break;
            }
        }
        if capture && !t.is_empty() {
            buf.push(*line);
            if buf.len() >= 18 {
                break;
            }
        }
    }
    if buf.is_empty() {
        lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .take(8)
            .copied()
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        buf.join("\n")
    }
}

#[tauri::command]
pub fn save_batch_inspection_report(
    state: State<'_, Arc<AppState>>,
    title: Option<String>,
    mut items: Vec<BatchReportItemInput>,
) -> Result<SaveReportResponse, String> {
    if items.is_empty() {
        return Err("巡检结果为空，无法生成报告".to_string());
    }
    items.sort_by_key(severity_rank);

    let total = items.len();
    let abnormal = items.iter().filter(|i| i.health_status.as_deref() == Some("abnormal")).count();
    let subhealthy = items.iter().filter(|i| i.health_status.as_deref() == Some("subhealthy")).count();
    let healthy = items.iter().filter(|i| i.health_status.as_deref() == Some("healthy")).count();
    let failed = items.iter().filter(|i| i.status == "failed").count();

    let overall_health = if abnormal > 0 || failed > 0 {
        "abnormal"
    } else if subhealthy > 0 {
        "subhealthy"
    } else {
        "healthy"
    };
    let overall_risk = if abnormal > 0 || items.iter().any(|i| i.risk_level.as_deref() == Some("high")) {
        "high"
    } else if subhealthy > 0 || failed > 0 || items.iter().any(|i| i.risk_level.as_deref() == Some("medium")) {
        "medium"
    } else {
        "low"
    };

    let problem_names: Vec<String> = items
        .iter()
        .filter(|i| matches!(i.health_status.as_deref(), Some("abnormal" | "subhealthy")) || i.status == "failed")
        .take(3)
        .map(|i| i.server_name.clone())
        .collect();

    let summary = if problem_names.is_empty() {
        format!("本次共巡检 {total} 项，全部健康运行，未发现异常。")
    } else {
        format!(
            "共巡检 {total} 项：异常 {abnormal}、亚健康 {subhealthy}、失败 {failed}，重点关注 {}。",
            problem_names.join("、")
        )
    };

    let mut md = String::new();
    md.push_str(&format!("## 诊断概要\n\n{summary}\n\n"));
    md.push_str(&format!(
        "## 1. 巡检结果汇总（共 {total} 项：健康 {healthy} · 亚健康 {subhealthy} · 异常 {abnormal} · 失败 {failed}）\n\n"
    ));
    md.push_str("| 服务器 | 检查项 | 健康状态 | 风险等级 | 问题/结论摘要 |\n|---|---|---|---|---|\n");
    for it in &items {
        let note = it
            .error
            .as_deref()
            .or(it.summary.as_deref())
            .unwrap_or("—")
            .replace('|', " ")
            .replace('\n', " ");
        md.push_str(&format!(
            "| {} ({}) | {} | {} | {} | {} |\n",
            it.server_name,
            it.host,
            it.label,
            health_cn(it.health_status.as_deref()),
            risk_cn(it.risk_level.as_deref()),
            note
        ));
    }

    let issue_items: Vec<&BatchReportItemInput> = items
        .iter()
        .filter(|i| matches!(i.health_status.as_deref(), Some("abnormal" | "subhealthy")) || i.status == "failed")
        .collect();

    md.push_str("\n## 2. 重点异常与问题详情\n\n");
    if issue_items.is_empty() {
        md.push_str("本次巡检所有目标均处于健康状态，无异常需要处理。\n");
    } else {
        for it in issue_items {
            md.push_str(&format!(
                "### {} ({}) · {} [{}]\n\n",
                it.server_name,
                it.host,
                it.label,
                if it.status == "failed" {
                    "执行失败"
                } else {
                    health_cn(it.health_status.as_deref())
                }
            ));
            if let Some(err) = &it.error {
                md.push_str(&format!("> 执行异常：{err}\n\n"));
            } else if let Some(raw_md) = &it.markdown {
                md.push_str(&extract_issue_excerpt(raw_md));
                md.push_str("\n\n");
            }
        }
    }

    md.push_str(&format!(
        "\n## 3. 综合结论与风险等级\n\n综合健康结论：{} · 风险等级：{}\n",
        health_cn(Some(overall_health)),
        risk_cn(Some(overall_risk))
    ));

    let report_title = title.unwrap_or_else(|| format!("批量巡检总览 · {total} 项"));
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let report_id = db::save_batch_report(
        &conn,
        &report_title,
        &summary,
        Some(overall_risk),
        Some(overall_health),
        &md,
    )
    .map_err(|e| e.to_string())?;
    Ok(SaveReportResponse { report_id })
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

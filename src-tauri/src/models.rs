use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub ai_enabled: bool,
    pub ai_base_url: String,
    pub ai_api_key: String,
    pub ai_model: String,
    pub ai_timeout_ms: u64,
    pub ssh_default_port: u16,
    pub ssh_connect_timeout_sec: u64,
    pub evidence_max_step_bytes: usize,
    pub evidence_max_total_bytes: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ai_enabled: true,
            ai_base_url: String::new(),
            ai_api_key: String::new(),
            ai_model: "deepseek-chat".to_string(),
            ai_timeout_ms: 120_000,
            ssh_default_port: 22,
            ssh_connect_timeout_sec: 10,
            evidence_max_step_bytes: 8192,
            evidence_max_total_bytes: 32768,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: i64,
    pub username: String,
    pub password: String,
    pub auth_type: String,
    pub private_key: Option<String>,
    pub passphrase: Option<String>,
    pub bastion_host: Option<String>,
    pub bastion_port: Option<i64>,
    pub bastion_username: Option<String>,
    pub bastion_password: Option<String>,
    pub bastion_auth_type: Option<String>,
    pub bastion_private_key: Option<String>,
    pub bastion_passphrase: Option<String>,
    pub env: String,
    pub system_name: Option<String>,
    pub os_type: Option<String>,
    pub tags: Option<String>,
    pub remark: Option<String>,
    pub last_probe_status: Option<String>,
    pub last_probe_at: Option<String>,
    pub last_probe_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInput {
    pub name: String,
    pub host: String,
    pub port: i64,
    pub username: String,
    pub password: String,
    pub auth_type: Option<String>,
    pub private_key: Option<String>,
    pub passphrase: Option<String>,
    pub bastion_host: Option<String>,
    pub bastion_port: Option<i64>,
    pub bastion_username: Option<String>,
    pub bastion_password: Option<String>,
    pub bastion_auth_type: Option<String>,
    pub bastion_private_key: Option<String>,
    pub bastion_passphrase: Option<String>,
    pub env: String,
    pub system_name: Option<String>,
    pub os_type: Option<String>,
    pub tags: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub server_id: String,
    pub r#type: String,
    pub name: String,
    pub port: Option<i64>,
    pub config_json: Option<String>,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub last_probe_status: Option<String>,
    pub last_probe_at: Option<String>,
    pub last_probe_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceInput {
    pub server_id: String,
    pub r#type: String,
    pub name: String,
    pub port: Option<i64>,
    pub config_json: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub server_count: i64,
    pub resource_count: i64,
    pub middleware_count: i64,
    pub diagnosis_count_7d: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardAlert {
    pub id: String,
    pub severity: String,
    pub title: String,
    pub message: String,
    pub action_tab: String,
    pub action_label: String,
    pub server_id: Option<String>,
    pub resource_id: Option<String>,
    pub report_id: Option<String>,
    pub diagnosis_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosisActivity {
    pub id: String,
    pub scenario_id: String,
    pub scenario_name: String,
    pub server_id: String,
    pub server_name: String,
    pub status: String,
    pub is_health: bool,
    pub report_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardOverview {
    pub stats: DashboardStats,
    pub ai_configured: bool,
    pub alerts: Vec<DashboardAlert>,
    pub servers: Vec<ServerCard>,
    pub recent_reports: Vec<ReportSummary>,
    pub recent_activities: Vec<DiagnosisActivity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSummary {
    pub r#type: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerCard {
    pub id: String,
    pub name: String,
    pub host: String,
    pub env: String,
    pub system_name: Option<String>,
    pub os_type: Option<String>,
    pub resource_count: i64,
    pub resource_summary: Vec<ResourceSummary>,
    pub last_probe_status: Option<String>,
    pub last_probe_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub resource_types: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectStepInput {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub commands: Vec<String>,
    pub tail_lines: Option<usize>,
    pub tail_config_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioPlanResponse {
    pub scenario_id: String,
    pub name: String,
    pub category: String,
    pub markdown: String,
    pub steps: Vec<CollectStepInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepProgress {
    pub id: String,
    pub title: String,
    pub status: String,
    pub duration_ms: i64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosisStatusResponse {
    pub status: String,
    pub steps: Vec<StepProgress>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosisResult {
    pub id: String,
    pub server_id: String,
    pub resource_id: Option<String>,
    pub scenario_id: String,
    pub user_note: Option<String>,
    pub status: String,
    pub evidence_json: Option<String>,
    pub report_markdown: Option<String>,
    pub chat_history_json: Option<String>,
    pub error_message: Option<String>,
    pub created_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosisSummary {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub id: String,
    pub r#type: String,
    pub title: String,
    pub summary: Option<String>,
    pub scenario_id: Option<String>,
    pub risk_level: Option<String>,
    pub health_status: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportDetail {
    pub id: String,
    pub r#type: String,
    pub ref_id: String,
    pub title: String,
    pub summary: Option<String>,
    pub scenario_id: Option<String>,
    pub risk_level: Option<String>,
    pub health_status: Option<String>,
    pub markdown: String,
    pub evidence_json: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomScenario {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub plan_markdown: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomScenarioInput {
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub plan_markdown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OkMessage {
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeResult {
    pub ok: bool,
    pub message: String,
    pub os_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredResource {
    pub id: String,
    pub r#type: String,
    pub name: String,
    pub port: Option<i64>,
    pub pid: Option<i64>,
    pub detail: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceProbeResult {
    pub ok: bool,
    pub message: String,
    pub version: Option<String>,
    pub username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoverResourcesResponse {
    pub items: Vec<DiscoveredResource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartDiagnosisResponse {
    pub diagnosis_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveReportResponse {
    pub report_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub reply: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceStep {
    pub id: String,
    pub title: String,
    pub status: String,
    pub duration_ms: i64,
    pub output: Option<String>,
    pub error: Option<String>,
    pub truncated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceBundle {
    pub diagnosis_id: String,
    pub scenario_id: String,
    pub target: EvidenceTarget,
    pub collected_at: String,
    pub steps: Vec<EvidenceStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceTarget {
    pub server_name: String,
    pub host: String,
    pub env: String,
    pub resource_name: Option<String>,
    pub resource_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

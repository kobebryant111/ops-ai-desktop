export interface Settings {
  ai_enabled: boolean;
  ai_base_url: string;
  ai_api_key: string;
  ai_model: string;
  ai_timeout_ms: number;
  ssh_default_port: number;
  ssh_connect_timeout_sec: number;
  evidence_max_step_bytes: number;
  evidence_max_total_bytes: number;
}

export interface Server {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  password: string;
  auth_type: 'password' | 'key' | string;
  private_key?: string;
  passphrase?: string;
  bastion_host?: string;
  bastion_port?: number;
  bastion_username?: string;
  bastion_password?: string;
  bastion_auth_type?: 'password' | 'key' | string;
  bastion_private_key?: string;
  bastion_passphrase?: string;
  env: string;
  system_name?: string;
  os_type?: string;
  tags?: string;
  remark?: string;
  last_probe_status?: string;
  last_probe_at?: string;
  last_probe_message?: string;
  created_at: string;
  updated_at: string;
}

export interface ServerInput {
  name: string;
  host: string;
  port: number;
  username: string;
  password: string;
  auth_type?: 'password' | 'key' | string;
  private_key?: string;
  passphrase?: string;
  bastion_host?: string;
  bastion_port?: number;
  bastion_username?: string;
  bastion_password?: string;
  bastion_auth_type?: 'password' | 'key' | string;
  bastion_private_key?: string;
  bastion_passphrase?: string;
  env: string;
  system_name?: string;
  os_type?: string;
  tags?: string;
  remark?: string;
}

export interface Resource {
  id: string;
  server_id: string;
  type: string;
  name: string;
  port?: number;
  config_json?: string;
  remark?: string;
  last_probe_status?: string;
  last_probe_at?: string;
  last_probe_message?: string;
  created_at: string;
  updated_at: string;
}

export interface ResourceInput {
  server_id: string;
  type: string;
  name: string;
  port?: number;
  config_json?: string;
  remark?: string;
}

export interface DiscoveredResource {
  id: string;
  type: string;
  name: string;
  port?: number;
  pid?: number;
  detail?: string;
  version?: string;
}

export interface ResourceProbeResult {
  ok: boolean;
  message: string;
  version?: string;
  username?: string;
}

export interface ResourceConfig {
  host?: string;
  port?: number;
  database?: string;
  username?: string;
  password?: string;
  version?: string;
  /** Application log directory (newest log file is used for diagnosis). */
  log_path?: string;
  /** GC log directory (newest log file is used for diagnosis). */
  gc_log_path?: string;
}

export interface DashboardStats {
  server_count: number;
  resource_count: number;
  middleware_count: number;
  diagnosis_count_7d: number;
}

export interface DashboardAlert {
  id: string;
  severity: 'critical' | 'warning' | 'info' | string;
  title: string;
  message: string;
  action_tab: TabId | 'settings' | string;
  action_label: string;
  server_id?: string;
  resource_id?: string;
  report_id?: string;
  diagnosis_id?: string;
}

export interface DiagnosisActivity {
  id: string;
  scenario_id: string;
  scenario_name: string;
  server_id: string;
  server_name: string;
  status: string;
  is_health: boolean;
  report_id?: string;
  created_at: string;
}

export interface DashboardOverview {
  stats: DashboardStats;
  ai_configured: boolean;
  alerts: DashboardAlert[];
  servers: ServerCard[];
  recent_reports: ReportSummary[];
  recent_activities: DiagnosisActivity[];
}

export interface ServerCard {
  id: string;
  name: string;
  host: string;
  env: string;
  system_name?: string;
  os_type?: string;
  resource_count: number;
  resource_summary: { type: string; count: number }[];
  last_probe_status?: string;
  last_probe_at?: string;
}

export interface Scenario {
  id: string;
  name: string;
  description: string;
  category: string;
  resource_types: string[];
}

export interface CollectStepInput {
  id: string;
  title: string;
  kind: string;
  commands: string[];
  tail_lines?: number;
  tail_config_key?: string;
}

export interface ScenarioPlan {
  scenario_id: string;
  name: string;
  category: string;
  markdown: string;
  steps: CollectStepInput[];
}

export interface DiagnosisStatusResponse {
  status: string;
  steps: { id: string; title: string; status: string; duration_ms: number; error?: string }[];
}

export interface DiagnosisResult {
  id: string;
  server_id: string;
  resource_id?: string;
  scenario_id: string;
  user_note?: string;
  status: string;
  evidence_json?: string;
  report_markdown?: string;
  chat_history_json?: string;
  error_message?: string;
  created_at: string;
  finished_at?: string;
}

export interface ReportSummary {
  id: string;
  type: string;
  title: string;
  summary?: string;
  scenario_id?: string;
  risk_level?: 'high' | 'medium' | 'low' | string;
  health_status?: 'healthy' | 'subhealthy' | 'abnormal' | string;
  created_at: string;
}

export interface ReportDetail {
  id: string;
  type: string;
  ref_id: string;
  title: string;
  summary?: string;
  scenario_id?: string;
  risk_level?: 'high' | 'medium' | 'low' | string;
  health_status?: 'healthy' | 'subhealthy' | 'abnormal' | string;
  markdown: string;
  evidence_json?: string;
  created_at: string;
}

export interface CustomScenario {
  id: string;
  name: string;
  description: string;
  category: string;
  plan_markdown: string;
  created_at: string;
  updated_at: string;
}

export interface CustomScenarioInput {
  name: string;
  description?: string;
  category: string;
  plan_markdown: string;
}

export type TabId = 'dashboard' | 'servers' | 'resources' | 'diagnosis' | 'fault_analysis' | 'inspection' | 'reports' | 'settings';

export interface NavContext {
  serverId?: string;
  resourceId?: string;
  reportId?: string;
}

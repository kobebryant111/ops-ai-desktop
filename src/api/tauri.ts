import { invoke } from '@tauri-apps/api/core';
import type {
  DashboardOverview,
  DashboardStats,
  DiagnosisResult,
  DiagnosisStatusResponse,
  ReportDetail,
  ReportSummary,
  CustomScenario,
  CustomScenarioInput,
  DiscoveredResource,
  Resource,
  ResourceInput,
  ResourceProbeResult,
  Scenario,
  ScenarioPlan,
  Server,
  ServerCard,
  ServerInput,
  Settings,
} from '../types';

export const api = {
  getSettings: () => invoke<Settings>('get_settings'),
  saveSettings: (settings: Settings) => invoke<void>('save_settings', { settings }),
  testAiConnection: (settings?: Settings) =>
    invoke<{ ok: boolean; message: string }>('test_ai_connection', { settings: settings ?? null }),

  listServers: (env?: string, keyword?: string) =>
    invoke<Server[]>('list_servers', { env: env || null, keyword: keyword || null }),
  createServer: (input: ServerInput) => invoke<Server>('create_server', { input }),
  updateServer: (id: string, input: ServerInput) => invoke<Server>('update_server', { id, input }),
  deleteServer: (id: string) => invoke<void>('delete_server', { id }),
  testServerConnection: (id: string) => invoke<{ ok: boolean; message: string }>('test_server_connection', { id }),
  probeServerCredentials: (input: ServerInput) =>
    invoke<{ ok: boolean; message: string; os_type?: string }>('probe_server_credentials', { input }),

  listResources: (serverId?: string) =>
    invoke<Resource[]>('list_resources', { serverId: serverId || null }),
  createResource: (input: ResourceInput) => invoke<Resource>('create_resource', { input }),
  updateResource: (id: string, input: ResourceInput) => invoke<Resource>('update_resource', { id, input }),
  deleteResource: (id: string) => invoke<void>('delete_resource', { id }),
  discoverServerResources: (serverId: string) =>
    invoke<{ items: DiscoveredResource[] }>('discover_server_resources', { serverId }),
  probeResourceConfig: (serverId: string, input: ResourceInput, resourceId?: string) =>
    invoke<ResourceProbeResult>('probe_resource_config', {
      serverId,
      input,
      resourceId: resourceId || null,
    }),

  getDashboardStats: () => invoke<DashboardStats>('get_dashboard_stats'),
  getDashboardOverview: () => invoke<DashboardOverview>('get_dashboard_overview'),
  listServerCards: (env?: string, keyword?: string) =>
    invoke<ServerCard[]>('list_server_cards', { env: env || null, keyword: keyword || null }),
  listRecentDiagnosis: (limit = 5) => invoke<{ id: string; title: string; status: string; created_at: string }[]>('list_recent_diagnosis', { limit }),

  listScenarios: (category?: string, resourceType?: string) =>
    invoke<Scenario[]>('list_scenarios_cmd', {
      category: category || null,
      resourceType: resourceType || null,
    }),
  getScenarioPlan: (scenarioId: string) =>
    invoke<ScenarioPlan>('get_scenario_plan_cmd', { scenarioId }),
  listCustomScenarios: () => invoke<CustomScenario[]>('list_custom_scenarios'),
  saveCustomScenario: (input: CustomScenarioInput) =>
    invoke<CustomScenario>('save_custom_scenario', { input }),
  deleteCustomScenario: (id: string) => invoke<void>('delete_custom_scenario', { id }),
  collectDiagnosisEvidence: (params: {
    server_id: string;
    resource_id?: string;
    scenario_id: string;
    user_note?: string;
    plan_markdown?: string;
  }) => invoke<{ diagnosis_id: string }>('collect_diagnosis_evidence', { params }),
  analyzeDiagnosis: (diagnosisId: string, autoSaveReport = true) =>
    invoke<{ ok: boolean; message: string }>('analyze_diagnosis', { diagnosisId, autoSaveReport }),
  saveBatchInspectionReport: (
    items: {
      server_name: string;
      host: string;
      env: string;
      label: string;
      status: string;
      health_status?: string;
      risk_level?: string;
      summary?: string;
      markdown?: string;
      error?: string;
    }[],
    title?: string,
  ) => invoke<{ report_id: string }>('save_batch_inspection_report', { title: title || null, items }),
  startDiagnosis: (params: {
    server_id: string;
    resource_id?: string;
    scenario_id: string;
    user_note?: string;
    plan_markdown?: string;
  }) => invoke<{ diagnosis_id: string }>('start_diagnosis', { params }),
  cancelDiagnosis: (diagnosisId: string) => invoke<void>('cancel_diagnosis', { diagnosisId }),
  getDiagnosisStatus: (diagnosisId: string) =>
    invoke<DiagnosisStatusResponse>('get_diagnosis_status', { diagnosisId }),
  getDiagnosisResult: (diagnosisId: string) =>
    invoke<DiagnosisResult>('get_diagnosis_result', { diagnosisId }),
  diagnosisChat: (diagnosisId: string, message: string) =>
    invoke<{ reply: string }>('diagnosis_chat_cmd', { diagnosisId, message }),
  saveDiagnosisReport: (diagnosisId: string) =>
    invoke<{ report_id: string }>('save_diagnosis_report', { diagnosisId }),

  listReports: (keyword?: string) => invoke<ReportSummary[]>('list_reports', { keyword: keyword || null }),
  getReport: (id: string) => invoke<ReportDetail>('get_report', { id }),
  deleteReport: (id: string) => invoke<void>('delete_report', { id }),
};

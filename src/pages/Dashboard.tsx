import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from '../api/tauri';
import { Badge, envVariant, statusVariant } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card } from '../components/ui/Card';
import type { DashboardAlert, DashboardOverview, NavContext, TabId } from '../types';

interface Props {
  onNavigate: (tab: TabId | 'settings', ctx?: NavContext) => void;
}

const QUICK_ACTIONS = [
  {
    tab: 'diagnosis' as const,
    title: 'AI 健康诊断',
    desc: '全量只读检查，评估服务器与应用健康度',
    icon: '◉',
    accent: 'from-emerald-500/20 to-teal-500/10 text-emerald-600',
  },
  {
    tab: 'fault_analysis' as const,
    title: 'AI 故障分析',
    desc: '场景化采集证据，AI 定位根因并归档报告',
    icon: '✦',
    accent: 'from-amber-500/20 to-orange-500/10 text-amber-600',
  },
  {
    tab: 'reports' as const,
    title: '报告中心',
    desc: '查看 AI 概要、下载报告、继续追问',
    icon: '☰',
    accent: 'from-violet-500/20 to-purple-500/10 text-violet-600',
  },
];

function greeting() {
  const hour = new Date().getHours();
  if (hour < 12) return '早上好';
  if (hour < 18) return '下午好';
  return '晚上好';
}

function alertStyles(severity: string) {
  if (severity === 'critical') {
    return {
      ring: 'ring-danger/30',
      bg: 'bg-danger/5',
      border: 'border-danger/25',
      dot: 'bg-danger',
      badge: 'danger' as const,
    };
  }
  if (severity === 'warning') {
    return {
      ring: 'ring-warning/30',
      bg: 'bg-warning/5',
      border: 'border-warning/25',
      dot: 'bg-warning',
      badge: 'warning' as const,
    };
  }
  return {
    ring: 'ring-accent/25',
    bg: 'bg-accent/5',
    border: 'border-accent/20',
    dot: 'bg-accent',
    badge: 'info' as const,
  };
}

function activityStatusLabel(status: string) {
  const map: Record<string, string> = {
    success: '已完成',
    partial: '部分完成',
    failed: '失败',
    analyzing: '分析中',
    collecting: '采集中',
    evidence_ready: '待分析',
    pending: '排队中',
  };
  return map[status] || status;
}

function reportKindLabel(scenarioId?: string) {
  if (scenarioId?.startsWith('health_')) return '健康诊断';
  if (scenarioId) return '故障分析';
  return 'AI 报告';
}

function buildHeadline(overview: DashboardOverview) {
  const critical = overview.alerts.filter((a) => a.severity === 'critical').length;
  const warning = overview.alerts.filter((a) => a.severity === 'warning').length;
  if (overview.stats.server_count === 0) return '先纳管资产，再开启 AI 运维';
  if (critical > 0) return `发现 ${critical} 项需立即关注的风险`;
  if (warning > 0) return `有 ${warning} 项待处理，建议今日完成排查`;
  if (overview.recent_reports.length > 0) return '资产运行平稳，持续跟踪 AI 洞察';
  return '一切就绪，发起一次健康诊断建立基线';
}

function buildSubheadline(overview: DashboardOverview) {
  const top = overview.alerts[0];
  if (top && (top.severity === 'critical' || top.severity === 'warning')) {
    return top.message;
  }
  if (overview.stats.diagnosis_count_7d > 0) {
    return `近 7 日已完成 ${overview.stats.diagnosis_count_7d} 次 AI 诊断，报告已自动归档可追溯。`;
  }
  return 'SSH 白名单采集 · AI 根因分析 · 报告可追问，让运维决策有据可依。';
}

function navigateAlert(alert: DashboardAlert, onNavigate: Props['onNavigate']) {
  const ctx: NavContext = {
    serverId: alert.server_id,
    resourceId: alert.resource_id,
    reportId: alert.report_id,
  };
  if (alert.action_tab === 'settings') {
    onNavigate('settings');
    return;
  }
  onNavigate(alert.action_tab as TabId, ctx);
}

export function DashboardPage({ onNavigate }: Props) {
  const [overview, setOverview] = useState<DashboardOverview | null>(null);
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setOverview(await api.getDashboardOverview());
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load().catch(console.error);
  }, [load]);

  const onlineServers = useMemo(
    () => overview?.servers.filter((s) => s.last_probe_status === 'success').length ?? 0,
    [overview],
  );

  if (loading && !overview) {
    return (
      <div className="max-w-[1440px] mx-auto flex items-center justify-center py-32">
        <div className="flex items-center gap-3 text-text-secondary">
          <span className="w-5 h-5 border-2 border-accent border-t-transparent rounded-full animate-spin" />
          加载运维驾驶舱…
        </div>
      </div>
    );
  }

  if (!overview) return null;

  const headline = buildHeadline(overview);
  const subheadline = buildSubheadline(overview);
  const primaryServer = overview.servers[0];

  return (
    <div className="max-w-[1440px] mx-auto space-y-6 pb-10 dashboard-enter">
      {/* Hero */}
      <section className="hero-banner dashboard-hero relative overflow-hidden rounded-3xl px-8 py-8 md:px-10 md:py-10 text-white">
        <div className="hero-glow hero-glow-1" />
        <div className="hero-glow hero-glow-2" />
        <div className="dashboard-grid-overlay absolute inset-0 pointer-events-none" />

        <div className="relative z-10 grid lg:grid-cols-[1.2fr_0.8fr] gap-8 items-end">
          <div>
            <p className="text-sm font-medium text-white/70 m-0">{greeting()}，欢迎回来</p>
            <h2 className="text-3xl md:text-[2rem] font-bold mt-2 mb-0 tracking-tight leading-tight">{headline}</h2>
            <p className="text-sm md:text-base text-white/80 mt-3 mb-0 leading-relaxed max-w-2xl">{subheadline}</p>

            <div className="flex flex-wrap gap-3 mt-6">
              <Button
                variant="primary"
                className="!bg-white !text-accent hover:!bg-white/90 !shadow-lg !shadow-black/10"
                onClick={() => onNavigate('diagnosis', primaryServer ? { serverId: primaryServer.id } : undefined)}
              >
                一键健康诊断
              </Button>
              <Button
                variant="ghost"
                className="!text-white !bg-white/10 hover:!bg-white/20 border border-white/20"
                onClick={() => onNavigate('fault_analysis', primaryServer ? { serverId: primaryServer.id } : undefined)}
              >
                故障根因分析
              </Button>
              {overview.recent_reports[0] && (
                <Button
                  variant="ghost"
                  className="!text-white/90 !bg-transparent hover:!bg-white/10"
                  onClick={() => onNavigate('reports', { reportId: overview.recent_reports[0].id })}
                >
                  查看最新报告
                </Button>
              )}
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div className="dashboard-stat-pill rounded-2xl bg-white/10 backdrop-blur-md border border-white/15 px-4 py-3">
              <p className="text-[11px] text-white/65 m-0 uppercase tracking-wide">资产在线</p>
              <p className="text-2xl font-bold mt-1 mb-0 tabular-nums">
                {overview.servers.length ? `${onlineServers}/${overview.servers.length}` : '—'}
              </p>
              <p className="text-xs text-white/55 mt-1 mb-0">SSH 探测可达</p>
            </div>
            <div className="dashboard-stat-pill rounded-2xl bg-white/10 backdrop-blur-md border border-white/15 px-4 py-3">
              <p className="text-[11px] text-white/65 m-0 uppercase tracking-wide">待关注</p>
              <p className="text-2xl font-bold mt-1 mb-0 tabular-nums">
                {overview.alerts.filter((a) => a.severity !== 'info').length}
              </p>
              <p className="text-xs text-white/55 mt-1 mb-0">风险与异常项</p>
            </div>
            <div className="dashboard-stat-pill rounded-2xl bg-white/10 backdrop-blur-md border border-white/15 px-4 py-3 col-span-2">
              <p className="text-[11px] text-white/65 m-0 uppercase tracking-wide">AI 洞察</p>
              <p className="text-sm font-medium mt-1.5 mb-0 line-clamp-2 text-white/90 leading-relaxed">
                {overview.recent_reports[0]?.summary?.trim() || '完成诊断后，AI 摘要将出现在这里'}
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Alerts */}
      {overview.alerts.length > 0 && (
        <section className="space-y-3">
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-sm font-semibold text-text-primary m-0">需要你的关注</h3>
            <span className="text-xs text-text-muted">{overview.alerts.length} 项建议操作</span>
          </div>
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {overview.alerts.map((alert) => {
              const style = alertStyles(alert.severity);
              return (
                <article
                  key={alert.id}
                  className={`group rounded-2xl border ${style.border} ${style.bg} p-4 ring-1 ${style.ring} transition-all hover:shadow-card`}
                >
                  <div className="flex items-start gap-3">
                    <span className={`mt-1.5 w-2 h-2 rounded-full shrink-0 ${style.dot} ${alert.severity === 'critical' ? 'dashboard-pulse' : ''}`} />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2 flex-wrap">
                        <h4 className="text-sm font-semibold text-text-primary m-0">{alert.title}</h4>
                        <Badge variant={style.badge}>
                          {alert.severity === 'critical' ? '紧急' : alert.severity === 'warning' ? '提醒' : '引导'}
                        </Badge>
                      </div>
                      <p className="text-sm text-text-secondary mt-2 mb-0 line-clamp-3 leading-relaxed">{alert.message}</p>
                      <Button
                        size="sm"
                        variant="secondary"
                        className="mt-3"
                        onClick={() => navigateAlert(alert, onNavigate)}
                      >
                        {alert.action_label}
                      </Button>
                    </div>
                  </div>
                </article>
              );
            })}
          </div>
        </section>
      )}

      <div className="grid xl:grid-cols-5 gap-6">
        {/* Asset fleet */}
        <section className="xl:col-span-3 space-y-3">
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-sm font-semibold text-text-primary m-0">纳管资产</h3>
            <Button size="sm" variant="ghost" onClick={() => onNavigate('servers')}>管理服务器</Button>
          </div>

          {overview.servers.length === 0 ? (
            <Card className="py-12">
              <div className="text-center max-w-md mx-auto">
                <div className="w-14 h-14 rounded-2xl bg-accent/10 text-accent mx-auto flex items-center justify-center text-2xl mb-4">
                  ⬡
                </div>
                <h4 className="font-semibold m-0">三步开启智能运维</h4>
                <ol className="text-sm text-text-secondary mt-4 mb-0 space-y-2 text-left inline-block">
                  <li>1. 添加服务器 SSH 连接信息</li>
                  <li>2. 登记 Java 应用 / 中间件资源</li>
                  <li>3. 发起 AI 诊断，获取报告与概要</li>
                </ol>
                <Button variant="primary" className="mt-6" onClick={() => onNavigate('servers')}>
                  添加第一台服务器
                </Button>
              </div>
            </Card>
          ) : (
            <div className="grid gap-3 sm:grid-cols-2">
              {overview.servers.map((server) => {
                const online = server.last_probe_status === 'success';
                const unknown = !server.last_probe_status;
                return (
                  <article
                    key={server.id}
                    className="rounded-2xl border border-border bg-surface shadow-card p-5 hover:border-accent/30 hover:shadow-glow transition-all"
                  >
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0">
                        <div className="flex items-center gap-2 flex-wrap">
                          <span className={`w-2.5 h-2.5 rounded-full shrink-0 ${online ? 'bg-success' : unknown ? 'bg-text-muted' : 'bg-danger'}`} />
                          <h4 className="font-semibold text-text-primary m-0 truncate">{server.name}</h4>
                          <Badge variant={envVariant(server.env)}>{server.env.toUpperCase()}</Badge>
                        </div>
                        <p className="text-xs text-text-muted mt-1.5 mb-0 font-mono">{server.host}</p>
                      </div>
                      <span className="text-xs text-text-secondary shrink-0">
                        {server.resource_count} 个资源
                      </span>
                    </div>

                    {server.resource_summary.length > 0 && (
                      <div className="flex flex-wrap gap-1.5 mt-3">
                        {server.resource_summary.map((r) => (
                          <span
                            key={r.type}
                            className="text-[11px] px-2 py-0.5 rounded-md bg-surface-elevated text-text-secondary"
                          >
                            {r.type} ×{r.count}
                          </span>
                        ))}
                      </div>
                    )}

                    <div className="flex flex-wrap gap-2 mt-4 pt-4 border-t border-border/70">
                      <Button
                        size="sm"
                        variant="primary"
                        onClick={() => onNavigate('diagnosis', { serverId: server.id })}
                      >
                        健康诊断
                      </Button>
                      <Button
                        size="sm"
                        variant="secondary"
                        onClick={() => onNavigate('fault_analysis', { serverId: server.id })}
                      >
                        故障分析
                      </Button>
                    </div>
                  </article>
                );
              })}
            </div>
          )}
        </section>

        {/* Quick actions */}
        <section className="xl:col-span-2 space-y-3">
          <h3 className="text-sm font-semibold text-text-primary m-0">快捷入口</h3>
          <div className="space-y-3">
            {QUICK_ACTIONS.map((action) => (
              <button
                key={action.tab}
                type="button"
                onClick={() => onNavigate(action.tab, primaryServer ? { serverId: primaryServer.id } : undefined)}
                className="w-full text-left rounded-2xl border border-border bg-surface p-4 hover:border-accent/30 hover:shadow-card transition-all group"
              >
                <div className="flex items-start gap-3">
                  <div className={`w-11 h-11 rounded-xl bg-gradient-to-br ${action.accent} flex items-center justify-center text-lg shrink-0 group-hover:scale-105 transition-transform`}>
                    {action.icon}
                  </div>
                  <div>
                    <p className="font-semibold text-text-primary m-0 group-hover:text-accent transition-colors">{action.title}</p>
                    <p className="text-xs text-text-secondary mt-1 mb-0 leading-relaxed">{action.desc}</p>
                  </div>
                </div>
              </button>
            ))}
          </div>
        </section>
      </div>

      {/* AI insights + Activity */}
      <div className="grid lg:grid-cols-2 gap-6">
        <section className="space-y-3">
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-sm font-semibold text-text-primary m-0">AI 洞察摘要</h3>
            <Button size="sm" variant="ghost" onClick={() => onNavigate('reports')}>全部报告</Button>
          </div>

          {overview.recent_reports.length === 0 ? (
            <Card className="py-10 text-center">
              <p className="text-sm text-text-secondary m-0">暂无 AI 报告</p>
              <p className="text-xs text-text-muted mt-2 mb-0">完成一次诊断后，摘要将自动出现在这里</p>
            </Card>
          ) : (
            <div className="space-y-3">
              {overview.recent_reports.map((report) => (
                <button
                  key={report.id}
                  type="button"
                  onClick={() => onNavigate('reports', { reportId: report.id })}
                  className="w-full text-left rounded-2xl border border-border bg-surface p-4 hover:border-accent/30 hover:shadow-card transition-all group"
                >
                  <div className="flex items-center justify-between gap-2 mb-2">
                    <Badge variant={report.scenario_id?.startsWith('health_') ? 'success' : 'warning'}>
                      {reportKindLabel(report.scenario_id)}
                    </Badge>
                    <span className="text-[11px] text-text-muted">{report.created_at}</span>
                  </div>
                  <p className="font-medium text-sm text-text-primary m-0 group-hover:text-accent transition-colors line-clamp-1">
                    {report.title}
                  </p>
                  <p className="text-sm text-text-secondary mt-2 mb-0 line-clamp-3 leading-relaxed">
                    {report.summary?.trim() || '点击查看完整 AI 分析报告'}
                  </p>
                </button>
              ))}
            </div>
          )}
        </section>

        <section className="space-y-3">
          <h3 className="text-sm font-semibold text-text-primary m-0">最近 AI 活动</h3>
          <Card padding={false}>
            {overview.recent_activities.length === 0 ? (
              <div className="text-center py-10 px-6">
                <p className="text-sm text-text-secondary m-0">还没有诊断记录</p>
                <Button variant="primary" size="sm" className="mt-4" onClick={() => onNavigate('diagnosis')}>
                  开始第一次诊断
                </Button>
              </div>
            ) : (
              <ul className="divide-y divide-border">
                {overview.recent_activities.map((item) => (
                  <li key={item.id} className="px-5 py-3.5 hover:bg-surface-elevated/40 transition-colors">
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0">
                        <p className="text-sm font-medium text-text-primary m-0 truncate">
                          {item.scenario_name}
                          <span className="text-text-muted font-normal"> · {item.server_name}</span>
                        </p>
                        <p className="text-xs text-text-muted mt-1 mb-0">{item.created_at}</p>
                      </div>
                      <Badge variant={statusVariant(item.status)}>{activityStatusLabel(item.status)}</Badge>
                    </div>
                    {item.report_id && item.status !== 'failed' && (
                      <button
                        type="button"
                        className="text-xs text-accent mt-2 hover:underline"
                        onClick={() => onNavigate('reports', { reportId: item.report_id })}
                      >
                        查看报告 →
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            )}
          </Card>
        </section>
      </div>
    </div>
  );
}

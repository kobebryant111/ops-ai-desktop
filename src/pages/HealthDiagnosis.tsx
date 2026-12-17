import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from '../api/tauri';
import { MarkdownView } from '../components/MarkdownView';
import { PlanEditorModal } from '../components/diagnosis/PlanEditorModal';
import { ScenarioCardGrid } from '../components/diagnosis/ScenarioCardGrid';
import { CategoryIcon } from '../components/icons/DiagnosisIcons';
import { Badge, statusVariant } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card, PageHeader } from '../components/ui/Card';
import { Field, Input, Select } from '../components/ui/Input';
import { Modal } from '../components/ui/Modal';
import { getReportMarkdown, waitForStatus } from '../utils/diagnosisWorkflow';
import type { DiagnosisResult, NavContext, Resource, Server } from '../types';

interface Props {
  nav: NavContext;
}

type TargetCategory = 'server' | 'java' | 'mysql' | 'redis' | 'nginx';
type Phase = 'idle' | 'checking' | 'reporting' | 'done' | 'failed';

const CATEGORY_META: Record<TargetCategory, { label: string; hint: string; scenarioId: string; description: string }> = {
  server: {
    label: '服务器健康检查',
    hint: '主机 · CPU · 内存 · 磁盘 · 网络 · 服务',
    scenarioId: 'health_server',
    description: '全面评估 Linux 主机运行状态与资源使用',
  },
  java: {
    label: 'Java 应用健康检查',
    hint: '进程 · 端口 · JVM · GC · 线程 · 日志',
    scenarioId: 'health_java',
    description: '评估 Java 进程、JVM 与应用日志健康度',
  },
  mysql: {
    label: 'MySQL 健康检查',
    hint: '进程 · 连接数 · InnoDB · 慢查询 · 日志',
    scenarioId: 'health_mysql',
    description: '评估 MySQL 连接、锁与错误日志状态',
  },
  redis: {
    label: 'Redis 健康检查',
    hint: '内存 · 命中率 · 持久化 · 慢日志',
    scenarioId: 'health_redis',
    description: '评估 Redis 内存碎片、客户端与慢日志',
  },
  nginx: {
    label: 'Nginx 健康检查',
    hint: 'Worker · 端口 · 配置语法 · 错误日志',
    scenarioId: 'health_nginx',
    description: '评估 Nginx 进程、配置与 5xx 异常状态',
  },
};

function statusLabel(status: string, phase: Phase) {
  if (phase === 'reporting') return 'AI 生成报告中';
  const map: Record<string, string> = {
    pending: '准备中',
    connecting: '连接服务器',
    collecting: '健康检查中',
    evidence_ready: '检查完成',
    analyzing: 'AI 生成报告中',
    success: '完成',
    partial: '部分完成',
    failed: '失败',
  };
  return map[status] || status;
}

export function HealthDiagnosisPage({ nav }: Props) {
  const [servers, setServers] = useState<Server[]>([]);
  const [resources, setResources] = useState<Resource[]>([]);
  const [category, setCategory] = useState<TargetCategory>('server');
  const [serverId, setServerId] = useState(nav.serverId || '');
  const [resourceId, setResourceId] = useState(nav.resourceId || '');
  const [userNote, setUserNote] = useState('');
  const [planMarkdown, setPlanMarkdown] = useState('');
  const [planDirty, setPlanDirty] = useState(false);
  const [planEditing, setPlanEditing] = useState(false);
  const [planModalOpen, setPlanModalOpen] = useState(false);
  const [checkCount, setCheckCount] = useState(0);
  const [status, setStatus] = useState('');
  const [phase, setPhase] = useState<Phase>('idle');
  const [steps, setSteps] = useState<{ id: string; title: string; status: string; error?: string }[]>([]);
  const [result, setResult] = useState<DiagnosisResult | null>(null);
  const [reportModalOpen, setReportModalOpen] = useState(false);
  const [msg, setMsg] = useState('');
  const [msgOk, setMsgOk] = useState(true);
  const [busy, setBusy] = useState(false);
  const [activeDiagnosisId, setActiveDiagnosisId] = useState('');
  const [streamingMarkdown, setStreamingMarkdown] = useState('');

  const scenarioId = CATEGORY_META[category].scenarioId;
  const typedResources = useMemo(
    () => (category === 'server' ? [] : resources.filter((r) => r.type === category)),
    [resources, category],
  );
  const reportMarkdown = useMemo(() => getReportMarkdown(result), [result]);
  const selectedServer = servers.find((s) => s.id === serverId);

  const typeCards = useMemo(() => (
    (Object.keys(CATEGORY_META) as TargetCategory[]).map((cat) => ({
      id: cat,
      title: CATEGORY_META[cat].label,
      description: CATEGORY_META[cat].description,
      meta: cat === category ? `${checkCount} 项检查` : CATEGORY_META[cat].hint,
    }))
  ), [category, checkCount]);

  const flash = (text: string, ok: boolean) => {
    setMsg(text);
    setMsgOk(ok);
  };

  useEffect(() => {
    api.listServers().then(setServers).catch(console.error);
  }, []);

  useEffect(() => {
    if (nav.serverId) setServerId(nav.serverId);
    if (nav.resourceId) {
      setResourceId(nav.resourceId);
      setCategory('java');
    }
  }, [nav]);

  useEffect(() => {
    if (!serverId) {
      setResources([]);
      return;
    }
    api.listResources(serverId).then(setResources).catch(console.error);
  }, [serverId]);

  useEffect(() => {
    if (category !== 'server' && resourceId && !typedResources.some((r) => r.id === resourceId)) {
      setResourceId(typedResources[0]?.id || '');
    }
    if (category === 'server') setResourceId('');
  }, [category, typedResources, resourceId]);

  const loadPlan = useCallback(async (id: string) => {
    const plan = await api.getScenarioPlan(id);
    setPlanMarkdown(plan.markdown);
    setCheckCount(plan.steps.length);
    setPlanDirty(false);
    setPlanEditing(false);
  }, []);

  useEffect(() => {
    loadPlan(scenarioId).catch(console.error);
  }, [scenarioId, loadPlan]);

  useEffect(() => {
    if (reportMarkdown) setReportModalOpen(true);
  }, [reportMarkdown]);

  const resetSession = () => {
    setStatus('');
    setPhase('idle');
    setSteps([]);
    setResult(null);
    setReportModalOpen(false);
    setBusy(false);
    flash('', true);
  };

  const selectCategory = (cat: TargetCategory) => {
    if (cat !== category) resetSession();
    setCategory(cat);
  };

  const openPlanForCategory = (cat: TargetCategory) => {
    selectCategory(cat);
    setPlanModalOpen(true);
  };

  const onStatusTick = (st: string, s: typeof steps) => {
    setStatus(st);
    setSteps(s);
  };

  const runFullDiagnosis = async () => {
    if (!serverId) {
      flash('请选择服务器', false);
      return;
    }
    if (category !== 'server' && !resourceId) {
      flash(`请选择 ${CATEGORY_META[category].label.replace('健康检查', '')} 资源`, false);
      return;
    }

    resetSession();
    setBusy(true);
    setPhase('checking');
    let currentId = '';

    try {
      const settings = await api.getSettings();
      if (settings.ai_enabled && (!settings.ai_base_url || !settings.ai_api_key)) {
        flash('请先在「设置」中配置 AI API 地址和 Key', false);
        setPhase('failed');
        setBusy(false);
        return;
      }

      const { diagnosis_id } = await api.collectDiagnosisEvidence({
        server_id: serverId,
        resource_id: category !== 'server' ? resourceId : undefined,
        scenario_id: scenarioId,
        user_note: userNote || undefined,
        plan_markdown: planDirty ? planMarkdown : undefined,
      });
      currentId = diagnosis_id;
      setActiveDiagnosisId(diagnosis_id);
      setStatus('pending');

      await waitForStatus(diagnosis_id, ['evidence_ready'], onStatusTick);

      setPhase('reporting');
      setStreamingMarkdown('');
      flash('检查完成，正在生成 AI 健康报告…', true);
      await api.analyzeDiagnosis(diagnosis_id);
      setStatus('analyzing');

      await waitForStatus(diagnosis_id, ['success', 'partial'], onStatusTick, (text) => {
        setStreamingMarkdown(text);
      });

      const res = await api.getDiagnosisResult(diagnosis_id);
      const markdown = getReportMarkdown(res);
      if (!markdown) throw new Error('AI 报告为空，请检查 AI 配置后重试');

      setResult(res);
      setPhase('done');
      flash('健康诊断报告已生成，并已保存到「报告」页', true);
    } catch (e) {
      flash(String(e), false);
      setPhase('failed');
      if (currentId) {
        try {
          setResult(await api.getDiagnosisResult(currentId));
        } catch {
          /* ignore */
        }
      }
    } finally {
      setBusy(false);
      setActiveDiagnosisId('');
      setStreamingMarkdown('');
    }
  };

  const cancelCurrent = async () => {
    if (!activeDiagnosisId) return;
    await api.cancelDiagnosis(activeDiagnosisId).catch(console.error);
  };

  const saveReport = async () => {
    if (!result) return;
    const { report_id } = await api.saveDiagnosisReport(result.id);
    flash(`报告已保存 (${report_id.slice(0, 8)}…)`, true);
  };

  const busyLabel =
    phase === 'reporting' || status === 'analyzing' ? 'AI 报告生成中…' :
    phase === 'checking' ? '健康检查中…' :
    reportMarkdown ? '重新诊断' : '开始 AI 诊断';

  const canStart = !busy && !!serverId && (category === 'server' || !!resourceId);

  return (
    <div className="max-w-[1200px] mx-auto space-y-6 pb-10">
      <PageHeader
        title="AI 诊断"
        subtitle="选择诊断类型与目标，一键完成健康检查并生成报告"
      />

      {msg && (
        <p className={`text-sm rounded-xl px-4 py-2.5 ${msgOk ? 'text-success bg-success/10' : 'text-danger bg-danger/10'}`}>
          {msg}
        </p>
      )}

      {busy && (
        <div className="rounded-xl border border-accent/30 bg-accent/5 px-4 py-3 flex items-center gap-3">
          <span className="inline-block w-4 h-4 border-2 border-accent border-t-transparent rounded-full animate-spin" />
          <span className="text-sm">{statusLabel(status, phase)}</span>
          {busy && streamingMarkdown && (
        <Card title="AI 报告生成中（实时输出）">
          <div className="max-h-[360px] overflow-y-auto pr-2">
            <MarkdownView content={streamingMarkdown} />
          </div>
        </Card>
      )}

      {steps.length > 0 && (
            <span className="text-xs text-text-muted ml-auto">
              {steps.filter((s) => s.status === 'success').length}/{steps.length} 项
            </span>
          )}
          {activeDiagnosisId && (
            <Button size="sm" variant="ghost" onClick={cancelCurrent} className={steps.length > 0 ? '' : 'ml-auto'}>
              停止
            </Button>
          )}
        </div>
      )}

      <Card
        title="诊断对象"
        headerAction={(
          <Button variant="primary" disabled={!canStart} onClick={runFullDiagnosis}>
            {busy && <span className="inline-block w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />}
            {busyLabel}
          </Button>
        )}
      >
        <div className={`grid gap-3 ${category !== 'server' ? 'sm:grid-cols-3' : 'sm:grid-cols-2'}`}>
          <Field label="服务器">
            <Select value={serverId} disabled={busy} onChange={(e) => { setServerId(e.target.value); setResourceId(''); resetSession(); }}>
              <option value="">请选择</option>
              {servers.map((s) => <option key={s.id} value={s.id}>{s.name} · {s.host}</option>)}
            </Select>
          </Field>
          {category !== 'server' && (
            <Field label={`${category.toUpperCase()} 资源`}>
              <Select value={resourceId} disabled={busy} onChange={(e) => { setResourceId(e.target.value); resetSession(); }}>
                <option value="">请选择</option>
                {typedResources.map((r) => <option key={r.id} value={r.id}>{r.name}{r.port ? ` :${r.port}` : ''}</option>)}
              </Select>
            </Field>
          )}
          <Input
            value={userNote}
            disabled={busy}
            onChange={(e) => setUserNote(e.target.value)}
            placeholder="备注（可选）"
          />
        </div>
        {selectedServer && (
          <p className="text-xs text-text-secondary mt-2 mb-0">
            环境 <Badge variant="info">{selectedServer.env}</Badge>
          </p>
        )}
      </Card>

      <section className="space-y-3">
        <ScenarioCardGrid
          sectionTitle="诊断类型"
          sectionHint="点击选择类型"
          items={typeCards}
          selectedId={category}
          onSelect={(id) => openPlanForCategory(id as TargetCategory)}
          disabled={busy}
          renderIcon={(id) => <CategoryIcon category={id as TargetCategory} size={16} />}
        />
        <p className="text-xs text-text-muted m-0">
          {checkCount} 项检查
          {planDirty && ' · 计划已修改'}
          {' · '}
          <button type="button" className="text-accent hover:underline disabled:opacity-50" disabled={busy} onClick={() => setPlanModalOpen(true)}>
            查看检查项
          </button>
        </p>
      </section>

      {steps.length > 0 && busy && (
        <Card title="检查进度" subtitle={statusLabel(status, phase)} padding={false}>
          <ul className="divide-y divide-border">
            {steps.map((s) => (
              <li key={s.id} className="flex items-center gap-3 text-sm px-5 py-3">
                <Badge variant={statusVariant(s.status === 'success' ? 'success' : s.status === 'failed' ? 'failed' : undefined)}>
                  {s.status === 'success' ? '正常' : s.status === 'failed' ? '失败' : '…'}
                </Badge>
                <span className="font-medium">{s.title}</span>
                {s.error && <span className="text-danger text-xs truncate">{s.error}</span>}
              </li>
            ))}
          </ul>
        </Card>
      )}

      <PlanEditorModal
        open={planModalOpen}
        onClose={() => { setPlanModalOpen(false); setPlanEditing(false); }}
        title={CATEGORY_META[category].label}
        subtitle={`${checkCount} 项健康检查 · ${CATEGORY_META[category].hint}`}
        markdown={planMarkdown}
        editing={planEditing}
        onEditingChange={setPlanEditing}
        onChange={(md) => { setPlanMarkdown(md); setPlanDirty(true); }}
        onRestore={() => loadPlan(scenarioId)}
        dirty={planDirty}
        disabled={busy}
      />

      <Modal
        open={reportModalOpen && !!reportMarkdown}
        onClose={() => setReportModalOpen(false)}
        title="健康诊断报告"
        subtitle={`${checkCount} 项检查结果 · 已自动归档到「报告」页`}
        size="xl"
        footer={reportMarkdown && (
          <div className="flex flex-wrap gap-2 justify-end">
            <Button size="sm" variant="primary" onClick={saveReport}>保存报告</Button>
            <Button size="sm" variant="secondary" onClick={() => navigator.clipboard.writeText(reportMarkdown)}>复制</Button>
            <Button size="sm" variant="ghost" onClick={() => setReportModalOpen(false)}>关闭</Button>
          </div>
        )}
      >
        {reportMarkdown && <MarkdownView content={reportMarkdown} />}
      </Modal>
    </div>
  );
}

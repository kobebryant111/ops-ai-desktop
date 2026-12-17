import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from '../api/tauri';
import { MarkdownView } from '../components/MarkdownView';
import { PlanEditorModal } from '../components/diagnosis/PlanEditorModal';
import { ScenarioCardGrid } from '../components/diagnosis/ScenarioCardGrid';
import { ScenarioIcon } from '../components/icons/DiagnosisIcons';
import { Badge, statusVariant } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card, PageHeader } from '../components/ui/Card';
import { Field, Input, SegmentSelect, Select } from '../components/ui/Input';
import { Modal } from '../components/ui/Modal';
import { getReportMarkdown, waitForStatus } from '../utils/diagnosisWorkflow';
import type { CustomScenario, DiagnosisResult, NavContext, Resource, Scenario, Server } from '../types';

interface Props {
  nav: NavContext;
}

type DiagnosisCategory = 'server' | 'java' | 'mysql' | 'redis' | 'nginx';
type Phase = 'idle' | 'collecting' | 'analyzing' | 'done' | 'failed';

const CATEGORY_META: Record<DiagnosisCategory, { label: string; hint: string }> = {
  server: { label: '服务器故障', hint: 'CPU / 内存 / 磁盘 / 负载 / 网络' },
  java: { label: 'Java 故障', hint: 'JVM / GC / 线程 / 日志 / OOM' },
  mysql: { label: 'MySQL', hint: '慢查询 / 锁等待 / 连接数' },
  redis: { label: 'Redis', hint: '内存碎片 / 慢日志 / 阻塞' },
  nginx: { label: 'Nginx', hint: 'Worker / 连接 / 5xx 日志' },
};

function statusLabel(status: string, phase: Phase) {
  if (phase === 'analyzing' || status === 'analyzing') return 'AI 分析中';
  const map: Record<string, string> = {
    pending: '准备中',
    connecting: '连接主机',
    collecting: '采集证据中',
    evidence_ready: '采集完成',
    analyzing: 'AI 分析中',
    success: '完成',
    partial: '部分完成',
    failed: '失败',
  };
  return map[status] || status;
}

export function FaultAnalysisPage({ nav }: Props) {
  const [servers, setServers] = useState<Server[]>([]);
  const [resources, setResources] = useState<Resource[]>([]);
  const [scenarios, setScenarios] = useState<Scenario[]>([]);
  const [customScenarios, setCustomScenarios] = useState<CustomScenario[]>([]);
  const [category, setCategory] = useState<DiagnosisCategory>('server');
  const [serverId, setServerId] = useState(nav.serverId || '');
  const [resourceId, setResourceId] = useState(nav.resourceId || '');
  const [scenarioId, setScenarioId] = useState('host_overview');
  const [userNote, setUserNote] = useState('');
  const [planMarkdown, setPlanMarkdown] = useState('');
  const [planDirty, setPlanDirty] = useState(false);
  const [planEditing, setPlanEditing] = useState(false);
  const [planModalOpen, setPlanModalOpen] = useState(false);
  const [stepCount, setStepCount] = useState(0);
  const [status, setStatus] = useState('');
  const [phase, setPhase] = useState<Phase>('idle');
  const [steps, setSteps] = useState<{ id: string; title: string; status: string; error?: string }[]>([]);
  const [result, setResult] = useState<DiagnosisResult | null>(null);
  const [reportModalOpen, setReportModalOpen] = useState(false);
  const [chatInput, setChatInput] = useState('');
  const [chatLog, setChatLog] = useState<{ role: string; content: string }[]>([]);
  const [msg, setMsg] = useState('');
  const [msgOk, setMsgOk] = useState(true);
  const [busy, setBusy] = useState(false);
  const [activeDiagnosisId, setActiveDiagnosisId] = useState('');
  const [streamingMarkdown, setStreamingMarkdown] = useState('');

  const typedResources = useMemo(
    () => (category === 'server' ? [] : resources.filter((r) => r.type === category)),
    [resources, category],
  );
  const reportMarkdown = useMemo(() => getReportMarkdown(result), [result]);
  const activeScenario = scenarios.find((s) => s.id === scenarioId);
  const selectedServer = servers.find((s) => s.id === serverId);
  const selectedResource = resources.find((r) => r.id === resourceId);

  const scenarioCards = useMemo(() => {
    const builtIn = scenarios.map((s) => ({
      id: s.id,
      title: s.name,
      description: s.description,
      meta: s.id === scenarioId ? `${stepCount} 项采集` : undefined,
    }));
    const custom = customScenarios
      .filter((c) => c.category === category)
      .map((c) => ({
        id: c.id,
        title: `★ ${c.name}`,
        description: c.description || '自定义保存的采集模板',
        meta: c.id === scenarioId ? `${stepCount} 项采集` : '自定义模板',
      }));
    return [...builtIn, ...custom];
  }, [scenarios, customScenarios, category, scenarioId, stepCount]);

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

  const loadScenarios = useCallback(async () => {
    const [list, customList] = await Promise.all([
      api.listScenarios(category),
      api.listCustomScenarios(),
    ]);
    setScenarios(list);
    setCustomScenarios(customList);
    const allIds = [...list.map((s) => s.id), ...customList.map((c) => c.id)];
    if (list.length && !allIds.includes(scenarioId)) {
      setScenarioId(list[0].id);
    }
  }, [category, scenarioId]);

  useEffect(() => {
    loadScenarios().catch(console.error);
  }, [loadScenarios]);

  const loadPlan = useCallback(async (id: string) => {
    const custom = customScenarios.find((c) => c.id === id);
    if (custom) {
      setPlanMarkdown(custom.plan_markdown);
      setStepCount((custom.plan_markdown.match(/^### /gm) || []).length || 1);
      setPlanDirty(true);
      setPlanEditing(false);
      return;
    }
    const plan = await api.getScenarioPlan(id);
    setPlanMarkdown(plan.markdown);
    setStepCount(plan.steps.length);
    setPlanDirty(false);
    setPlanEditing(false);
  }, [customScenarios]);

  useEffect(() => {
    if (scenarioId) loadPlan(scenarioId).catch(console.error);
  }, [scenarioId, loadPlan]);

  useEffect(() => {
    if (reportMarkdown) setReportModalOpen(true);
  }, [reportMarkdown]);

  const resetSession = () => {
    setStatus('');
    setPhase('idle');
    setSteps([]);
    setResult(null);
    setChatLog([]);
    setReportModalOpen(false);
    setBusy(false);
    flash('', true);
  };

  const changeCategory = (cat: DiagnosisCategory) => {
    if (cat !== category) resetSession();
    setCategory(cat);
  };

  const selectScenario = async (id: string) => {
    if (id === scenarioId) return;
    resetSession();
    setScenarioId(id);
    await loadPlan(id);
  };

  const onStatusTick = (st: string, s: typeof steps) => {
    setStatus(st);
    setSteps(s);
  };

  const runFullAnalysis = async () => {
    if (!serverId) {
      flash('请选择服务器', false);
      return;
    }
    if (category !== 'server' && !resourceId) {
      flash(`请选择 ${CATEGORY_META[category].label} 资源`, false);
      return;
    }

    resetSession();
    setBusy(true);
    setPhase('collecting');
    let currentId = '';

    try {
      const settings = await api.getSettings();
      if (settings.ai_enabled && (!settings.ai_base_url || !settings.ai_api_key)) {
        flash('请先在「设置」中配置 AI API 地址和 Key', false);
        setPhase('failed');
        setBusy(false);
        return;
      }

      const isCustomTpl = scenarioId.startsWith('tpl_');
      const { diagnosis_id } = await api.collectDiagnosisEvidence({
        server_id: serverId,
        resource_id: category !== 'server' ? resourceId : undefined,
        scenario_id: isCustomTpl ? 'custom' : scenarioId,
        user_note: userNote || undefined,
        plan_markdown: (planDirty || isCustomTpl) ? planMarkdown : undefined,
      });
      currentId = diagnosis_id;
      setActiveDiagnosisId(diagnosis_id);
      setStatus('pending');

      await waitForStatus(diagnosis_id, ['evidence_ready'], onStatusTick);

      setPhase('analyzing');
      setStreamingMarkdown('');
      flash('证据采集完成，正在 AI 分析…', true);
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
      flash('故障分析报告已生成，并已保存到「报告」页', true);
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

  const sendChat = async () => {
    if (!result || !chatInput.trim()) return;
    const { reply } = await api.diagnosisChat(result.id, chatInput);
    setChatLog((l) => [...l, { role: 'user', content: chatInput }, { role: 'assistant', content: reply }]);
    setChatInput('');
  };

  const saveAsTemplate = async () => {
    const name = window.prompt('请输入自定义场景模板名称：');
    if (!name?.trim()) return;
    try {
      const created = await api.saveCustomScenario({
        name: name.trim(),
        description: `基于「${activeScenario?.name || '自定义'}」保存`,
        category,
        plan_markdown: planMarkdown,
      });
      await loadScenarios();
      setScenarioId(created.id);
      flash(`已保存模板「${created.name}」`, true);
    } catch (e) {
      flash(String(e), false);
    }
  };

  const busyLabel =
    phase === 'analyzing' || status === 'analyzing' ? 'AI 分析中…' :
    phase === 'collecting' ? '采集证据中…' :
    reportMarkdown ? '重新分析' : '开始 AI 故障分析';

  const canStart = !busy && !!serverId && (category === 'server' || !!resourceId);

  return (
    <div className="max-w-[1200px] mx-auto space-y-6 pb-10">
      <PageHeader
        title="AI 故障分析"
        subtitle="选择故障场景与目标，一键采集证据并生成根因分析报告"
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
        <Card title="AI 故障分析中（实时输出）">
          <div className="max-h-[360px] overflow-y-auto pr-2">
            <MarkdownView content={streamingMarkdown} />
          </div>
        </Card>
      )}

      {steps.length > 0 && (
            <span className="text-xs text-text-muted ml-auto">
              {steps.filter((s) => s.status === 'success').length}/{steps.length} 步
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
        title="分析目标"
        headerAction={(
          <Button variant="primary" disabled={!canStart || !scenarioId} onClick={runFullAnalysis}>
            {busy && <span className="inline-block w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />}
            {busyLabel}
          </Button>
        )}
      >
        <div className="space-y-3">
          <Field label="故障类型">
            <SegmentSelect
              value={category}
              onChange={(v) => changeCategory(v)}
              options={(Object.keys(CATEGORY_META) as DiagnosisCategory[]).map((cat) => ({
                value: cat,
                label: CATEGORY_META[cat].label,
              }))}
            />
          </Field>
          <div className={`grid gap-3 ${category !== 'server' ? 'sm:grid-cols-3' : 'sm:grid-cols-2'}`}>
            <Field label="服务器">
              <Select
                value={serverId}
                disabled={busy}
                onChange={(e) => { setServerId(e.target.value); setResourceId(''); resetSession(); }}
              >
                <option value="">请选择</option>
                {servers.map((s) => (
                  <option key={s.id} value={s.id}>{s.name} · {s.host}</option>
                ))}
              </Select>
            </Field>
            {category !== 'server' && (
              <Field label={`${category.toUpperCase()} 资源`}>
                <Select
                  value={resourceId}
                  disabled={busy}
                  onChange={(e) => { setResourceId(e.target.value); resetSession(); }}
                >
                  <option value="">请选择</option>
                  {typedResources.map((r) => (
                    <option key={r.id} value={r.id}>{r.name}{r.port ? ` :${r.port}` : ''}</option>
                  ))}
                </Select>
              </Field>
            )}
            <Input
              value={userNote}
              disabled={busy}
              onChange={(e) => setUserNote(e.target.value)}
              placeholder="补充说明（可选）"
            />
          </div>
          {selectedServer && (
            <p className="text-xs text-text-secondary m-0">
              环境 <Badge variant="info">{selectedServer.env}</Badge>
              {selectedResource && <> · 应用 {selectedResource.name}</>}
            </p>
          )}
        </div>
      </Card>

      <section className="space-y-3">
        <ScenarioCardGrid
          sectionTitle="故障场景"
          sectionHint={`${CATEGORY_META[category].hint} · 点击选择`}
          items={scenarioCards}
          selectedId={scenarioId}
          onSelect={selectScenario}
          disabled={busy}
          renderIcon={(id, active) => <ScenarioIcon id={id} active={active} size={16} />}
        />
        <p className="text-xs text-text-muted m-0">
          {activeScenario?.name || '请选择场景'}
          {' · '}{stepCount} 项采集
          {planDirty && ' · 计划已修改'}
          {' · '}
          <button type="button" className="text-accent hover:underline disabled:opacity-50" disabled={busy || !scenarioId} onClick={() => setPlanModalOpen(true)}>
            查看采集计划
          </button>
          {' · '}
          <button type="button" className="text-accent hover:underline disabled:opacity-50" disabled={busy || !planMarkdown} onClick={saveAsTemplate}>
            另存为模板
          </button>
          {scenarioId.startsWith('tpl_') && (
            <>
              {' · '}
              <button
                type="button"
                className="text-danger hover:underline disabled:opacity-50"
                disabled={busy}
                onClick={async () => {
                  if (!confirm('确定删除该自定义模板？')) return;
                  await api.deleteCustomScenario(scenarioId);
                  await loadScenarios();
                }}
              >
                删除模板
              </button>
            </>
          )}
        </p>
      </section>

      {steps.length > 0 && busy && (
        <Card title="执行进度" subtitle={statusLabel(status, phase)} padding={false}>
          <ul className="divide-y divide-border">
            {steps.map((s) => (
              <li key={s.id} className="flex items-center gap-3 text-sm px-5 py-3">
                <Badge variant={statusVariant(s.status === 'success' ? 'success' : s.status === 'failed' ? 'failed' : undefined)}>
                  {s.status === 'success' ? '完成' : s.status === 'failed' ? '失败' : '…'}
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
        title={activeScenario?.name || '采集计划'}
        subtitle={`${stepCount} 项证据采集 · ${activeScenario?.description || ''}`}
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
        title="AI 故障分析报告"
        subtitle={`${activeScenario?.name} · 已自动归档 · 可继续追问`}
        size="xl"
        footer={reportMarkdown && (
          <div className="flex flex-wrap gap-2 justify-end">
            <Button size="sm" variant="primary" onClick={saveReport}>保存报告</Button>
            <Button size="sm" variant="secondary" onClick={() => navigator.clipboard.writeText(reportMarkdown)}>复制</Button>
            <Button size="sm" variant="ghost" onClick={() => setReportModalOpen(false)}>关闭</Button>
          </div>
        )}
      >
        {reportMarkdown && (
          <div className="space-y-5">
            <MarkdownView content={reportMarkdown} />
            <div className="rounded-xl border border-border bg-surface-elevated/40 p-4">
              <p className="text-sm font-medium m-0 mb-3">继续追问</p>
              {chatLog.length > 0 && (
                <div className="space-y-2 mb-3 max-h-40 overflow-auto">
                  {chatLog.map((c, i) => (
                    <div key={i} className={`text-sm p-2.5 rounded-lg ${c.role === 'user' ? 'bg-accent/10' : 'bg-surface'}`}>
                      <strong className="text-xs text-text-muted">{c.role === 'user' ? '你' : 'AI'} </strong>
                      {c.content}
                    </div>
                  ))}
                </div>
              )}
              <div className="flex gap-2">
                <Input
                  className="flex-1"
                  value={chatInput}
                  onChange={(e) => setChatInput(e.target.value)}
                  placeholder="例如：最可能的根因是什么？"
                  onKeyDown={(e) => e.key === 'Enter' && sendChat()}
                />
                <Button variant="primary" size="sm" onClick={sendChat}>发送</Button>
              </div>
            </div>
          </div>
        )}
      </Modal>
    </div>
  );
}

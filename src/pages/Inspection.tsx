import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api } from '../api/tauri';
import { MarkdownView } from '../components/MarkdownView';
import { Badge, envVariant } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card, PageHeader } from '../components/ui/Card';
import { Select } from '../components/ui/Input';
import { Modal } from '../components/ui/Modal';
import { getReportMarkdown, waitForStatus } from '../utils/diagnosisWorkflow';
import { downloadTextFile } from '../utils/download';
import type { Resource, Server } from '../types';

interface InspectionItem {
  key: string;
  server: Server;
  resource?: Resource;
  scenarioId: string;
  label: string;
  status: 'queued' | 'collecting' | 'analyzing' | 'done' | 'failed' | 'cancelled';
  diagnosisId?: string;
  healthStatus?: 'healthy' | 'subhealthy' | 'abnormal' | 'unknown';
  riskLevel?: 'high' | 'medium' | 'low' | 'unknown';
  summary?: string;
  markdown?: string;
  error?: string;
}

function parseHealthAndRisk(md: string): {
  healthStatus: InspectionItem['healthStatus'];
  riskLevel: InspectionItem['riskLevel'];
  summary: string;
} {
  let healthStatus: InspectionItem['healthStatus'] = 'unknown';
  if (md.includes('综合健康结论：异常') || md.includes('异常')) healthStatus = 'abnormal';
  if (md.includes('亚健康')) healthStatus = 'subhealthy';
  else if (md.includes('综合健康结论：健康') || md.includes('整体健康')) healthStatus = 'healthy';

  let riskLevel: InspectionItem['riskLevel'] = 'unknown';
  if (md.includes('高风险') || /风险等级[：:\s]*高/.test(md)) riskLevel = 'high';
  else if (md.includes('中风险') || /风险等级[：:\s]*中/.test(md)) riskLevel = 'medium';
  else if (md.includes('低风险') || /风险等级[：:\s]*低/.test(md)) riskLevel = 'low';

  const lines = md
    .split('\n')
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith('#') && !l.startsWith('>') && !l.startsWith('|'));
  const summary = (lines[0] || '已完成巡检').replace(/\*\*/g, '').slice(0, 90);
  return { healthStatus, riskLevel, summary };
}

function healthBadge(h?: InspectionItem['healthStatus']) {
  if (h === 'healthy') return <Badge variant="success">健康</Badge>;
  if (h === 'subhealthy') return <Badge variant="warning">亚健康</Badge>;
  if (h === 'abnormal') return <Badge variant="danger">异常</Badge>;
  return <Badge variant="neutral">—</Badge>;
}

function riskBadge(r?: InspectionItem['riskLevel']) {
  if (r === 'high') return <Badge variant="danger">高风险</Badge>;
  if (r === 'medium') return <Badge variant="warning">中风险</Badge>;
  if (r === 'low') return <Badge variant="success">低风险</Badge>;
  return <Badge variant="neutral">—</Badge>;
}

function itemStatusText(s: InspectionItem['status']) {
  const map: Record<InspectionItem['status'], string> = {
    queued: '排队中',
    collecting: '采集中',
    analyzing: 'AI 分析中',
    done: '已完成',
    failed: '失败',
    cancelled: '已取消',
  };
  return map[s];
}

export function InspectionPage({ active = true }: { active?: boolean }) {
  const [servers, setServers] = useState<Server[]>([]);
  const [resourcesByServer, setResourcesByServer] = useState<Record<string, Resource[]>>({});
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [includeResources, setIncludeResources] = useState(false);
  const [concurrency, setConcurrency] = useState(3);
  const [running, setRunning] = useState(false);
  const [items, setItems] = useState<InspectionItem[]>([]);
  const [previewItem, setPreviewItem] = useState<InspectionItem | null>(null);
  const [batchMsg, setBatchMsg] = useState('');
  const cancelRef = useRef(false);
  const initializedRef = useRef(false);

  const load = useCallback(async () => {
    const [srvList, resList] = await Promise.all([api.listServers(), api.listResources()]);
    setServers(srvList);
    const grouped: Record<string, Resource[]> = {};
    for (const r of resList) {
      if (!grouped[r.server_id]) grouped[r.server_id] = [];
      grouped[r.server_id].push(r);
    }
    setResourcesByServer(grouped);
    if (!initializedRef.current) {
      initializedRef.current = true;
      setSelectedIds(srvList.map((s) => s.id));
    }
  }, []);

  useEffect(() => {
    if (active) {
      load().catch(console.error);
    }
  }, [active, load]);

  const systemGroups = useMemo(() => {
    const map = new Map<string, string[]>();
    for (const s of servers) {
      const key = s.system_name?.trim() || '未分组';
      const arr = map.get(key) || [];
      arr.push(s.id);
      map.set(key, arr);
    }
    return Array.from(map.entries()).map(([name, serverIds]) => ({ name, serverIds }));
  }, [servers]);

  const toggleServer = (id: string) => {
    setSelectedIds((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  const toggleSystemGroup = (serverIds: string[]) => {
    const allSelected = serverIds.every((id) => selectedIds.includes(id));
    if (allSelected) {
      setSelectedIds((prev) => prev.filter((id) => !serverIds.includes(id)));
    } else {
      setSelectedIds((prev) => Array.from(new Set([...prev, ...serverIds])));
    }
  };

  const updateItem = (key: string, patch: Partial<InspectionItem>) => {
    setItems((prev) => prev.map((it) => (it.key === key ? { ...it, ...patch } : it)));
  };

  const startBatch = async () => {
    const chosen = servers.filter((s) => selectedIds.includes(s.id));
    if (!chosen.length) return;

    const queue: InspectionItem[] = [];
    for (const s of chosen) {
      queue.push({
        key: `srv_${s.id}`,
        server: s,
        scenarioId: 'health_server',
        label: '主机健康检查',
        status: 'queued',
      });
      if (includeResources) {
        const res = resourcesByServer[s.id] || [];
        for (const r of res) {
          const supported = ['java', 'mysql', 'redis', 'nginx'].includes(r.type);
          if (!supported) continue;
          queue.push({
            key: `res_${r.id}`,
            server: s,
            resource: r,
            scenarioId: `health_${r.type}`,
            label: `${r.type.toUpperCase()} · ${r.name}`,
            status: 'queued',
          });
        }
      }
    }

    cancelRef.current = false;
    setBatchMsg('');
    setItems(queue);
    setRunning(true);

    const completedMap = new Map<string, InspectionItem>();
    let cursor = 0;
    const worker = async () => {
      while (!cancelRef.current) {
        const idx = cursor++;
        if (idx >= queue.length) break;
        const item = queue[idx];
        try {
          updateItem(item.key, { status: 'collecting' });
          const { diagnosis_id } = await api.collectDiagnosisEvidence({
            server_id: item.server.id,
            resource_id: item.resource?.id,
            scenario_id: item.scenarioId,
          });
          updateItem(item.key, { diagnosisId: diagnosis_id });
          await waitForStatus(diagnosis_id, ['evidence_ready'], () => {});
          if (cancelRef.current) {
            await api.cancelDiagnosis(diagnosis_id).catch(() => {});
            updateItem(item.key, { status: 'cancelled' });
            break;
          }
          updateItem(item.key, { status: 'analyzing' });
          await api.analyzeDiagnosis(diagnosis_id, false);
          await waitForStatus(diagnosis_id, ['success', 'partial'], () => {});
          const res = await api.getDiagnosisResult(diagnosis_id);
          const md = getReportMarkdown(res);
          const parsed = parseHealthAndRisk(md);
          const doneItem: InspectionItem = {
            ...item,
            diagnosisId: diagnosis_id,
            status: 'done',
            markdown: md,
            ...parsed,
          };
          completedMap.set(item.key, doneItem);
          updateItem(item.key, {
            status: 'done',
            markdown: md,
            ...parsed,
          });
        } catch (e) {
          const finalStatus = cancelRef.current ? 'cancelled' : 'failed';
          const failedItem: InspectionItem = {
            ...item,
            status: finalStatus,
            error: String(e),
          };
          completedMap.set(item.key, failedItem);
          updateItem(item.key, {
            status: finalStatus,
            error: String(e),
          });
        }
      }
    };

    const workerCount = Math.min(concurrency, queue.length);
    await Promise.all(Array.from({ length: workerCount }, () => worker()));
    setRunning(false);

    if (!cancelRef.current && completedMap.size > 0) {
      try {
        const payload = queue.map((q) => {
          const done = completedMap.get(q.key) || q;
          return {
            server_name: done.server.name,
            host: done.server.host,
            env: done.server.env,
            label: done.label,
            status: done.status,
            health_status: done.healthStatus === 'unknown' ? undefined : done.healthStatus,
            risk_level: done.riskLevel === 'unknown' ? undefined : done.riskLevel,
            summary: done.summary,
            markdown: done.markdown,
            error: done.error,
          };
        });
        const chosenSystems = Array.from(
          new Set(chosen.map((s) => s.system_name?.trim()).filter(Boolean) as string[]),
        );
        const batchTitle =
          chosenSystems.length === 1
            ? `批量巡检总览 · ${chosenSystems[0]} (${payload.length} 项)`
            : undefined;
        await api.saveBatchInspectionReport(payload, batchTitle);
        setBatchMsg('已自动生成 1 份批量巡检总报告（已按异常优先排序，可在「报告」页查看）');
      } catch (e) {
        setBatchMsg(`汇总报告保存失败: ${String(e)}`);
      }
    }
  };

  const stopBatch = async () => {
    cancelRef.current = true;
    for (const it of items) {
      if (it.diagnosisId && (it.status === 'collecting' || it.status === 'analyzing')) {
        await api.cancelDiagnosis(it.diagnosisId).catch(() => {});
      }
    }
  };

  const summaryStats = useMemo(() => {
    const done = items.filter((i) => i.status === 'done');
    return {
      total: items.length,
      done: done.length,
      healthy: done.filter((i) => i.healthStatus === 'healthy').length,
      subhealthy: done.filter((i) => i.healthStatus === 'subhealthy').length,
      abnormal: done.filter((i) => i.healthStatus === 'abnormal').length,
      failed: items.filter((i) => i.status === 'failed').length,
    };
  }, [items]);

  const exportSummary = () => {
    if (!items.length) return;
    const rows = items.map(
      (i) =>
        `| ${i.server.name} (${i.server.host}) | ${i.label} | ${itemStatusText(i.status)} | ${i.healthStatus || '-'} | ${i.riskLevel || '-'} | ${(i.summary || i.error || '').replace(/\|/g, ' ')} |`,
    );
    const md = [
      `# 批量巡检汇总报告`,
      `生成时间：${new Date().toLocaleString()}`,
      `总计：${summaryStats.total} 项 · 健康 ${summaryStats.healthy} · 亚健康 ${summaryStats.subhealthy} · 异常 ${summaryStats.abnormal} · 失败 ${summaryStats.failed}`,
      '',
      '| 服务器 | 检查项 | 执行状态 | 健康结论 | 风险等级 | 概要 |',
      '|---|---|---|---|---|---|',
      ...rows,
    ].join('\n');
    downloadTextFile(`batch-inspection-${new Date().toISOString().slice(0, 10)}.md`, md);
  };

  return (
    <div className="max-w-[1200px] mx-auto space-y-6 pb-10">
      <PageHeader
        title="批量巡检"
        subtitle="多服务器并发健康体检，自动生成巡检红黑榜与汇总报告"
        action={
          items.length > 0 && !running ? (
            <Button variant="secondary" onClick={exportSummary}>
              导出汇总报告 (.md)
            </Button>
          ) : undefined
        }
      />

      {batchMsg && (
        <p className="text-sm rounded-xl px-4 py-2.5 text-success bg-success/10 m-0">{batchMsg}</p>
      )}

      <Card
        title="巡检范围与并发设置"
        headerAction={
          running ? (
            <Button variant="danger" onClick={stopBatch}>停止巡检</Button>
          ) : (
            <Button variant="primary" disabled={selectedIds.length === 0} onClick={startBatch}>
              开始批量巡检 ({selectedIds.length} 台)
            </Button>
          )
        }
      >
        <div className="space-y-4">
          <div className="flex flex-wrap items-center gap-3">
            <Button size="sm" variant="ghost" disabled={running} onClick={() => setSelectedIds(servers.map((s) => s.id))}>
              全选
            </Button>
            <Button
              size="sm"
              variant="ghost"
              disabled={running}
              onClick={() => setSelectedIds(servers.filter((s) => s.env === 'prod').map((s) => s.id))}
            >
              仅选 PROD
            </Button>
            <Button size="sm" variant="ghost" disabled={running} onClick={() => setSelectedIds([])}>
              清空
            </Button>
            <label className="flex items-center gap-2 text-xs text-text-secondary ml-2 cursor-pointer">
              <input
                type="checkbox"
                checked={includeResources}
                disabled={running}
                onChange={(e) => setIncludeResources(e.target.checked)}
              />
              同时巡检已纳管应用/中间件 (Java/MySQL/Redis/Nginx)
            </label>
            <div className="flex items-center gap-2 ml-auto">
              <span className="text-xs text-text-secondary">并发数</span>
              <Select
                className="w-24"
                value={concurrency}
                disabled={running}
                onChange={(e) => setConcurrency(Number(e.target.value))}
              >
                <option value={1}>1</option>
                <option value={2}>2</option>
                <option value={3}>3</option>
                <option value={5}>5</option>
              </Select>
            </div>
          </div>

          {systemGroups.length > 0 && (
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-xs text-text-muted">按系统勾选：</span>
              {systemGroups.map((g) => {
                const selectedCount = g.serverIds.filter((id) => selectedIds.includes(id)).length;
                const allIn = selectedCount === g.serverIds.length && g.serverIds.length > 0;
                return (
                  <button
                    key={g.name}
                    type="button"
                    disabled={running}
                    onClick={() => toggleSystemGroup(g.serverIds)}
                    className={`px-2.5 py-1 rounded-lg text-xs border transition-colors disabled:opacity-50 ${
                      allIn
                        ? 'border-accent bg-accent/10 text-accent font-medium'
                        : selectedCount > 0
                        ? 'border-accent/40 bg-accent/5 text-text-primary'
                        : 'border-border bg-surface-elevated text-text-secondary hover:text-text-primary'
                    }`}
                  >
                    {g.name} ({selectedCount}/{g.serverIds.length})
                  </button>
                );
              })}
            </div>
          )}

          {servers.length === 0 ? (
            <p className="text-sm text-text-muted">暂无服务器，请先在「服务器管理」中添加。</p>
          ) : (
            <div className="grid sm:grid-cols-2 lg:grid-cols-3 gap-2.5">
              {servers.map((s) => {
                const checked = selectedIds.includes(s.id);
                const resCount = (resourcesByServer[s.id] || []).length;
                return (
                  <label
                    key={s.id}
                    className={`flex items-center gap-3 p-3 rounded-xl border cursor-pointer transition-colors ${
                      checked ? 'border-accent bg-accent/5' : 'border-border hover:bg-surface-elevated'
                    }`}
                  >
                    <input
                      type="checkbox"
                      checked={checked}
                      disabled={running}
                      onChange={() => toggleServer(s.id)}
                    />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-1.5 flex-wrap">
                        <span className="text-sm font-medium truncate">{s.name}</span>
                        <Badge variant={envVariant(s.env)}>{s.env.toUpperCase()}</Badge>
                        {s.system_name && <Badge variant="neutral">{s.system_name}</Badge>}
                      </div>
                      <p className="text-xs text-text-muted font-mono truncate m-0">
                        {s.host} · {resCount} 个资源
                      </p>
                    </div>
                  </label>
                );
              })}
            </div>
          )}
        </div>
      </Card>

      {items.length > 0 && (
        <Card
          title="巡检结果矩阵"
          subtitle={`已完成 ${summaryStats.done}/${summaryStats.total} · 健康 ${summaryStats.healthy} · 亚健康 ${summaryStats.subhealthy} · 异常 ${summaryStats.abnormal} · 失败 ${summaryStats.failed}`}
          padding={false}
        >
          <div className="overflow-x-auto">
            <table className="data-table">
              <thead>
                <tr>
                  <th>服务器</th>
                  <th>检查项</th>
                  <th>执行状态</th>
                  <th>健康结论</th>
                  <th>风险等级</th>
                  <th>概要</th>
                  <th>操作</th>
                </tr>
              </thead>
              <tbody>
                {items.map((it) => (
                  <tr key={it.key}>
                    <td className="font-medium text-sm">
                      {it.server.name}
                      <div className="text-xs text-text-muted font-mono">{it.server.host}</div>
                    </td>
                    <td className="text-sm">{it.label}</td>
                    <td>
                      <Badge
                        variant={
                          it.status === 'done'
                            ? 'success'
                            : it.status === 'failed'
                            ? 'danger'
                            : it.status === 'cancelled'
                            ? 'neutral'
                            : 'info'
                        }
                      >
                        {itemStatusText(it.status)}
                      </Badge>
                    </td>
                    <td>{healthBadge(it.healthStatus)}</td>
                    <td>{riskBadge(it.riskLevel)}</td>
                    <td className="text-xs text-text-secondary max-w-xs truncate">
                      {it.error ? <span className="text-danger">{it.error}</span> : it.summary || '—'}
                    </td>
                    <td>
                      {it.markdown && (
                        <button
                          type="button"
                          className="text-accent text-xs font-medium hover:underline"
                          onClick={() => setPreviewItem(it)}
                        >
                          查看报告
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      )}

      <Modal
        open={!!previewItem}
        onClose={() => setPreviewItem(null)}
        title={previewItem ? `${previewItem.server.name} · ${previewItem.label}` : ''}
        size="xl"
        footer={
          previewItem?.diagnosisId && (
            <div className="flex justify-end gap-2">
              <Button
                size="sm"
                variant="secondary"
                onClick={async () => {
                  if (!previewItem?.diagnosisId) return;
                  await api.saveDiagnosisReport(previewItem.diagnosisId);
                  setBatchMsg(`已将「${previewItem.server.name}」另存为独立报告`);
                }}
              >
                另存为独立报告
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setPreviewItem(null)}>
                关闭
              </Button>
            </div>
          )
        }
      >
        {previewItem?.markdown && <MarkdownView content={previewItem.markdown} />}
      </Modal>
    </div>
  );
}

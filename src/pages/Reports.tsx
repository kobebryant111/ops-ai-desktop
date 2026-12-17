import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from '../api/tauri';
import { MarkdownView } from '../components/MarkdownView';
import { Badge } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card, PageHeader } from '../components/ui/Card';
import { Input, Select } from '../components/ui/Input';
import { Modal } from '../components/ui/Modal';
import { downloadTextFile, exportReportHtml, exportReportWord, safeFilename } from '../utils/download';
import type { ReportDetail, ReportSummary } from '../types';

function riskBadge(risk?: string) {
  if (risk === 'high') return <Badge variant="danger">高风险</Badge>;
  if (risk === 'medium') return <Badge variant="warning">中风险</Badge>;
  if (risk === 'low') return <Badge variant="success">低风险</Badge>;
  return null;
}

function healthBadge(health?: string) {
  if (health === 'abnormal') return <Badge variant="danger">异常</Badge>;
  if (health === 'subhealthy') return <Badge variant="warning">亚健康</Badge>;
  if (health === 'healthy') return <Badge variant="success">健康</Badge>;
  return null;
}

function isHealthReport(scenarioId?: string, title?: string) {
  if (scenarioId?.startsWith('health_')) return true;
  return !!title?.includes('健康检查');
}

function isFaultReport(scenarioId?: string, title?: string) {
  if (scenarioId && !scenarioId.startsWith('health_')) return true;
  return !!title?.includes('故障');
}

function reportKind(scenarioId?: string, title?: string, type?: string) {
  if (type === 'batch_inspection') {
    return { label: '批量巡检', variant: 'info' as const };
  }
  if (isHealthReport(scenarioId, title)) {
    return { label: '健康诊断', variant: 'success' as const };
  }
  if (isFaultReport(scenarioId, title)) {
    return { label: '故障分析', variant: 'warning' as const };
  }
  return { label: '诊断报告', variant: 'info' as const };
}

function cardSummary(summary?: string) {
  const text = summary?.trim();
  if (!text || text.startsWith('#') || text.includes('|---|') || text.includes('| 项目 |')) {
    return '暂无概要，点击查看完整报告';
  }
  return text;
}

function ReportIcon() {
  return (
    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" aria-hidden>
      <path
        d="M7 3h7l5 5v13a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Z"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinejoin="round"
      />
      <path d="M14 3v5h5M8 12h8M8 16h8" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
    </svg>
  );
}

export function ReportsPage({ initialReportId }: { initialReportId?: string }) {
  const [reports, setReports] = useState<ReportSummary[]>([]);
  const [keyword, setKeyword] = useState('');
  const [typeFilter, setTypeFilter] = useState<'all' | 'health' | 'fault'>('all');
  const [riskFilter, setRiskFilter] = useState<'all' | 'high' | 'medium' | 'low'>('all');
  const [compareMode, setCompareMode] = useState(false);
  const [compareIds, setCompareIds] = useState<string[]>([]);
  const [comparePair, setComparePair] = useState<[ReportDetail, ReportDetail] | null>(null);
  const [selected, setSelected] = useState<ReportDetail | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const [loadingId, setLoadingId] = useState<string | null>(null);

  const load = useCallback(async () => {
    setReports(await api.listReports(keyword || undefined));
  }, [keyword]);

  useEffect(() => {
    load().catch(console.error);
  }, [load]);

  const open = async (id: string) => {
    if (compareMode) {
      setCompareIds((prev) => {
        if (prev.includes(id)) return prev.filter((x) => x !== id);
        if (prev.length >= 2) return [prev[1], id];
        return [...prev, id];
      });
      return;
    }
    setLoadingId(id);
    try {
      const detail = await api.getReport(id);
      setSelected(detail);
      setModalOpen(true);
    } finally {
      setLoadingId(null);
    }
  };

  const runCompare = async () => {
    if (compareIds.length !== 2) return;
    const [a, b] = await Promise.all([api.getReport(compareIds[0]), api.getReport(compareIds[1])]);
    setComparePair([a, b]);
  };

  useEffect(() => {
    if (initialReportId) {
      open(initialReportId).catch(console.error);
    }
  }, [initialReportId]);

  const closeModal = () => {
    setModalOpen(false);
    setSelected(null);
  };

  const remove = async (id: string) => {
    if (!confirm('删除该报告？删除后不可恢复。')) return;
    await api.deleteReport(id);
    closeModal();
    await load();
  };

  const handleDownload = (report: ReportDetail) => {
    downloadTextFile(safeFilename(report.title, report.created_at), report.markdown);
  };

  const handleCopy = async (content: string) => {
    await navigator.clipboard.writeText(content);
  };

  const filteredReports = useMemo(() => {
    return reports.filter((r) => {
      if (typeFilter === 'health' && !isHealthReport(r.scenario_id, r.title)) return false;
      if (typeFilter === 'fault' && !isFaultReport(r.scenario_id, r.title)) return false;
      if (riskFilter !== 'all' && r.risk_level !== riskFilter) return false;
      return true;
    });
  }, [reports, typeFilter, riskFilter]);

  const stats = useMemo(() => ({
    total: reports.length,
    health: reports.filter((r) => isHealthReport(r.scenario_id, r.title)).length,
    fault: reports.filter((r) => isFaultReport(r.scenario_id, r.title)).length,
  }), [reports]);

  return (
    <div className="max-w-[1400px] mx-auto space-y-6 pb-8">
      <PageHeader
        title="报告归档"
        subtitle="AI 诊断与故障分析报告，支持多维筛选、对比与多格式导出"
        action={(
          <div className="flex flex-wrap gap-2 w-full sm:w-auto">
            <Input
              className="w-full sm:w-52"
              placeholder="搜索报告标题…"
              value={keyword}
              onChange={(e) => setKeyword(e.target.value)}
              onKeyDown={(e) => { if (e.key === 'Enter') load(); }}
            />
            <Select className="w-28" value={typeFilter} onChange={(e) => setTypeFilter(e.target.value as typeof typeFilter)}>
              <option value="all">全部类型</option>
              <option value="health">健康诊断</option>
              <option value="fault">故障分析</option>
            </Select>
            <Select className="w-28" value={riskFilter} onChange={(e) => setRiskFilter(e.target.value as typeof riskFilter)}>
              <option value="all">全部风险</option>
              <option value="high">高风险</option>
              <option value="medium">中风险</option>
              <option value="low">低风险</option>
            </Select>
            <Button variant="primary" size="sm" onClick={load}>查询</Button>
            <Button
              variant={compareMode ? 'secondary' : 'ghost'}
              size="sm"
              onClick={() => { setCompareMode(!compareMode); setCompareIds([]); }}
            >
              {compareMode ? '退出对比' : '历史对比'}
            </Button>
          </div>
        )}
      />

      {compareMode && (
        <div className="rounded-xl border border-accent/30 bg-accent/5 px-4 py-3 flex items-center justify-between gap-3">
          <span className="text-sm text-text-primary">
            已选择 <strong className="text-accent">{compareIds.length}/2</strong> 份报告进行对比
          </span>
          <Button size="sm" variant="primary" disabled={compareIds.length !== 2} onClick={runCompare}>
            开始对比
          </Button>
        </div>
      )}

      <div className="flex flex-wrap gap-3">
        <Card className="flex-1 min-w-[140px]" padding={false}>
          <div className="p-4">
            <p className="text-xs text-text-secondary m-0">全部报告</p>
            <p className="text-2xl font-bold text-text-primary mt-1 mb-0">{stats.total}</p>
          </div>
        </Card>
        <Card className="flex-1 min-w-[140px]" padding={false}>
          <div className="p-4">
            <p className="text-xs text-text-secondary m-0">健康诊断</p>
            <p className="text-2xl font-bold text-success mt-1 mb-0">{stats.health}</p>
          </div>
        </Card>
        <Card className="flex-1 min-w-[140px]" padding={false}>
          <div className="p-4">
            <p className="text-xs text-text-secondary m-0">故障分析</p>
            <p className="text-2xl font-bold text-warning mt-1 mb-0">{stats.fault}</p>
          </div>
        </Card>
      </div>

      {filteredReports.length === 0 ? (
        <Card className="py-16">
          <div className="text-center max-w-md mx-auto">
            <div className="w-14 h-14 rounded-2xl bg-surface-elevated text-accent mx-auto flex items-center justify-center mb-4">
              <ReportIcon />
            </div>
            <h3 className="font-semibold text-text-primary m-0">暂无报告</h3>
            <p className="text-sm text-text-secondary mt-2 mb-0">
              完成「AI 诊断」或「AI 故障分析」后，报告会自动归档到这里。
            </p>
          </div>
        </Card>
      ) : (
        <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-4">
          {filteredReports.map((r) => {
            const kind = reportKind(r.scenario_id, r.title, r.type);
            const loading = loadingId === r.id;
            const isPicked = compareIds.includes(r.id);
            return (
              <button
                key={r.id}
                type="button"
                disabled={loading}
                onClick={() => open(r.id)}
                className={`group text-left bg-surface rounded-2xl border shadow-card hover:border-accent/35 hover:shadow-glow transition-all duration-200 overflow-hidden disabled:opacity-60 ${
                  isPicked ? 'border-accent ring-2 ring-accent/30' : 'border-border'
                }`}
              >
                <div className="px-5 pt-5 pb-4 border-b border-border/70 bg-gradient-to-br from-accent/5 to-transparent">
                  <div className="flex items-start justify-between gap-2">
                    <div className="w-10 h-10 rounded-xl bg-accent/10 text-accent flex items-center justify-center shrink-0 group-hover:bg-accent group-hover:text-white transition-colors">
                      <ReportIcon />
                    </div>
                    <div className="flex flex-wrap justify-end gap-1.5">
                      {healthBadge(r.health_status)}
                      {riskBadge(r.risk_level)}
                      <Badge variant={kind.variant}>{kind.label}</Badge>
                    </div>
                  </div>
                  <h3 className="font-semibold text-text-primary mt-4 mb-0 line-clamp-2 leading-snug group-hover:text-accent transition-colors">
                    {r.title}
                  </h3>
                </div>
                <div className="px-5 py-4 space-y-3">
                  <div className="rounded-xl bg-surface-elevated/70 border border-border/60 px-3.5 py-3 min-h-[5rem]">
                    <p className="text-[11px] font-semibold text-text-muted uppercase tracking-wide mb-1.5">诊断概要</p>
                    <p className="text-sm text-text-primary m-0 line-clamp-3 leading-relaxed">
                      {cardSummary(r.summary)}
                    </p>
                  </div>
                  <div className="flex items-center justify-between gap-2 text-xs text-text-muted">
                    <span>{r.created_at}</span>
                    <span className="text-accent opacity-0 group-hover:opacity-100 transition-opacity">
                      {loading ? '加载中…' : '查看详情 →'}
                    </span>
                  </div>
                </div>
              </button>
            );
          })}
        </div>
      )}

      <Modal
        open={modalOpen && !!selected}
        onClose={closeModal}
        title={selected?.title || '报告详情'}
        subtitle={selected ? `${cardSummary(selected.summary)} · ${selected.created_at}` : undefined}
        size="xl"
        footer={selected && (
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="text-xs text-text-muted m-0">Markdown 格式 · 可下载后在 IDE 或文档工具中编辑</p>
            <div className="flex flex-wrap gap-2">
              <Button size="sm" variant="primary" onClick={() => handleDownload(selected)}>
                下载 .md
              </Button>
              <Button size="sm" variant="secondary" onClick={() => exportReportHtml(selected.title, selected.created_at, selected.markdown)}>
                导出 HTML
              </Button>
              <Button size="sm" variant="secondary" onClick={() => exportReportWord(selected.title, selected.created_at, selected.markdown)}>
                导出 Word
              </Button>
              <Button size="sm" variant="secondary" onClick={() => handleCopy(selected.markdown)}>
                复制内容
              </Button>
              <Button size="sm" variant="danger" onClick={() => remove(selected.id)}>
                删除
              </Button>
              <Button size="sm" variant="ghost" onClick={closeModal}>
                关闭
              </Button>
            </div>
          </div>
        )}
      >
        {selected && (
          <>
            {selected.summary && !selected.summary.startsWith('#') && (
              <div className="mb-4 rounded-xl border border-accent/20 bg-accent/5 px-4 py-3">
                <p className="text-xs font-semibold text-accent m-0 mb-1">诊断概要</p>
                <p className="text-sm text-text-primary m-0 leading-relaxed">{cardSummary(selected.summary)}</p>
              </div>
            )}
            <div className="rounded-xl border border-border bg-surface-elevated/30 px-5 py-4">
              <MarkdownView content={selected.markdown} />
            </div>
          </>
        )}
      </Modal>

      <Modal
        open={!!comparePair}
        onClose={() => setComparePair(null)}
        title="历史诊断对比"
        subtitle={comparePair ? `${comparePair[0].title} (${comparePair[0].created_at}) vs ${comparePair[1].title} (${comparePair[1].created_at})` : undefined}
        size="xl"
      >
        {comparePair && (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            {comparePair.map((rep) => (
              <div key={rep.id} className="rounded-xl border border-border bg-surface-elevated/30 p-4 space-y-3">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-2">
                  <div>
                    <h4 className="text-sm font-semibold m-0">{rep.title}</h4>
                    <p className="text-xs text-text-muted m-0">{rep.created_at}</p>
                  </div>
                  <div className="flex gap-1.5">
                    {healthBadge(rep.health_status)}
                    {riskBadge(rep.risk_level)}
                  </div>
                </div>
                <div className="max-h-[55vh] overflow-y-auto pr-1">
                  <MarkdownView content={rep.markdown} />
                </div>
              </div>
            ))}
          </div>
        )}
      </Modal>
    </div>
  );
}

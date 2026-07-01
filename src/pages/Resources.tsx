import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from '../api/tauri';
import { Badge, statusVariant } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card } from '../components/ui/Card';
import { Drawer, DrawerFooter } from '../components/ui/Drawer';
import { EmptyState, FormGrid, FormSection } from '../components/ui/FormPanel';
import { Field, Input, ReadOnlyValue } from '../components/ui/Input';
import type { DiscoveredResource, Resource, ResourceConfig, ResourceInput, Server } from '../types';

const TYPE_META: Record<string, { label: string; icon: string }> = {
  java: { label: 'Java', icon: '☕' },
  redis: { label: 'Redis', icon: '◉' },
  mysql: { label: 'MySQL', icon: '▣' },
  nginx: { label: 'Nginx', icon: '⬒' },
  oracle: { label: 'Oracle', icon: '◈' },
  process: { label: '进程', icon: '◎' },
  other: { label: '其他', icon: '⋯' },
};

const TYPE_ORDER = ['java', 'redis', 'mysql', 'nginx', 'oracle', 'process'];

const emptyConfigFields = () => ({
  gc_log_path: '',
  log_path: '',
  database: '',
  username: 'root',
  password: '',
  version: '',
});

function typeLabel(type: string) {
  return TYPE_META[type]?.label ?? type;
}

function parseConfig(config_json?: string): ResourceConfig {
  try {
    return JSON.parse(config_json || '{}') as ResourceConfig;
  } catch {
    return {};
  }
}

function isRegistered(resources: Resource[], item: DiscoveredResource) {
  return resources.some(
    (r) => r.type === item.type && (item.port ? r.port === item.port : r.name === item.name),
  );
}

function detailRows(type: string, fields: ReturnType<typeof emptyConfigFields>) {
  const rows: { label: string; value: string }[] = [];
  if (fields.version) rows.push({ label: '版本', value: fields.version });
  if (type === 'mysql') {
    if (fields.username) rows.push({ label: 'DB 用户', value: fields.username });
    if (fields.database) rows.push({ label: '库名', value: fields.database });
  }
  if (type === 'redis') {
    rows.push({ label: '认证方式', value: fields.password ? '密码认证' : '无密码' });
  }
  return rows;
}

function resourceProbeLabel(status?: string) {
  if (status === 'success') return '已连通';
  if (status === 'failed') return '连接失败';
  return '未检测';
}

export function ResourcesPage({ initialServerId }: { initialServerId?: string }) {
  const [servers, setServers] = useState<Server[]>([]);
  const [selectedServerId, setSelectedServerId] = useState('');
  const [resources, setResources] = useState<Resource[]>([]);
  const [discovered, setDiscovered] = useState<DiscoveredResource[]>([]);
  const [scanning, setScanning] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [editingResourceId, setEditingResourceId] = useState<string | null>(null);
  const [probing, setProbing] = useState(false);
  const [refreshingId, setRefreshingId] = useState<string | null>(null);
  const [form, setForm] = useState<ResourceInput>({
    server_id: '',
    type: 'java',
    name: '',
    port: undefined,
    config_json: '{}',
    remark: '',
  });
  const [configFields, setConfigFields] = useState(emptyConfigFields);
  const [msg, setMsg] = useState('');

  const loadServers = useCallback(async () => {
    const list = await api.listServers();
    setServers(list);
    if (!selectedServerId && list.length) {
      setSelectedServerId(initialServerId || list[0].id);
    }
  }, [selectedServerId, initialServerId]);

  const loadResources = useCallback(async () => {
    if (!selectedServerId) return;
    setResources(await api.listResources(selectedServerId));
  }, [selectedServerId]);

  useEffect(() => {
    loadServers().catch(console.error);
  }, [loadServers]);

  useEffect(() => {
    setDiscovered([]);
    loadResources().catch(console.error);
    setForm((f) => ({ ...f, server_id: selectedServerId }));
  }, [selectedServerId, loadResources]);

  const buildConfigJson = (type: string, fields: ReturnType<typeof emptyConfigFields>, port?: number) => {
    const base: ResourceConfig = { version: fields.version || undefined };
    if (type === 'java') {
      return JSON.stringify({ ...base, log_path: fields.log_path, gc_log_path: fields.gc_log_path });
    }
    if (type === 'mysql') {
      return JSON.stringify({
        ...base,
        host: '127.0.0.1',
        port: port || 3306,
        database: fields.database,
        username: fields.username,
        password: fields.password,
      });
    }
    if (type === 'redis') {
      return JSON.stringify({ ...base, port: port || 6379, password: fields.password });
    }
    return JSON.stringify(base);
  };

  const applyProbeMeta = (result: { version?: string; username?: string }) => {
    setConfigFields((f) => ({
      ...f,
      version: result.version || f.version,
      username: result.username || f.username,
    }));
  };

  const resetDrawer = () => {
    setEditingResourceId(null);
    setForm({ server_id: selectedServerId, type: 'java', name: '', port: undefined, config_json: '{}', remark: '' });
    setConfigFields(emptyConfigFields());
    setMsg('');
  };

  const openManual = (type = 'java') => {
    resetDrawer();
    setForm((f) => ({ ...f, type }));
    setDrawerOpen(true);
  };

  const openFromDiscovery = (item: DiscoveredResource) => {
    resetDrawer();
    setForm({
      server_id: selectedServerId,
      type: item.type,
      name: item.name,
      port: item.port,
      config_json: '{}',
      remark: item.detail?.slice(0, 200) || '',
    });
    setConfigFields({ ...emptyConfigFields(), version: item.version || '' });
    setDrawerOpen(true);
  };

  const openEdit = (r: Resource) => {
    const cfg = parseConfig(r.config_json);
    setEditingResourceId(r.id);
    setForm({
      server_id: r.server_id,
      type: r.type,
      name: r.name,
      port: r.port,
      config_json: r.config_json || '{}',
      remark: r.remark || '',
    });
    setConfigFields({
      gc_log_path: cfg.gc_log_path || '',
      log_path: cfg.log_path || '',
      database: cfg.database || '',
      username: cfg.username || 'root',
      password: cfg.password || '',
      version: cfg.version || '',
    });
    setMsg('');
    setDrawerOpen(true);
  };

  const closeDrawer = () => {
    setDrawerOpen(false);
    resetDrawer();
  };

  const scan = async () => {
    if (!selectedServerId) return;
    setScanning(true);
    setMsg('');
    try {
      const { items } = await api.discoverServerResources(selectedServerId);
      setDiscovered(items);
      if (items.length === 0) setMsg('未发现运行中的 Java/中间件，可手动添加');
    } catch (e) {
      setMsg(String(e));
    } finally {
      setScanning(false);
    }
  };

  const probe = async (silent = false, resourceId?: string | null) => {
    if (!form.name.trim()) {
      if (!silent) setMsg('请先填写资源名称');
      return null;
    }
    setProbing(true);
    if (!silent) setMsg('');
    try {
      const input: ResourceInput = {
        ...form,
        server_id: selectedServerId,
        config_json: buildConfigJson(form.type, configFields, form.port),
      };
      const r = await api.probeResourceConfig(selectedServerId, input, resourceId || undefined);
      if (r.ok) applyProbeMeta(r);
      if (!silent) setMsg(r.message);
      if (resourceId) await loadResources();
      return r;
    } catch (e) {
      if (!silent) setMsg(String(e));
      return null;
    } finally {
      setProbing(false);
    }
  };

  const submit = async () => {
    const input: ResourceInput = {
      ...form,
      server_id: selectedServerId,
      config_json: buildConfigJson(form.type, configFields, form.port),
    };
    if (editingResourceId) {
      await api.updateResource(editingResourceId, input);
    } else {
      await api.createResource(input);
    }
    closeDrawer();
    await loadResources();
  };

  const refreshResource = async (r: Resource) => {
    setRefreshingId(r.id);
    try {
      const cfg = parseConfig(r.config_json);
      const input: ResourceInput = {
        server_id: r.server_id,
        type: r.type,
        name: r.name,
        port: r.port,
        config_json: r.config_json || '{}',
        remark: r.remark,
      };
      const result = await api.probeResourceConfig(selectedServerId, input, r.id);
      if (result.ok) {
        const merged = {
          ...cfg,
          version: result.version || cfg.version,
          username: result.username || cfg.username,
        };
        await api.updateResource(r.id, {
          ...input,
          config_json: JSON.stringify(merged),
        });
      }
      await loadResources();
      setMsg(result.message);
    } catch (e) {
      setMsg(String(e));
    } finally {
      setRefreshingId(null);
    }
  };

  const selectedServer = servers.find((s) => s.id === selectedServerId);

  const grouped = useMemo(() => {
    const map = new Map<string, DiscoveredResource[]>();
    discovered.forEach((item) => {
      const list = map.get(item.type) || [];
      list.push(item);
      map.set(item.type, list);
    });
    return TYPE_ORDER.filter((t) => map.has(t)).map((t) => ({ type: t, items: map.get(t)! }));
  }, [discovered]);

  if (servers.length === 0) {
    return (
      <div className="max-w-lg mx-auto mt-12">
        <Card>
          <EmptyState title="请先录入服务器" description="在「服务器」页面添加主机后，再绑定应用与中间件资源" />
        </Card>
      </div>
    );
  }

  return (
    <div className="max-w-[1200px] mx-auto space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap gap-2 p-1 rounded-xl bg-surface-elevated">
          {servers.map((s) => (
            <button
              key={s.id}
              type="button"
              onClick={() => setSelectedServerId(s.id)}
              className={`px-4 py-2 rounded-lg text-sm font-medium transition-all ${
                selectedServerId === s.id
                  ? 'bg-accent text-white shadow-glow'
                  : 'text-text-secondary hover:text-text-primary'
              }`}
            >
              {s.name}
            </button>
          ))}
        </div>
        <div className="flex gap-2">
          <Button variant="secondary" disabled={scanning} onClick={scan}>
            {scanning ? '扫描中…' : '扫描资源'}
          </Button>
          <Button variant="primary" onClick={() => openManual()}>+ 手动添加</Button>
        </div>
      </div>

      {msg && !drawerOpen && (
        <p className="text-sm text-accent bg-accent/10 rounded-xl px-4 py-2">{msg}</p>
      )}

      {/* 已绑定资源 — 置顶 */}
      <Card
        title="已绑定资源"
        subtitle={selectedServer ? `${selectedServer.name} · ${resources.length} 个资源可用于诊断与分析` : undefined}
        padding={false}
      >
        {resources.length === 0 ? (
          <EmptyState
            title="暂无已绑定资源"
            description="绑定后可在此管理配置，并用于 AI 诊断"
            action={<Button variant="primary" onClick={scan}>扫描并添加</Button>}
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="data-table">
              <thead>
                <tr>
                  {['类型', '名称', '端口', '状态', '操作'].map((h) => (
                    <th key={h}>{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {resources.map((r) => (
                  <tr key={r.id}>
                    <td><Badge variant="info">{typeLabel(r.type)}</Badge></td>
                    <td>
                      <p className="font-medium">{r.name}</p>
                      {r.remark && <p className="text-xs text-text-muted mt-0.5 truncate max-w-[240px]">{r.remark}</p>}
                    </td>
                    <td className="text-text-secondary font-mono text-xs">{r.port ?? '—'}</td>
                    <td>
                      {refreshingId === r.id ? (
                        <span className="text-xs text-text-muted">检测中…</span>
                      ) : (
                        <span title={[r.last_probe_message, r.last_probe_at].filter(Boolean).join(' · ') || undefined}>
                          <Badge variant={statusVariant(r.last_probe_status)}>
                            {resourceProbeLabel(r.last_probe_status)}
                          </Badge>
                        </span>
                      )}
                    </td>
                    <td>
                      <div className="flex gap-3">
                        <button type="button" className="text-accent text-xs font-medium hover:underline" onClick={() => openEdit(r)}>编辑</button>
                        <button
                          type="button"
                          className="text-accent text-xs font-medium hover:underline disabled:opacity-50"
                          disabled={refreshingId === r.id}
                          onClick={() => refreshResource(r)}
                        >
                          {refreshingId === r.id ? '检测中' : '检测'}
                        </button>
                        <button type="button" className="text-danger text-xs font-medium hover:underline" onClick={async () => { await api.deleteResource(r.id); loadResources(); }}>删除</button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      {/* 自动发现 — 次要区域 */}
      <Card
        title="自动发现"
        subtitle="SSH 探测 Java 进程与常见中间件端口，点击即可快速绑定"
        className="opacity-95"
      >
        {discovered.length === 0 ? (
          <EmptyState
            title={scanning ? '正在扫描…' : '尚未扫描'}
            description="识别 Java、Redis、MySQL、Nginx、Oracle 等"
            action={!scanning ? <Button variant="secondary" onClick={scan}>开始扫描</Button> : undefined}
          />
        ) : (
          <div className="space-y-6">
            {grouped.map(({ type, items }) => (
              <div key={type}>
                <h4 className="text-xs font-semibold text-text-muted uppercase tracking-wider mb-3 flex items-center gap-2">
                  <span>{TYPE_META[type]?.icon}</span>
                  {typeLabel(type)}
                  <span className="text-text-secondary font-normal normal-case">({items.length})</span>
                </h4>
                <div className="grid sm:grid-cols-2 lg:grid-cols-3 gap-3">
                  {items.map((item) => {
                    const added = isRegistered(resources, item);
                    return (
                      <div key={item.id} className="rounded-xl border border-border bg-surface-elevated/40 p-4 flex flex-col gap-2">
                        <div className="flex items-start justify-between gap-2">
                          <div className="min-w-0">
                            <p className="font-medium text-sm truncate">{item.name}</p>
                            <p className="text-xs text-text-secondary mt-1 font-mono">
                              {item.port ? `: ${item.port}` : '端口未知'}
                              {item.version ? ` · v${item.version}` : ''}
                            </p>
                          </div>
                          <Badge variant="info">{typeLabel(item.type)}</Badge>
                        </div>
                        {item.detail && <p className="text-xs text-text-muted line-clamp-2">{item.detail}</p>}
                        <Button size="sm" variant={added ? 'ghost' : 'primary'} className="w-full mt-1" disabled={added} onClick={() => openFromDiscovery(item)}>
                          {added ? '已添加' : '配置并添加'}
                        </Button>
                      </div>
                    );
                  })}
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>

      <Drawer
        open={drawerOpen}
        onClose={closeDrawer}
        title={editingResourceId ? '编辑资源' : '添加资源'}
        subtitle={selectedServer ? `绑定到 ${selectedServer.name}` : undefined}
        width="lg"
        footer={
          <>
            {msg && (
              <p className={`text-sm rounded-xl px-3 py-2 mb-3 ${msg.includes('成功') || msg.includes('PONG') || msg.includes('存活') || msg.includes('HTTP') || msg.includes('连通') || msg.includes('连接') ? 'text-success bg-success/10' : 'text-accent bg-accent/10'}`}>
                {msg}
              </p>
            )}
            <DrawerFooter submitLabel={editingResourceId ? '保存修改' : '保存资源'} onSubmit={submit} onCancel={closeDrawer} />
          </>
        }
      >
        <div className="space-y-6">
          {!editingResourceId && (
            <FormSection title="资源类型">
              <div className="flex flex-wrap gap-2">
                {[...TYPE_ORDER, 'other'].map((id) => (
                  <button
                    key={id}
                    type="button"
                    onClick={() => setForm({ ...form, type: id })}
                    className={`flex items-center gap-2 px-3 py-2 rounded-xl text-sm font-medium transition-all ${
                      form.type === id ? 'bg-accent text-white shadow-glow' : 'bg-surface-elevated text-text-secondary hover:text-text-primary'
                    }`}
                  >
                    <span>{TYPE_META[id]?.icon ?? '⋯'}</span>
                    {TYPE_META[id]?.label ?? id}
                  </button>
                ))}
              </div>
            </FormSection>
          )}

          <FormSection title="基本信息">
            <FormGrid>
              <Field label="名称">
                <Input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} />
              </Field>
              <Field label="端口">
                <Input type="number" value={form.port ?? ''} onChange={(e) => setForm({ ...form, port: Number(e.target.value) || undefined })} />
              </Field>
            </FormGrid>
          </FormSection>

          {form.type === 'java' && (
            <FormSection title="日志目录">
              <p className="text-xs text-text-secondary -mt-2 mb-3">
                应用日志与 GC 日志均填写目录即可（如 /data/logs/app、/data/logs/gc），无需指定具体 .log
                文件名；诊断时会自动读取各目录下最新的日志文件
              </p>
              <Field label="应用日志目录">
                <Input
                  value={configFields.log_path}
                  onChange={(e) => setConfigFields({ ...configFields, log_path: e.target.value })}
                  placeholder="/data/logs/app"
                />
              </Field>
              <Field label="GC 日志目录">
                <Input
                  value={configFields.gc_log_path}
                  onChange={(e) => setConfigFields({ ...configFields, gc_log_path: e.target.value })}
                  placeholder="/data/logs/gc"
                />
              </Field>
            </FormSection>
          )}

          {(form.type === 'mysql' || form.type === 'redis') && (
            <FormSection title="连接配置">
              {form.type === 'mysql' && (
                <FormGrid>
                  <Field label="库名">
                    <Input value={configFields.database} onChange={(e) => setConfigFields({ ...configFields, database: e.target.value })} placeholder="可选" />
                  </Field>
                  <Field label="DB 用户">
                    <Input value={configFields.username} onChange={(e) => setConfigFields({ ...configFields, username: e.target.value })} />
                  </Field>
                  <Field label="DB 密码">
                    <Input type="password" value={configFields.password} onChange={(e) => setConfigFields({ ...configFields, password: e.target.value })} placeholder="检测连接时需要" />
                  </Field>
                </FormGrid>
              )}
              {form.type === 'redis' && (
                <Field label="Redis 密码（可选）">
                  <Input type="password" value={configFields.password} onChange={(e) => setConfigFields({ ...configFields, password: e.target.value })} />
                </Field>
              )}
              <Button variant="secondary" className="w-full" disabled={probing} onClick={() => probe(false, editingResourceId)}>
                {probing ? '检测中…' : '检测连接'}
              </Button>
            </FormSection>
          )}

          {form.type !== 'mysql' && form.type !== 'redis' && (
            <Button variant="secondary" className="w-full" disabled={probing} onClick={() => probe(false, editingResourceId)}>
              {probing ? '检测中…' : '检测连接'}
            </Button>
          )}

          {(() => {
            const rows = detailRows(form.type, configFields);
            if (rows.length === 0 && !editingResourceId) return null;
            return (
              <FormSection title="详细信息">
                {rows.length === 0 ? (
                  <p className="text-sm text-text-muted">点击「检测连接」或保存后，版本等信息将显示在此</p>
                ) : (
                  <div className="rounded-xl border border-border bg-surface-elevated/40 px-4 py-1">
                    {rows.map((row) => (
                      <div key={row.label} className="flex justify-between gap-4 py-2.5 border-b border-border last:border-0 text-sm">
                        <span className="text-text-secondary shrink-0">{row.label}</span>
                        <span className="text-text-primary font-medium text-right break-all">{row.value}</span>
                      </div>
                    ))}
                  </div>
                )}
                {form.remark && (
                  <Field label="进程/备注">
                    <ReadOnlyValue value={form.remark} />
                  </Field>
                )}
              </FormSection>
            );
          })()}
        </div>
      </Drawer>
    </div>
  );
}

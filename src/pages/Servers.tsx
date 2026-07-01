import { useCallback, useEffect, useState } from 'react';
import { api } from '../api/tauri';
import { Badge, envVariant, statusVariant } from '../components/ui/Badge';
import { Button } from '../components/ui/Button';
import { Card } from '../components/ui/Card';
import { Drawer, DrawerFooter } from '../components/ui/Drawer';
import { EmptyState, FormGrid, FormSection } from '../components/ui/FormPanel';
import { Field, Input, ReadOnlyValue, SegmentSelect } from '../components/ui/Input';
import type { Server, ServerInput } from '../types';

const ENV_OPTIONS = [
  { value: 'sit', label: 'SIT' },
  { value: 'uat', label: 'UAT' },
  { value: 'prod', label: 'PROD' },
] as const;

const emptyForm = (): ServerInput => ({
  name: '',
  host: '',
  port: 22,
  username: 'root',
  password: '',
  env: 'prod',
  tags: '',
  remark: '',
});

function probeLabel(status?: string) {
  if (status === 'success') return '在线';
  if (status === 'failed') return '失败';
  return '未测试';
}

function ServerFormFields({
  form,
  setForm,
  showPwd,
  setShowPwd,
  detectedOs,
  probing,
  onProbe,
  onConnectionChange,
}: {
  form: ServerInput;
  setForm: (f: ServerInput) => void;
  showPwd: boolean;
  setShowPwd: (v: boolean) => void;
  detectedOs?: string;
  probing: boolean;
  onProbe: () => void;
  onConnectionChange: () => void;
}) {
  return (
    <div className="space-y-6">
      <FormSection title="基本信息">
        <Field label="名称">
          <Input placeholder="如：核心交易-01" value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} />
        </Field>
        <Field label="环境">
          <SegmentSelect
            value={form.env as typeof ENV_OPTIONS[number]['value']}
            onChange={(env) => setForm({ ...form, env })}
            options={[...ENV_OPTIONS]}
          />
        </Field>
        <Field label="操作系统">
          <ReadOnlyValue value={detectedOs} placeholder="测试连接后自动识别" />
        </Field>
      </FormSection>

      <FormSection title="连接信息">
        <Field label="IP / 主机">
          <Input
            placeholder="192.168.1.100"
            value={form.host}
            onChange={(e) => { onConnectionChange(); setForm({ ...form, host: e.target.value }); }}
          />
        </Field>
        <FormGrid>
          <Field label="端口">
            <Input
              type="number"
              value={form.port}
              onChange={(e) => { onConnectionChange(); setForm({ ...form, port: Number(e.target.value) }); }}
            />
          </Field>
          <Field label="用户名">
            <Input
              value={form.username}
              onChange={(e) => { onConnectionChange(); setForm({ ...form, username: e.target.value }); }}
            />
          </Field>
        </FormGrid>
        <Field label="密码">
          <div className="flex gap-2">
            <Input
              className="flex-1"
              type={showPwd ? 'text' : 'password'}
              placeholder="SSH 密码"
              value={form.password}
              onChange={(e) => { onConnectionChange(); setForm({ ...form, password: e.target.value }); }}
            />
            <Button size="sm" variant="ghost" onClick={() => setShowPwd(!showPwd)}>
              {showPwd ? '隐藏' : '显示'}
            </Button>
          </div>
        </Field>
        <Button variant="secondary" className="w-full" disabled={probing} onClick={onProbe}>
          {probing ? '正在连接…' : '测试连接并识别系统'}
        </Button>
      </FormSection>

      <FormSection title="备注">
        <Field label="备注说明">
          <Input placeholder="可选" value={form.remark} onChange={(e) => setForm({ ...form, remark: e.target.value })} />
        </Field>
      </FormSection>
    </div>
  );
}

export function ServersPage() {
  const [servers, setServers] = useState<Server[]>([]);
  const [form, setForm] = useState<ServerInput>(emptyForm());
  const [editingId, setEditingId] = useState<string | null>(null);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [showPwd, setShowPwd] = useState(false);
  const [detectedOs, setDetectedOs] = useState('');
  const [probing, setProbing] = useState(false);
  const [msg, setMsg] = useState('');

  const load = useCallback(async () => {
    setServers(await api.listServers());
  }, []);

  useEffect(() => {
    load().catch(console.error);
  }, [load]);

  const openCreate = () => {
    setEditingId(null);
    setForm(emptyForm());
    setDetectedOs('');
    setMsg('');
    setShowPwd(false);
    setDrawerOpen(true);
  };

  const openEdit = (s: Server) => {
    setEditingId(s.id);
    setForm({
      name: s.name,
      host: s.host,
      port: s.port,
      username: s.username,
      password: s.password,
      env: s.env,
      tags: s.tags || '',
      remark: s.remark || '',
    });
    setDetectedOs(s.os_type || '');
    setMsg('');
    setDrawerOpen(true);
  };

  const closeDrawer = () => {
    setDrawerOpen(false);
    setEditingId(null);
    setForm(emptyForm());
    setDetectedOs('');
    setMsg('');
  };

  const probe = async () => {
    if (!form.host || !form.username) {
      setMsg('请先填写主机和用户名');
      return;
    }
    setProbing(true);
    setMsg('');
    try {
      const r = await api.probeServerCredentials(form);
      if (r.ok && r.os_type) {
        setDetectedOs(r.os_type);
        setMsg(`连接成功 · ${r.os_type}`);
      } else if (r.ok) {
        setMsg(r.message);
      } else {
        setDetectedOs('');
        setMsg(r.message);
      }
    } catch (e) {
      setMsg(String(e));
    } finally {
      setProbing(false);
    }
  };

  const submit = async () => {
    try {
      const payload: ServerInput = {
        ...form,
        os_type: detectedOs || undefined,
      };
      if (editingId) {
        await api.updateServer(editingId, payload);
      } else {
        await api.createServer(payload);
      }
      await load();
      closeDrawer();
    } catch (e) {
      setMsg(String(e));
    }
  };

  const remove = async (id: string) => {
    if (!confirm('确定删除该服务器？关联资源也会删除。')) return;
    await api.deleteServer(id);
    await load();
  };

  const test = async (id: string) => {
    const r = await api.testServerConnection(id);
    alert(r.message);
    await load();
  };

  return (
    <div className="max-w-[1200px] mx-auto space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-sm text-text-secondary">
          共 <span className="font-medium text-text-primary">{servers.length}</span> 台服务器
        </p>
        <Button variant="primary" onClick={openCreate}>+ 新增服务器</Button>
      </div>

      <Card padding={false}>
        {servers.length === 0 ? (
          <EmptyState
            title="还没有服务器"
            description="录入 SSH 连接信息后即可进行探测与 AI 诊断"
            action={<Button variant="primary" onClick={openCreate}>新增第一台服务器</Button>}
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="data-table">
              <thead>
                <tr>
                  {['名称', '主机地址', '环境', '操作系统', '探测状态', '操作'].map((h) => (
                    <th key={h}>{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {servers.map((s) => (
                  <tr key={s.id}>
                    <td className="font-medium">{s.name}</td>
                    <td className="text-text-secondary font-mono text-xs">{s.host}:{s.port}</td>
                    <td><Badge variant={envVariant(s.env)}>{s.env.toUpperCase()}</Badge></td>
                    <td className="text-text-secondary text-sm">{s.os_type || '—'}</td>
                    <td>
                      <Badge variant={statusVariant(s.last_probe_status === 'success' ? 'success' : s.last_probe_status === 'failed' ? 'failed' : undefined)}>
                        {probeLabel(s.last_probe_status)}
                      </Badge>
                    </td>
                    <td>
                      <div className="flex gap-3">
                        <button type="button" className="text-accent text-xs font-medium hover:underline" onClick={() => openEdit(s)}>编辑</button>
                        <button type="button" className="text-accent text-xs font-medium hover:underline" onClick={() => test(s.id)}>测试连接</button>
                        <button type="button" className="text-danger text-xs font-medium hover:underline" onClick={() => remove(s.id)}>删除</button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      <Drawer
        open={drawerOpen}
        onClose={closeDrawer}
        title={editingId ? '编辑服务器' : '新增服务器'}
        subtitle="录入 SSH 连接信息，支持一键探测"
        footer={
          <>
            {msg && (
              <p className={`text-sm rounded-xl px-3 py-2 mb-3 ${msg.includes('成功') ? 'text-success bg-success/10' : 'text-accent bg-accent/10'}`}>
                {msg}
              </p>
            )}
            <DrawerFooter
              submitLabel={editingId ? '保存修改' : '创建服务器'}
              onSubmit={submit}
              onCancel={closeDrawer}
              hint="密码本地明文存储，仅用于测试/演示环境"
            />
          </>
        }
      >
        <ServerFormFields
          form={form}
          setForm={setForm}
          showPwd={showPwd}
          setShowPwd={setShowPwd}
          detectedOs={detectedOs}
          probing={probing}
          onProbe={probe}
          onConnectionChange={() => setDetectedOs('')}
        />
      </Drawer>
    </div>
  );
}

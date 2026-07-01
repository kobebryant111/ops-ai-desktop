import { useEffect, useState } from 'react';
import { api } from '../api/tauri';
import { Button } from '../components/ui/Button';
import { Card } from '../components/ui/Card';
import { Field, Input } from '../components/ui/Input';
import type { Settings } from '../types';

function normalizeSettings(s: Settings): Settings {
  return {
    ...s,
    ai_timeout_ms: Number(s.ai_timeout_ms) || 120_000,
    ssh_default_port: Number(s.ssh_default_port) || 22,
    ssh_connect_timeout_sec: Number(s.ssh_connect_timeout_sec) || 10,
    evidence_max_step_bytes: Number(s.evidence_max_step_bytes) || 8192,
    evidence_max_total_bytes: Number(s.evidence_max_total_bytes) || 32768,
  };
}

export function SettingsPage({ onClose }: { onClose?: () => void }) {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [msg, setMsg] = useState('');
  const [msgOk, setMsgOk] = useState(true);
  const [showKey, setShowKey] = useState(false);
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);

  useEffect(() => {
    api.getSettings().then(setSettings).catch((e) => {
      console.error(e);
      setMsgOk(false);
      setMsg(`加载设置失败: ${e}`);
    });
  }, []);

  if (!settings) {
    return (
      <div className="max-w-2xl mx-auto py-12 text-center text-text-secondary text-sm">
        {msg || '加载设置中…'}
      </div>
    );
  }

  const flash = (text: string, ok: boolean) => {
    setMsg(text);
    setMsgOk(ok);
  };

  const save = async () => {
    setSaving(true);
    flash('', true);
    try {
      const payload = normalizeSettings(settings);
      await api.saveSettings(payload);
      setSettings(payload);
      flash('设置已保存', true);
    } catch (e) {
      flash(String(e), false);
    } finally {
      setSaving(false);
    }
  };

  const testAi = async () => {
    setTesting(true);
    flash('', true);
    try {
      const payload = normalizeSettings(settings);
      // 先用当前表单值测试，成功后再写入本地
      const r = await api.testAiConnection(payload);
      if (r.ok) {
        await api.saveSettings(payload);
        setSettings(payload);
        flash(r.message || 'AI 连接成功', true);
      } else {
        flash(r.message || 'AI 连接失败', false);
      }
    } catch (e) {
      flash(String(e), false);
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <div className="flex justify-between items-center">
        <h2 className="font-semibold text-2xl m-0 text-text-primary">设置</h2>
        {onClose && <Button variant="ghost" onClick={onClose}>关闭</Button>}
      </div>

      <Card title="AI 配置">
        <div className="grid gap-4">
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              className="w-4 h-4 rounded accent-accent"
              checked={settings.ai_enabled}
              onChange={(e) => setSettings({ ...settings, ai_enabled: e.target.checked })}
            />
            <span className="text-sm font-medium text-text-primary">启用 AI</span>
          </label>
          <Field label="API 地址">
            <Input value={settings.ai_base_url} onChange={(e) => setSettings({ ...settings, ai_base_url: e.target.value })} placeholder="https://api.xxx.com/v1" />
          </Field>
          <Field label="API Key">
            <div className="flex gap-2">
              <Input className="flex-1" type={showKey ? 'text' : 'password'} value={settings.ai_api_key} onChange={(e) => setSettings({ ...settings, ai_api_key: e.target.value })} />
              <Button size="sm" variant="ghost" onClick={() => setShowKey(!showKey)}>{showKey ? '隐藏' : '显示'}</Button>
            </div>
          </Field>
          <Field label="模型">
            <Input value={settings.ai_model} onChange={(e) => setSettings({ ...settings, ai_model: e.target.value })} />
          </Field>
          <Field label="超时 (ms)">
            <Input type="number" value={settings.ai_timeout_ms} onChange={(e) => setSettings({ ...settings, ai_timeout_ms: Number(e.target.value) })} />
          </Field>
        </div>

        {msg && (
          <p className={`mt-4 text-sm rounded-xl px-4 py-2.5 ${msgOk ? 'text-success bg-success/10' : 'text-danger bg-danger/10'}`}>
            {msg}
          </p>
        )}

        <div className="flex flex-wrap gap-2 mt-4">
          <Button variant="secondary" disabled={testing || saving} onClick={testAi}>
            {testing ? '测试中…' : '测试 AI 连接'}
          </Button>
          <Button variant="primary" disabled={saving || testing} onClick={save}>
            {saving ? '保存中…' : '保存'}
          </Button>
        </div>
      </Card>

      <Card title="SSH 配置">
        <div className="grid gap-4">
          <Field label="默认端口">
            <Input type="number" value={settings.ssh_default_port} onChange={(e) => setSettings({ ...settings, ssh_default_port: Number(e.target.value) })} />
          </Field>
          <Field label="连接超时 (秒)">
            <Input type="number" value={settings.ssh_connect_timeout_sec} onChange={(e) => setSettings({ ...settings, ssh_connect_timeout_sec: Number(e.target.value) })} />
          </Field>
        </div>
        <p className="text-xs text-text-muted mt-4">修改 SSH 配置后请点击上方「保存」。</p>
      </Card>

      <div className="rounded-xl bg-warning/10 border border-warning/20 px-4 py-3 text-xs text-text-secondary">
        密码与 API Key 均存储在本地 SQLite 明文，仅适用于测试/演示环境。
      </div>
    </div>
  );
}

import { useEffect, useState } from 'react';
import type { TabId } from '../../types';
import { useTheme } from '../../context/ThemeContext';

const SIDEBAR_KEY = 'ops-ai-sidebar-labels';

const NAV: { id: TabId | 'settings'; label: string; icon: string }[] = [
  { id: 'dashboard', label: '仪表盘', icon: '▦' },
  { id: 'servers', label: '服务器', icon: '⬡' },
  { id: 'resources', label: '应用', icon: '◫' },
  { id: 'diagnosis', label: 'AI 诊断', icon: '◉' },
  { id: 'fault_analysis', label: 'AI 故障分析', icon: '✦' },
  { id: 'inspection', label: '批量巡检', icon: '◎' },
  { id: 'reports', label: '报告', icon: '☰' },
];

const PAGE_TITLES: Record<TabId | 'settings', string> = {
  dashboard: '仪表盘',
  servers: '服务器管理',
  resources: '应用 & 中间件',
  diagnosis: 'AI 诊断',
  fault_analysis: 'AI 故障分析',
  inspection: '批量巡检',
  reports: '报告',
  settings: '设置',
};

interface Props {
  active: TabId | 'settings';
  onNavigate: (tab: TabId | 'settings') => void;
  children: React.ReactNode;
}

function NavButton({
  icon,
  label,
  expanded,
  active,
  onClick,
}: {
  icon: string;
  label: string;
  expanded: boolean;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      title={label}
      onClick={onClick}
      className={`group flex items-center rounded-xl transition-all duration-200 ${
        expanded ? 'w-full gap-3 px-3.5 py-3' : 'w-12 h-12 justify-center mx-auto'
      } ${
        active
          ? 'bg-accent text-white shadow-glow'
          : 'text-text-secondary hover:bg-surface-elevated hover:text-text-primary'
      }`}
    >
      <span className={`text-xl shrink-0 leading-none ${active ? '' : 'group-hover:scale-110 transition-transform'}`}>
        {icon}
      </span>
      {expanded && <span className="text-sm font-medium truncate">{label}</span>}
    </button>
  );
}

export function AppShell({ active, onNavigate, children }: Props) {
  const { theme, toggleTheme } = useTheme();
  const [expanded, setExpanded] = useState(() => localStorage.getItem(SIDEBAR_KEY) === 'true');
  const title = PAGE_TITLES[active];

  useEffect(() => {
    localStorage.setItem(SIDEBAR_KEY, String(expanded));
  }, [expanded]);

  return (
    <div className="flex h-screen overflow-hidden bg-base">
      <aside
        className={`shrink-0 flex flex-col py-5 bg-surface border-r border-border transition-all duration-300 ${
          expanded ? 'w-[220px] px-3' : 'w-[88px] px-2'
        }`}
      >
        <div className={`flex items-center mb-6 ${expanded ? 'px-2 gap-3' : 'flex-col gap-3'}`}>
          <div className="w-12 h-12 rounded-2xl bg-accent flex items-center justify-center text-white font-bold text-sm shadow-glow shrink-0">
            AI
          </div>
          {expanded && (
            <div className="min-w-0">
              <p className="text-sm font-semibold text-text-primary leading-tight">Ops AI</p>
              <p className="text-xs text-text-secondary">智能运维助手</p>
            </div>
          )}
        </div>

        <nav className={`flex flex-col gap-1.5 flex-1 ${expanded ? '' : 'items-center'}`}>
          {NAV.map((item) => (
            <NavButton
              key={item.id}
              icon={item.icon}
              label={item.label}
              expanded={expanded}
              active={active === item.id}
              onClick={() => onNavigate(item.id)}
            />
          ))}
        </nav>

        <div className={`mt-4 pt-4 border-t border-border space-y-1.5 ${expanded ? '' : 'flex flex-col items-center'}`}>
          <NavButton
            icon="⚙"
            label="设置"
            expanded={expanded}
            active={active === 'settings'}
            onClick={() => onNavigate('settings')}
          />
          <button
            type="button"
            onClick={() => setExpanded(!expanded)}
            className={`flex items-center rounded-xl text-text-secondary hover:bg-surface-elevated hover:text-text-primary transition-colors ${
              expanded ? 'w-full gap-2 px-3.5 py-2.5 text-xs font-medium' : 'w-12 h-10 justify-center mx-auto'
            }`}
            title={expanded ? '收起菜单' : '展开中文菜单'}
          >
            <span className="text-base leading-none">{expanded ? '◀' : '▶'}</span>
            {expanded && <span>{expanded ? '收起菜单' : ''}</span>}
          </button>
        </div>
      </aside>

      <div className="flex-1 flex flex-col min-w-0 overflow-hidden">
        <header className="shrink-0 flex items-center justify-between px-8 py-4 border-b border-border bg-base/80 backdrop-blur-sm">
          <h1 className="text-xl font-semibold text-text-primary">{title}</h1>
          <button
            type="button"
            onClick={toggleTheme}
            className="w-10 h-10 rounded-xl bg-surface-elevated text-text-secondary hover:text-text-primary flex items-center justify-center transition-colors"
            title={theme === 'dark' ? '切换浅色' : '切换深色'}
          >
            {theme === 'dark' ? '☀' : '☾'}
          </button>
        </header>

        <main className="flex-1 overflow-y-auto px-8 py-6">{children}</main>
      </div>
    </div>
  );
}

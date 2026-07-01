import type { ReactNode } from 'react';

type IconProps = { size?: number; className?: string };

const base = (size: number, className: string, children: ReactNode) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="1.75"
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden
  >
    {children}
  </svg>
);

export function IconServer({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <rect x="2" y="3" width="20" height="14" rx="2" />
      <path d="M8 21h8" />
      <path d="M12 17v4" />
      <path d="M7 8h.01" />
      <path d="M7 12h.01" />
    </>
  ));
}

export function IconJava({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="M8 3h8l4 4v14H4V7z" />
      <path d="M8 3v4h8" />
      <path d="M8 14h3" />
      <path d="M13 14h3" />
      <path d="M8 18h8" />
    </>
  ));
}

export function IconHostOverview({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <rect x="3" y="3" width="7" height="9" rx="1" />
      <rect x="14" y="3" width="7" height="5" rx="1" />
      <rect x="14" y="12" width="7" height="9" rx="1" />
      <rect x="3" y="16" width="7" height="5" rx="1" />
    </>
  ));
}

export function IconCpuHigh({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <rect x="4" y="4" width="16" height="16" rx="2" />
      <rect x="9" y="9" width="6" height="6" rx="1" />
      <path d="M9 1v3" />
      <path d="M15 1v3" />
      <path d="M9 20v3" />
      <path d="M15 20v3" />
      <path d="M20 9h3" />
      <path d="M20 14h3" />
      <path d="M1 9h3" />
      <path d="M1 14h3" />
    </>
  ));
}

export function IconMemoryHigh({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="M6 19v-3" />
      <path d="M10 19v-3" />
      <path d="M14 19v-3" />
      <path d="M18 19v-3" />
      <path d="M8 19V8a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v11" />
      <path d="M6 5h12v3H6z" />
    </>
  ));
}

export function IconDiskFull({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <line x1="22" y1="12" x2="2" y2="12" />
      <path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" />
      <line x1="6" y1="16" x2="6.01" y2="16" />
      <line x1="10" y1="16" x2="10.01" y2="16" />
    </>
  ));
}

export function IconLoadHigh({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="m12 14 4-4" />
      <path d="M3.34 19a10 10 0 1 1 17.32 0" />
      <path d="M12 6v2" />
    </>
  ));
}

export function IconNetworkIssue({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <circle cx="12" cy="12" r="10" />
      <path d="M2 12h20" />
      <path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
    </>
  ));
}

export function IconFullGc({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" />
      <path d="M21 3v5h-5" />
      <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
      <path d="M8 16H3v5" />
    </>
  ));
}

export function IconJavaSlow({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <circle cx="12" cy="12" r="10" />
      <polyline points="12 6 12 12 16 14" />
    </>
  ));
}

export function IconJavaThread({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <circle cx="18" cy="18" r="3" />
      <circle cx="6" cy="6" r="3" />
      <path d="M6 9v6a3 3 0 0 0 3 3h3" />
      <path d="M15 9V6a3 3 0 0 0-3-3H9" />
    </>
  ));
}

export function IconJavaHeap({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z" />
      <polyline points="3.27 6.96 12 12.01 20.73 6.96" />
      <line x1="12" y1="22.08" x2="12" y2="12" />
    </>
  ));
}

export function IconJavaOom({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" />
      <line x1="12" y1="9" x2="12" y2="13" />
      <line x1="12" y1="17" x2="12.01" y2="17" />
    </>
  ));
}

export function IconCustom({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <path d="M12 20h9" />
      <path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" />
    </>
  ));
}

export function IconDefault({ size = 18, className = '' }: IconProps) {
  return base(size, className, (
    <>
      <circle cx="12" cy="12" r="10" />
      <path d="M12 8v4" />
      <path d="M12 16h.01" />
    </>
  ));
}

const SCENARIO_ICON_MAP: Record<string, (props: IconProps) => ReactNode> = {
  host_overview: IconHostOverview,
  cpu_high: IconCpuHigh,
  memory_high: IconMemoryHigh,
  disk_full: IconDiskFull,
  load_high: IconLoadHigh,
  network_issue: IconNetworkIssue,
  full_gc: IconFullGc,
  java_slow: IconJavaSlow,
  java_thread: IconJavaThread,
  java_heap: IconJavaHeap,
  java_oom: IconJavaOom,
  custom: IconCustom,
};

export function ScenarioIcon({ id, active, size = 18 }: { id: string; active?: boolean; size?: number }) {
  const Icon = SCENARIO_ICON_MAP[id] || IconDefault;
  return (
    <span
      className={`shrink-0 inline-flex items-center justify-center w-9 h-9 rounded-lg transition-colors ${
        active ? 'bg-accent/15 text-accent' : 'bg-surface-elevated text-text-secondary'
      }`}
    >
      <Icon size={size} />
    </span>
  );
}

export function CategoryIcon({ category, size = 16 }: { category: 'server' | 'java'; size?: number }) {
  return category === 'server' ? <IconServer size={size} /> : <IconJava size={size} />;
}

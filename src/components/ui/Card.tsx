import type { ReactNode } from 'react';

interface Props {
  children: ReactNode;
  className?: string;
  title?: string;
  subtitle?: string;
  headerAction?: ReactNode;
  padding?: boolean;
}

export function Card({ children, className = '', title, subtitle, headerAction, padding = true }: Props) {
  const hasHeader = title || headerAction;

  return (
    <div className={`bg-surface rounded-2xl shadow-card overflow-hidden ${className}`}>
      {hasHeader && (
        <div className="flex items-center justify-between gap-4 px-6 py-4 border-b border-border">
          <div>
            {title && <h3 className="text-base font-semibold text-text-primary">{title}</h3>}
            {subtitle && <p className="text-sm text-text-secondary mt-0.5">{subtitle}</p>}
          </div>
          {headerAction}
        </div>
      )}
      <div className={padding ? 'p-6' : ''}>{children}</div>
    </div>
  );
}

export function PageHeader({ title, subtitle, action }: { title: string; subtitle?: string; action?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-start justify-between gap-4 mb-6">
      <div>
        <h2 className="text-2xl font-semibold text-text-primary tracking-tight">{title}</h2>
        {subtitle && <p className="text-sm text-text-secondary mt-1">{subtitle}</p>}
      </div>
      {action}
    </div>
  );
}

import type { ReactNode } from 'react';

export function FormPanel({
  title,
  subtitle,
  icon,
  children,
  footer,
}: {
  title: string;
  subtitle?: string;
  icon?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
}) {
  return (
    <div className="bg-surface rounded-2xl shadow-card overflow-hidden">
      <div className="px-6 py-5 border-b border-border bg-gradient-to-r from-accent/5 to-transparent">
        <div className="flex items-start gap-4">
          {icon && (
            <div className="w-11 h-11 rounded-xl bg-accent/15 text-accent flex items-center justify-center text-lg shrink-0">
              {icon}
            </div>
          )}
          <div>
            <h3 className="text-base font-semibold text-text-primary">{title}</h3>
            {subtitle && <p className="text-sm text-text-secondary mt-0.5">{subtitle}</p>}
          </div>
        </div>
      </div>
      <div className="p-6">{children}</div>
      {footer && <div className="px-6 py-4 border-t border-border bg-surface-elevated/50">{footer}</div>}
    </div>
  );
}

export function FormSection({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="space-y-4">
      <h4 className="text-xs font-semibold text-text-muted uppercase tracking-wider">{title}</h4>
      <div className="space-y-4">{children}</div>
    </section>
  );
}

export function FormGrid({ children, cols = 2 }: { children: ReactNode; cols?: 1 | 2 }) {
  return (
    <div className={cols === 2 ? 'grid sm:grid-cols-2 gap-4' : 'grid gap-4'}>{children}</div>
  );
}

export function EmptyState({
  title,
  description,
  action,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
}) {
  return (
    <div className="flex flex-col items-center justify-center py-16 px-6 text-center">
      <div className="w-16 h-16 rounded-2xl bg-surface-elevated flex items-center justify-center text-2xl mb-4 opacity-60">
        ◌
      </div>
      <p className="font-medium text-text-primary">{title}</p>
      {description && <p className="text-sm text-text-secondary mt-1 max-w-xs">{description}</p>}
      {action && <div className="mt-5">{action}</div>}
    </div>
  );
}

type Variant = 'success' | 'warning' | 'danger' | 'info' | 'neutral';

const styles: Record<Variant, string> = {
  success: 'bg-success/15 text-success',
  warning: 'bg-warning/15 text-warning',
  danger: 'bg-danger/15 text-danger',
  info: 'bg-accent/15 text-accent',
  neutral: 'bg-surface-elevated text-text-secondary',
};

export function Badge({ variant = 'neutral', children, className = '' }: { variant?: Variant; children: React.ReactNode; className?: string }) {
  return (
    <span className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium ${styles[variant]} ${className}`}>
      {children}
    </span>
  );
}

export function envVariant(env: string): Variant {
  if (env === 'prod') return 'danger';
  if (env === 'uat') return 'warning';
  return 'info';
}

export function statusVariant(status?: string): Variant {
  if (status === 'success') return 'success';
  if (status === 'failed') return 'danger';
  if (status === 'partial') return 'warning';
  return 'neutral';
}

import type { ReactNode } from 'react';
import { useEffect } from 'react';
import { Button } from './Button';

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  subtitle?: string;
  children: ReactNode;
  footer?: ReactNode;
  width?: 'md' | 'lg';
}

export function Drawer({ open, onClose, title, subtitle, children, footer, width = 'md' }: Props) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onClose]);

  if (!open) return null;

  const maxW = width === 'lg' ? 'max-w-[560px]' : 'max-w-[480px]';

  return (
    <div className="fixed inset-0 z-50 flex justify-end">
      <button
        type="button"
        className="absolute inset-0 bg-black/40 backdrop-blur-[2px] animate-fade-in"
        aria-label="关闭"
        onClick={onClose}
      />
      <aside
        className={`relative h-full w-full ${maxW} bg-surface shadow-2xl flex flex-col animate-slide-in-right border-l border-border`}
        role="dialog"
        aria-modal
      >
        <div className="shrink-0 flex items-start justify-between gap-4 px-6 py-5 border-b border-border">
          <div>
            <h2 className="text-lg font-semibold text-text-primary">{title}</h2>
            {subtitle && <p className="text-sm text-text-secondary mt-0.5">{subtitle}</p>}
          </div>
          <button
            type="button"
            onClick={onClose}
            className="w-9 h-9 rounded-xl text-text-secondary hover:bg-surface-elevated hover:text-text-primary flex items-center justify-center transition-colors"
          >
            ✕
          </button>
        </div>

        <div className="flex-1 overflow-y-auto px-6 py-5">{children}</div>

        {footer && (
          <div className="shrink-0 px-6 py-4 border-t border-border bg-surface-elevated/40">{footer}</div>
        )}
      </aside>
    </div>
  );
}

export function DrawerFooter({
  onCancel,
  onSubmit,
  submitLabel,
  cancelLabel = '取消',
  hint,
}: {
  onCancel: () => void;
  onSubmit: () => void;
  submitLabel: string;
  cancelLabel?: string;
  hint?: string;
}) {
  return (
    <div className="space-y-3">
      <div className="flex gap-3">
        <Button variant="primary" className="flex-1" onClick={onSubmit}>{submitLabel}</Button>
        <Button variant="ghost" onClick={onCancel}>{cancelLabel}</Button>
      </div>
      {hint && <p className="text-xs text-text-muted">{hint}</p>}
    </div>
  );
}

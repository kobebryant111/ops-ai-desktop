import type { ReactNode } from 'react';
import { useEffect } from 'react';

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  subtitle?: string;
  children: ReactNode;
  footer?: ReactNode;
  headerAction?: ReactNode;
  size?: 'md' | 'lg' | 'xl';
}

const sizes = {
  md: 'max-w-lg',
  lg: 'max-w-3xl',
  xl: 'max-w-5xl',
};

export function Modal({ open, onClose, title, subtitle, children, footer, headerAction, size = 'lg' }: Props) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    document.body.style.overflow = 'hidden';
    window.addEventListener('keydown', onKey);
    return () => {
      document.body.style.overflow = '';
      window.removeEventListener('keydown', onKey);
    };
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 md:p-8">
      <button
        type="button"
        className="absolute inset-0 bg-black/45 backdrop-blur-[3px] animate-fade-in"
        aria-label="关闭"
        onClick={onClose}
      />
      <div
        className={`relative w-full ${sizes[size]} max-h-[92vh] bg-surface rounded-2xl shadow-2xl border border-border flex flex-col animate-scale-in`}
        role="dialog"
        aria-modal
      >
        <div className="shrink-0 flex items-start justify-between gap-4 px-6 py-5 border-b border-border">
          <div className="min-w-0">
            <h2 className="text-lg font-semibold text-text-primary truncate">{title}</h2>
            {subtitle && <p className="text-sm text-text-secondary mt-1">{subtitle}</p>}
          </div>
          <div className="flex items-center gap-2 shrink-0">
            {headerAction}
            <button
              type="button"
              onClick={onClose}
              className="w-9 h-9 rounded-xl text-text-secondary hover:bg-surface-elevated hover:text-text-primary flex items-center justify-center transition-colors"
              aria-label="关闭"
            >
              ✕
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto px-6 py-5">{children}</div>

        {footer && (
          <div className="shrink-0 px-6 py-4 border-t border-border bg-surface-elevated/40">{footer}</div>
        )}
      </div>
    </div>
  );
}

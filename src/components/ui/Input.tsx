import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import type { ChangeEvent, InputHTMLAttributes, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react';

const fieldClass =
  'w-full px-3.5 py-2.5 text-sm rounded-xl bg-surface-elevated border border-border text-text-primary placeholder:text-text-muted focus:outline-none focus:ring-2 focus:ring-accent/40 focus:border-accent transition-colors';

export function Input(props: InputHTMLAttributes<HTMLInputElement>) {
  const { className = '', type, ...rest } = props;
  const noSpinner = type === 'number' ? '[appearance:textfield] [&::-webkit-outer-spin-button]:appearance-none [&::-webkit-inner-spin-button]:appearance-none' : '';
  return <input className={`${fieldClass} ${noSpinner} ${className}`} type={type} {...rest} />;
}

export function Textarea(props: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  const { className = '', ...rest } = props;
  return <textarea className={`${fieldClass} resize-y min-h-[88px] ${className}`} {...rest} />;
}

interface SelectOption {
  value: string;
  label: React.ReactNode;
  disabled?: boolean;
}

function parseOptions(children: React.ReactNode): SelectOption[] {
  const out: SelectOption[] = [];
  React.Children.forEach(children, (child) => {
    if (!child) return;
    if (Array.isArray(child)) {
      out.push(...parseOptions(child));
      return;
    }
    if (React.isValidElement<{ value?: string | number; children?: React.ReactNode; disabled?: boolean }>(child)) {
      if (child.type === React.Fragment) {
        out.push(...parseOptions(child.props.children));
      } else {
        out.push({
          value: child.props.value !== undefined ? String(child.props.value) : '',
          label: child.props.children,
          disabled: child.props.disabled,
        });
      }
    }
  });
  return out;
}

export function Select(props: SelectHTMLAttributes<HTMLSelectElement>) {
  const { className = '', value, onChange, disabled, children, style } = props;
  const [open, setOpen] = useState(false);
  const [menuPos, setMenuPos] = useState<{ top: number; left: number; width: number }>({
    top: 0,
    left: 0,
    width: 0,
  });
  const rootRef = useRef<HTMLDivElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);

  const options = useMemo(() => parseOptions(children), [children]);
  const currentValue = value !== undefined && value !== null ? String(value) : '';
  const selected = options.find((o) => o.value === currentValue) || options[0];

  const updatePos = () => {
    if (!rootRef.current) return;
    const rect = rootRef.current.getBoundingClientRect();
    setMenuPos({
      top: rect.bottom + 6,
      left: rect.left,
      width: Math.max(rect.width, 160),
    });
  };

  useLayoutEffect(() => {
    if (open) updatePos();
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onDocMouseDown = (e: MouseEvent) => {
      const target = e.target as Node;
      const inRoot = rootRef.current?.contains(target);
      const inMenu = menuRef.current?.contains(target);
      if (!inRoot && !inMenu) {
        setOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false);
    };
    const onScrollOrResize = () => updatePos();
    document.addEventListener('mousedown', onDocMouseDown);
    document.addEventListener('keydown', onKeyDown);
    window.addEventListener('scroll', onScrollOrResize, true);
    window.addEventListener('resize', onScrollOrResize);
    return () => {
      document.removeEventListener('mousedown', onDocMouseDown);
      document.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('scroll', onScrollOrResize, true);
      window.removeEventListener('resize', onScrollOrResize);
    };
  }, [open]);

  const handleSelect = (opt: SelectOption) => {
    if (opt.disabled) return;
    setOpen(false);
    if (onChange) {
      const synthetic = {
        target: { value: opt.value },
        currentTarget: { value: opt.value },
      } as ChangeEvent<HTMLSelectElement>;
      onChange(synthetic);
    }
  };

  return (
    <div ref={rootRef} className={`relative ${className || 'w-full'}`} style={style}>
      <button
        type="button"
        disabled={disabled}
        onClick={() => !disabled && setOpen((v) => !v)}
        className={`w-full flex items-center justify-between gap-2 px-3.5 py-2.5 text-sm rounded-xl bg-surface-elevated border text-left transition-colors focus:outline-none focus:ring-2 focus:ring-accent/40 disabled:opacity-50 disabled:cursor-not-allowed ${
          open ? 'border-accent ring-2 ring-accent/40' : 'border-border hover:border-accent/40'
        }`}
      >
        <span className={`truncate ${selected?.value ? 'text-text-primary' : 'text-text-secondary'}`}>
          {selected ? selected.label : '请选择'}
        </span>
        <svg
          className={`w-4 h-4 shrink-0 text-text-muted transition-transform duration-150 ${open ? 'rotate-180 text-accent' : ''}`}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M6 9l6 6 6-6" />
        </svg>
      </button>

      {open &&
        createPortal(
          <div
            ref={menuRef}
            style={{ top: menuPos.top, left: menuPos.left, width: menuPos.width }}
            className="fixed z-[9999] rounded-xl bg-surface border border-border shadow-card py-1.5 max-h-60 overflow-y-auto"
          >
            {options.map((opt, idx) => {
              const isSelected = opt.value === currentValue;
              return (
                <button
                  key={`${opt.value}_${idx}`}
                  type="button"
                  disabled={opt.disabled}
                  onClick={() => handleSelect(opt)}
                  className={`w-full flex items-center justify-between gap-2 px-3.5 py-2 text-sm text-left transition-colors disabled:opacity-40 ${
                    isSelected
                      ? 'bg-accent/10 text-accent font-medium'
                      : 'text-text-primary hover:bg-surface-elevated'
                  }`}
                >
                  <span className="truncate">{opt.label}</span>
                  {isSelected && (
                    <svg className="w-3.5 h-3.5 shrink-0 text-accent" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5">
                      <path d="M20 6L9 17l-5-5" />
                    </svg>
                  )}
                </button>
              );
            })}
          </div>,
          document.body,
        )}
    </div>
  );
}

export function SegmentSelect<T extends string>({
  value,
  onChange,
  options,
}: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: string }[];
}) {
  return (
    <div className="flex gap-1 p-1 rounded-xl bg-surface-elevated border border-border">
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          onClick={() => onChange(o.value)}
          className={`flex-1 min-w-0 px-3 py-2 rounded-lg text-sm font-medium transition-all ${
            value === o.value
              ? 'bg-accent text-white shadow-glow'
              : 'text-text-secondary hover:text-text-primary hover:bg-surface'
          }`}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function ReadOnlyValue({ value, placeholder }: { value?: string; placeholder?: string }) {
  return (
    <div
      className={`w-full px-3.5 py-2.5 text-sm rounded-xl border border-border ${
        value ? 'bg-surface-elevated/60 text-text-primary' : 'bg-surface-elevated/30 text-text-muted italic'
      }`}
    >
      {value || placeholder || '—'}
    </div>
  );
}

export function Label({ children, className = '' }: { children: React.ReactNode; className?: string }) {
  return <span className={`block text-xs font-medium text-text-secondary mb-1.5 ${className}`}>{children}</span>;
}

export function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <label className="block">
      <Label>{label}</Label>
      {children}
    </label>
  );
}

import type { InputHTMLAttributes, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react';

const fieldClass =
  'w-full px-3.5 py-2.5 text-sm rounded-xl bg-surface-elevated border border-border text-text-primary placeholder:text-text-muted focus:outline-none focus:ring-2 focus:ring-accent/40 focus:border-accent transition-colors';

const selectClass =
  'w-full px-3.5 py-2.5 text-sm rounded-xl bg-surface-elevated border border-border text-text-primary focus:outline-none focus:ring-2 focus:ring-accent/40 focus:border-accent transition-colors appearance-none cursor-pointer bg-[length:16px] bg-[right_12px_center] bg-no-repeat pr-10';

export function Input(props: InputHTMLAttributes<HTMLInputElement>) {
  const { className = '', type, ...rest } = props;
  const noSpinner = type === 'number' ? '[appearance:textfield] [&::-webkit-outer-spin-button]:appearance-none [&::-webkit-inner-spin-button]:appearance-none' : '';
  return <input className={`${fieldClass} ${noSpinner} ${className}`} type={type} {...rest} />;
}

export function Textarea(props: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea className={`${fieldClass} resize-y min-h-[88px] ${props.className || ''}`} {...props} />;
}

export function Select(props: SelectHTMLAttributes<HTMLSelectElement>) {
  return (
    <select
      className={`${selectClass} ${props.className || ''}`}
      style={{
        backgroundImage: `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='16' viewBox='0 0 24 24' fill='none' stroke='%239ca3af' stroke-width='2'%3E%3Cpath d='M6 9l6 6 6-6'/%3E%3C/svg%3E")`,
        ...props.style,
      }}
      {...props}
    />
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

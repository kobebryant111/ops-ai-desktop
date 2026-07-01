interface Props {
  label: string;
  value: string | number;
  icon?: React.ReactNode;
}

export function StatCard({ label, value, icon }: Props) {
  return (
    <div className="bg-surface rounded-2xl p-5 shadow-card flex items-start justify-between gap-3">
      <div>
        <p className="text-xs font-medium text-text-secondary uppercase tracking-wide">{label}</p>
        <p className="text-3xl font-semibold text-text-primary mt-2 tabular-nums">{value}</p>
      </div>
      {icon && (
        <div className="w-10 h-10 rounded-xl bg-accent/15 text-accent flex items-center justify-center shrink-0">
          {icon}
        </div>
      )}
    </div>
  );
}

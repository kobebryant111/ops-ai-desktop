import type { ReactNode } from 'react';
import { Badge } from '../ui/Badge';

export interface ScenarioCardItem {
  id: string;
  title: string;
  description: string;
  meta?: string;
}

interface Props {
  items: ScenarioCardItem[];
  selectedId: string;
  onSelect: (id: string) => void;
  disabled?: boolean;
  sectionTitle: string;
  sectionHint?: string;
  renderIcon?: (id: string, active: boolean) => ReactNode;
}

export function ScenarioCardGrid({
  items,
  selectedId,
  onSelect,
  disabled,
  sectionTitle,
  sectionHint,
  renderIcon,
}: Props) {
  return (
    <section className="space-y-2">
      <div>
        <h3 className="text-sm font-medium text-text-secondary m-0">{sectionTitle}</h3>
        {sectionHint && <p className="text-xs text-text-muted mt-1 mb-0">{sectionHint}</p>}
      </div>
      <div className={`grid gap-2.5 ${items.length <= 2 ? 'grid-cols-1 sm:grid-cols-2' : 'grid-cols-1 sm:grid-cols-2 xl:grid-cols-3'}`}>
        {items.map((item) => {
          const active = item.id === selectedId;
          return (
            <button
              key={item.id}
              type="button"
              disabled={disabled}
              onClick={() => onSelect(item.id)}
              className={`group text-left rounded-xl border px-4 py-3 transition-colors disabled:opacity-50 ${
                active
                  ? 'border-accent bg-accent/5'
                  : 'border-border bg-surface hover:border-accent/25 hover:bg-surface-elevated/50'
              }`}
            >
              <div className="flex items-center gap-3">
                <div className={`w-9 h-9 rounded-lg flex items-center justify-center shrink-0 ${
                  active ? 'bg-accent text-white' : 'bg-surface-elevated text-accent'
                }`}>
                  {renderIcon?.(item.id, active)}
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <h4 className={`font-medium text-sm m-0 truncate ${active ? 'text-accent' : 'text-text-primary'}`}>
                      {item.title}
                    </h4>
                    {active && <Badge variant="info">已选</Badge>}
                  </div>
                  <p className="text-xs text-text-muted m-0 mt-0.5 line-clamp-1">{item.description}</p>
                </div>
              </div>
            </button>
          );
        })}
      </div>
    </section>
  );
}

import { useEffect, useRef } from 'react';
import { MarkdownView } from '../MarkdownView';
import { Button } from '../ui/Button';
import { Modal } from '../ui/Modal';

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  subtitle?: string;
  markdown: string;
  editing: boolean;
  onEditingChange: (editing: boolean) => void;
  onChange: (markdown: string) => void;
  onRestore?: () => void;
  dirty?: boolean;
  disabled?: boolean;
}

export function PlanEditorModal({
  open,
  onClose,
  title,
  subtitle,
  markdown,
  editing,
  onEditingChange,
  onChange,
  onRestore,
  dirty,
  disabled,
}: Props) {
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);

  useEffect(() => {
    if (open && editing) {
      requestAnimationFrame(() => textareaRef.current?.focus());
    }
  }, [open, editing]);

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={title}
      subtitle={subtitle}
      size="xl"
      footer={(
        <div className="flex flex-wrap items-center justify-between gap-3">
          <p className="text-xs text-text-muted m-0">仅允许只读 SSH 命令，禁止 rm / kill / 写操作</p>
          <div className="flex flex-wrap gap-2">
            {editing ? (
              <Button size="sm" variant="primary" onClick={() => onEditingChange(false)}>完成编辑</Button>
            ) : (
              <Button size="sm" variant="secondary" onClick={() => onEditingChange(true)} disabled={disabled}>
                编辑
              </Button>
            )}
            {onRestore && (
              <Button size="sm" variant="ghost" onClick={onRestore} disabled={!dirty || disabled}>
                恢复默认
              </Button>
            )}
            <Button size="sm" variant="ghost" onClick={onClose}>关闭</Button>
          </div>
        </div>
      )}
    >
      {editing ? (
        <textarea
          ref={textareaRef}
          value={markdown}
          disabled={disabled}
          onChange={(e) => onChange(e.target.value)}
          className="w-full min-h-[420px] px-4 py-3 text-[13px] font-mono leading-6 rounded-xl border border-accent/30 bg-surface-elevated/40 focus:outline-none focus:ring-2 focus:ring-accent/20 resize-y"
          spellCheck={false}
        />
      ) : (
        <div className="rounded-xl border border-border bg-surface-elevated/30 px-5 py-4 max-h-[60vh] overflow-auto">
          <MarkdownView content={markdown} className="plan-markdown" />
        </div>
      )}
    </Modal>
  );
}

import React from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';

const STATUS_PILLS: Record<string, string> = {
  正常: 'bg-success/15 text-success',
  健康: 'bg-success/15 text-success',
  低: 'bg-success/15 text-success',
  低风险: 'bg-success/15 text-success',
  关注: 'bg-warning/15 text-warning',
  亚健康: 'bg-warning/15 text-warning',
  中: 'bg-warning/15 text-warning',
  中风险: 'bg-warning/15 text-warning',
  异常: 'bg-danger/15 text-danger',
  高: 'bg-danger/15 text-danger',
  高风险: 'bg-danger/15 text-danger',
};

function extractPlainText(node: React.ReactNode): string {
  if (typeof node === 'string' || typeof node === 'number') return String(node);
  if (Array.isArray(node)) return node.map(extractPlainText).join('');
  if (React.isValidElement<{ children?: React.ReactNode }>(node)) {
    return extractPlainText(node.props.children);
  }
  return '';
}

export function MarkdownView({ content, className = '' }: { content: string; className?: string }) {
  return (
    <div className={`markdown-body text-sm ${className}`}>
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        components={{
          table: ({ children }) => (
            <div className="overflow-x-auto my-3 rounded-xl border border-border bg-surface">
              <table>{children}</table>
            </div>
          ),
          td: ({ children }) => {
            const text = extractPlainText(children).trim();
            const pillClass = STATUS_PILLS[text];
            if (pillClass) {
              return (
                <td className="whitespace-nowrap">
                  <span className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium whitespace-nowrap ${pillClass}`}>
                    {text}
                  </span>
                </td>
              );
            }
            return <td>{children}</td>;
          },
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}

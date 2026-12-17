export function safeFilename(title: string, createdAt: string, ext = 'md') {
  const base = title.replace(/[\\/:*?"<>|]/g, '_').replace(/\s+/g, '_').slice(0, 80);
  const date = createdAt.slice(0, 10);
  return `${base}_${date}.${ext}`;
}

export function downloadTextFile(filename: string, content: string, mime = 'text/markdown;charset=utf-8') {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
}

function escapeHtml(s: string) {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

function markdownToSimpleHtml(md: string): string {
  const lines = md.split('\n');
  const out: string[] = [];
  let inCode = false;
  for (const raw of lines) {
    if (raw.trim().startsWith('```')) {
      out.push(inCode ? '</pre>' : '<pre style="background:#f5f5f5;padding:10px;border-radius:6px;overflow-x:auto;">');
      inCode = !inCode;
      continue;
    }
    if (inCode) {
      out.push(escapeHtml(raw));
      continue;
    }
    const line = raw.trim();
    if (!line) {
      out.push('<br/>');
    } else if (line.startsWith('### ')) {
      out.push(`<h3>${escapeHtml(line.slice(4))}</h3>`);
    } else if (line.startsWith('## ')) {
      out.push(`<h2>${escapeHtml(line.slice(3))}</h2>`);
    } else if (line.startsWith('# ')) {
      out.push(`<h1>${escapeHtml(line.slice(2))}</h1>`);
    } else if (line.startsWith('> ')) {
      out.push(`<blockquote style="border-left:3px solid #6366f1;padding-left:10px;color:#555;">${escapeHtml(line.slice(2))}</blockquote>`);
    } else {
      const formatted = escapeHtml(line).replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>');
      out.push(`<p style="margin:4px 0;">${formatted}</p>`);
    }
  }
  if (inCode) out.push('</pre>');
  return out.join('\n');
}

export function exportReportHtml(title: string, createdAt: string, markdown: string) {
  const html = `<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<title>${escapeHtml(title)}</title>
<style>
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; max-width: 900px; margin: 40px auto; padding: 0 20px; color: #1f2937; line-height: 1.65; }
  h1, h2, h3 { color: #111827; margin-top: 24px; }
  .meta { color: #6b7280; font-size: 13px; margin-bottom: 24px; border-bottom: 1px solid #e5e7eb; padding-bottom: 12px; }
</style>
</head>
<body>
  <h1>${escapeHtml(title)}</h1>
  <div class="meta">生成时间：${escapeHtml(createdAt)} · Ops AI Desktop</div>
  ${markdownToSimpleHtml(markdown)}
</body>
</html>`;
  downloadTextFile(safeFilename(title, createdAt, 'html'), html, 'text/html;charset=utf-8');
}

export function exportReportWord(title: string, createdAt: string, markdown: string) {
  const doc = `<html xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:w="urn:schemas-microsoft-com:office:word" xmlns="http://www.w3.org/TR/REC-html40">
<head><meta charset="utf-8" /><title>${escapeHtml(title)}</title></head>
<body style="font-family:微软雅黑, sans-serif;line-height:1.6;">
  <h1>${escapeHtml(title)}</h1>
  <p style="color:#666;font-size:12px;">生成时间：${escapeHtml(createdAt)} · Ops AI Desktop</p>
  <hr/>
  ${markdownToSimpleHtml(markdown)}
</body>
</html>`;
  downloadTextFile(safeFilename(title, createdAt, 'doc'), doc, 'application/msword;charset=utf-8');
}

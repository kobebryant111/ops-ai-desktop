import { listen } from '@tauri-apps/api/event';
import { api } from '../api/tauri';
import type { DiagnosisResult } from '../types';

export type StepProgress = { id: string; title: string; status: string; error?: string };

export function getReportMarkdown(result: DiagnosisResult | null): string {
  if (!result) return '';
  const raw = result as DiagnosisResult & { reportMarkdown?: string };
  return (result.report_markdown || raw.reportMarkdown || '').trim();
}

export function waitForStatus(
  diagnosisId: string,
  until: string[],
  onTick: (status: string, steps: StepProgress[]) => void,
  onChunk?: (fullText: string) => void,
): Promise<void> {
  return new Promise((resolve, reject) => {
    let settled = false;
    let unlistenProgress: (() => void) | null = null;
    let unlistenChunk: (() => void) | null = null;
    let timer = 0;

    const cleanup = () => {
      if (timer) clearInterval(timer);
      unlistenProgress?.();
      unlistenChunk?.();
    };

    const handleStatus = async (status: string, steps: StepProgress[]) => {
      if (settled) return;
      onTick(status, steps);
      if (until.includes(status)) {
        settled = true;
        cleanup();
        resolve();
      } else if (status === 'failed' || status === 'cancelled') {
        settled = true;
        cleanup();
        try {
          const res = await api.getDiagnosisResult(diagnosisId);
          reject(new Error(res.error_message || (status === 'cancelled' ? '诊断已取消' : '诊断失败')));
        } catch (e) {
          reject(e);
        }
      }
    };

    listen<{ diagnosis_id: string; status: string; steps: StepProgress[] }>('diagnosis:progress', (event) => {
      if (event.payload.diagnosis_id === diagnosisId) {
        void handleStatus(event.payload.status, event.payload.steps);
      }
    }).then((unlisten) => {
      if (settled) unlisten();
      else unlistenProgress = unlisten;
    }).catch(() => {});

    if (onChunk) {
      listen<{ diagnosis_id: string; chunk: string; full_text: string }>('diagnosis:chunk', (event) => {
        if (!settled && event.payload.diagnosis_id === diagnosisId) {
          onChunk(event.payload.full_text);
        }
      }).then((unlisten) => {
        if (settled) unlisten();
        else unlistenChunk = unlisten;
      }).catch(() => {});
    }

    // Fallback poll at 1500ms in case an event is missed
    timer = window.setInterval(async () => {
      try {
        const st = await api.getDiagnosisStatus(diagnosisId);
        await handleStatus(st.status, st.steps);
      } catch (e) {
        if (!settled) {
          settled = true;
          cleanup();
          reject(e);
        }
      }
    }, 1500);
  });
}

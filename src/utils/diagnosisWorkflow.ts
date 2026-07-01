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
): Promise<void> {
  return new Promise((resolve, reject) => {
    const timer = window.setInterval(async () => {
      try {
        const st = await api.getDiagnosisStatus(diagnosisId);
        onTick(st.status, st.steps);
        if (until.includes(st.status)) {
          clearInterval(timer);
          resolve();
        } else if (st.status === 'failed') {
          clearInterval(timer);
          const res = await api.getDiagnosisResult(diagnosisId);
          reject(new Error(res.error_message || '诊断失败'));
        }
      } catch (e) {
        clearInterval(timer);
        reject(e);
      }
    }, 500);
  });
}

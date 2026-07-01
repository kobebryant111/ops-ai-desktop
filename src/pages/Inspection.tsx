import { Badge } from '../components/ui/Badge';
import { Card } from '../components/ui/Card';

export function InspectionPage() {
  return (
    <div className="max-w-lg mx-auto mt-12">
      <Card className="text-center py-16">
        <div className="text-5xl mb-4 opacity-40">◎</div>
        <h2 className="font-semibold text-xl m-0 text-text-primary">批量巡检</h2>
        <p className="text-text-secondary mt-3 text-sm leading-relaxed max-w-sm mx-auto">
          多服务器定时/批量健康检查与汇总报告。单台体检请使用「AI 诊断」，故障根因请使用「AI 故障分析」。
        </p>
        <Badge variant="info" className="mt-6 inline-block">规划中</Badge>
      </Card>
    </div>
  );
}

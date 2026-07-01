import { useState } from 'react';
import { AppShell } from './components/layout/AppShell';
import { DashboardPage } from './pages/Dashboard';
import { FaultAnalysisPage } from './pages/FaultAnalysis';
import { HealthDiagnosisPage } from './pages/HealthDiagnosis';
import { InspectionPage } from './pages/Inspection';
import { ReportsPage } from './pages/Reports';
import { ResourcesPage } from './pages/Resources';
import { ServersPage } from './pages/Servers';
import { SettingsPage } from './pages/Settings';
import type { NavContext, TabId } from './types';

function App() {
  const [tab, setTab] = useState<TabId>('dashboard');
  const [nav, setNav] = useState<NavContext>({});
  const [settingsOpen, setSettingsOpen] = useState(false);

  const handleNav = (next: TabId | 'settings') => {
    if (next === 'settings') {
      setSettingsOpen(true);
      return;
    }
    setSettingsOpen(false);
    setTab(next);
  };

  return (
    <AppShell active={settingsOpen ? 'settings' : tab} onNavigate={handleNav}>
      {settingsOpen ? (
        <SettingsPage onClose={() => setSettingsOpen(false)} />
      ) : (
        <>
          {tab === 'dashboard' && (
            <DashboardPage
              onNavigate={(t, ctx) => {
                if (t === 'settings') {
                  setSettingsOpen(true);
                  return;
                }
                setNav(ctx || {});
                setTab(t);
              }}
            />
          )}
          {tab === 'servers' && <ServersPage />}
          {tab === 'resources' && <ResourcesPage initialServerId={nav.serverId} />}
          {tab === 'diagnosis' && <HealthDiagnosisPage nav={nav} />}
          {tab === 'fault_analysis' && <FaultAnalysisPage nav={nav} />}
          {tab === 'inspection' && <InspectionPage />}
          {tab === 'reports' && <ReportsPage initialReportId={nav.reportId} />}
        </>
      )}
    </AppShell>
  );
}

export default App;

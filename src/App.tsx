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
      {settingsOpen && <SettingsPage onClose={() => setSettingsOpen(false)} />}
      {!settingsOpen && tab === 'dashboard' && (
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
      {!settingsOpen && tab === 'servers' && <ServersPage />}
      {!settingsOpen && tab === 'resources' && <ResourcesPage initialServerId={nav.serverId} />}
      {!settingsOpen && tab === 'reports' && <ReportsPage initialReportId={nav.reportId} />}

      {/* Keep long-running diagnosis & inspection pages mounted so in-progress state persists across tab switches */}
      <div className={!settingsOpen && tab === 'diagnosis' ? '' : 'hidden'}>
        <HealthDiagnosisPage nav={nav} active={!settingsOpen && tab === 'diagnosis'} />
      </div>
      <div className={!settingsOpen && tab === 'fault_analysis' ? '' : 'hidden'}>
        <FaultAnalysisPage nav={nav} active={!settingsOpen && tab === 'fault_analysis'} />
      </div>
      <div className={!settingsOpen && tab === 'inspection' ? '' : 'hidden'}>
        <InspectionPage active={!settingsOpen && tab === 'inspection'} />
      </div>
    </AppShell>
  );
}

export default App;

import { useCallback, useEffect, useMemo, useState } from "react";
import {
  DiagnosticsReport,
  FixResult,
  Locale,
} from "./types/diagnostics";
import {
  apiApplyFix,
  apiCheckChromeRunning,
  apiForceCloseChrome,
  apiLaunchChromeOverride,
  apiRestoreBackup,
  apiRunDiagnostics,
  isTauriRuntime,
} from "./utils/tauriBridge";
import { t } from "./i18n/dict";
import { buildStages, pickInitialStage, StageId } from "./utils/stages";
import { TitleBar } from "./components/TitleBar";
import { VerdictHeader } from "./components/VerdictHeader";
import { StageWorkspace } from "./components/StageWorkspace";
import { BackupPanel } from "./components/BackupPanel";
import { ShareCardPanel } from "./components/ShareCardPanel";
import { ModalDialog } from "./components/ModalDialog";

type ActiveModal = "backups" | "share" | null;

export function App() {
  const [locale, setLocale] = useState<Locale>("zh");
  const [activeModal, setActiveModal] = useState<ActiveModal>(null);
  const [report, setReport] = useState<DiagnosticsReport | null>(null);
  const [selectedStageId, setSelectedStageId] = useState<StageId>("network");
  const [scanAnimKey, setScanAnimKey] = useState(0);
  const [loading, setLoading] = useState(true);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [fixNotice, setFixNotice] = useState<FixResult | null>(null);
  const [fixing, setFixing] = useState(false);
  const [closingChrome, setClosingChrome] = useState(false);
  const [confirmKill, setConfirmKill] = useState(false);
  const [setEnUsLocale, setSetEnUsLocale] = useState(false);
  const [restoringId, setRestoringId] = useState<string | null>(null);
  const [showDemoBanner, setShowDemoBanner] = useState(() => !isTauriRuntime());

  const copy = t(locale);

  const loadDiagnostics = useCallback(async () => {
    setLoading(true);
    setErrorMsg(null);
    try {
      const data = await apiRunDiagnostics();
      setReport(data);
      setScanAnimKey((k) => k + 1);
      // pickInitialStage inspects status only, which is locale-independent
      const computedStages = buildStages(data, "zh");
      setSelectedStageId(pickInitialStage(computedStages));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadDiagnostics();
  }, [loadDiagnostics]);

  // Poll Chrome running state every 2s when open
  useEffect(() => {
    if (!report?.chromeRunning || !isTauriRuntime()) return;
    const timer = window.setInterval(async () => {
      try {
        const state = await apiCheckChromeRunning();
        if (!state.running || state.count !== report.chromeProcessCount) {
          setReport((prev) =>
            prev
              ? {
                  ...prev,
                  chromeRunning: state.running,
                  chromeProcessCount: state.count,
                }
              : prev
          );
          if (!state.running) {
            void loadDiagnostics();
          }
        }
      } catch {
        // Ignore transient poll error
      }
    }, 2000);
    return () => window.clearInterval(timer);
  }, [report?.chromeRunning, report?.chromeProcessCount, loadDiagnostics]);

  const handleApplyFix = async () => {
    setFixing(true);
    setFixNotice(null);
    try {
      const res = await apiApplyFix(setEnUsLocale);
      setFixNotice(res);
      await loadDiagnostics();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setFixing(false);
    }
  };

  const handleForceCloseChrome = async () => {
    setClosingChrome(true);
    setConfirmKill(false);
    setErrorMsg(null);
    try {
      await apiForceCloseChrome();
      await loadDiagnostics();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setClosingChrome(false);
    }
  };

  const handleRestore = async (backupId: string) => {
    setRestoringId(backupId);
    setFixNotice(null);
    try {
      const res = await apiRestoreBackup(backupId);
      setFixNotice(res);
      setActiveModal(null);
      await loadDiagnostics();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setRestoringId(null);
    }
  };

  const stages = useMemo(
    () => (report ? buildStages(report, locale) : []),
    [report, locale]
  );

  // Show Chrome quit helper in verdict header only when Chrome blocks a pending repair
  const showChromeQuitPrompt = Boolean(
    report?.chromeRunning && report.fixableIssuesCount > 0
  );

  return (
    <div className="instrument-shell">
      <TitleBar
        locale={locale}
        onLocaleChange={setLocale}
        chromeVersion={report?.chromeVersion ?? null}
        overallStatus={report?.overallStatus ?? null}
        backupCount={report?.backups.length ?? 0}
        scanning={loading}
        onRescan={loadDiagnostics}
        onOpenBackups={() => setActiveModal("backups")}
        onOpenShare={() => setActiveModal("share")}
      />

      <main className="workspace-body">
        {loading && !report ? (
          <div className="full-pane" aria-busy="true">
            <div className="skeleton" style={{ height: 32, width: "36%" }} />
            <div
              className="skeleton"
              style={{ height: 74, width: "100%", marginTop: 14 }}
            />
            <div
              className="skeleton"
              style={{ height: 220, width: "100%", marginTop: 14 }}
            />
          </div>
        ) : report ? (
          <>
            <VerdictHeader
              report={report}
              locale={locale}
              fixing={fixing}
              closingChrome={closingChrome}
              confirmKill={confirmKill}
              onSetConfirmKill={setConfirmKill}
              setEnUsLocale={setEnUsLocale}
              onSetEnUsLocaleChange={setSetEnUsLocale}
              showChromeQuitPrompt={showChromeQuitPrompt}
              onApplyFix={handleApplyFix}
              onForceCloseChrome={handleForceCloseChrome}
              onLaunchChrome={() => void apiLaunchChromeOverride()}
              fixNotice={fixNotice}
              errorMsg={errorMsg}
              showDemoBanner={showDemoBanner}
              onDismissDemo={() => setShowDemoBanner(false)}
            />

            <StageWorkspace
              report={report}
              stages={stages}
              selectedStageId={selectedStageId}
              onSelectStage={setSelectedStageId}
              scanAnimKey={scanAnimKey}
              locale={locale}
              fixing={fixing}
              closingChrome={closingChrome}
              setEnUsLocale={setEnUsLocale}
              onSetEnUsLocaleChange={setSetEnUsLocale}
              onApplyFix={handleApplyFix}
              onForceCloseChrome={handleForceCloseChrome}
              onLaunchChrome={() => void apiLaunchChromeOverride()}
            />

            <ModalDialog
              open={activeModal === "backups"}
              title={copy.backupsHeading}
              subtitle={copy.backupsSubtitle}
              onClose={() => setActiveModal(null)}
            >
              <BackupPanel
                backups={report.backups}
                chromeRunning={report.chromeRunning}
                closingChrome={closingChrome}
                restoringId={restoringId}
                locale={locale}
                onRestore={handleRestore}
                onForceCloseChrome={handleForceCloseChrome}
              />
            </ModalDialog>

            <ModalDialog
              open={activeModal === "share"}
              title={copy.shareHeading}
              subtitle={copy.shareSubtitle}
              onClose={() => setActiveModal(null)}
              wide
            >
              <ShareCardPanel report={report} locale={locale} />
            </ModalDialog>
          </>
        ) : null}
      </main>
    </div>
  );
}

export default App;

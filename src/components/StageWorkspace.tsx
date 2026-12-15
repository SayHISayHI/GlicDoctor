import { useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  ExternalLink,
  Loader2,
  Power,
  Wrench,
} from "lucide-react";
import { CheckStatus, DiagnosticsReport, Locale } from "../types/diagnostics";
import { t } from "../i18n/dict";
import { DiagnosticStage, StageId } from "../utils/stages";
import { apiOpenExternalUrl } from "../utils/tauriBridge";

interface StageWorkspaceProps {
  report: DiagnosticsReport;
  stages: DiagnosticStage[];
  selectedStageId: StageId;
  onSelectStage: (id: StageId) => void;
  scanAnimKey: number;
  locale: Locale;
  fixing: boolean;
  closingChrome: boolean;
  setEnUsLocale: boolean;
  onSetEnUsLocaleChange: (v: boolean) => void;
  onApplyFix: () => void;
  onForceCloseChrome: () => void;
  onLaunchChrome: () => void;
}

function statusWord(status: CheckStatus, locale: Locale): string {
  const copy = t(locale);
  switch (status) {
    case "pass":
      return copy.statusPass;
    case "warn":
      return copy.statusWarn;
    case "fail":
      return copy.statusFail;
    case "info":
      return copy.statusInfo;
  }
}

export function StageWorkspace({
  report,
  stages,
  selectedStageId,
  onSelectStage,
  scanAnimKey,
  locale,
  fixing,
  closingChrome,
  setEnUsLocale,
  onSetEnUsLocaleChange,
  onApplyFix,
  onForceCloseChrome,
  onLaunchChrome,
}: StageWorkspaceProps) {
  const copy = t(locale);
  const [techExpanded, setTechExpanded] = useState(false);

  const selectedStage =
    stages.find((s) => s.id === selectedStageId) ?? stages[0];

  const showCacheMaintenance =
    selectedStage.id === "local_lock" &&
    report.fixableIssuesCount === 0 &&
    report.hasCnCache;

  return (
    <div className="master-detail">
      {/* Left Rail: Flat Frameless Nav List */}
      <nav className="stage-rail" aria-label={copy.stagesHeading}>
        <div className="stage-list">
          {stages.map((stage, idx) => {
            const active = stage.id === selectedStage.id;
            const showFlag = stage.status === "fail" || stage.status === "warn";
            return (
              <button
                key={`${scanAnimKey}-${stage.id}`}
                type="button"
                className="stage-item animate-in"
                style={{ animationDelay: `${idx * 35}ms` }}
                aria-pressed={active}
                onClick={() => {
                  onSelectStage(stage.id);
                  setTechExpanded(false);
                }}
              >
                <div className="stage-item-top">
                  <div className="stage-item-title-wrap">
                    <span className="stage-num">{stage.indexLabel}</span>
                    <span className="stage-item-title">{stage.title}</span>
                  </div>
                  <span className={`stage-item-status ${stage.status}`}>
                    {showFlag && <span>{statusWord(stage.status, locale)}</span>}
                    <span className={`led ${stage.status}`} aria-hidden="true" />
                  </span>
                </div>
                <div className="stage-item-caption">{stage.caption}</div>
              </button>
            );
          })}
        </div>
      </nav>

      {/* Right Pane: Crisp Editorial Detail View */}
      <section className="stage-detail" aria-label={selectedStage.title}>
        <div className="inspector-title-row">
          <div className="inspector-title-wrap">
            <span className="stage-index-tag">{selectedStage.indexLabel}</span>
            <h2 className="inspector-title">{selectedStage.title}</h2>
          </div>
          <span className={`inspector-status-label ${selectedStage.status}`}>
            <span className={`led ${selectedStage.status}`} aria-hidden="true" />
            <span>{statusWord(selectedStage.status, locale)}</span>
          </span>
        </div>

        <p className="inspector-summary">{selectedStage.explanation}</p>

        {/* Hairline Spec Sheet */}
        {selectedStage.friendlyRows.length > 0 && (
          <div className="spec-sheet">
            {selectedStage.friendlyRows.map((row) => (
              <div key={row.key} className="spec-line">
                <div className="spec-k">{row.key}</div>
                <div className="spec-v">{row.value}</div>
                <div className={`spec-badge ${row.status}`}>
                  <span className={`led ${row.status}`} aria-hidden="true" />
                  <span>{statusWord(row.status, locale)}</span>
                </div>
              </div>
            ))}
          </div>
        )}

        {/* Stage 1: Unified Hardware Endpoint Meter Strip */}
        {selectedStage.id === "network" &&
          report.network.endpoints.length > 0 && (
            <div className="endpoint-strip" aria-label="Google Endpoints">
              {report.network.endpoints.map((ep, idx) => (
                <div key={ep.name} className="endpoint-cell">
                  <div className="endpoint-cell-top">
                    <span>
                      <span className="endpoint-cell-ch">0{idx + 1} </span>
                      {ep.name}
                    </span>
                    <span
                      className={`led ${ep.reachable ? "pass" : "fail"}`}
                      aria-hidden="true"
                    />
                  </div>
                  <div className="endpoint-cell-ms">
                    {ep.reachable
                      ? `${ep.latencyMs ?? 0} ms`
                      : locale === "zh"
                      ? "超时"
                      : "Timeout"}
                  </div>
                </div>
              ))}
            </div>
          )}

        {/* Stage 2: Optional Cache Cleanup */}
        {showCacheMaintenance && (
          <div className="inline-action-strip">
            <label className="checkbox-inline">
              <input
                type="checkbox"
                checked={setEnUsLocale}
                onChange={(e) => onSetEnUsLocaleChange(e.target.checked)}
              />
              <span>{copy.setEnUsLocaleLabel}</span>
            </label>
            <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
              <button
                type="button"
                className="btn"
                disabled={report.chromeRunning || fixing}
                onClick={onApplyFix}
              >
                {fixing ? (
                  <Loader2 size={13} className="spin" aria-hidden="true" />
                ) : (
                  <Wrench size={13} aria-hidden="true" />
                )}
                <span>
                  {fixing
                    ? copy.fixing
                    : report.chromeRunning
                    ? copy.closeChromeFirst
                    : copy.resetRegionCache}
                </span>
              </button>
              {report.chromeRunning && (
                <button
                  type="button"
                  className="btn"
                  disabled={closingChrome}
                  onClick={onForceCloseChrome}
                >
                  <Power size={13} aria-hidden="true" />
                  <span>
                    {closingChrome ? copy.closingChrome : copy.forceCloseChrome}
                  </span>
                </button>
              )}
            </div>
          </div>
        )}

        {/* Stage 3: Profiles & Google Account Region (Zero Pill Tag Clutter) */}
        {selectedStage.id === "profiles" && (
          <>
            <div className="profile-rows">
              {report.profiles.map((p) => {
                const unlocked =
                  p.isGlicEligible === true && p.previouslyNotAllowed !== true;
                const isManaged =
                  Boolean(p.hostedDomain) &&
                  p.hostedDomain !== "NO_HOSTED_DOMAIN";

                return (
                  <div key={p.dirName} className="profile-row">
                    <div className="profile-row-left">
                      <div className="profile-name-line">
                        <span className="profile-name">{p.displayName}</span>
                        <span className="profile-sub-mono">{p.dirName}</span>
                        <span className="profile-sub-dot">·</span>
                        <span className="profile-sub-text">
                          {isManaged ? p.hostedDomain : copy.personalAccount}
                        </span>
                      </div>
                      <div className="profile-meta-line">
                        <span>{unlocked ? copy.eligibleYes : copy.eligibleNo}</span>
                        <span>·</span>
                        <span>
                          {p.previouslyNotAllowed === true
                            ? copy.blockedYes
                            : p.previouslyNotAllowed === false
                            ? copy.blockedNo
                            : copy.unknown}
                        </span>
                        <span>·</span>
                        <span className="mono">{p.languages}</span>
                      </div>
                    </div>
                    <span className={`spec-badge ${p.status}`}>
                      <span className={`led ${p.status}`} aria-hidden="true" />
                      <span>{statusWord(p.status, locale)}</span>
                    </span>
                  </div>
                );
              })}
            </div>

            <div className="account-verify-block">
              <div className="account-verify-title">{copy.accountHeading}</div>
              <div className="account-verify-desc">{copy.accountHint}</div>
              <div className="link-row">
                <button
                  type="button"
                  className="inline-link-btn"
                  onClick={() =>
                    void apiOpenExternalUrl("https://policies.google.com/terms")
                  }
                >
                  <span>{copy.openTermsPage}</span>
                  <ExternalLink size={11} aria-hidden="true" />
                </button>
                <button
                  type="button"
                  className="inline-link-btn"
                  onClick={() =>
                    void apiOpenExternalUrl("https://pay.google.com")
                  }
                >
                  <span>{copy.openPayPage}</span>
                  <ExternalLink size={11} aria-hidden="true" />
                </button>
              </div>
            </div>
          </>
        )}

        {/* Stage 4: Runtime Next Step Guidance */}
        {selectedStage.id === "runtime" && (
          <div className="inline-action-strip">
            {report.chromeRunning && report.fixableIssuesCount === 0 ? (
              <>
                <div style={{ fontSize: 12, color: "var(--ink-secondary)" }}>
                  {copy.readyActionHint}
                </div>
                <div>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => onSelectStage("profiles")}
                  >
                    <span>{copy.goToAccountVerify}</span>
                  </button>
                </div>
              </>
            ) : report.chromeRunning && report.fixableIssuesCount > 0 ? (
              <>
                <div style={{ fontSize: 12, color: "var(--ink-secondary)" }}>
                  {copy.chromeTrayHint}
                </div>
                <div>
                  <button
                    type="button"
                    className="btn"
                    disabled={closingChrome}
                    onClick={onForceCloseChrome}
                  >
                    <Power size={13} aria-hidden="true" />
                    <span>
                      {closingChrome ? copy.closingChrome : copy.forceCloseChrome}
                    </span>
                  </button>
                </div>
              </>
            ) : (
              <div>
                <button
                  type="button"
                  className="btn btn-ink"
                  onClick={onLaunchChrome}
                >
                  <ExternalLink size={14} aria-hidden="true" />
                  <span>{copy.launchChromeOverride}</span>
                </button>
              </div>
            )}
          </div>
        )}

        {/* Quiet Borderless Technical Parameter Disclosure */}
        {selectedStage.rawRows.length > 0 && (
          <div className="tech-fold">
            <button
              type="button"
              className="tech-fold-trigger"
              aria-expanded={techExpanded}
              onClick={() => setTechExpanded((prev) => !prev)}
            >
              {techExpanded ? (
                <ChevronDown size={13} aria-hidden="true" />
              ) : (
                <ChevronRight size={13} aria-hidden="true" />
              )}
              <span>
                {copy.techParamsToggle} ({selectedStage.rawRows.length})
              </span>
            </button>
            {techExpanded && (
              <div className="spec-sheet" style={{ marginTop: 10 }}>
                {selectedStage.rawRows.map((row) => (
                  <div key={row.key} className="spec-line">
                    <div className="spec-k">{row.key}</div>
                    <div className="spec-v">{row.value}</div>
                    <div className={`spec-badge ${row.status}`}>
                      <span className={`led ${row.status}`} aria-hidden="true" />
                      <span>{statusWord(row.status, locale)}</span>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </section>
    </div>
  );
}

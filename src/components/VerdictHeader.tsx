import { ExternalLink, Loader2, Power, Wrench } from "lucide-react";
import { DiagnosticsReport, FixResult, Locale } from "../types/diagnostics";
import { t } from "../i18n/dict";

interface VerdictHeaderProps {
  report: DiagnosticsReport;
  locale: Locale;
  fixing: boolean;
  closingChrome: boolean;
  confirmKill: boolean;
  onSetConfirmKill: (v: boolean) => void;
  setEnUsLocale: boolean;
  onSetEnUsLocaleChange: (v: boolean) => void;
  showChromeQuitPrompt: boolean;
  onApplyFix: () => void;
  onForceCloseChrome: () => void;
  onLaunchChrome: () => void;
  fixNotice: FixResult | null;
  errorMsg: string | null;
  showDemoBanner: boolean;
  onDismissDemo: () => void;
}

export function VerdictHeader({
  report,
  locale,
  fixing,
  closingChrome,
  confirmKill,
  onSetConfirmKill,
  setEnUsLocale,
  onSetEnUsLocaleChange,
  showChromeQuitPrompt,
  onApplyFix,
  onForceCloseChrome,
  onLaunchChrome,
  fixNotice,
  errorMsg,
  showDemoBanner,
  onDismissDemo,
}: VerdictHeaderProps) {
  const copy = t(locale);

  const heroCode =
    report.overallStatus === "pass"
      ? copy.codePass
      : report.overallStatus === "warn"
      ? copy.codeWarn
      : copy.codeFail;

  const reason =
    locale === "zh" ? report.blockingReasonZh : report.blockingReasonEn;

  const hasFixable = report.fixableIssuesCount > 0;

  return (
    <section className="verdict-banner" aria-live="polite">
      <div className="hero-row">
        <div className="hero-left">
          <div className="eyebrow-strip">
            <span>{report.osLabel}</span>
            <span className="eyebrow-sep">/</span>
            <span>
              {copy.exitLabel} {report.network.exitCountry ?? "?"} (
              {report.network.exitIpMasked ?? "masked"})
            </span>
            <span className="eyebrow-sep">/</span>
            <span>
              {copy.chromeLangLabel} {report.appLocale ?? copy.systemDefault}
            </span>
          </div>

          <div className="hero-verdict-line">
            <h1 className="hero-code">
              <span
                className={`hero-led ${report.overallStatus}`}
                aria-hidden="true"
              />
              <span>{heroCode}</span>
            </h1>
            <p className="hero-sub">{reason}</p>
          </div>
        </div>

        {(hasFixable || !report.chromeRunning) && (
          <div className="hero-actions">
            {hasFixable ? (
              <button
                type="button"
                className="btn btn-signal"
                disabled={report.chromeRunning || fixing}
                onClick={onApplyFix}
              >
                {fixing ? (
                  <Loader2 size={14} className="spin" aria-hidden="true" />
                ) : (
                  <Wrench size={14} aria-hidden="true" />
                )}
                <span>
                  {fixing
                    ? copy.fixing
                    : report.chromeRunning
                    ? copy.closeChromeFirst
                    : copy.applyFix}
                </span>
              </button>
            ) : !report.chromeRunning ? (
              <button
                type="button"
                className="btn btn-ink"
                onClick={onLaunchChrome}
              >
                <ExternalLink size={14} aria-hidden="true" />
                <span>{copy.launchChromeOverride}</span>
              </button>
            ) : null}
          </div>
        )}
      </div>

      {hasFixable && (
        <label className="checkbox-inline">
          <input
            type="checkbox"
            checked={setEnUsLocale}
            onChange={(e) => onSetEnUsLocaleChange(e.target.checked)}
          />
          <span>{copy.setEnUsLocaleLabel}</span>
        </label>
      )}

      {showDemoBanner && (
        <div className="strip-alert" role="status">
          <span>{copy.demoNotice}</span>
          <button type="button" className="btn btn-subtle" onClick={onDismissDemo}>
            {copy.dismiss}
          </button>
        </div>
      )}

      {errorMsg && (
        <div className="strip-alert fail" role="alert">
          <span>{errorMsg}</span>
        </div>
      )}

      {fixNotice && (
        <div
          className={`strip-alert ${fixNotice.success ? "pass" : "warn"}`}
          role="status"
        >
          <span>
            {locale === "zh" ? fixNotice.messageZh : fixNotice.messageEn}
          </span>
        </div>
      )}

      {showChromeQuitPrompt && (
        <div className="strip-alert warn">
          <span>{copy.chromeTrayHint}</span>
          <div style={{ display: "flex", gap: 6, flexShrink: 0 }}>
            {!confirmKill ? (
              <button
                type="button"
                className="btn"
                disabled={closingChrome}
                onClick={() => onSetConfirmKill(true)}
              >
                <Power size={13} aria-hidden="true" />
                <span>{copy.forceCloseChrome}</span>
              </button>
            ) : (
              <>
                <button
                  type="button"
                  className="btn btn-signal"
                  disabled={closingChrome}
                  onClick={onForceCloseChrome}
                >
                  <Power size={13} aria-hidden="true" />
                  <span>
                    {closingChrome ? copy.closingChrome : copy.confirmForceClose}
                  </span>
                </button>
                <button
                  type="button"
                  className="btn"
                  disabled={closingChrome}
                  onClick={() => onSetConfirmKill(false)}
                >
                  {copy.cancel}
                </button>
              </>
            )}
          </div>
        </div>
      )}
    </section>
  );
}

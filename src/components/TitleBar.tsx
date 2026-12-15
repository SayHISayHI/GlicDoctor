import { Archive, Minus, RefreshCw, Share2, Square, X } from "lucide-react";
import { CheckStatus, Locale } from "../types/diagnostics";
import { t } from "../i18n/dict";
import {
  apiWindowClose,
  apiWindowMinimize,
  apiWindowToggleMaximize,
} from "../utils/tauriBridge";

interface TitleBarProps {
  locale: Locale;
  onLocaleChange: (next: Locale) => void;
  chromeVersion: string | null;
  overallStatus: CheckStatus | null;
  backupCount: number;
  scanning: boolean;
  onRescan: () => void;
  onOpenBackups: () => void;
  onOpenShare: () => void;
}

export function TitleBar({
  locale,
  onLocaleChange,
  chromeVersion,
  overallStatus,
  backupCount,
  scanning,
  onRescan,
  onOpenBackups,
  onOpenShare,
}: TitleBarProps) {
  const copy = t(locale);

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar-left" data-tauri-drag-region>
        <div className="brand-chip" data-tauri-drag-region>
          <span
            className={`brand-led ${overallStatus ?? "info"}`}
            aria-hidden="true"
          />
          <span className="brand-name">{copy.appName}</span>
        </div>
        {chromeVersion && (
          <span className="rev-tag" data-tauri-drag-region>
            CHM {chromeVersion}
          </span>
        )}
      </div>

      <div className="titlebar-right">
        <button
          type="button"
          className="tb-ghost-btn"
          onClick={onOpenBackups}
          title={copy.backupsHeading}
        >
          <Archive size={13} aria-hidden="true" />
          <span>
            {copy.toolBackups} {backupCount > 0 ? `(${backupCount})` : ""}
          </span>
        </button>

        <button
          type="button"
          className="tb-ghost-btn"
          onClick={onOpenShare}
          title={copy.shareHeading}
        >
          <Share2 size={13} aria-hidden="true" />
          <span>{copy.toolShare}</span>
        </button>

        <button
          type="button"
          className="tb-ghost-btn"
          onClick={onRescan}
          disabled={scanning}
          title={copy.rescan}
        >
          <RefreshCw
            size={13}
            className={scanning ? "spin" : undefined}
            aria-hidden="true"
          />
          <span>{scanning ? copy.scanning : copy.rescan}</span>
        </button>

        <span className="tb-divider" aria-hidden="true" />

        <div className="lang-switch" role="group" aria-label="Language">
          <button
            type="button"
            aria-pressed={locale === "zh"}
            onClick={() => onLocaleChange("zh")}
          >
            中
          </button>
          <button
            type="button"
            aria-pressed={locale === "en"}
            onClick={() => onLocaleChange("en")}
          >
            EN
          </button>
        </div>

        <div className="win-controls">
          <button
            type="button"
            className="win-btn"
            onClick={() => void apiWindowMinimize()}
            aria-label="Minimize"
          >
            <Minus size={13} aria-hidden="true" />
          </button>
          <button
            type="button"
            className="win-btn"
            onClick={() => void apiWindowToggleMaximize()}
            aria-label="Maximize"
          >
            <Square size={11} aria-hidden="true" />
          </button>
          <button
            type="button"
            className="win-btn close"
            onClick={() => void apiWindowClose()}
            aria-label="Close"
          >
            <X size={13} aria-hidden="true" />
          </button>
        </div>
      </div>
    </header>
  );
}

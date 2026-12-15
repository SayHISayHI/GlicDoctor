import { RotateCcw, Archive, Power } from "lucide-react";
import { BackupEntry, Locale } from "../types/diagnostics";
import { t } from "../i18n/dict";

interface BackupPanelProps {
  backups: BackupEntry[];
  chromeRunning: boolean;
  closingChrome: boolean;
  restoringId: string | null;
  locale: Locale;
  onRestore: (backupId: string) => void;
  onForceCloseChrome: () => void;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  return `${(bytes / 1024).toFixed(1)} KB`;
}

export function BackupPanel({
  backups,
  chromeRunning,
  closingChrome,
  restoringId,
  locale,
  onRestore,
  onForceCloseChrome,
}: BackupPanelProps) {
  const copy = t(locale);

  return (
    <div>
      {chromeRunning && backups.length > 0 && (
        <div className="strip-alert warn" style={{ marginBottom: 14 }}>
          <span>{copy.chromeRestoreHint}</span>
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
      )}

      {backups.length === 0 ? (
        <div
          style={{
            padding: "24px 0",
            borderTop: "1px solid var(--border-strong)",
            color: "var(--ink-muted)",
            display: "flex",
            alignItems: "center",
            gap: 8,
          }}
        >
          <Archive size={15} aria-hidden="true" />
          <span>{copy.backupsEmpty}</span>
        </div>
      ) : (
        <div className="spec-sheet">
          {backups.map((b) => (
            <div
              key={b.id}
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 14,
                padding: "12px 2px",
                borderBottom: "1px solid var(--border-hairline)",
              }}
            >
              <div style={{ minWidth: 0 }}>
                <div className="mono" style={{ fontWeight: 700, fontSize: 13 }}>
                  {b.timestampLabel}
                </div>
                <div
                  style={{
                    fontSize: 11.5,
                    color: "var(--ink-secondary)",
                    marginTop: 3,
                  }}
                >
                  {copy.backupFiles}:{" "}
                  <span className="mono">{b.files.join(", ")}</span> (
                  {formatBytes(b.totalBytes)})
                </div>
              </div>

              <button
                type="button"
                className="btn"
                disabled={chromeRunning || restoringId !== null}
                onClick={() => onRestore(b.id)}
              >
                <RotateCcw size={13} aria-hidden="true" />
                <span>
                  {restoringId === b.id
                    ? copy.restoring
                    : chromeRunning
                    ? copy.closeChromeFirst
                    : copy.restoreBtn}
                </span>
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

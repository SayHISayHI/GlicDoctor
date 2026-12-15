import { useEffect, useMemo, useRef, useState } from "react";
import { Download, Copy, Check } from "lucide-react";
import { DiagnosticsReport, Locale } from "../types/diagnostics";
import { t } from "../i18n/dict";
import {
  generateMarkdownReport,
  renderShareCardCanvas,
} from "../utils/report";
import { apiSaveExportFile } from "../utils/tauriBridge";

interface ShareCardPanelProps {
  report: DiagnosticsReport;
  locale: Locale;
}

export function ShareCardPanel({ report, locale }: ShareCardPanelProps) {
  const copy = t(locale);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [copied, setCopied] = useState(false);
  const [savedPath, setSavedPath] = useState<string | null>(null);

  const markdown = useMemo(
    () => generateMarkdownReport(report, locale),
    [report, locale]
  );

  useEffect(() => {
    if (canvasRef.current) {
      renderShareCardCanvas(canvasRef.current, report, locale);
    }
  }, [report, locale]);

  const handleCopyMarkdown = async () => {
    await navigator.clipboard.writeText(markdown);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const handleDownloadPng = async () => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dataUrl = canvas.toDataURL("image/png");
    const base64 = dataUrl.split(",")[1];
    const filename = `glic-doctor-report-${report.generatedAt.replace(
      /[: ]/g,
      "-"
    )}.png`;

    const saved = await apiSaveExportFile(filename, base64);
    if (saved) {
      setSavedPath(saved);
      return;
    }

    const link = document.createElement("a");
    link.href = dataUrl;
    link.download = filename;
    link.click();
  };

  return (
    <div>
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "flex-end",
          gap: 8,
          marginBottom: 12,
        }}
      >
        <button
          type="button"
          className="btn btn-ink"
          onClick={handleDownloadPng}
        >
          <Download size={14} aria-hidden="true" />
          <span>{copy.downloadPng}</span>
        </button>
        <button type="button" className="btn" onClick={handleCopyMarkdown}>
          {copied ? (
            <Check size={14} aria-hidden="true" />
          ) : (
            <Copy size={14} aria-hidden="true" />
          )}
          <span>{copied ? copy.copied : copy.copyMarkdown}</span>
        </button>
      </div>

      {savedPath && (
        <div className="strip-alert pass" style={{ marginBottom: 12 }}>
          <span className="mono">
            {copy.savedTo}
            {savedPath}
          </span>
        </div>
      )}

      <div className="share-frame">
        <canvas ref={canvasRef} />
      </div>

      <pre className="md-box">{markdown}</pre>
    </div>
  );
}

import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ChromeProcessState,
  DiagnosticsReport,
  FixResult,
} from "../types/diagnostics";
import { mockDiagnosticsReport } from "./mockData";

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    Boolean((window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__)
  );
}

export async function apiWindowMinimize(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().minimize();
}

export async function apiWindowToggleMaximize(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().toggleMaximize();
}

export async function apiWindowClose(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().close();
}

export async function apiRunDiagnostics(): Promise<DiagnosticsReport> {
  if (!isTauriRuntime()) {
    return structuredClone(mockDiagnosticsReport);
  }
  return invoke<DiagnosticsReport>("run_diagnostics");
}

export async function apiCheckChromeRunning(): Promise<ChromeProcessState> {
  if (!isTauriRuntime()) {
    return {
      running: mockDiagnosticsReport.chromeRunning,
      count: mockDiagnosticsReport.chromeProcessCount,
    };
  }
  return invoke<ChromeProcessState>("check_chrome_running");
}

export async function apiApplyFix(setEnUsLocale: boolean): Promise<FixResult> {
  if (!isTauriRuntime()) {
    return {
      success: true,
      messageZh: "预览模式：已模拟创建备份并更新 4 个配置文件。",
      messageEn: "Preview mode: simulated backup and patched 4 files.",
      backupId: "_glic_doctor_backup_preview",
      modifiedFiles: [
        "Local State",
        "VariationsSeedV2",
        "VariationsSafeSeedV2",
        "Default/Preferences",
      ],
    };
  }
  return invoke<FixResult>("apply_fix", { setEnUsLocale });
}

export async function apiForceCloseChrome(): Promise<ChromeProcessState> {
  if (!isTauriRuntime()) {
    return { running: false, count: 0 };
  }
  return invoke<ChromeProcessState>("force_close_chrome");
}

export async function apiRestoreBackup(backupId: string): Promise<FixResult> {
  if (!isTauriRuntime()) {
    return {
      success: true,
      messageZh: `预览模式：已模拟从 ${backupId} 还原配置。`,
      messageEn: `Preview mode: simulated restore from ${backupId}.`,
      backupId,
      modifiedFiles: ["Local State", "VariationsSeedV2"],
    };
  }
  return invoke<FixResult>("restore_backup", { backupId });
}

export async function apiOpenExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  return invoke<void>("open_external_url", { url });
}

export async function apiLaunchChromeOverride(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  return invoke<void>("launch_chrome_override");
}

export async function apiSaveExportFile(
  filename: string,
  contentBase64: string
): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invoke<string>("save_export_file", { filename, contentBase64 });
}

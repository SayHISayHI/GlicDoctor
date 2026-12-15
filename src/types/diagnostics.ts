export type CheckStatus = "pass" | "warn" | "fail" | "info";

export type Locale = "zh" | "en";

export interface DetailRow {
  key: string;
  value: string;
  expected?: string | null;
  status: CheckStatus;
}

export interface DiagnosticCheck {
  id: string;
  layer: string;
  titleZh: string;
  titleEn: string;
  status: CheckStatus;
  summaryZh: string;
  summaryEn: string;
  detailRows: DetailRow[];
  fixable: boolean;
}

export interface ProfileReport {
  dirName: string;
  displayName: string;
  isGlicEligible: boolean | null;
  previouslyNotAllowed: boolean | null;
  lastReadyState: number | null;
  hostedDomain: string | null;
  languages: string;
  countryId: number | null;
  countryLabel: string | null;
  countryAtInstallLabel: string | null;
  hasAccount: boolean;
  status: CheckStatus;
}

export interface EndpointProbe {
  name: string;
  url: string;
  reachable: boolean;
  statusCode: number | null;
  latencyMs: number | null;
}

export interface NetworkProbe {
  exitCountry: string | null;
  exitIpMasked: string | null;
  variationsXCountry: string | null;
  proxyEnabled: boolean | null;
  proxyServer: string | null;
  tunDetected: boolean | null;
  tunAdapterName: string | null;
  endpoints: EndpointProbe[];
}

export interface BackupEntry {
  id: string;
  timestampLabel: string;
  path: string;
  files: string[];
  totalBytes: number;
}

export interface DiagnosticsReport {
  generatedAt: string;
  osLabel: string;
  chromeRunning: boolean;
  chromeProcessCount: number;
  chromeVersion: string | null;
  userDataDir: string | null;
  appLocale: string | null;
  overallStatus: CheckStatus;
  fixableIssuesCount: number;
  hasCnCache: boolean;
  blockingReasonZh: string;
  blockingReasonEn: string;
  checks: DiagnosticCheck[];
  profiles: ProfileReport[];
  network: NetworkProbe;
  backups: BackupEntry[];
}

export interface FixResult {
  success: boolean;
  messageZh: string;
  messageEn: string;
  backupId: string | null;
  modifiedFiles: string[];
}

export interface ChromeProcessState {
  running: boolean;
  count: number;
}

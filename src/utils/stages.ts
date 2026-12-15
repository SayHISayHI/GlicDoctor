import {
  CheckStatus,
  DetailRow,
  DiagnosticCheck,
  DiagnosticsReport,
  Locale,
} from "../types/diagnostics";
import { t } from "../i18n/dict";

export type StageId = "network" | "local_lock" | "profiles" | "runtime";

export interface DiagnosticStage {
  id: StageId;
  indexLabel: string;
  title: string;
  status: CheckStatus;
  caption: string;
  explanation: string;
  friendlyRows: DetailRow[];
  rawRows: DetailRow[];
}

const SEVERITY: Record<CheckStatus, number> = {
  fail: 3,
  warn: 2,
  info: 1,
  pass: 0,
};

function worstStatus(statuses: CheckStatus[]): CheckStatus {
  if (statuses.length === 0) return "info";
  return statuses.reduce(
    (acc, s) => (SEVERITY[s] > SEVERITY[acc] ? s : acc),
    "pass"
  );
}

function findCheck(
  report: DiagnosticsReport,
  id: string
): DiagnosticCheck | undefined {
  return report.checks.find((c) => c.id === id);
}

function findRowValue(
  check: DiagnosticCheck | undefined,
  keySubstr: string
): DetailRow | undefined {
  return check?.detailRows.find((r) => r.key.includes(keySubstr));
}

function formatCountryLockValue(
  raw: string | undefined,
  status: CheckStatus | undefined,
  locale: Locale
): string {
  if (!raw) return t(locale).unknown;
  if (status === "fail") {
    return locale === "zh" ? `${raw} · 阻塞` : `${raw} · Blocked`;
  }
  if (status === "pass") {
    return locale === "zh" ? `${raw} · 已解锁` : `${raw} · Unlocked`;
  }
  return raw;
}

export function buildStages(
  report: DiagnosticsReport,
  locale: Locale
): DiagnosticStage[] {
  const copy = t(locale);
  const netChk = findCheck(report, "network");
  const localChk = findCheck(report, "local_state");
  const seedChk = findCheck(report, "seed_v2");
  const profChk = findCheck(report, "profiles");
  const procChk = findCheck(report, "process_install");

  // 1. Network & Proxy Stage
  const netStatus: CheckStatus = netChk?.status ?? "info";
  const exitCountry = report.network.exitCountry ?? "?";
  const exitIp = report.network.exitIpMasked ?? "masked";
  const xc = report.network.variationsXCountry;

  const netCaption =
    netStatus === "pass"
      ? locale === "zh"
        ? `出口 ${exitCountry} · Google 可达`
        : `Exit ${exitCountry} · Reachable`
      : locale === "zh"
      ? "分流或节点异常"
      : "Routing issue";

  const netRows: DetailRow[] = [
    {
      key: locale === "zh" ? "系统出口地区" : "Exit Region",
      value: `${exitCountry} (${exitIp})`,
      status:
        netStatus === "fail" &&
        ["CN", "HK", "MO", "RU"].includes(exitCountry)
          ? "fail"
          : "pass",
    },
    {
      key: locale === "zh" ? "Google 分流" : "Google Variations",
      value:
        xc === "CN"
          ? netStatus === "pass"
            ? locale === "zh"
              ? "X-Country: CN · 仅会话字段"
              : "X-Country: CN · Session only"
            : locale === "zh"
            ? "X-Country: CN · 未命中分流"
            : "X-Country: CN · Flagged"
          : xc ?? copy.unknown,
      status:
        xc === "CN"
          ? netStatus === "pass"
            ? "info"
            : "fail"
          : xc
          ? "pass"
          : "warn",
    },
    {
      key: locale === "zh" ? "TUN 虚拟网卡" : "TUN Adapter",
      value:
        report.network.tunDetected === true
          ? report.network.tunAdapterName
            ? locale === "zh"
              ? `已开启 · ${report.network.tunAdapterName}`
              : `Active · ${report.network.tunAdapterName}`
            : locale === "zh"
            ? "已开启"
            : "Active"
          : report.network.tunDetected === false
          ? locale === "zh"
            ? "未检测到"
            : "Not detected"
          : copy.unknown,
      status: report.network.tunDetected === true ? "pass" : "info",
    },
    {
      key: locale === "zh" ? "系统代理" : "System Proxy",
      value:
        report.network.proxyEnabled === true
          ? report.network.proxyServer ?? (locale === "zh" ? "已开启" : "Enabled")
          : report.network.proxyEnabled === false
          ? locale === "zh"
            ? "未开启"
            : "Disabled"
          : copy.unknown,
      status: "info",
    },
  ];

  // 2. Local Region Lock Stage
  const localLockStatus = worstStatus([
    localChk?.status ?? "pass",
    seedChk?.status ?? "pass",
  ]);
  const isLocalFixable = Boolean(localChk?.fixable || seedChk?.fixable);

  const localLockCaption = isLocalFixable
    ? locale === "zh"
      ? "本地被锁定 · 需修复"
      : "Region locked · Fix needed"
    : report.hasCnCache
    ? locale === "zh"
      ? "已解锁 · 有历史缓存"
      : "Unlocked · Legacy cache"
    : locale === "zh"
    ? "Local State 与种子正常"
    : "Locks & seeds clean";

  const localLockExplanation = isLocalFixable
    ? locale === "zh"
      ? "Local State 或 VariationsSeedV2 中存在 cn 地区锁，会直接阻止 Ask Gemini。"
      : "Local State or VariationsSeedV2 contains a cn lock blocking Ask Gemini."
    : locale === "zh"
    ? "永久地区锁已解除；旧版本留下的历史 cn 会话缓存不会阻止 Chrome 158+ 使用，按需清理即可。"
    : "Permanent locks are clear. Historical cn session cache does not block Chrome 158+.";

  const permLocalRow =
    findRowValue(localChk, "permanent_consistency") ??
    findRowValue(localChk, "safe_seed_permanent");
  const permSeedRow = findRowValue(seedChk, "permanent");

  const localLockRows: DetailRow[] = [
    {
      key: locale === "zh" ? "Local State 永久锁" : "Local State Permanent",
      value: formatCountryLockValue(
        permLocalRow?.value,
        permLocalRow?.status,
        locale
      ),
      status: permLocalRow?.status ?? localChk?.status ?? "info",
    },
    {
      key: locale === "zh" ? "VariationsSeedV2 种子" : "VariationsSeedV2 Seed",
      value: formatCountryLockValue(
        permSeedRow?.value,
        permSeedRow?.status,
        locale
      ),
      status: permSeedRow?.status ?? seedChk?.status ?? "info",
    },
    {
      key: locale === "zh" ? "历史 cn 会话缓存" : "Historical cn Cache",
      value: report.hasCnCache
        ? locale === "zh"
          ? "存在残留 · 可选清理"
          : "Present · Optional cleanup"
        : locale === "zh"
        ? "无残留"
        : "Clean",
      status: report.hasCnCache ? "info" : "pass",
    },
    {
      key: locale === "zh" ? "Chrome 界面语言" : "Chrome UI Locale",
      value: report.appLocale ?? copy.systemDefault,
      status: "pass",
    },
  ];

  // 3. Profiles & Account Region Stage
  const profStatus: CheckStatus = profChk?.status ?? "info";
  const unlockedCount = report.profiles.filter(
    (p) => p.isGlicEligible === true && p.previouslyNotAllowed !== true
  ).length;

  const profCaption =
    report.profiles.length === 0
      ? locale === "zh"
        ? "未发现配置文件"
        : "No profiles found"
      : profStatus === "pass"
      ? locale === "zh"
        ? `${unlockedCount}/${report.profiles.length} 个配置已解锁`
        : `${unlockedCount}/${report.profiles.length} unlocked`
      : locale === "zh"
      ? `${unlockedCount}/${report.profiles.length} 就绪 · 需检查`
      : `${unlockedCount}/${report.profiles.length} ready · Check`;

  // 4. Chrome Runtime Stage
  const procStatus: CheckStatus = procChk?.status ?? "info";
  const procCaption =
    report.chromeRunning && report.fixableIssuesCount > 0
      ? locale === "zh"
        ? `${report.chromeProcessCount} 个进程 · 需先退出`
        : `${report.chromeProcessCount} procs · Quit first`
      : report.chromeRunning
      ? locale === "zh"
        ? `运行中 · ${report.chromeProcessCount} 个进程`
        : `Running · ${report.chromeProcessCount} procs`
      : locale === "zh"
      ? "已退出 · 可写配置"
      : "Stopped · Ready";

  const procExplanation =
    report.chromeRunning && report.fixableIssuesCount > 0
      ? locale === "zh"
        ? "写入修复或还原快照前必须彻底关闭 Chrome，防止配置被内存回写覆盖。"
        : "Quit Chrome before patching or restoring so memory state does not overwrite files."
      : locale === "zh"
      ? "修改配置或切换代理节点后，彻底重启 Chrome 即可刷新 Ask Gemini 入口。"
      : "After patching or switching proxy nodes, restart Chrome completely to refresh Ask Gemini.";

  const procRows: DetailRow[] = [
    {
      key: locale === "zh" ? "运行状态" : "Process State",
      value: report.chromeRunning
        ? locale === "zh"
          ? `运行中 · ${report.chromeProcessCount} 个进程`
          : `Running · ${report.chromeProcessCount} processes`
        : locale === "zh"
        ? "未运行"
        : "Stopped",
      status:
        report.chromeRunning && report.fixableIssuesCount > 0
          ? "warn"
          : "pass",
    },
    {
      key: locale === "zh" ? "Chrome 版本" : "Chrome Version",
      value: report.chromeVersion ?? copy.unknown,
      status: report.chromeVersion ? "pass" : "warn",
    },
    {
      key: locale === "zh" ? "用户数据目录" : "User Data Path",
      value: report.userDataDir ?? copy.unknown,
      status: report.userDataDir ? "pass" : "fail",
    },
  ];

  return [
    {
      id: "network",
      indexLabel: "01",
      title: copy.stageNetworkTitle,
      status: netStatus,
      caption: netCaption,
      explanation:
        locale === "zh"
          ? netChk?.summaryZh ?? ""
          : netChk?.summaryEn ?? "",
      friendlyRows: netRows,
      rawRows: netChk?.detailRows ?? [],
    },
    {
      id: "local_lock",
      indexLabel: "02",
      title: copy.stageLocalLockTitle,
      status: localLockStatus,
      caption: localLockCaption,
      explanation: localLockExplanation,
      friendlyRows: localLockRows,
      rawRows: [
        ...(localChk?.detailRows ?? []),
        ...(seedChk?.detailRows ?? []),
      ],
    },
    {
      id: "profiles",
      indexLabel: "03",
      title: copy.stageProfilesTitle,
      status: profStatus,
      caption: profCaption,
      explanation:
        locale === "zh"
          ? "查看每个 Chrome 配置文件的本地解锁情况，并确认 Google 账号归属国家不在受限区域。"
          : "Inspect local eligibility for each Chrome profile and verify your Google account region.",
      friendlyRows: [],
      rawRows: profChk?.detailRows ?? [],
    },
    {
      id: "runtime",
      indexLabel: "04",
      title: copy.stageRuntimeTitle,
      status: procStatus,
      caption: procCaption,
      explanation: procExplanation,
      friendlyRows: procRows,
      rawRows: procChk?.detailRows ?? [],
    },
  ];
}

export function pickInitialStage(stages: DiagnosticStage[]): StageId {
  return (
    stages.find((s) => s.status === "fail")?.id ??
    stages.find((s) => s.status === "warn")?.id ??
    "network"
  );
}

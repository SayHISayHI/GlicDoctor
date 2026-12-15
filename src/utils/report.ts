import { CheckStatus, DiagnosticsReport, Locale } from "../types/diagnostics";

function statusTag(status: CheckStatus): string {
  switch (status) {
    case "pass":
      return "[PASS]";
    case "warn":
      return "[WARN]";
    case "fail":
      return "[FAIL]";
    case "info":
      return "[INFO]";
  }
}

export function generateMarkdownReport(
  report: DiagnosticsReport,
  locale: Locale
): string {
  const lines: string[] = [];
  lines.push(`## GlicDoctor Diagnostic Report (${report.generatedAt})`);
  lines.push("");
  lines.push(
    `- **Verdict**: ${statusTag(report.overallStatus)} ${
      locale === "zh" ? report.blockingReasonZh : report.blockingReasonEn
    }`
  );
  lines.push(
    `- **Chrome**: ${report.chromeVersion ?? "unknown"} | **UI Locale**: ${
      report.appLocale ?? (locale === "zh" ? "跟随系统" : "System Default")
    } | **OS**: ${report.osLabel}`
  );
  lines.push(
    `- **Exit Region**: ${report.network.exitCountry ?? "unknown"} (${
      report.network.exitIpMasked ?? "masked"
    }) | **Google X-Country**: ${
      report.network.variationsXCountry ?? "unknown"
    } | **TUN**: ${
      report.network.tunDetected === true
        ? "Detected"
        : report.network.tunDetected === false
        ? "Not detected"
        : "Unknown"
    }`
  );
  lines.push("");
  lines.push("### Checks");
  for (const chk of report.checks) {
    const title = locale === "zh" ? chk.titleZh : chk.titleEn;
    const summary = locale === "zh" ? chk.summaryZh : chk.summaryEn;
    lines.push(`- ${statusTag(chk.status)} **${title}**: ${summary}`);
  }
  lines.push("");
  lines.push(`### Profiles (${report.profiles.length}, sanitized)`);
  report.profiles.forEach((p, idx) => {
    lines.push(
      `- Profile #${idx + 1} (${p.dirName}): ${statusTag(
        p.status
      )} eligible=${String(p.isGlicEligible)}, prev_not_allowed=${String(
        p.previouslyNotAllowed
      )}, lang=${p.languages}`
    );
  });
  lines.push("");
  lines.push("_Generated locally by GlicDoctor (sensitive paths and usernames masked)._");
  return lines.join("\n");
}

function drawRoundedRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number
) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

function wrapText(
  ctx: CanvasRenderingContext2D,
  text: string,
  maxWidth: number
): string[] {
  const lines: string[] = [];
  let current = "";
  for (const ch of text) {
    const next = current + ch;
    if (ctx.measureText(next).width > maxWidth && current.length > 0) {
      lines.push(current);
      current = ch;
    } else {
      current = next;
    }
  }
  if (current) lines.push(current);
  return lines;
}

export function renderShareCardCanvas(
  canvas: HTMLCanvasElement,
  report: DiagnosticsReport,
  locale: Locale
) {
  const width = 960;
  const height = 540;
  const dpr = 2;
  canvas.width = width * dpr;
  canvas.height = height * dpr;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.scale(dpr, dpr);

  // Braun Warm Chassis + Technical Paper Sheet
  ctx.fillStyle = "#eeece6";
  ctx.fillRect(0, 0, width, height);

  drawRoundedRect(ctx, 20, 20, width - 40, height - 40, 6);
  ctx.fillStyle = "#f9f8f4";
  ctx.fill();
  ctx.strokeStyle = "#22211e";
  ctx.lineWidth = 1.25;
  ctx.stroke();

  // Top Charcoal Instrument Bar
  ctx.save();
  drawRoundedRect(ctx, 20, 20, width - 40, 44, 6);
  ctx.clip();
  ctx.fillStyle = "#191816";
  ctx.fillRect(20, 20, width - 40, 44);
  ctx.restore();

  const signalColors: Record<CheckStatus, { color: string; code: string; label: string }> = {
    pass: {
      color: "#1c824c",
      code: "READY · 5/5",
      label: locale === "zh" ? "正常" : "READY",
    },
    warn: {
      color: "#c87b08",
      code: "CHECK",
      label: locale === "zh" ? "注意" : "WARN",
    },
    fail: {
      color: "#e44b19",
      code: "BLOCKED",
      label: locale === "zh" ? "阻塞" : "BLOCKED",
    },
    info: {
      color: "#276fa3",
      code: "INFO",
      label: locale === "zh" ? "参考" : "INFO",
    },
  };

  const vs = signalColors[report.overallStatus];

  // Brand + LED in top bar
  ctx.fillStyle = vs.color;
  ctx.beginPath();
  ctx.arc(42, 42, 4.5, 0, Math.PI * 2);
  ctx.fill();

  ctx.fillStyle = "#f9f8f4";
  ctx.font = "700 13px 'Cascadia Mono', Consolas, monospace";
  ctx.fillText("GLIC·DOCTOR", 56, 47);

  ctx.textAlign = "right";
  ctx.fillStyle = "#b9b5ab";
  ctx.font = "500 11px 'Cascadia Mono', Consolas, monospace";
  ctx.fillText(
    `CHM ${report.chromeVersion ?? "N/A"}  //  ${report.generatedAt}`,
    width - 38,
    46
  );
  ctx.textAlign = "left";

  // Hero Code + Verdict Summary
  ctx.fillStyle = vs.color;
  ctx.font = "700 30px 'Cascadia Mono', Consolas, monospace";
  ctx.fillText(vs.code, 42, 108);

  ctx.fillStyle = "#191816";
  ctx.font = "600 15px 'Segoe UI', system-ui, sans-serif";
  const reason = locale === "zh" ? report.blockingReasonZh : report.blockingReasonEn;
  const reasonLines = wrapText(ctx, reason, width - 90).slice(0, 2);
  reasonLines.forEach((ln, i) => {
    ctx.fillText(ln, 42, 134 + i * 20);
  });

  // 5-Node Signal Strip Diagram
  const nodeIds = ["01 PROC", "02 CACHE", "03 SEED", "04 GLIC", "05 NET"];
  const shortLabels: Record<string, { zh: string; en: string }> = {
    process_install: { zh: "Chrome 进程", en: "Process" },
    local_state: { zh: "地区缓存", en: "Local State" },
    seed_v2: { zh: "V2 种子", en: "V2 Seeds" },
    profiles: { zh: "Profile 资格", en: "Eligibility" },
    network: { zh: "网络出口", en: "Network" },
  };
  const startX = 42;
  const gap = 10;
  const boxW = (width - 84 - gap * 4) / 5;
  const boxY = 176;
  const boxH = 72;

  report.checks.slice(0, 5).forEach((chk, idx) => {
    const x = startX + idx * (boxW + gap);
    const sp = signalColors[chk.status];

    // Connector line to next node
    if (idx < 4) {
      ctx.strokeStyle = "#c8c4ba";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.moveTo(x + boxW, boxY + boxH / 2);
      ctx.lineTo(x + boxW + gap, boxY + boxH / 2);
      ctx.stroke();
    }

    drawRoundedRect(ctx, x, boxY, boxW, boxH, 4);
    ctx.fillStyle = "#eeece6";
    ctx.fill();
    ctx.strokeStyle = chk.status === "fail" ? "#e44b19" : "#22211e";
    ctx.lineWidth = chk.status === "fail" ? 1.4 : 1;
    ctx.stroke();

    ctx.fillStyle = "#7d7a72";
    ctx.font = "700 10px 'Cascadia Mono', Consolas, monospace";
    ctx.fillText(nodeIds[idx] ?? `0${idx + 1}`, x + 10, boxY + 19);

    ctx.fillStyle = sp.color;
    ctx.beginPath();
    ctx.arc(x + boxW - 14, boxY + 15, 4, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = "#191816";
    ctx.font = "600 12.5px 'Segoe UI', system-ui, sans-serif";
    const shortTitle =
      shortLabels[chk.id]?.[locale] ?? (locale === "zh" ? chk.titleZh : chk.titleEn);
    ctx.fillText(shortTitle, x + 10, boxY + 42);

    ctx.fillStyle = sp.color;
    ctx.font = "700 11px 'Cascadia Mono', Consolas, monospace";
    ctx.fillText(sp.label, x + 10, boxY + 60);
  });

  // Lower Two-Column Spec Table
  ctx.strokeStyle = "#22211e";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(42, 272);
  ctx.lineTo(width - 42, 272);
  ctx.stroke();

  const specs: [string, string][] = [
    ["EXIT_REGION", `${report.network.exitCountry ?? "N/A"} (${report.network.exitIpMasked ?? "masked"})`],
    ["GOOGLE_X_COUNTRY", report.network.variationsXCountry ?? "N/A"],
    ["UI_LOCALE", report.appLocale ?? (locale === "zh" ? "跟随系统" : "System Default")],
    ["PROFILES", `${report.profiles.length} checked`],
    ["TUN_ADAPTER", report.network.tunDetected ? "DETECTED" : "NOT_DETECTED"],
  ];

  specs.forEach(([k, v], i) => {
    const y = 298 + i * 34;
    ctx.fillStyle = "#7d7a72";
    ctx.font = "700 11px 'Cascadia Mono', Consolas, monospace";
    ctx.fillText(k, 42, y);

    ctx.textAlign = "right";
    ctx.fillStyle = "#191816";
    ctx.font = "600 12px 'Cascadia Mono', Consolas, monospace";
    ctx.fillText(v, width / 2 - 20, y);
    ctx.textAlign = "left";

    ctx.strokeStyle = "#d1cec5";
    ctx.setLineDash([3, 3]);
    ctx.beginPath();
    ctx.moveTo(42, y + 10);
    ctx.lineTo(width / 2 - 20, y + 10);
    ctx.stroke();
    ctx.setLineDash([]);
  });

  // Right column: Profiles status
  report.profiles.slice(0, 5).forEach((p, i) => {
    const y = 298 + i * 34;
    const sp = signalColors[p.status];
    ctx.fillStyle = sp.color;
    ctx.beginPath();
    ctx.arc(width / 2 + 24, y - 4, 3.5, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = "#191816";
    ctx.font = "600 12px 'Segoe UI', system-ui, sans-serif";
    ctx.fillText(`Profile #${i + 1} (${p.dirName})`, width / 2 + 36, y);

    ctx.textAlign = "right";
    ctx.fillStyle = sp.color;
    ctx.font = "700 11px 'Cascadia Mono', Consolas, monospace";
    const unlocked = p.isGlicEligible === true && p.previouslyNotAllowed !== true;
    ctx.fillText(unlocked ? "UNLOCKED" : "LOCKED", width - 42, y);
    ctx.textAlign = "left";

    ctx.strokeStyle = "#d1cec5";
    ctx.setLineDash([3, 3]);
    ctx.beginPath();
    ctx.moveTo(width / 2 + 20, y + 10);
    ctx.lineTo(width - 42, y + 10);
    ctx.stroke();
    ctx.setLineDash([]);
  });

  // Footer
  ctx.fillStyle = "#7d7a72";
  ctx.font = "500 11px 'Cascadia Mono', Consolas, monospace";
  ctx.fillText(
    "SANITIZED LOCAL DIAGNOSTIC // USERNAMES & IPS MASKED",
    42,
    height - 36
  );
}

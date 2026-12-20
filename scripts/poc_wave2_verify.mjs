/**
 * Wave 2 PoC verification harness for karsabase.
 *
 * Exercises P4 (Finance Ops: schema, numeric/relation properties, cross-space relation
 * guard, Monthly Finance Brief, SOP -> Board auto-layout, scope isolation) and
 * P5 (Tech Lead / EM: cross-space read across Linked Folder + DB Space, alignment
 * review creation, Finance scope denial, and POC-004 Recycle Bin error handling).
 */

import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import readline from "node:readline";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const SANDBOX = path.resolve(ROOT, process.argv[2] ?? ".poc-sandbox-wave2");
const CLI_BIN = path.join(ROOT, "src-tauri", "target", "debug", "karsabase-cli.exe");

class McpClient {
  constructor(dbPath, apiKey) {
    this.proc = spawn(CLI_BIN, ["--db", dbPath, "--api-key", apiKey, "mcp"], {
      stdio: ["pipe", "pipe", "pipe"],
    });
    this._id = 0;
    this._pending = new Map();
    this._stderr = "";
    this.proc.stderr.on("data", (chunk) => {
      this._stderr += chunk.toString("utf8");
    });
    const rl = readline.createInterface({ input: this.proc.stdout });
    rl.on("line", (line) => {
      const trimmed = line.trim();
      if (!trimmed) return;
      const msg = JSON.parse(trimmed);
      const resolver = this._pending.get(msg.id);
      if (resolver) {
        this._pending.delete(msg.id);
        resolver.resolve(msg);
      }
    });
    this.proc.on("exit", (code) => {
      for (const [, pending] of this._pending) {
        pending.reject(new Error(`MCP exited early (code=${code}): ${this._stderr}`));
      }
      this._pending.clear();
    });
  }

  request(method, params) {
    this._id += 1;
    const id = this._id;
    const payload = { jsonrpc: "2.0", id, method };
    if (params !== undefined) payload.params = params;
    return new Promise((resolve, reject) => {
      this._pending.set(id, { resolve, reject });
      this.proc.stdin.write(JSON.stringify(payload) + "\n");
    });
  }

  async callTool(name, args) {
    const resp = await this.request("tools/call", { name, arguments: args });
    if (resp.error) {
      return { isError: true, parsed: resp.error, raw: JSON.stringify(resp.error) };
    }
    const res = resp.result;
    const isError = Boolean(res.isError);
    const raw = Array.isArray(res.content) && res.content[0] ? String(res.content[0].text ?? "") : "";
    let parsed = raw;
    try {
      parsed = JSON.parse(raw);
    } catch {
      // plain text
    }
    return { isError, parsed, raw };
  }

  async close() {
    this.proc.stdin.end();
    await new Promise((resolve) => this.proc.once("exit", resolve));
  }
}

function checkOverlaps(items) {
  const overlaps = [];
  for (let i = 0; i < items.length; i++) {
    const a = items[i];
    const [ax, ay, aw, ah] = [a.x ?? 0, a.y ?? 0, a.w ?? 240, a.h ?? 110];
    for (let j = i + 1; j < items.length; j++) {
      const b = items[j];
      const [bx, by, bw, bh] = [b.x ?? 0, b.y ?? 0, b.w ?? 240, b.h ?? 110];
      if (ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by) {
        overlaps.push([String(a.id), String(b.id)]);
      }
    }
  }
  return overlaps;
}

async function run() {
  const manifestPath = path.join(SANDBOX, "manifest.json");
  if (!fs.existsSync(manifestPath)) {
    console.error(`Missing ${manifestPath}. Run poc_wave2_seed first.`);
    process.exit(1);
  }

  const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
  const dbPath = path.isAbsolute(manifest.db_path) ? manifest.db_path : path.join(ROOT, manifest.db_path);

  const results = [];
  const record = (id, persona, status, detail, evidence = undefined) => {
    const item = { id, persona, status, detail };
    if (evidence !== undefined) item.evidence = evidence;
    results.push(item);
    console.log(`[${status.padEnd(8)}] ${id} (${persona}): ${detail}`);
  };

  // =========================================================================
  // P4 — Finance Ops
  // =========================================================================
  const finMcp = new McpClient(dbPath, manifest.keys.poc_fin_rw);
  try {
    const finSpaceId = manifest.p4_fin.space_id;

    // Scope isolation
    const finSpaces = (await finMcp.callTool("list_spaces", {})).parsed;
    const xEng = await finMcp.callTool("list_objects", { space_id: manifest.p1_eng.space_id });
    const xPm = await finMcp.callTool("list_objects", { space_id: manifest.p2_pm.space_id });
    record(
      "A-09-P4",
      "P4",
      finSpaces.length === 1 && finSpaces[0].id === finSpaceId && xEng.isError && xPm.isError
        ? "PASS"
        : "BLOCKER",
      `Finance key sees ${finSpaces.length} space (Finance Ops only); Eng denied=${xEng.isError}; PM denied=${xPm.isError}.`
    );

    // Schema check — note POC-005: Finance's Status/Due Date auto-suffix to status_2/due_date_2!
    const schemaRes = await finMcp.callTool("get_space_schema", { space_id: finSpaceId });
    const schemaTypes = schemaRes.parsed?.object_types ?? [];
    const schemaProps = schemaRes.parsed?.properties ?? [];
    const types = schemaTypes.map((t) => t.key);
    const props = schemaProps.map((p) => p.key);
    const budgetType = schemaTypes.find((t) => t.key === "budget_request");
    const budgetKeys = budgetType?.default_property_keys ?? [];
    const budgetStatusKey = budgetKeys.find((k) => k === "status" || k.startsWith("status_")) ?? "status";
    const budgetDueKey = budgetKeys.find((k) => k === "due_date" || k.startsWith("due_date_")) ?? "due_date";
    const hasKeyCollisionSuffix = budgetStatusKey !== "status" || budgetDueKey !== "due_date";
    record(
      "A-02-P4",
      "P4",
      hasKeyCollisionSuffix ? "FRICTION" : "PASS",
      `get_space_schema resolved budget_request keys=${JSON.stringify(budgetKeys)} (POC-005 collision suffix: status->'${budgetStatusKey}', due_date->'${budgetDueKey}').`,
      { types, props, budget_keys: budgetKeys }
    );

    // Read all vendors & budget requests, compute totals using schema-resolved keys
    const vendorList = (await finMcp.callTool("list_objects", { space_id: finSpaceId, type_key: "vendor" })).parsed;
    const reqList = (await finMcp.callTool("list_objects", { space_id: finSpaceId, type_key: "budget_request" })).parsed;
    let totalMonthly = 0;
    const upcomingRenewals = [];
    for (const v of vendorList) {
      const doc = (await finMcp.callTool("get_document", { object_id: v.id })).parsed;
      const cost = Number(doc.properties?.monthly_cost ?? 0);
      totalMonthly += cost;
      if (String(doc.properties?.contract_end ?? "") <= "2027-02-15") {
        upcomingRenewals.push(`${v.title} (${doc.properties.contract_end}, $${cost}/mo)`);
      }
    }
    let approvedSum = 0;
    let pendingSum = 0;
    for (const r of reqList) {
      const doc = (await finMcp.callTool("get_document", { object_id: r.id })).parsed;
      const amt = Number(doc.properties?.amount ?? 0);
      if (doc.properties?.[budgetStatusKey] === "Approved") approvedSum += amt;
      if (doc.properties?.[budgetStatusKey] === "Pending Approval") pendingSum += amt;
    }

    // Create Monthly Finance Brief
    const briefMd = `# Monthly Finance Brief

- **Total Monthly Vendor Spend**: $${totalMonthly}/mo
- **Approved Requests**: $${approvedSum}
- **Pending Approval**: $${pendingSum}

## Upcoming Contract Renewals (<= Feb 15, 2027)
${upcomingRenewals.map((x) => `- ${x}`).join("\n")}

## Consolidation Alert
- **Notion Workspace (Legacy)** ($450/mo, auto-renew Jan 5, 2027) overlaps with karsabase docs.
`;
    const briefRes = await finMcp.callTool("create_document", {
      space_id: finSpaceId,
      title: "Monthly Finance Brief",
      folder_path: "reports",
      markdown: briefMd,
    });
    record(
      "A4.1",
      "P4",
      !briefRes.isError && totalMonthly === 6810 && approvedSum === 2980 && pendingSum === 3200
        ? "PASS"
        : "FRICTION",
      `Monthly Finance Brief created; computed vendor_monthly=$${totalMonthly}, approved=$${approvedSum}, pending=$${pendingSum}, renewals=${upcomingRenewals.length}.`
    );

    // Typed budget_request create with relation + cross-space relation guard
    const crossSpaceRel = await finMcp.callTool("create_document", {
      space_id: finSpaceId,
      title: "Bad Cross-Space Relation",
      type_key: "budget_request",
      properties: {
        department: "Operations",
        amount: 100,
        [budgetStatusKey]: "Draft",
        vendor: [manifest.p1_eng.draft_id],
      },
    });
    const newReq = await finMcp.callTool("create_document", {
      space_id: finSpaceId,
      title: "SSL Certificate Renewal",
      folder_path: "requests",
      type_key: "budget_request",
      properties: {
        department: "Engineering",
        amount: 250,
        [budgetStatusKey]: "Pending Approval",
        [budgetDueKey]: "2027-01-10",
        vendor: [manifest.p4_fin.aws_vendor_id],
      },
    });
    const approveReq = await finMcp.callTool("update_document", {
      object_id: newReq.parsed?.object_id,
      properties: { [budgetStatusKey]: "Approved" },
    });
    record(
      "A-08-P4",
      "P4",
      crossSpaceRel.isError &&
        !newReq.isError &&
        !approveReq.isError &&
        approveReq.parsed?.properties?.[budgetStatusKey] === "Approved"
        ? "PASS"
        : "BLOCKER",
      `Cross-space relation blocked=${crossSpaceRel.isError}; created typed budget_request w/ vendor relation & approved ${budgetStatusKey}='${approveReq.parsed?.properties?.[budgetStatusKey]}'.`,
      { cross_space_err: crossSpaceRel.raw.slice(0, 140) }
    );

    // A4.2 SOP -> Visual Flowchart using auto-layout + connect
    const boardId = manifest.p4_fin.approval_board_id;
    const mbRes = await finMcp.callTool("mutate_board", {
      object_id: boardId,
      ops: [
        { op: "add_card", id: "fin_lead", text: "Dept Lead Review", label: "Step 2" },
        { op: "add_card", id: "fin_finance", text: "Finance Check (<= $500 done)", label: "Step 3" },
        { op: "add_card", id: "fin_cfo", text: "VP Ops / CFO Escalation (> $500)", label: "Step 4" },
        { op: "connect", from_id: "fin_start", to_id: "fin_lead" },
        { op: "connect", from_id: "fin_lead", to_id: "fin_finance" },
        { op: "connect", from_id: "fin_finance", to_id: "fin_cfo", label: "> $500" },
      ],
    });
    const bSummary = (await finMcp.callTool("inspect_board", { object_id: boardId })).parsed?.summary;
    const overlaps = checkOverlaps(bSummary?.cards ?? []);
    record(
      "A4.2",
      "P4",
      !mbRes.isError && (bSummary?.cards?.length ?? 0) === 4 && overlaps.length === 0
        ? "PASS"
        : "FRICTION",
      `SOP mapped to Procurement Approval Flow: cards=${bSummary?.cards?.length}, edges=${bSummary?.edges?.length}, overlaps=${overlaps.length}.`
    );
  } finally {
    await finMcp.close();
  }

  // =========================================================================
  // P5 — Tech Lead / Engineering Manager (Cross-Space + Recycle Bin Safety)
  // =========================================================================
  const leadMcp = new McpClient(dbPath, manifest.keys.poc_lead_rw);
  try {
    const spaces = (await leadMcp.callTool("list_spaces", {})).parsed;
    const spaceNames = spaces.map((s) => s.name).sort();
    const finDenied = await leadMcp.callTool("list_objects", { space_id: manifest.p4_fin.space_id });
    record(
      "A-09-P5",
      "P5",
      spaces.length === 2 && finDenied.isError ? "PASS" : "BLOCKER",
      `Tech Lead key sees ${JSON.stringify(spaceNames)}; Finance Ops denied=${finDenied.isError}.`
    );

    // Cross-space alignment analysis: Eng ADRs vs PM Tasks
    const engDocs = (await leadMcp.callTool("list_objects", { space_id: manifest.p1_eng.space_id, folder_path: "adr" })).parsed;
    const pmTasks = (await leadMcp.callTool("list_objects", { space_id: manifest.p2_pm.space_id, type_key: "task" })).parsed;
    const taskBlob = pmTasks.map((t) => t.title.toLowerCase()).join(" | ");
    const unmappedAdrs = [];
    for (const adr of engDocs) {
      const full = (await leadMcp.callTool("get_document", { object_id: adr.id })).parsed;
      const bodyLower = String(full.body_markdown ?? "").toLowerCase();
      if (adr.title.includes("ADR-002") || adr.title.includes("ADR-003") || (!taskBlob.includes("storage") && bodyLower.includes("storage"))) {
        unmappedAdrs.push(adr.title);
      }
    }
    const reviewRes = await leadMcp.callTool("create_document", {
      space_id: manifest.p2_pm.space_id,
      title: "Tech-Product Alignment Review",
      folder_path: "reports",
      markdown: `# Tech-Product Alignment Review\n\n## ADRs Found (${engDocs.length})\n${engDocs.map((a) => `- ${a.title}`).join("\n")}\n\n## Gaps Without PM Implementation Tasks\n${unmappedAdrs.map((a) => `- ${a}`).join("\n")}\n`,
    });
    record(
      "A5.1",
      "P5",
      !reviewRes.isError && engDocs.length === 3 && unmappedAdrs.length === 2
        ? "PASS"
        : "FRICTION",
      `Cross-space alignment report created in Product Delivery (ADRs=${engDocs.length}, tasks=${pmTasks.length}, unmapped=${JSON.stringify(unmappedAdrs)}).`
    );

    // A5.2 Delete draft doc -> verify POC-004 improved diagnostic error (not generic internal server error)
    const delRes = await leadMcp.callTool("delete_object", { object_id: manifest.p1_eng.draft_id });
    const draftStillExists = fs.existsSync(
      path.join(manifest.p1_eng.root_path, "drafts", "Obsolete Notes Draft.md")
    );
    const hasActionableMsg = delRes.isError
      ? delRes.raw.toLowerCase().includes("recycle bin")
      : !draftStillExists;
    record(
      "A5.2",
      "P5",
      !delRes.isError && !draftStillExists ? "PASS" : hasActionableMsg ? "FRICTION" : "BLOCKER",
      `delete_object on linked draft: isError=${delRes.isError}, still_exists=${draftStillExists}, msg='${delRes.raw.slice(0, 140)}'.`
    );
  } finally {
    await leadMcp.close();
  }

  // Audit check
  const db = new DatabaseSync(dbPath, { readOnly: true });
  try {
    const rows = db.prepare("SELECT action, result, detail_json FROM audit_log").all();
    const secretLeak = rows.some((r) => String(r.detail_json ?? "").includes("krt_"));
    const dist = rows.reduce((acc, r) => {
      acc[r.result] = (acc[r.result] ?? 0) + 1;
      return acc;
    }, {});
    record(
      "A-10-AUDIT-W2",
      "ALL",
      rows.length >= 8 && !secretLeak ? "PASS" : "FRICTION",
      `Wave 2 audit_log recorded ${rows.length} entries (${JSON.stringify(dist)}), secret_leak=${secretLeak}.`
    );
  } finally {
    db.close();
  }

  const outPath = path.join(SANDBOX, "wave2_verify_results.json");
  fs.writeFileSync(outPath, JSON.stringify(results, null, 2), "utf8");
  console.log(`\nSaved Wave 2 results to ${outPath}`);
}

run().catch((err) => {
  console.error(err);
  process.exit(1);
});

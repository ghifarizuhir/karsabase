/**
 * Wave 1 PoC verification harness for karsabase.
 *
 * Exercises real `karsabase-cli mcp` (JSON-RPC 2.0 stdio), Linked Folder Git sync,
 * board mutations, optimistic concurrency (`expected_hash`), scoped API key isolation,
 * read-only enforcement, and SQLite `audit_log` integrity across P1 (Dev/Eng),
 * P2 (PM), and P3 (HR).
 */

import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import readline from "node:readline";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const SANDBOX = path.resolve(ROOT, process.argv[2] ?? ".poc-sandbox");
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
      // plain text error or message
    }
    return { isError, parsed, raw };
  }

  async close() {
    this.proc.stdin.end();
    await new Promise((resolve) => this.proc.once("exit", resolve));
  }
}

function checkBoardOverlaps(cards) {
  const overlaps = [];
  for (let i = 0; i < cards.length; i++) {
    const a = cards[i];
    const [ax, ay, aw, ah] = [a.x ?? 0, a.y ?? 0, a.w ?? 200, a.h ?? 80];
    for (let j = i + 1; j < cards.length; j++) {
      const b = cards[j];
      const [bx, by, bw, bh] = [b.x ?? 0, b.y ?? 0, b.w ?? 200, b.h ?? 80];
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
    console.error(`Missing ${manifestPath}. Run poc_wave1_seed first.`);
    process.exit(1);
  }

  const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
  const dbPath = path.isAbsolute(manifest.db_path)
    ? manifest.db_path
    : path.join(ROOT, manifest.db_path);
  const repoDir = path.isAbsolute(manifest.p1_eng.root_path)
    ? manifest.p1_eng.root_path
    : path.join(ROOT, manifest.p1_eng.root_path);

  const results = [];
  const record = (id, persona, status, detail, evidence = undefined) => {
    const item = { id, persona, status, detail };
    if (evidence !== undefined) item.evidence = evidence;
    results.push(item);
    console.log(`[${status.padEnd(8)}] ${id} (${persona}): ${detail}`);
  };

  // =========================================================================
  // P1 — Developer / Engineer
  // =========================================================================
  const engMcp = new McpClient(dbPath, manifest.keys.poc_eng_rw);
  try {
    const init = await engMcp.request("initialize", { protocolVersion: "2025-03-26" });
    const toolsResp = await engMcp.request("tools/list");
    const tools = toolsResp.result.tools;
    const toolNames = tools.map((t) => t.name);
    record(
      "A-01",
      "P1",
      "PASS",
      `MCP initialize (${init.result.protocolVersion}) & tools/list returned ${toolNames.length} tools.`,
      { tools: toolNames }
    );

    const spacesRes = await engMcp.callTool("list_spaces", {});
    const spaces = Array.isArray(spacesRes.parsed)
      ? spacesRes.parsed
      : spacesRes.parsed?.spaces ?? [];
    const engSpaceId = manifest.p1_eng.space_id;
    if (!spacesRes.isError && spaces.length === 1 && spaces[0].id === engSpaceId) {
      record("A-02-P1", "P1", "PASS", "Scoped list_spaces returned only Eng - Core Repo.");
    } else {
      record("A-02-P1", "P1", "BLOCKER", `Unexpected list_spaces: ${spacesRes.raw}`);
    }

    const searchRes = await engMcp.callTool("search_objects", {
      space_id: engSpaceId,
      query: "storage",
    });
    const adr1Res = await engMcp.callTool("get_document", {
      object_id: manifest.p1_eng.adr001_id,
    });
    const adr1Doc = adr1Res.parsed;
    const hits = Array.isArray(searchRes.parsed)
      ? searchRes.parsed
      : searchRes.parsed?.results ?? [];
    record(
      "A-03-P1",
      "P1",
      !searchRes.isError && !adr1Res.isError && adr1Doc?.file_hash ? "PASS" : "BLOCKER",
      `FTS search found ${hits.length} hit(s); get_document returned file_hash & has_frontmatter=${Boolean(adr1Doc?.has_frontmatter)}.`,
      { adr1_keys: adr1Doc && typeof adr1Doc === "object" ? Object.keys(adr1Doc).sort() : null }
    );

    const adr2Md = `# ADR-002 Backup Strategy

## Context
Based on ADR-001 Local-First Storage and DB Recovery Runbook, users need automated local backups.

## Options

| Option | RPO | Complexity |
| :--- | :--- | :--- |
| Manual copy | High | Low |
| Scheduled SQLite online backup + Git push | Low | Medium |

## Flow

\`\`\`mermaid
flowchart LR
    DB["SQLite WAL"] --> Snap["Snapshot Worker"]
    Snap --> Arch["Encrypted Archive"]
\`\`\`
`;
    const adr2Create = await engMcp.callTool("create_document", {
      space_id: engSpaceId,
      title: "ADR-002 Backup Strategy",
      folder_path: "adr",
      markdown: adr2Md,
    });
    const adr2Id = adr2Create.parsed?.object_id ?? adr2Create.parsed?.id;
    const adr2Rel = adr2Create.parsed?.file_rel_path;
    const adr2DiskExists = Boolean(adr2Rel && fs.existsSync(path.join(repoDir, adr2Rel)));
    record(
      "A1.1",
      "P1",
      !adr2Create.isError && adr2Id && adr2DiskExists ? "PASS" : "BLOCKER",
      `create_document wrote linked file '${adr2Rel}' on disk (exists=${adr2DiskExists}).`,
      { raw: adr2Create.raw.slice(0, 300) }
    );

    // H1.2 Frontmatter preservation
    const adr1Upd = await engMcp.callTool("update_document", {
      object_id: manifest.p1_eng.adr001_id,
      markdown: `${adr1Doc.markdown}\n## Addendum\nVerified during PoC Wave 1.\n`,
      expected_hash: adr1Doc.file_hash,
    });
    const adr1DiskText = fs.readFileSync(
      path.join(repoDir, "adr", "ADR-001 Local-First Storage.md"),
      "utf8"
    );
    const fmPreserved = adr1DiskText.startsWith("---\nstatus: Accepted\nowner: platform-team\n");
    record(
      "H1.2-FM",
      "P1",
      !adr1Upd.isError && fmPreserved ? "PASS" : "BLOCKER",
      `Updating ADR-001 via update_document preserved YAML frontmatter verbatim=${fmPreserved}.`,
      { isError: adr1Upd.isError, raw: adr1Upd.raw.slice(0, 200) }
    );

    // A1.2 Board inspection & mutation
    const boardId = manifest.p1_eng.architecture_board_id;
    const bBefore = await engMcp.callTool("inspect_board", { object_id: boardId });
    const mbRes = await engMcp.callTool("mutate_board", {
      object_id: boardId,
      ops: [
        {
          op: "add_group",
          id: "grp_backup",
          label: "Backup Pipeline",
          x: 880,
          y: 40,
          w: 360,
          h: 340,
          color: "#f59e0b",
        },
        {
          op: "add_card",
          id: "card_snap",
          text: "Snapshot Worker",
          x: 910,
          y: 100,
          w: 240,
          h: 80,
          label: "Worker",
        },
        {
          op: "add_card",
          id: "card_archive",
          text: "Encrypted Archive",
          x: 910,
          y: 220,
          w: 240,
          h: 80,
          label: "Archive",
        },
        {
          op: "add_ref",
          id: "ref_adr002",
          object_id: adr2Id,
          x: 70,
          y: 300,
          w: 240,
          h: 72,
        },
        {
          op: "connect",
          id: "edge_tauri_snap",
          from_id: "card_tauri",
          from_side: "right",
          to_id: "card_snap",
          to_side: "left",
          label: "Schedule",
        },
        {
          op: "connect",
          id: "edge_snap_arch",
          from_id: "card_snap",
          from_side: "bottom",
          to_id: "card_archive",
          to_side: "top",
          label: "Store",
        },
      ],
    });
    const bAfter = await engMcp.callTool("inspect_board", { object_id: boardId });
    const bAfterSummary = bAfter.parsed?.summary ?? bAfter.parsed;
    const boardFile = path.join(repoDir, "architecture", "System Architecture.kboard.json");
    const boardDisk = JSON.parse(fs.readFileSync(boardFile, "utf8"));
    const hasViewportOnDisk = "viewport" in boardDisk;
    const overlaps = checkBoardOverlaps(bAfterSummary?.cards ?? []);
    record(
      "A1.2",
      "P1",
      !bBefore.isError && !mbRes.isError && !hasViewportOnDisk && overlaps.length === 0
        ? "PASS"
        : "FRICTION",
      `mutate_board applied 6 ops; cards=${(bAfterSummary?.cards ?? []).length}, groups=${(bAfterSummary?.groups ?? []).length}, refs=${(bAfterSummary?.object_refs ?? []).length}, edges=${(bAfterSummary?.edges ?? []).length}, viewport_on_disk=${hasViewportOnDisk}, card_overlaps=${overlaps.length}.`,
      { raw: mbRes.raw.slice(0, 250) }
    );

    // Auto-layout probe when agent omits x, y
    const tbCreate = await engMcp.callTool("create_board", {
      space_id: engSpaceId,
      title: "Auto Layout Probe",
      folder_path: "architecture",
    });
    const tbId = tbCreate.parsed?.object_id ?? tbCreate.parsed?.id;
    if (!tbCreate.isError && tbId) {
      await engMcp.callTool("mutate_board", {
        object_id: tbId,
        ops: [
          { op: "add_card", id: "auto1", text: "Auto Card 1" },
          { op: "add_card", id: "auto2", text: "Auto Card 2" },
          { op: "add_card", id: "auto3", text: "Auto Card 3" },
        ],
      });
      const tbAfter = await engMcp.callTool("inspect_board", { object_id: tbId });
      const tbSummary = tbAfter.parsed?.summary ?? tbAfter.parsed;
      const autoCards = tbSummary?.cards ?? [];
      const autoOverlaps = checkBoardOverlaps(autoCards);
      const coords = autoCards.map((c) => [c.id, c.x, c.y]);
      record(
        "A1.2-AUTOLAYOUT",
        "P1",
        autoCards.length === 3 && autoOverlaps.length === 0 ? "PASS" : "FRICTION",
        `Omitting x/y on add_card placed ${autoCards.length} cards at ${JSON.stringify(coords)} (overlaps=${autoOverlaps.length}).`,
        { coords, overlaps: autoOverlaps }
      );
      const delRes = await engMcp.callTool("delete_object", { object_id: tbId });
      const probeFile = path.join(repoDir, "architecture", "Auto Layout Probe.kboard.json");
      record(
        "A-10-DELETE",
        "P1",
        !delRes.isError && !fs.existsSync(probeFile) ? "PASS" : "BLOCKER",
        `delete_object isError=${delRes.isError}, file_still_exists=${fs.existsSync(probeFile)}, msg=${delRes.raw.slice(0, 180)}`,
        { raw: delRes.raw.slice(0, 240) }
      );
    }

    // A1.3 Optimistic concurrency guard (expected_hash)
    const adr2Get = await engMcp.callTool("get_document", { object_id: adr2Id });
    const staleHash = adr2Get.parsed?.file_hash;
    const edit1 = await engMcp.callTool("update_document", {
      object_id: adr2Id,
      markdown: `${adr2Md}\n## Human Edit\nAdded retention policy: 30 days.\n`,
      expected_hash: staleHash,
    });
    const conflict = await engMcp.callTool("update_document", {
      object_id: adr2Id,
      markdown: "# Overwritten blindly\n",
      expected_hash: staleHash,
    });
    record(
      "A1.3",
      "P1",
      !edit1.isError && conflict.isError ? "PASS" : "BLOCKER",
      `Stale expected_hash rejected=${conflict.isError}: ${conflict.raw.slice(0, 140)}`
    );

    const gitStatus = execFileSync("git", ["status", "--short"], {
      cwd: repoDir,
      encoding: "utf8",
    }).trim();
    record(
      "F-07-GIT",
      "P1",
      gitStatus.includes("ADR-002") && gitStatus.includes("System Architecture.kboard.json")
        ? "PASS"
        : "FRICTION",
      `Git status cleanly reflects agent edits:\n${gitStatus}`
    );
  } finally {
    await engMcp.close();
  }

  // =========================================================================
  // P2 — Project Manager
  // =========================================================================
  const pmMcp = new McpClient(dbPath, manifest.keys.poc_pm_rw);
  try {
    const pmSpaceId = manifest.p2_pm.space_id;
    const pmList = await pmMcp.callTool("list_objects", { space_id: pmSpaceId });
    const pmObjs = Array.isArray(pmList.parsed) ? pmList.parsed : pmList.parsed?.objects ?? [];
    const typeKeysSeen = [...new Set(pmObjs.map((o) => o.type_key ?? ""))].sort();

    const taskRes = await pmMcp.callTool("get_document", {
      object_id: manifest.p2_pm.setup_ci_task_id,
    });
    const taskDoc = taskRes.parsed;
    const propsInDoc = taskDoc?.properties ?? null;
    const propValsInDoc = taskDoc?.property_values ?? null;
    const hasReadableProps = Boolean(
      (propsInDoc && Object.keys(propsInDoc).length > 0) ||
        (Array.isArray(propValsInDoc) && propValsInDoc.length > 0)
    );
    const hasHumanReadablePropKeys = Boolean(
      propsInDoc &&
        typeof propsInDoc === "object" &&
        "status" in propsInDoc &&
        propsInDoc.status === "In Progress"
    );
    const schemaRes = await pmMcp.callTool("get_space_schema", { space_id: pmSpaceId });
    const schemaTypes = (schemaRes.parsed?.object_types ?? []).map((t) => t.key);
    const schemaProps = (schemaRes.parsed?.properties ?? []).map((p) => p.key);
    record(
      "A2.1-READ-PROPS",
      "P2",
      !taskRes.isError && !schemaRes.isError && hasHumanReadablePropKeys && schemaTypes.includes("task")
        ? "PASS"
        : hasReadableProps
          ? "FRICTION"
          : "BLOCKER",
      `get_space_schema types=${JSON.stringify(schemaTypes)}, props=${JSON.stringify(schemaProps)}; Task 'Setup CI' properties=${JSON.stringify(propsInDoc)}.`,
      {
        type_keys_seen: typeKeysSeen,
        properties: propsInDoc,
        backlinks: taskDoc?.backlinks,
      }
    );

    const summaryMd = `# Weekly Executive Summary - Week 1

## Progress Highlights
- **Audit Log CSV Export** and **MCP Auth Hardening** completed QA.
- **Setup CI** completed in staging (pending manual status update to Done in Kanban).
- **Implement Offline Sync** in progress (Budi).

## Top Risks
1. **Critical — Agent Missing Structured Property API**: Agents cannot directly create typed Tasks or update Status/Priority via MCP.
2. **Medium — Empty Workspace Friction**: Non-tech teams need starter templates.
3. **Watcher Latency Validation**: Pending Windows benchmark under 200 files.

## Action Items per PIC
- **Budi (BE)**: Finalize Offline Sync + design MCP structured object/property mutation.
- **Sari (FE)**: Kanban drag UX polish + Starter Space templates.
- **Rina (PM)**: Draft external pilot onboarding checklist.
- **Andi (QA)**: Run Windows file watcher benchmark.
`;
    const sumRes = await pmMcp.callTool("create_document", {
      space_id: pmSpaceId,
      title: "Weekly Executive Summary - Week 1",
      folder_path: "reports",
      markdown: summaryMd,
    });
    record(
      "A2.1",
      "P2",
      !sumRes.isError ? "PASS" : "BLOCKER",
      `Weekly Executive Summary created in reports/ (type_key=${sumRes.parsed?.type_key ?? "unknown"}).`
    );

    const pmBoardId = manifest.p2_pm.roadmap_board_id;
    const pmbRes = await pmMcp.callTool("mutate_board", {
      object_id: pmBoardId,
      ops: [
        {
          op: "add_group",
          id: "grp_blockers",
          label: "Active Blockers",
          x: 420,
          y: 40,
          w: 320,
          h: 260,
          color: "#ef4444",
        },
        {
          op: "add_card",
          id: "card_blk_mcp",
          text: "Blocker: MCP cannot mutate Task Status/Priority",
          x: 450,
          y: 100,
          w: 260,
          h: 80,
          label: "Critical",
        },
        {
          op: "add_ref",
          id: "ref_risk1",
          object_id: manifest.p2_pm.risk_1_id,
          x: 450,
          y: 200,
          w: 260,
          h: 72,
        },
        {
          op: "connect",
          id: "edge_blk_beta",
          from_id: "card_blk_mcp",
          from_side: "left",
          to_id: "card_beta",
          to_side: "right",
          label: "Blocks Beta",
        },
      ],
    });
    record(
      "A2.2",
      "P2",
      !pmbRes.isError ? "PASS" : "BLOCKER",
      `Roadmap board mutated with Active Blockers group & edge to milestone (isError=${pmbRes.isError}).`,
      { raw: pmbRes.raw.slice(0, 200) }
    );

    // A2.3 End-to-end: create typed Task with properties, reject bad option, update Setup CI -> Done
    const badTaskRes = await pmMcp.callTool("create_document", {
      space_id: pmSpaceId,
      title: "Should Not Exist",
      type_key: "task",
      properties: { status: "InvalidStatus", priority: "High" },
    });
    const newTaskRes = await pmMcp.callTool("create_document", {
      space_id: pmSpaceId,
      title: "Add MCP Structured Property Tool",
      folder_path: "tasks",
      type_key: "task",
      markdown: "## Notes\nCreated directly as a typed Task by the PM agent.\n",
      properties: {
        status: "Todo",
        priority: "High",
        owner: "Budi (BE)",
        sprint: "Sprint 1",
      },
    });
    const updCiRes = await pmMcp.callTool("update_document", {
      object_id: manifest.p2_pm.setup_ci_task_id,
      properties: { status: "Done" },
    });
    const ciAfter = await pmMcp.callTool("get_document", {
      object_id: manifest.p2_pm.setup_ci_task_id,
    });
    const a23Pass =
      badTaskRes.isError &&
      !newTaskRes.isError &&
      newTaskRes.parsed?.type_key === "task" &&
      newTaskRes.parsed?.properties?.priority === "High" &&
      !updCiRes.isError &&
      ciAfter.parsed?.properties?.status === "Done";
    record(
      "A2.3",
      "P2",
      a23Pass ? "PASS" : "BLOCKER",
      `Typed Task create type_key=${newTaskRes.parsed?.type_key}, props=${JSON.stringify(newTaskRes.parsed?.properties)}; invalid option rejected=${badTaskRes.isError}; 'Setup CI' status updated to '${ciAfter.parsed?.properties?.status}'.`,
      {
        bad_err: badTaskRes.raw.slice(0, 140),
        created_type_key: newTaskRes.parsed?.type_key,
        setup_ci_props_after: ciAfter.parsed?.properties,
      }
    );
  } finally {
    await pmMcp.close();
  }

  // =========================================================================
  // P3 — HR / People Ops
  // =========================================================================
  const hrRw = new McpClient(dbPath, manifest.keys.poc_hr_rw);
  try {
    const hrSpaceId = manifest.p3_hr.space_id;
    const hsRes = await hrRw.callTool("list_spaces", {});
    const hrSpaces = Array.isArray(hsRes.parsed) ? hsRes.parsed : hsRes.parsed?.spaces ?? [];
    const scopeOk = !hsRes.isError && hrSpaces.length === 1 && hrSpaces[0].id === hrSpaceId;

    const x1 = await hrRw.callTool("get_document", {
      object_id: manifest.p1_eng.adr001_id,
    });
    const x2 = await hrRw.callTool("list_objects", {
      space_id: manifest.p2_pm.space_id,
    });
    record(
      "A3.2-SCOPE",
      "P3",
      scopeOk && x1.isError && x2.isError ? "PASS" : "BLOCKER",
      `HR key sees only HR space (${hrSpaces.length} space); cross-space get_document(Eng) denied=${x1.isError}; list_objects(PM) denied=${x2.isError}.`,
      { eng_deny_msg: x1.raw.slice(0, 120), pm_deny_msg: x2.raw.slice(0, 120) }
    );

    const ftsRes = await hrRw.callTool("search_objects", {
      space_id: hrSpaceId,
      query: "system design",
    });
    const ftsHits = Array.isArray(ftsRes.parsed) ? ftsRes.parsed : ftsRes.parsed?.results ?? [];
    const hitTitles = ftsHits.map((h) => h.title);

    const candRes = await hrRw.callTool("get_document", {
      object_id: manifest.p3_hr.candidate_ids[0],
    });
    const candDoc = candRes.parsed;
    const candProps = candDoc?.properties ?? null;
    const candHasReadableProps = Boolean(
      candProps &&
        typeof candProps === "object" &&
        "role" in candProps &&
        "stage" in candProps &&
        "score" in candProps
    );
    record(
      "A3.1-CANDIDATE-READ",
      "P3",
      !ftsRes.isError && ftsHits.length === 3 && candHasReadableProps
        ? "PASS"
        : !ftsRes.isError && ftsHits.length === 3
          ? "FRICTION"
          : "BLOCKER",
      `FTS5 'system design' matched ${ftsHits.length}/3 Backend candidates (${JSON.stringify(hitTitles)}); Candidate named properties=${JSON.stringify(candProps)}.`,
      { cand_keys: Object.keys(candDoc ?? {}).sort(), cand_props: candProps }
    );

    const compMd = `# Shortlist Comparison - Backend

| Candidate | Strengths (from notes) | Risks (from notes) | Next Interview Focus |
| :--- | :--- | :--- | :--- |
| Dian Pratama | Strong Rust & SQLite WAL fundamentals; solid offline-first system design | Limited Windows security API experience | Final architecture deep-dive |
| Fajar Nugroho | Pragmatic debugging; strong API auth & rate-limiting system design | Top-of-band salary expectation; 2-month notice | Timeline & compensation alignment |
| Nadia Kusuma | Solid Go & Postgres; curious about Rust | No prior desktop app experience | Local-first conflict resolution probe |
`;
    const compRes = await hrRw.callTool("create_document", {
      space_id: hrSpaceId,
      title: "Shortlist Comparison - Backend",
      folder_path: "shortlists",
      markdown: compMd,
    });
    record(
      "A3.1",
      "P3",
      !compRes.isError ? "PASS" : "BLOCKER",
      "Created Shortlist Comparison - Backend document in People & HR."
    );
  } finally {
    await hrRw.close();
  }

  // Read-only HR key enforcement
  const hrRo = new McpClient(dbPath, manifest.keys.poc_hr_ro);
  try {
    const hrSpaceId = manifest.p3_hr.space_id;
    const roRead = await hrRo.callTool("list_objects", { space_id: hrSpaceId });
    const roWrite = await hrRo.callTool("create_document", {
      space_id: hrSpaceId,
      title: "Unauthorized Offer",
      markdown: "blocked",
    });
    const roDel = await hrRo.callTool("delete_object", {
      object_id: manifest.p3_hr.candidate_ids[0],
    });
    record(
      "A3.2-RO",
      "P3",
      !roRead.isError && roWrite.isError && roDel.isError ? "PASS" : "BLOCKER",
      `Read-only key allowed list_objects=${!roRead.isError}, blocked create_document=${roWrite.isError}, blocked delete_object=${roDel.isError}.`,
      { write_msg: roWrite.raw.slice(0, 120), del_msg: roDel.raw.slice(0, 120) }
    );
  } finally {
    await hrRo.close();
  }

  // =========================================================================
  // Audit Log & Secret Hygiene Check
  // =========================================================================
  const db = new DatabaseSync(dbPath, { readOnly: true });
  try {
    const rows = db
      .prepare("SELECT action, result, actor_name, detail_json FROM audit_log ORDER BY id ASC")
      .all();
    const deniedCount = rows.filter((r) => r.result !== "ok" && r.result !== "allowed").length;
    const secretLeak = rows.some((r) => String(r.detail_json ?? "").includes("krt_"));
    const actions = [...new Set(rows.map((r) => r.action))].sort();
    const resultsDist = rows.reduce((acc, r) => {
      acc[r.result] = (acc[r.result] ?? 0) + 1;
      return acc;
    }, {});
    record(
      "A-10-AUDIT",
      "ALL",
      rows.length >= 8 && deniedCount >= 2 && !secretLeak ? "PASS" : "FRICTION",
      `audit_log recorded ${rows.length} entries (results=${JSON.stringify(resultsDist)}), secret_leak=${secretLeak}, actions=${JSON.stringify(actions)}.`,
      { total_rows: rows.length, results_dist: resultsDist, actions }
    );
  } finally {
    db.close();
  }

  const reportPath = path.join(SANDBOX, "wave1_verify_results.json");
  fs.writeFileSync(reportPath, JSON.stringify(results, null, 2), "utf8");
  console.log(`\nSaved detailed results to ${reportPath}`);
}

run().catch((err) => {
  console.error(err);
  process.exit(1);
});

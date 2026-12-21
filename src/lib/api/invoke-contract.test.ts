import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { describe, expect, it } from "vitest";

const require = createRequire(import.meta.url);
const ts = require("typescript") as typeof import("typescript");

const ROOT = process.cwd();
const API_DIR = path.join(ROOT, "src", "lib", "api");
const RUST_SRC = path.join(ROOT, "src-tauri", "src");

const INJECTED_RUST_TYPES =
  /^(?:State|AppHandle|Window|WebviewWindow|tauri::State|tauri::AppHandle|tauri::Window|tauri::WebviewWindow)\b/;

/** Rust commands not called from the frontend (used by the local HTTP API/tests). */
const UNUSED_RUST_COMMANDS = ["list_pending_pairings_cmd"];

interface TsInvokeCall {
  file: string;
  keys: string[];
  dynamic: boolean;
}

interface RustCommand {
  file: string;
  params: Array<{ name: string; type: string }>;
}

function toPosix(value: string): string {
  return value.split(path.sep).join("/");
}

function walkFiles(dir: string, ext: string, out: string[] = []): string[] {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walkFiles(full, ext, out);
    else if (entry.name.endsWith(ext)) out.push(full);
  }
  return out;
}

function collectTsInvokes(): Map<string, TsInvokeCall[]> {
  const commands = new Map<string, TsInvokeCall[]>();
  const files = fs
    .readdirSync(API_DIR)
    .filter((name) => name.endsWith(".ts") && !name.endsWith(".test.ts"))
    .sort();
  for (const name of files) {
    const file = path.join(API_DIR, name);
    const source = fs.readFileSync(file, "utf8");
    const sf = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
    const rel = toPosix(path.relative(ROOT, file));
    function visit(node: import("typescript").Node) {
      if (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        node.expression.text === "invoke" &&
        node.arguments.length >= 1 &&
        ts.isStringLiteralLike(node.arguments[0])
      ) {
        const command = node.arguments[0].text;
        const call: TsInvokeCall = { file: rel, keys: [], dynamic: false };
        if (node.arguments.length > 1) {
          const payload = node.arguments[1];
          if (ts.isObjectLiteralExpression(payload)) {
            for (const prop of payload.properties) {
              if (ts.isShorthandPropertyAssignment(prop)) {
                call.keys.push(prop.name.text);
              } else if (
                ts.isPropertyAssignment(prop) &&
                (ts.isIdentifier(prop.name) || ts.isStringLiteral(prop.name))
              ) {
                call.keys.push(prop.name.text);
              } else {
                call.dynamic = true;
              }
            }
          } else {
            call.dynamic = true;
          }
        }
        const list = commands.get(command) ?? [];
        list.push(call);
        commands.set(command, list);
      }
      ts.forEachChild(node, visit);
    }
    visit(sf);
  }
  return commands;
}

function splitTopLevel(input: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of input) {
    if ("<([{".includes(ch)) depth++;
    else if (">)]}".includes(ch)) depth--;
    if (ch === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else {
      current += ch;
    }
  }
  if (current.trim()) parts.push(current);
  return parts.map((part) => part.trim()).filter(Boolean);
}

function collectRustCommands(): Map<string, RustCommand> {
  const commands = new Map<string, RustCommand>();
  for (const file of walkFiles(RUST_SRC, ".rs")) {
    const text = fs.readFileSync(file, "utf8");
    const re =
      /#\[tauri::command[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)\s*(?:<[^>]*>)?\s*\(/g;
    let match: RegExpExecArray | null;
    while ((match = re.exec(text))) {
      const name = match[1];
      let index = re.lastIndex;
      let depth = 1;
      let paramsText = "";
      while (index < text.length && depth > 0) {
        const ch = text[index];
        if (ch === "(") depth++;
        else if (ch === ")") {
          depth--;
          if (depth === 0) break;
        }
        paramsText += ch;
        index++;
      }
      const params = splitTopLevel(paramsText).map((param) => {
        const colon = param.indexOf(":");
        if (colon === -1) return { name: param.trim(), type: "" };
        return {
          name: param.slice(0, colon).replace(/^mut\s+/, "").trim(),
          type: param.slice(colon + 1).trim(),
        };
      });
      commands.set(name, { file: toPosix(path.relative(ROOT, file)), params });
      re.lastIndex = index;
    }
  }
  return commands;
}

function snakeToCamel(name: string): string {
  return name.replace(/_([a-z0-9])/g, (_, ch: string) => ch.toUpperCase());
}

function expectedInvokeKeys(command: RustCommand): string[] {
  return command.params
    .filter((param) => !INJECTED_RUST_TYPES.test(param.type))
    .map((param) => snakeToCamel(param.name))
    .sort();
}

const tsInvokes = collectTsInvokes();
const rustCommands = collectRustCommands();

describe("invoke() contract against Rust commands", () => {
  it("finds invoke calls and Rust commands", () => {
    expect(tsInvokes.size).toBeGreaterThan(0);
    expect(rustCommands.size).toBeGreaterThan(0);
  });

  it("every invoke() command exists as a #[tauri::command] in Rust", () => {
    const missing = [...tsInvokes.keys()].filter((command) => !rustCommands.has(command));
    expect(missing).toEqual([]);
  });

  it("every Rust command is used by the frontend or explicitly allowlisted", () => {
    const unused = [...rustCommands.keys()]
      .filter((command) => !tsInvokes.has(command))
      .sort();
    expect(unused).toEqual([...UNUSED_RUST_COMMANDS].sort());
  });

  it("static invoke payload keys match Rust parameter names (camelCase)", () => {
    const violations: string[] = [];
    for (const [command, calls] of tsInvokes) {
      const rust = rustCommands.get(command);
      if (!rust) continue;
      const expected = expectedInvokeKeys(rust);
      for (const call of calls) {
        if (call.dynamic) {
          violations.push(`${call.file}: ${command} has a dynamic payload`);
          continue;
        }
        const actual = [...call.keys].sort();
        const missingInRust = actual.filter((key) => !expected.includes(key));
        const missingInTs = expected.filter((key) => !actual.includes(key));
        if (missingInRust.length || missingInTs.length) {
          violations.push(
            `${call.file}: ${command} keys=${JSON.stringify(actual)} expected=${JSON.stringify(expected)}`
          );
        }
      }
    }
    expect(violations).toEqual([]);
  });

  it("registers every #[tauri::command] in generate_handler!", () => {
    const libSource = fs.readFileSync(path.join(RUST_SRC, "lib.rs"), "utf8");
    const match = /generate_handler!\s*\[([\s\S]*?)\]/.exec(libSource);
    expect(match).not.toBeNull();
    const registered = new Set(
      (match?.[1] ?? "")
        .split(",")
        .map((entry) => entry.replace(/\/\/.*$/gm, "").trim())
        .filter(Boolean)
    );
    const defined = new Set(rustCommands.keys());
    const missingFromRegistry = [...defined].filter((name) => !registered.has(name)).sort();
    const missingDefinition = [...registered].filter((name) => !defined.has(name)).sort();
    expect(missingFromRegistry).toEqual([]);
    expect(missingDefinition).toEqual([]);
    expect(registered.size).toBe(defined.size);
  });
});

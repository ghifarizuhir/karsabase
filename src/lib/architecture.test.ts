import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";

const SRC_LIB = path.resolve(process.cwd(), "src", "lib");
const SRC_ROOT = path.resolve(process.cwd(), "src");

const PURE_DIRS = new Set(["domain", "api", "preview", "blocks", "board", "codeHighlight"]);
const FORBIDDEN_FOR_PURE = new Set(["stores", "features", "shared"]);

function walk(dir: string, out: string[] = []): string[] {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, out);
    else if (/\.(svelte|ts)$/.test(entry.name)) out.push(full);
  }
  return out;
}

function toPosix(value: string): string {
  return value.split(path.sep).join("/");
}

function extractSpecifiers(content: string): string[] {
  const specs = new Set<string>();
  const patterns = [
    /\bfrom\s+["']([^"']+)["']/g,
    /\bimport\s+["']([^"']+)["']/g,
    /\bimport\s*\(\s*["']([^"']+)["']\s*\)/g,
    /\brequire\s*\(\s*["']([^"']+)["']\s*\)/g,
  ];
  for (const pattern of patterns) {
    let match: RegExpExecArray | null;
    while ((match = pattern.exec(content))) specs.add(match[1]);
  }
  return [...specs];
}

/** Resolves alias/relative specifiers to a path relative to src/lib (posix). */
function resolveTarget(file: string, spec: string): string | null {
  let absolute: string | null = null;
  if (spec.startsWith("$lib/")) {
    absolute = path.join(SRC_LIB, spec.slice("$lib/".length));
  } else if (spec.startsWith(".")) {
    absolute = path.resolve(path.dirname(file), spec);
  }
  if (!absolute) return null;
  return toPosix(path.relative(SRC_LIB, absolute));
}

const libFiles = walk(SRC_LIB).map((file) => ({
  file,
  rel: toPosix(path.relative(SRC_LIB, file)),
  content: fs.readFileSync(file, "utf8"),
}));

describe("architecture boundaries", () => {
  it("keeps pure layers free of stores, features, shared, and Svelte files", () => {
    const violations: string[] = [];
    for (const { file, rel, content } of libFiles) {
      const top = rel.split("/")[0];
      if (!PURE_DIRS.has(top)) continue;
      for (const spec of extractSpecifiers(content)) {
        const target = resolveTarget(file, spec);
        if (!target) continue;
        const targetTop = target.split("/")[0];
        if (
          FORBIDDEN_FOR_PURE.has(targetTop) ||
          target.endsWith(".svelte") ||
          targetTop === "workspace" ||
          targetTop === "settings.svelte" ||
          targetTop === "mermaid"
        ) {
          violations.push(`${rel} -> ${spec}`);
        }
      }
    }
    expect(violations).toEqual([]);
  });

  it("keeps shared modules free of feature imports", () => {
    const violations: string[] = [];
    for (const { file, rel, content } of libFiles) {
      if (rel.split("/")[0] !== "shared") continue;
      for (const spec of extractSpecifiers(content)) {
        const target = resolveTarget(file, spec);
        if (target && target.split("/")[0] === "features") {
          violations.push(`${rel} -> ${spec}`);
        }
      }
    }
    expect(violations).toEqual([]);
  });

  it("does not use the removed $lib/workspace barrel", () => {
    const violations: string[] = [];
    for (const file of walk(SRC_ROOT)) {
      const content = fs.readFileSync(file, "utf8");
      for (const spec of extractSpecifiers(content)) {
        const target = resolveTarget(file, spec);
        if (spec === "$lib/workspace" || target === "workspace" || target === "workspace.ts") {
          violations.push(`${toPosix(path.relative(SRC_ROOT, file))} -> ${spec}`);
        }
      }
    }
    expect(violations).toEqual([]);
    expect(fs.existsSync(path.join(SRC_LIB, "workspace.ts"))).toBe(false);
  });
});

import type { CodeToken, CodeTokenKind } from "./types";

export function pushToken(out: CodeToken[], kind: CodeTokenKind, text: string) {
  if (!text) return;
  const last = out[out.length - 1];
  if (last && last.kind === kind) {
    last.text += text;
  } else {
    out.push({ kind, text });
  }
}

export function isIdentStart(ch: string): boolean {
  return /[A-Za-z_$]/.test(ch);
}

export function isIdentPart(ch: string): boolean {
  return /[A-Za-z0-9_$]/.test(ch);
}

export function isDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

export function isHexDigit(ch: string): boolean {
  return /[0-9a-fA-F]/.test(ch);
}

export function readQuotedString(src: string, start: number, quote: string): number {
  let i = start + 1;
  while (i < src.length) {
    const ch = src[i];
    if (ch === "\\" && i + 1 < src.length) {
      i += 2;
      continue;
    }
    if (ch === quote) {
      return i + 1;
    }
    if (quote !== "`" && ch === "\n") {
      return i;
    }
    i++;
  }
  return src.length;
}

export function readNumber(src: string, start: number): number {
  let i = start;
  if (src[i] === "0" && i + 1 < src.length) {
    const next = src[i + 1];
    if (next === "x" || next === "X") {
      i += 2;
      while (i < src.length && (isHexDigit(src[i]) || src[i] === "_")) i++;
      return i;
    }
    if (next === "b" || next === "B" || next === "o" || next === "O") {
      i += 2;
      while (i < src.length && (/[0-7]/.test(src[i]) || src[i] === "_")) i++;
      return i;
    }
  }
  while (i < src.length && (isDigit(src[i]) || src[i] === "_")) i++;
  if (i + 1 < src.length && src[i] === "." && isDigit(src[i + 1])) {
    i++;
    while (i < src.length && (isDigit(src[i]) || src[i] === "_")) i++;
  }
  if (i < src.length && (src[i] === "e" || src[i] === "E")) {
    let j = i + 1;
    if (j < src.length && (src[j] === "+" || src[j] === "-")) j++;
    if (j < src.length && isDigit(src[j])) {
      i = j;
      while (i < src.length && isDigit(src[i])) i++;
    }
  }
  // Numeric suffixes (Rust u32/f64/usize, JS n)
  while (i < src.length && /[A-Za-z0-9]/.test(src[i])) i++;
  return i;
}

export function nextNonSpaceIndex(src: string, start: number): number {
  let i = start;
  while (i < src.length && (src[i] === " " || src[i] === "\t")) i++;
  return i;
}

export function nextNonWhitespaceIndex(src: string, start: number): number {
  let i = start;
  while (i < src.length && /\s/.test(src[i])) i++;
  return i;
}

import type { CodeToken } from "../types";
import { pushToken, readQuotedString } from "../scanners";
import { tokenizeCLike } from "./clike";

export function tokenizeHTML(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;

  while (i < src.length) {
    if (src.startsWith("<!--", i)) {
      const end = src.indexOf("-->", i + 4);
      const stop = end === -1 ? src.length : end + 3;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    // Svelte block tags {#if ...}, {/if}, {:else}, {@const ...}
    if (src[i] === "{" && /[#/:@]/.test(src[i + 1] ?? "")) {
      const end = src.indexOf("}", i + 1);
      const stop = end === -1 ? src.length : end + 1;
      pushToken(out, "keyword", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (src[i] === "<" && (/[A-Za-z/!]/.test(src[i + 1] ?? ""))) {
      pushToken(out, "punct", src[i] === "<" && src[i + 1] === "/" ? "</" : "<");
      i += src[i + 1] === "/" ? 2 : 1;

      // Tag name
      let j = i;
      while (j < src.length && /[A-Za-z0-9:._!-]/.test(src[j])) j++;
      pushToken(out, "tag", src.slice(i, j));
      i = j;

      // Attributes until >
      while (i < src.length && src[i] !== ">") {
        const ch = src[i];
        if (ch === "/" && src[i + 1] === ">") {
          pushToken(out, "punct", "/>");
          i += 2;
          break;
        }
        if (ch === '"' || ch === "'") {
          const stop = readQuotedString(src, i, ch);
          pushToken(out, "string", src.slice(i, stop));
          i = stop;
          continue;
        }
        if (ch === "{") {
          let depth = 1;
          let k = i + 1;
          while (k < src.length && depth > 0) {
            if (src[k] === "{") depth++;
            else if (src[k] === "}") depth--;
            k++;
          }
          pushToken(out, "punct", "{");
          const inner = tokenizeCLike(src.slice(i + 1, Math.max(i + 1, k - 1)), "typescript");
          for (const t of inner) pushToken(out, t.kind, t.text);
          if (src[k - 1] === "}") pushToken(out, "punct", "}");
          i = k;
          continue;
        }
        if (ch === "=") {
          pushToken(out, "operator", "=");
          i++;
          continue;
        }
        if (/[A-Za-z:@_-]/.test(ch)) {
          let k = i + 1;
          while (k < src.length && /[A-Za-z0-9:@._|-]/.test(src[k])) k++;
          pushToken(out, "attr", src.slice(i, k));
          i = k;
          continue;
        }
        pushToken(out, "plain", ch);
        i++;
      }

      if (src[i] === ">") {
        pushToken(out, "punct", ">");
        i++;
      }
      continue;
    }

    pushToken(out, "plain", src[i]);
    i++;
  }

  return out;
}

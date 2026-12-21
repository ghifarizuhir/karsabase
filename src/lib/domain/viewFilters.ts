import type { ObjectWithProperties, ViewFilterOp, ViewFilterRule, ViewSortRule } from "./types";
import { SORT_TITLE_KEY, SORT_UPDATED_AT_KEY } from "./catalog";

export function parseViewSorts(raw: string | undefined): ViewSortRule[] {
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const rules: ViewSortRule[] = [];
    for (const item of parsed) {
      if (
        item &&
        typeof item === "object" &&
        typeof item.propertyId === "string" &&
        item.propertyId.trim().length > 0
      ) {
        const direction = item.direction === "asc" ? "asc" : "desc";
        rules.push({ propertyId: item.propertyId.trim(), direction });
      }
    }
    return rules;
  } catch {
    return [];
  }
}

export function parseViewFilters(raw: string | undefined): ViewFilterRule[] {
  if (!raw) return [];
  const validOps = new Set<string>([
    "equals",
    "not_equals",
    "contains",
    "is_empty",
    "is_not_empty",
    "gt",
    "lt",
  ]);
  try {
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const rules: ViewFilterRule[] = [];
    for (const item of parsed) {
      if (
        item &&
        typeof item === "object" &&
        typeof item.propertyId === "string" &&
        item.propertyId.trim().length > 0 &&
        typeof item.op === "string" &&
        validOps.has(item.op)
      ) {
        rules.push({
          propertyId: item.propertyId.trim(),
          op: item.op as ViewFilterOp,
          value: item.value ?? null,
        });
      }
    }
    return rules;
  } catch {
    return [];
  }
}

export function getParsedItemPropValue(
  item: ObjectWithProperties,
  propertyId: string
): unknown {
  const pv = item.property_values.find((p) => p.property_id === propertyId);
  if (!pv) return null;
  try {
    return JSON.parse(pv.value_json);
  } catch {
    return pv.value_json;
  }
}

export function isEmptyPropValue(val: unknown): boolean {
  if (val === null || val === undefined) return true;
  if (typeof val === "string") return val.trim() === "";
  if (Array.isArray(val)) return val.length === 0;
  return false;
}

export function matchesViewFilter(
  item: ObjectWithProperties,
  rule: ViewFilterRule
): boolean {
  const val = getParsedItemPropValue(item, rule.propertyId);
  if (rule.op === "is_empty") return isEmptyPropValue(val);
  if (rule.op === "is_not_empty") return !isEmptyPropValue(val);

  const target = rule.value;
  if (target === null || target === undefined || String(target).trim() === "") {
    return true;
  }

  if (rule.op === "equals") {
    if (Array.isArray(val)) {
      return val.some((x) => String(x).toLowerCase() === String(target).toLowerCase());
    }
    if (typeof val === "boolean") {
      return val === (String(target).toLowerCase() === "true");
    }
    if (typeof val === "number") {
      const n = Number(target);
      return !Number.isNaN(n) && val === n;
    }
    return !isEmptyPropValue(val) && String(val).toLowerCase() === String(target).toLowerCase();
  }

  if (rule.op === "not_equals") {
    if (Array.isArray(val)) {
      return !val.some((x) => String(x).toLowerCase() === String(target).toLowerCase());
    }
    if (typeof val === "boolean") {
      return val !== (String(target).toLowerCase() === "true");
    }
    if (typeof val === "number") {
      const n = Number(target);
      return Number.isNaN(n) || val !== n;
    }
    return isEmptyPropValue(val) || String(val).toLowerCase() !== String(target).toLowerCase();
  }

  if (rule.op === "contains") {
    const needle = String(target).toLowerCase();
    if (Array.isArray(val)) {
      return val.some((x) => String(x).toLowerCase().includes(needle));
    }
    return !isEmptyPropValue(val) && String(val).toLowerCase().includes(needle);
  }

  if (rule.op === "gt" || rule.op === "lt") {
    if (isEmptyPropValue(val)) return false;
    const numVal = typeof val === "number" ? val : Number(val);
    const numTarget = Number(target);
    if (!Number.isNaN(numVal) && !Number.isNaN(numTarget)) {
      return rule.op === "gt" ? numVal > numTarget : numVal < numTarget;
    }
    const cmp = String(val).localeCompare(String(target));
    return rule.op === "gt" ? cmp > 0 : cmp < 0;
  }

  return true;
}

export function compareBySortRule(
  a: ObjectWithProperties,
  b: ObjectWithProperties,
  rule: ViewSortRule
): number {
  const dir = rule.direction === "asc" ? 1 : -1;
  if (rule.propertyId === SORT_UPDATED_AT_KEY) {
    return (a.object.updated_at - b.object.updated_at) * dir;
  }
  if (rule.propertyId === SORT_TITLE_KEY) {
    return (
      (a.object.title || "Untitled").localeCompare(b.object.title || "Untitled") *
      dir
    );
  }

  const av = getParsedItemPropValue(a, rule.propertyId);
  const bv = getParsedItemPropValue(b, rule.propertyId);
  const aEmpty = isEmptyPropValue(av);
  const bEmpty = isEmptyPropValue(bv);
  if (aEmpty && bEmpty) return 0;
  // Always keep empty values at the bottom regardless of sort direction.
  if (aEmpty) return 1;
  if (bEmpty) return -1;

  if (typeof av === "number" && typeof bv === "number") {
    return (av - bv) * dir;
  }
  if (typeof av === "boolean" && typeof bv === "boolean") {
    return ((av ? 1 : 0) - (bv ? 1 : 0)) * dir;
  }
  const as = Array.isArray(av) ? av.join(", ") : String(av);
  const bs = Array.isArray(bv) ? bv.join(", ") : String(bv);
  return as.localeCompare(bs) * dir;
}

export function parseJsonStringArray(raw: string | undefined): string[] {
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      return parsed.filter((item): item is string => typeof item === "string");
    }
  } catch {
    // ignore malformed JSON
  }
  return [];
}

// Fractional indexing for stacking order (`z`). Keys compare correctly with plain
// string comparison, and a new key can always be generated between any two keys
// without touching other elements, which keeps concurrent edits conflict-free.
// Based on the midpoint algorithm used by the `fractional-indexing` library.

const DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

function midpoint(a: string, b: string | null): string {
  if (b !== null && a >= b) {
    throw new Error(`zBetween: ${a} must sort before ${b}`);
  }
  if (b !== null) {
    // Strip the common prefix.
    let n = 0;
    while ((a[n] ?? DIGITS[0]) === b[n]) n++;
    if (n > 0) return b.slice(0, n) + midpoint(a.slice(n), b.slice(n));
  }
  const digitA = a ? DIGITS.indexOf(a[0]) : 0;
  const digitB = b !== null ? DIGITS.indexOf(b[0]) : DIGITS.length;
  if (digitB - digitA > 1) {
    return DIGITS[Math.round(0.5 * (digitA + digitB))];
  }
  if (b !== null && b.length > 1) {
    return b.slice(0, 1);
  }
  return DIGITS[digitA] + midpoint(a.slice(1), null);
}

/** Returns a key strictly between `lo` and `hi` (either may be null for open-ended). */
export function zBetween(lo: string | null, hi: string | null): string {
  return midpoint(lo ?? "", hi);
}

export function compareZ(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

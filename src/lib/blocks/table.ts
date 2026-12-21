// Pure table-data helpers used by the block editor's table block.

export interface TableColumns {
  headers: string[];
  rows: string[][];
}

/** Appends an empty row with `colCount` cells. */
export function appendTableRow(rows: string[][], colCount: number): string[][] {
  const width = Math.max(1, colCount);
  return [...rows, Array.from({ length: width }, () => "")];
}

/** Removes a row unless it would leave the table without any rows. */
export function removeTableRow(rows: string[][], rowIdx: number): string[][] {
  if (rows.length <= 1 || rowIdx < 0 || rowIdx >= rows.length) return rows;
  return rows.filter((_, idx) => idx !== rowIdx);
}

/** Adds a named column at the end and pads every row with an empty cell. */
export function appendTableColumn(headers: string[], rows: string[][]): TableColumns {
  return {
    headers: [...headers, `Column ${headers.length + 1}`],
    rows: rows.map((row) => [...row, ""]),
  };
}

/** Removes a column unless it would leave the table without any columns. */
export function removeTableColumn(
  headers: string[],
  rows: string[][],
  colIdx: number
): TableColumns {
  if (headers.length <= 1 || colIdx < 0 || colIdx >= headers.length) {
    return { headers, rows };
  }
  return {
    headers: headers.filter((_, idx) => idx !== colIdx),
    rows: rows.map((row) => row.filter((_, idx) => idx !== colIdx)),
  };
}

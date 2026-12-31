import { useEffect, useMemo, useState } from "react";
import type { QueryResult } from "../types";
import { formatCellValue, maskPiiValue } from "../utils/pii";

interface DataTableProps {
  result: QueryResult;
  piiBlur: boolean;
  stmtSuccessLabel: string;
}

const STATUS_BADGE_VALUES = new Set(["ORDER_PAID", "INVOICE_SYNC", "SETTLED", "ACTIVE", "ADMIN", "PAID"]);

function compareValues(a: unknown, b: unknown): number {
  const aNull = a === null || a === undefined;
  const bNull = b === null || b === undefined;
  if (aNull && bNull) return 0;
  if (aNull) return 1;
  if (bNull) return -1;

  const numA = typeof a === "number" ? a : Number(String(a).trim());
  const numB = typeof b === "number" ? b : Number(String(b).trim());
  if (!Number.isNaN(numA) && !Number.isNaN(numB) && String(a).trim() !== "" && String(b).trim() !== "") {
    return numA - numB;
  }
  return formatCellValue(a).toLowerCase().localeCompare(formatCellValue(b).toLowerCase());
}

export function DataTable({ result, piiBlur, stmtSuccessLabel }: DataTableProps) {
  const [sortState, setSortState] = useState<{ col: number; asc: boolean } | null>(null);

  useEffect(() => {
    setSortState(null);
  }, [result]);

  const sortedRows = useMemo(() => {
    if (!sortState) return result.rows;
    const { col, asc } = sortState;
    return [...result.rows].sort((ra, rb) => {
      const a = ra[col];
      const b = rb[col];
      const aNull = a === null || a === undefined;
      const bNull = b === null || b === undefined;
      const ord = compareValues(a, b);
      if (aNull || bNull) return ord;
      return asc ? ord : -ord;
    });
  }, [result.rows, sortState]);

  if (result.columns.length === 0) {
    return (
      <div className="flex h-full items-center justify-center rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-6 text-xs text-omni-on-surface-variant">
        {stmtSuccessLabel} ({result.affected_rows} • {result.execution_time_ms} ms)
      </div>
    );
  }

  const piiSet = new Set(result.pii_columns);

  const toggleSort = (colIdx: number) => {
    setSortState((prev) =>
      prev && prev.col === colIdx ? { col: colIdx, asc: !prev.asc } : { col: colIdx, asc: true }
    );
  };

  return (
    <div className="overflow-x-auto rounded-lg border border-omni-outline-variant bg-omni-surface-lowest">
      <table className="min-w-full border-collapse text-left">
        <thead className="border-b border-omni-outline-variant bg-omni-surface-low">
          <tr>
            {result.columns.map((col, idx) => {
              const active = sortState?.col === idx;
              const indicator = active ? (sortState.asc ? " ▲" : " ▼") : "";
              return (
                <th
                  key={`${col}-${idx}`}
                  scope="col"
                  aria-sort={
                    active ? (sortState.asc ? "ascending" : "descending") : "none"
                  }
                  className="whitespace-nowrap px-4 py-2.5 font-mono text-xs font-medium text-omni-on-surface-variant"
                >
                  <button
                    type="button"
                    onClick={() => toggleSort(idx)}
                    className={`inline-flex cursor-pointer items-center gap-1 hover:text-omni-on-surface ${
                      active ? "font-semibold text-omni-primary" : ""
                    }`}
                  >
                    <span>
                      {col}
                      {piiSet.has(idx) && " (PII)"}
                    </span>
                    {indicator && <span>{indicator}</span>}
                  </button>
                </th>
              );
            })}
          </tr>
        </thead>
        <tbody className="divide-y divide-omni-outline-variant">
          {sortedRows.map((row, rIdx) => (
            <tr
              key={rIdx}
              className="transition-colors duration-100 hover:bg-omni-surface-low"
            >
              {row.map((cell, cIdx) => {
                const colName = result.columns[cIdx];
                const isNull = cell === null || cell === undefined;
                const isPii = piiSet.has(cIdx);
                const text = isNull
                  ? "NULL"
                  : isPii && piiBlur
                  ? maskPiiValue(cell, colName)
                  : formatCellValue(cell);
                const isStatusBadge =
                  !isNull &&
                  typeof cell === "string" &&
                  STATUS_BADGE_VALUES.has(cell.toUpperCase());

                return (
                  <td
                    key={cIdx}
                    className={`whitespace-nowrap px-4 py-2.5 ${
                      isPii || isNull || typeof cell === "number"
                        ? "font-mono text-xs tabular-nums"
                        : "text-[13px]"
                    } ${
                      isNull
                        ? "italic text-omni-on-surface-variant"
                        : isPii && piiBlur
                        ? "text-omni-on-surface-variant"
                        : "text-omni-on-surface"
                    }`}
                  >
                    {isStatusBadge ? (
                      <span className="rounded-sm bg-omni-success-container px-2 py-0.5 font-mono text-[11px] font-semibold text-omni-on-success-container">
                        {text}
                      </span>
                    ) : (
                      text
                    )}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

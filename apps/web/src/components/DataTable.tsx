import type { QueryResult } from "../types";
import { formatCellValue, maskPiiValue } from "../utils/pii";

interface DataTableProps {
  result: QueryResult;
  piiBlur: boolean;
  stmtSuccessLabel: string;
}

const STATUS_BADGE_VALUES = new Set(["ORDER_PAID", "INVOICE_SYNC", "SETTLED", "ACTIVE", "ADMIN", "PAID"]);

export function DataTable({ result, piiBlur, stmtSuccessLabel }: DataTableProps) {
  if (result.columns.length === 0) {
    return (
      <div className="flex h-full items-center justify-center rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-6 text-xs text-omni-on-surface-variant">
        {stmtSuccessLabel} ({result.affected_rows} • {result.execution_time_ms} ms)
      </div>
    );
  }

  const piiSet = new Set(result.pii_columns);

  return (
    <div className="overflow-x-auto rounded-lg border border-omni-outline-variant bg-omni-surface-lowest">
      <table className="w-full border-collapse text-left">
        <thead className="border-b border-omni-outline-variant bg-omni-surface-low">
          <tr>
            {result.columns.map((col, idx) => (
              <th
                key={`${col}-${idx}`}
                scope="col"
                className="whitespace-nowrap px-4 py-2.5 font-mono text-xs font-medium text-omni-on-surface-variant"
              >
                {col}
                {piiSet.has(idx) && " (PII)"}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-omni-outline-variant">
          {result.rows.map((row, rIdx) => (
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
                    className={`max-w-xs truncate px-4 py-2.5 ${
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

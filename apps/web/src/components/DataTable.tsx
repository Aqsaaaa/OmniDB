import { CheckCircle2 } from "lucide-react";
import type { QueryResult } from "../types";
import { MASK_PLACEHOLDER, formatCellValue } from "../utils/pii";

interface DataTableProps {
  result: QueryResult;
  piiBlur: boolean;
}

export function DataTable({ result, piiBlur }: DataTableProps) {
  if (result.columns.length === 0) {
    return (
      <div className="flex h-full items-center justify-center p-8">
        <div className="flex flex-col items-center rounded-2xl border border-emerald-200 bg-emerald-50/70 px-8 py-6 text-center dark:border-emerald-500/30 dark:bg-emerald-500/10">
          <CheckCircle2 className="h-8 w-8 text-emerald-500" />
          <p className="mt-2 text-sm font-semibold text-emerald-800 dark:text-emerald-200">
            Statement executed cleanly
          </p>
          <p className="mt-1 text-xs text-emerald-700/80 dark:text-emerald-300/80">
            {result.affected_rows} rows affected in {result.execution_time_ms} ms
          </p>
        </div>
      </div>
    );
  }

  const piiSet = new Set(result.pii_columns);

  return (
    <div className="h-full overflow-auto bg-white dark:bg-zinc-950">
      <table className="min-w-full border-collapse text-left text-xs">
        <thead className="sticky top-0 z-10 bg-zinc-100 dark:bg-zinc-900">
          <tr>
            <th className="w-11 border-b border-r border-zinc-200 px-3 py-2 text-center font-semibold text-zinc-400 dark:border-zinc-800 dark:text-zinc-500">
              #
            </th>
            {result.columns.map((col, idx) => (
              <th
                key={`${col}-${idx}`}
                className="whitespace-nowrap border-b border-r border-zinc-200 px-3 py-2 font-bold text-zinc-700 dark:border-zinc-800 dark:text-zinc-200"
              >
                {col}
                {piiSet.has(idx) && (
                  <span className="ml-1.5 rounded bg-amber-100 px-1.5 py-0.5 text-[9px] font-bold text-amber-800 dark:bg-amber-500/20 dark:text-amber-300">
                    PII
                  </span>
                )}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {result.rows.map((row, rIdx) => (
            <tr
              key={rIdx}
              className="border-b border-zinc-100 odd:bg-white even:bg-amber-50/25 hover:bg-amber-50/70 dark:border-zinc-800/70 dark:odd:bg-zinc-950 dark:even:bg-zinc-900/45 dark:hover:bg-zinc-800/70"
            >
              <td className="border-r border-zinc-100 px-3 py-1.5 text-center font-mono text-[11px] text-zinc-400 dark:border-zinc-800/70 dark:text-zinc-500">
                {rIdx + 1}
              </td>
              {row.map((cell, cIdx) => {
                const isNull = cell === null || cell === undefined;
                const masked = piiBlur && piiSet.has(cIdx) && !isNull;
                return (
                  <td
                    key={cIdx}
                    className={`max-w-xs truncate border-r border-zinc-100 px-3 py-1.5 font-mono dark:border-zinc-800/70 ${
                      masked
                        ? "select-none text-amber-600 blur-[2px] dark:text-amber-300"
                        : "text-zinc-700 dark:text-zinc-200"
                    }`}
                    title={masked ? "Masked PII value" : formatCellValue(cell)}
                  >
                    {masked ? (
                      MASK_PLACEHOLDER
                    ) : isNull ? (
                      <span className="rounded bg-zinc-100 px-1.5 py-0.5 text-[10px] italic text-zinc-400 dark:bg-zinc-800 dark:text-zinc-500">
                        NULL
                      </span>
                    ) : (
                      formatCellValue(cell)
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

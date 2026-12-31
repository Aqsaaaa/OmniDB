import type { QueryResult } from "../types";
import { MASK_PLACEHOLDER, formatCellValue } from "../utils/pii";

interface DataTableProps {
  result: QueryResult;
  piiBlur: boolean;
}

export function DataTable({ result, piiBlur }: DataTableProps) {
  if (result.columns.length === 0) {
    return (
      <div className="flex h-full items-center justify-center p-6 text-sm text-slate-400">
        Statement executed: {result.affected_rows} rows affected (
        {result.execution_time_ms} ms).
      </div>
    );
  }

  const piiSet = new Set(result.pii_columns);

  return (
    <div className="h-full overflow-auto">
      <table className="min-w-full border-collapse text-left text-xs">
        <thead className="sticky top-0 z-10 bg-slate-900">
          <tr>
            <th className="w-10 border-b border-r border-slate-800 px-3 py-2 text-center font-medium text-slate-500">
              #
            </th>
            {result.columns.map((col, idx) => (
              <th
                key={`${col}-${idx}`}
                className="whitespace-nowrap border-b border-r border-slate-800 px-3 py-2 font-semibold text-slate-200"
              >
                {col}
                {piiSet.has(idx) && (
                  <span className="ml-1.5 rounded bg-amber-500/20 px-1 py-0.5 text-[10px] font-medium text-amber-300">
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
              className="border-b border-slate-800/70 odd:bg-slate-950 even:bg-slate-900/30 hover:bg-slate-800/50"
            >
              <td className="border-r border-slate-800/70 px-3 py-1.5 text-center font-mono text-[11px] text-slate-500">
                {rIdx + 1}
              </td>
              {row.map((cell, cIdx) => {
                const isNull = cell === null || cell === undefined;
                const masked = piiBlur && piiSet.has(cIdx) && !isNull;
                return (
                  <td
                    key={cIdx}
                    className={`max-w-xs truncate border-r border-slate-800/70 px-3 py-1.5 font-mono ${
                      masked
                        ? "select-none text-amber-300 blur-[2px] hover:blur-[2px]"
                        : isNull
                        ? "italic text-slate-500"
                        : "text-slate-200"
                    }`}
                    title={masked ? "Masked PII value" : formatCellValue(cell)}
                  >
                    {masked ? MASK_PLACEHOLDER : formatCellValue(cell)}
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


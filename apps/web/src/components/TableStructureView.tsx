import { KeyRound, Link2 } from "lucide-react";
import type { TableInfo } from "../types";

interface TableStructureViewProps {
  table?: TableInfo;
}

export function TableStructureView({ table }: TableStructureViewProps) {
  if (!table) {
    return (
      <div className="flex h-full items-center justify-center p-6 text-xs text-zinc-400">
        Table metadata not available. Try refreshing the schema.
      </div>
    );
  }

  return (
    <div className="h-full overflow-auto bg-white dark:bg-zinc-950">
      <table className="min-w-full border-collapse text-left text-xs">
        <thead className="sticky top-0 z-10 bg-zinc-100 dark:bg-zinc-900">
          <tr>
            <th className="w-10 border-b border-r border-zinc-200 px-3 py-2 text-center font-semibold text-zinc-400 dark:border-zinc-800">
              #
            </th>
            <th className="border-b border-r border-zinc-200 px-3.5 py-2 font-bold text-zinc-700 dark:border-zinc-800 dark:text-zinc-200">
              Column Name
            </th>
            <th className="border-b border-r border-zinc-200 px-3.5 py-2 font-bold text-zinc-700 dark:border-zinc-800 dark:text-zinc-200">
              Data Type
            </th>
            <th className="border-b border-r border-zinc-200 px-3.5 py-2 font-bold text-zinc-700 dark:border-zinc-800 dark:text-zinc-200">
              Nullable
            </th>
            <th className="border-b border-r border-zinc-200 px-3.5 py-2 font-bold text-zinc-700 dark:border-zinc-800 dark:text-zinc-200">
              Key
            </th>
            <th className="border-b border-zinc-200 px-3.5 py-2 font-bold text-zinc-700 dark:border-zinc-800 dark:text-zinc-200">
              Foreign Reference
            </th>
          </tr>
        </thead>
        <tbody>
          {table.columns.map((col, idx) => (
            <tr
              key={col.name}
              className="border-b border-zinc-100 odd:bg-white even:bg-amber-50/25 hover:bg-amber-50/60 dark:border-zinc-800/70 dark:odd:bg-zinc-950 dark:even:bg-zinc-900/40 dark:hover:bg-zinc-800/60"
            >
              <td className="border-r border-zinc-100 px-3 py-2 text-center font-mono text-[11px] text-zinc-400 dark:border-zinc-800/70">
                {idx + 1}
              </td>
              <td className="border-r border-zinc-100 px-3.5 py-2 font-mono font-semibold text-zinc-800 dark:border-zinc-800/70 dark:text-zinc-100">
                {col.name}
              </td>
              <td className="border-r border-zinc-100 px-3.5 py-2 font-mono uppercase text-zinc-600 dark:border-zinc-800/70 dark:text-zinc-300">
                {col.data_type || "any"}
              </td>
              <td className="border-r border-zinc-100 px-3.5 py-2 dark:border-zinc-800/70">
                <span
                  className={`rounded px-1.5 py-0.5 text-[10px] font-bold ${
                    col.nullable
                      ? "bg-zinc-100 text-zinc-500 dark:bg-zinc-800 dark:text-zinc-400"
                      : "bg-amber-100 text-amber-800 dark:bg-amber-500/20 dark:text-amber-300"
                  }`}
                >
                  {col.nullable ? "YES" : "NO"}
                </span>
              </td>
              <td className="border-r border-zinc-100 px-3.5 py-2 dark:border-zinc-800/70">
                {col.is_primary_key ? (
                  <span className="inline-flex items-center gap-1 rounded bg-amber-100 px-2 py-0.5 text-[10px] font-bold text-amber-800 dark:bg-amber-500/20 dark:text-amber-300">
                    <KeyRound className="h-3 w-3" />
                    PK
                  </span>
                ) : (
                  <span className="text-zinc-300 dark:text-zinc-600">—</span>
                )}
              </td>
              <td className="px-3.5 py-2 font-mono text-zinc-600 dark:text-zinc-300">
                {col.foreign_key_table ? (
                  <span className="inline-flex items-center gap-1 rounded bg-indigo-50 px-2 py-0.5 text-[10px] font-semibold text-indigo-700 dark:bg-indigo-500/20 dark:text-indigo-300">
                    <Link2 className="h-3 w-3" />
                    {col.foreign_key_table}
                    {col.foreign_key_column ? `.${col.foreign_key_column}` : ""}
                  </span>
                ) : (
                  <span className="text-zinc-300 dark:text-zinc-600">—</span>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

import { useState } from "react";
import { ChevronDown, ChevronRight } from "lucide-react";
import type { QueryResult } from "../types";
import { MASK_PLACEHOLDER, isPiiKey } from "../utils/pii";

interface JsonNodeProps {
  label: string;
  value: unknown;
  piiBlur: boolean;
  defaultOpen?: boolean;
}

function JsonNode({
  label,
  value,
  piiBlur,
  defaultOpen = false,
}: JsonNodeProps) {
  const [open, setOpen] = useState(defaultOpen);
  const isObject = value !== null && typeof value === "object";
  const masked =
    piiBlur && isPiiKey(label) && value !== null && value !== undefined;

  if (!isObject || masked) {
    return (
      <div className="flex items-start gap-1.5 py-0.5 font-mono text-xs">
        <span className="font-semibold text-indigo-600 dark:text-sky-300">
          {label}:
        </span>
        {masked ? (
          <span className="select-none rounded bg-amber-100 px-1.5 text-amber-700 blur-[2px] dark:bg-amber-500/20 dark:text-amber-300">
            {MASK_PLACEHOLDER}
          </span>
        ) : value === null || value === undefined ? (
          <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] italic text-slate-400 dark:bg-slate-800 dark:text-slate-500">
            null
          </span>
        ) : typeof value === "string" ? (
          <span className="text-emerald-700 dark:text-emerald-300">
            "{value}"
          </span>
        ) : typeof value === "number" ? (
          <span className="text-purple-700 dark:text-purple-300">{value}</span>
        ) : (
          <span className="text-amber-700 dark:text-amber-300">
            {String(value)}
          </span>
        )}
      </div>
    );
  }

  const entries = Array.isArray(value)
    ? value.map((v, i) => [String(i), v] as const)
    : Object.entries(value as Record<string, unknown>);

  return (
    <div className="font-mono text-xs">
      <button
        type="button"
        onClick={() => setOpen((prev) => !prev)}
        className="flex items-center gap-1 rounded-lg px-1.5 py-0.5 text-left transition hover:bg-indigo-50 dark:hover:bg-slate-800/70"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 text-slate-400" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 text-slate-400" />
        )}
        <span className="font-semibold text-indigo-600 dark:text-sky-300">
          {label}
        </span>
        <span className="rounded-full bg-slate-100 px-1.5 py-0.5 text-[10px] text-slate-500 dark:bg-slate-800 dark:text-slate-400">
          {Array.isArray(value)
            ? `[${entries.length}]`
            : `{${entries.length}}`}
        </span>
      </button>
      {open && (
        <div className="ml-4 border-l-2 border-indigo-100 pl-3 dark:border-slate-800">
          {entries.map(([k, v]) => (
            <JsonNode key={k} label={k} value={v} piiBlur={piiBlur} />
          ))}
        </div>
      )}
    </div>
  );
}

interface JsonTreeProps {
  result: QueryResult;
  piiBlur: boolean;
}

export function JsonTree({ result, piiBlur }: JsonTreeProps) {
  const docs = result.rows.map((row) => {
    const obj: Record<string, unknown> = {};
    result.columns.forEach((col, idx) => {
      obj[col] = row[idx];
    });
    return obj;
  });

  if (docs.length === 0) {
    return (
      <div className="flex h-full items-center justify-center p-6 text-sm text-slate-400">
        No documents returned.
      </div>
    );
  }

  return (
    <div className="h-full overflow-auto bg-white p-4 transition-colors duration-200 dark:bg-slate-950">
      <div className="space-y-2">
        {docs.map((doc, idx) => (
          <div
            key={idx}
            className="rounded-2xl border border-slate-200/80 bg-slate-50/70 p-3 dark:border-slate-800 dark:bg-slate-900/50"
          >
            <JsonNode
              label={`doc[${idx}]`}
              value={doc}
              piiBlur={piiBlur}
              defaultOpen={idx === 0}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

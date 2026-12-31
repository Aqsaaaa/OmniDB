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
        <span className="font-semibold text-amber-700 dark:text-amber-300">
          {label}:
        </span>
        {masked ? (
          <span className="select-none rounded bg-amber-100 px-1.5 text-amber-700 blur-[2px] dark:bg-amber-500/20 dark:text-amber-300">
            {MASK_PLACEHOLDER}
          </span>
        ) : value === null || value === undefined ? (
          <span className="rounded bg-zinc-100 px-1.5 text-[10px] italic text-zinc-400 dark:bg-zinc-800 dark:text-zinc-500">
            null
          </span>
        ) : typeof value === "string" ? (
          <span className="text-emerald-700 dark:text-emerald-300">
            "{value}"
          </span>
        ) : typeof value === "number" ? (
          <span className="text-sky-700 dark:text-sky-300">{value}</span>
        ) : (
          <span className="text-indigo-700 dark:text-indigo-300">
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
        className="flex items-center gap-1 rounded px-1 py-0.5 text-left hover:bg-amber-50 dark:hover:bg-zinc-800"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 text-zinc-400" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 text-zinc-400" />
        )}
        <span className="font-semibold text-amber-700 dark:text-amber-300">
          {label}
        </span>
        <span className="rounded bg-zinc-100 px-1 text-[10px] text-zinc-500 dark:bg-zinc-800 dark:text-zinc-400">
          {Array.isArray(value)
            ? `[${entries.length}]`
            : `{${entries.length}}`}
        </span>
      </button>
      {open && (
        <div className="ml-4 border-l border-zinc-200 pl-3 dark:border-zinc-800">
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
      <div className="flex h-full items-center justify-center p-6 text-xs text-zinc-400">
        No documents returned.
      </div>
    );
  }

  return (
    <div className="h-full overflow-auto bg-white p-4 dark:bg-zinc-950">
      <div className="space-y-2">
        {docs.map((doc, idx) => (
          <div
            key={idx}
            className="rounded-lg border border-zinc-200 bg-zinc-50/70 p-2.5 dark:border-zinc-800 dark:bg-zinc-900/60"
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

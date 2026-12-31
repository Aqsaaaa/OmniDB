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

function JsonNode({ label, value, piiBlur, defaultOpen = false }: JsonNodeProps) {
  const [open, setOpen] = useState(defaultOpen);
  const isObject = value !== null && typeof value === "object";
  const masked = piiBlur && isPiiKey(label) && value !== null && value !== undefined;

  if (!isObject || masked) {
    return (
      <div className="flex items-start gap-1.5 py-0.5 font-mono text-xs">
        <span className="text-sky-300">{label}:</span>
        {masked ? (
          <span className="select-none text-amber-300 blur-[2px]">
            {MASK_PLACEHOLDER}
          </span>
        ) : value === null || value === undefined ? (
          <span className="italic text-slate-500">null</span>
        ) : typeof value === "string" ? (
          <span className="text-emerald-300">"{value}"</span>
        ) : typeof value === "number" ? (
          <span className="text-purple-300">{value}</span>
        ) : (
          <span className="text-amber-300">{String(value)}</span>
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
        className="flex items-center gap-1 rounded px-1 py-0.5 text-left hover:bg-slate-800/70"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 text-slate-400" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 text-slate-400" />
        )}
        <span className="text-sky-300">{label}</span>
        <span className="text-slate-500">
          {Array.isArray(value)
            ? `[${entries.length}]`
            : `{${entries.length}}`}
        </span>
      </button>
      {open && (
        <div className="ml-4 border-l border-slate-800 pl-3">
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
    <div className="h-full overflow-auto p-4">
      <div className="space-y-1.5">
        {docs.map((doc, idx) => (
          <JsonNode
            key={idx}
            label={`doc[${idx}]`}
            value={doc}
            piiBlur={piiBlur}
            defaultOpen={idx === 0}
          />
        ))}
      </div>
    </div>
  );
}


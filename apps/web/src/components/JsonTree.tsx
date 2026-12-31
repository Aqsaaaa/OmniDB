import { useState } from "react";
import { ChevronDown, ChevronRight } from "lucide-react";
import type { QueryResult } from "../types";
import { isPiiKey, maskPiiValue } from "../utils/pii";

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
        <span className="font-semibold text-omni-primary">{label}:</span>
        {masked ? (
          <span className="rounded-sm bg-omni-warning-container px-1.5 text-omni-on-warning-container">
            {maskPiiValue(value, label)}
          </span>
        ) : value === null || value === undefined ? (
          <span className="italic text-omni-on-surface-variant">null</span>
        ) : typeof value === "string" ? (
          <span className="text-omni-success">"{value}"</span>
        ) : (
          <span className="tabular-nums text-omni-on-surface">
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
        className="flex items-center gap-1 rounded-sm px-1 py-0.5 text-left hover:bg-omni-surface-low"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 text-omni-on-surface-variant" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 text-omni-on-surface-variant" />
        )}
        <span className="font-semibold text-omni-primary">{label}</span>
        <span className="text-omni-on-surface-variant">
          {Array.isArray(value)
            ? `[${entries.length}]`
            : `{${entries.length}}`}
        </span>
      </button>
      {open && (
        <div className="ml-4 border-l border-omni-outline-variant pl-3">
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
      <div className="rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-6 text-center text-xs text-omni-on-surface-variant">
        0 JSON docs
      </div>
    );
  }

  return (
    <div className="space-y-2 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4">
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
  );
}

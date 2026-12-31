import Editor from "@monaco-editor/react";
import { Eye, EyeOff, Play } from "lucide-react";
import type { DatabaseEngine, QueryResult } from "../types";

interface QueryEditorProps {
  query: string;
  engine?: DatabaseEngine;
  canRun: boolean;
  busy: boolean;
  piiBlur: boolean;
  lastResult: QueryResult | null;
  onChange: (value: string) => void;
  onRun: () => void;
  onTogglePiiBlur: () => void;
}

export function QueryEditor({
  query,
  engine,
  canRun,
  busy,
  piiBlur,
  lastResult,
  onChange,
  onRun,
  onTogglePiiBlur,
}: QueryEditorProps) {
  const language = engine === "mongo_db" ? "json" : "sql";

  return (
    <section className="flex h-64 shrink-0 flex-col border-b border-slate-800 bg-slate-950">
      <div className="flex items-center justify-between border-b border-slate-800 bg-slate-900/70 px-4 py-2">
        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={!canRun || busy}
            onClick={onRun}
            className="inline-flex items-center gap-1.5 rounded-md bg-emerald-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <Play className="h-3.5 w-3.5" />
            {busy ? "Running..." : "Run Query"}
          </button>

          <button
            type="button"
            onClick={onTogglePiiBlur}
            className={`inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium transition ${
              piiBlur
                ? "border-amber-500/60 bg-amber-500/20 text-amber-300"
                : "border-slate-700 bg-slate-800 text-slate-300 hover:bg-slate-700"
            }`}
          >
            {piiBlur ? (
              <EyeOff className="h-3.5 w-3.5" />
            ) : (
              <Eye className="h-3.5 w-3.5" />
            )}
            PII Blur: {piiBlur ? "ON" : "OFF"}
          </button>
        </div>

        <div className="flex items-center gap-3 text-[11px] text-slate-400">
          <span className="rounded bg-slate-800 px-1.5 py-0.5 uppercase">
            {language}
          </span>
          {lastResult && (
            <span>
              {lastResult.rows.length} rows · {lastResult.affected_rows}{" "}
              affected · {lastResult.execution_time_ms} ms
            </span>
          )}
        </div>
      </div>

      <div className="min-h-0 flex-1">
        <Editor
          height="100%"
          language={language}
          theme="vs-dark"
          value={query}
          onChange={(val) => onChange(val ?? "")}
          onMount={(editor, monaco) => {
            editor.addCommand(
              monaco.KeyMod.CtrlCmd | monaco.KeyCode.Enter,
              () => onRun()
            );
          }}
          options={{
            minimap: { enabled: false },
            fontSize: 13,
            scrollBeyondLastLine: false,
            automaticLayout: true,
            padding: { top: 8, bottom: 8 },
          }}
        />
      </div>
    </section>
  );
}


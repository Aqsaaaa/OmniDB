import Editor from "@monaco-editor/react";
import { Play, ShieldCheck, ShieldOff, Sparkles } from "lucide-react";
import type { DatabaseEngine, QueryResult } from "../types";

interface QueryEditorProps {
  query: string;
  engine?: DatabaseEngine;
  theme: "light" | "dark";
  canRun: boolean;
  busy: boolean;
  piiBlur: boolean;
  lastResult: QueryResult | null;
  onChange: (value: string) => void;
  onRun: () => void;
  onTogglePiiBlur: () => void;
}

const SQL_SNIPPETS = [
  { label: "SELECT", code: "SELECT * FROM users LIMIT 100;" },
  {
    label: "Tables",
    code: "SELECT name, type FROM sqlite_master WHERE type = 'table';",
  },
  {
    label: "Create Demo",
    code: "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, title TEXT, body TEXT);\nINSERT INTO notes (title, body) VALUES ('Hello OmniDB', 'Happy querying!');\nSELECT * FROM notes;",
  },
  { label: "Clear", code: "" },
];

const MONGO_SNIPPETS = [
  {
    label: "Find All",
    code: JSON.stringify({ collection: "users", action: "find", limit: 50 }, null, 2),
  },
  {
    label: "Ping",
    code: JSON.stringify({ action: "command", command: { ping: 1 } }, null, 2),
  },
  { label: "Clear", code: "" },
];

export function QueryEditor({
  query,
  engine,
  theme,
  canRun,
  busy,
  piiBlur,
  lastResult,
  onChange,
  onRun,
  onTogglePiiBlur,
}: QueryEditorProps) {
  const isMongo = engine === "mongo_db";
  const language = isMongo ? "json" : "sql";
  const snippets = isMongo ? MONGO_SNIPPETS : SQL_SNIPPETS;

  return (
    <section className="flex h-64 shrink-0 flex-col border-b border-slate-200 bg-white transition-colors duration-200 dark:border-slate-800 dark:bg-slate-950">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-slate-50/90 px-4 py-2.5 dark:border-slate-800 dark:bg-slate-900/70">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={!canRun || busy}
            onClick={onRun}
            className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500 px-4 py-1.5 text-xs font-semibold text-white shadow-sm transition hover:bg-emerald-600 active:scale-95 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <Play className="h-3.5 w-3.5 fill-current" />
            {busy ? "Running..." : "Run Query"}
            <span className="ml-0.5 hidden rounded bg-emerald-600/80 px-1.5 py-0.5 text-[10px] font-medium sm:inline">
              Ctrl+↵
            </span>
          </button>

          <button
            type="button"
            onClick={onTogglePiiBlur}
            className={`inline-flex items-center gap-1.5 rounded-full border px-3.5 py-1.5 text-xs font-semibold transition ${
              piiBlur
                ? "border-amber-300 bg-amber-100 text-amber-800 shadow-sm dark:border-amber-500/50 dark:bg-amber-500/20 dark:text-amber-300"
                : "border-slate-200 bg-white text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300 dark:hover:bg-slate-700"
            }`}
          >
            {piiBlur ? (
              <ShieldCheck className="h-3.5 w-3.5" />
            ) : (
              <ShieldOff className="h-3.5 w-3.5" />
            )}
            PII Shield: {piiBlur ? "ON" : "OFF"}
          </button>
        </div>

        <div className="flex items-center gap-2 text-[11px]">
          <span className="rounded-full bg-indigo-100 px-2.5 py-0.5 font-bold uppercase text-indigo-700 dark:bg-indigo-500/20 dark:text-indigo-300">
            {language}
          </span>
          {lastResult && (
            <span className="rounded-full bg-slate-200/70 px-2.5 py-0.5 font-medium text-slate-600 dark:bg-slate-800 dark:text-slate-300">
              {lastResult.rows.length} rows · {lastResult.affected_rows}{" "}
              affected · {lastResult.execution_time_ms} ms
            </span>
          )}
        </div>
      </div>

      <div className="flex items-center gap-1.5 overflow-x-auto border-b border-slate-100 bg-white px-4 py-1.5 dark:border-slate-800/80 dark:bg-slate-900/40">
        <span className="inline-flex shrink-0 items-center gap-1 text-[10px] font-semibold uppercase tracking-wider text-slate-400">
          <Sparkles className="h-3 w-3 text-amber-400" />
          Snippets:
        </span>
        {snippets.map((s) => (
          <button
            key={s.label}
            type="button"
            onClick={() => onChange(s.code)}
            className="shrink-0 rounded-full border border-slate-200 bg-slate-50 px-2.5 py-0.5 text-[11px] font-medium text-slate-600 transition hover:border-indigo-300 hover:bg-indigo-50 hover:text-indigo-700 dark:border-slate-700 dark:bg-slate-800/70 dark:text-slate-300 dark:hover:border-indigo-500/50 dark:hover:bg-indigo-500/15 dark:hover:text-indigo-300"
          >
            {s.label}
          </button>
        ))}
      </div>

      <div className="min-h-0 flex-1">
        <Editor
          height="100%"
          language={language}
          theme={theme === "dark" ? "vs-dark" : "light"}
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
            padding: { top: 10, bottom: 10 },
          }}
        />
      </div>
    </section>
  );
}

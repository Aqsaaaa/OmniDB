import { useState } from "react";
import Editor from "@monaco-editor/react";
import { Bookmark, Play, ShieldCheck, ShieldOff, X } from "lucide-react";
import type { DatabaseEngine } from "../types";

interface QueryEditorProps {
  query: string;
  engine?: DatabaseEngine;
  theme: "light" | "dark";
  busy: boolean;
  piiBlur: boolean;
  onChange: (value: string) => void;
  onRun: () => void;
  onSaveQuery: (name: string) => void;
  onTogglePiiBlur: () => void;
}

const SQL_SNIPPETS = [
  { label: "SELECT", code: "SELECT * FROM users LIMIT 100;" },
  {
    label: "Tables",
    code: "SELECT name, type FROM sqlite_master WHERE type = 'table';",
  },
  {
    label: "Create Notes",
    code: "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, title TEXT, body TEXT);\nINSERT INTO notes (title, body) VALUES ('Hello Beekeeper', 'Clean workspace!');\nSELECT * FROM notes;",
  },
  { label: "Clear", code: "" },
];

const MONGO_SNIPPETS = [
  {
    label: "Find",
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
  busy,
  piiBlur,
  onChange,
  onRun,
  onSaveQuery,
  onTogglePiiBlur,
}: QueryEditorProps) {
  const [saving, setSaving] = useState(false);
  const [saveName, setSaveName] = useState("");

  const isMongo = engine === "mongo_db";
  const language = isMongo ? "json" : "sql";
  const snippets = isMongo ? MONGO_SNIPPETS : SQL_SNIPPETS;

  const confirmSave = () => {
    const trimmed = saveName.trim();
    if (!trimmed || !query.trim()) return;
    onSaveQuery(trimmed);
    setSaveName("");
    setSaving(false);
  };

  return (
    <section className="flex h-64 shrink-0 flex-col border-b border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-950">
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
            lineHeight: 20,
            scrollBeyondLastLine: false,
            automaticLayout: true,
            padding: { top: 10, bottom: 8 },
          }}
        />
      </div>

      {/* Beekeeper-style Bottom Editor Action Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-zinc-200 bg-zinc-50 px-3 py-1.5 dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-center gap-1 overflow-x-auto">
          {snippets.map((s) => (
            <button
              key={s.label}
              type="button"
              onClick={() => onChange(s.code)}
              className="shrink-0 rounded border border-zinc-200 bg-white px-2 py-0.5 text-[11px] font-medium text-zinc-600 transition hover:border-amber-400 hover:text-amber-700 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:border-amber-500/60 dark:hover:text-amber-300"
            >
              {s.label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2">
          {saving ? (
            <div className="flex items-center gap-1">
              <input
                autoFocus
                value={saveName}
                onChange={(e) => setSaveName(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") confirmSave();
                  if (e.key === "Escape") setSaving(false);
                }}
                placeholder="Query name..."
                className="w-36 rounded-md border border-amber-400 bg-white px-2 py-1 text-[11px] outline-none dark:bg-zinc-950 dark:text-zinc-100"
              />
              <button
                type="button"
                onClick={confirmSave}
                className="rounded-md bg-amber-500 px-2 py-1 text-[11px] font-bold text-zinc-950 hover:bg-amber-400"
              >
                Save
              </button>
              <button
                type="button"
                onClick={() => setSaving(false)}
                className="rounded p-1 text-zinc-400 hover:text-zinc-600 dark:hover:text-zinc-200"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          ) : (
            <button
              type="button"
              disabled={!query.trim()}
              onClick={() => setSaving(true)}
              className="inline-flex items-center gap-1 rounded-md border border-zinc-200 bg-white px-2.5 py-1 text-[11px] font-semibold text-zinc-600 transition hover:border-amber-400 hover:text-amber-700 disabled:opacity-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:text-amber-300"
            >
              <Bookmark className="h-3 w-3" />
              Save
            </button>
          )}

          <button
            type="button"
            onClick={onTogglePiiBlur}
            className={`inline-flex items-center gap-1 rounded-md border px-2.5 py-1 text-[11px] font-semibold transition ${
              piiBlur
                ? "border-amber-400 bg-amber-100 text-amber-800 dark:border-amber-500/50 dark:bg-amber-500/20 dark:text-amber-300"
                : "border-zinc-200 bg-white text-zinc-600 hover:bg-zinc-100 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700"
            }`}
          >
            {piiBlur ? (
              <ShieldCheck className="h-3 w-3" />
            ) : (
              <ShieldOff className="h-3 w-3" />
            )}
            PII
          </button>

          <button
            type="button"
            disabled={busy || !query.trim()}
            onClick={onRun}
            className="inline-flex items-center gap-1.5 rounded-md bg-amber-500 px-3.5 py-1 text-xs font-bold text-zinc-950 shadow-2xs transition hover:bg-amber-400 active:scale-95 disabled:opacity-50"
          >
            <Play className="h-3 w-3 fill-current" />
            {busy ? "Running..." : "Run"}
            <span className="hidden rounded bg-zinc-950/15 px-1 text-[10px] sm:inline">
              Ctrl+↵
            </span>
          </button>
        </div>
      </div>
    </section>
  );
}

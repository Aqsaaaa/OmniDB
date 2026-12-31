import { useCallback, useEffect, useState } from "react";
import {
  Braces,
  Check,
  Copy,
  Database,
  Moon,
  Plus,
  Sparkles,
  Sun,
  Table,
  X,
} from "lucide-react";
import { DataTable } from "./components/DataTable";
import { JsonTree } from "./components/JsonTree";
import { QueryEditor } from "./components/QueryEditor";
import { ENGINE_META, Sidebar } from "./components/Sidebar";
import { api } from "./services/api";
import type {
  ConnectionConfig,
  CreateConnectionPayload,
  QueryResult,
  SchemaInfo,
} from "./types";

type ResultView = "table" | "json";
type ThemeMode = "light" | "dark";

const THEME_KEY = "omnidb-theme";

function loadInitialTheme(): ThemeMode {
  try {
    const saved = window.localStorage.getItem(THEME_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // ignore storage errors
  }
  return "light";
}

function csvEscape(val: unknown): string {
  const s = val === null || val === undefined ? "" : String(val);
  if (/[",\n]/.test(s)) return `"${s.replace(/"/g, '""')}"`;
  return s;
}

export default function App() {
  const [theme, setTheme] = useState<ThemeMode>(loadInitialTheme);
  const [connections, setConnections] = useState<ConnectionConfig[]>([]);
  const [activeIds, setActiveIds] = useState<Set<string>>(new Set());
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [schema, setSchema] = useState<SchemaInfo | null>(null);
  const [query, setQuery] = useState("SELECT 1 AS status;");
  const [result, setResult] = useState<QueryResult | null>(null);
  const [view, setView] = useState<ResultView>("table");
  const [piiBlur, setPiiBlur] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const [copied, setCopied] = useState<"json" | "csv" | null>(null);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", theme === "dark");
    try {
      window.localStorage.setItem(THEME_KEY, theme);
    } catch {
      // ignore storage errors
    }
  }, [theme]);

  const selectedConn = connections.find((c) => c.id === selectedId);
  const isConnected = selectedId ? activeIds.has(selectedId) : false;

  const refreshConnections = useCallback(async () => {
    const data = await api.listConnections();
    setConnections(data.connections);
    setActiveIds(new Set(data.active_ids));
  }, []);

  const loadSchema = useCallback(async (id: string) => {
    try {
      const nextSchema = await api.getSchema(id);
      setSchema(nextSchema);
    } catch {
      setSchema(null);
    }
  }, []);

  useEffect(() => {
    refreshConnections().catch((err) => setError(String(err)));
  }, [refreshConnections]);

  const runQueryFor = useCallback(async (id: string, sql: string) => {
    // Pass false so the UI can toggle PII Shield instantly without re-running the query;
    // server-side masking remains available via the API `pii_blur` field.
    const res = await api.executeQuery(id, sql, false);
    setResult(res);
  }, []);

  const handleCreate = async (payload: CreateConnectionPayload) => {
    setBusy(true);
    setError(null);
    try {
      const created = await api.createConnection(payload);
      await refreshConnections();
      setSelectedId(created.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleQuickDemo = async () => {
    setBusy(true);
    setError(null);
    try {
      const demo = await api.createConnection({
        name: "Demo Playground",
        engine: "sqlite",
        file_path: ":memory:",
      });
      await api.connect(demo.id);
      await api.executeQuery(
        demo.id,
        "CREATE TABLE users (id INTEGER PRIMARY KEY, full_name TEXT, email TEXT, phone TEXT, role TEXT);",
        false
      );
      await api.executeQuery(
        demo.id,
        "CREATE TABLE orders (id INTEGER PRIMARY KEY, user_id INTEGER, item TEXT, total INTEGER, FOREIGN KEY (user_id) REFERENCES users(id));",
        false
      );
      await api.executeQuery(
        demo.id,
        "INSERT INTO users VALUES (1, 'Alya Putri', 'alya@example.com', '0812-3456-7890', 'Admin'), (2, 'Budi Santoso', 'budi@example.com', '0813-9876-5432', 'Editor'), (3, 'Citra Lestari', 'citra@example.com', '0856-1122-3344', 'Viewer');",
        false
      );
      await api.executeQuery(
        demo.id,
        "INSERT INTO orders VALUES (101, 1, 'Pro License', 490000), (102, 2, 'Team Seat', 250000);",
        false
      );
      await refreshConnections();
      setSelectedId(demo.id);
      await loadSchema(demo.id);
      const starter = "SELECT * FROM users;";
      setQuery(starter);
      await runQueryFor(demo.id, starter);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (id: string) => {
    setBusy(true);
    setError(null);
    try {
      await api.deleteConnection(id);
      if (selectedId === id) {
        setSelectedId(null);
        setSchema(null);
        setResult(null);
      }
      await refreshConnections();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleConnect = async (id: string) => {
    setBusy(true);
    setError(null);
    try {
      await api.connect(id);
      await refreshConnections();
      setSelectedId(id);
      await loadSchema(id);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleDisconnect = async (id: string) => {
    setBusy(true);
    setError(null);
    try {
      await api.disconnect(id);
      await refreshConnections();
      if (selectedId === id) {
        setSchema(null);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSelect = async (id: string) => {
    setSelectedId(id);
    if (activeIds.has(id)) {
      await loadSchema(id);
    } else {
      setSchema(null);
    }
  };

  const handlePickTable = async (tableName: string, runNow = false) => {
    const nextQuery =
      selectedConn?.engine === "mongo_db"
        ? JSON.stringify(
            { collection: tableName, action: "find", limit: 100 },
            null,
            2
          )
        : `SELECT * FROM ${tableName} LIMIT 100;`;
    setQuery(nextQuery);
    if (selectedConn?.engine === "mongo_db") {
      setView("json");
    }
    if (runNow && selectedId && activeIds.has(selectedId)) {
      setBusy(true);
      setError(null);
      try {
        await runQueryFor(selectedId, nextQuery);
      } catch (err) {
        setError(err instanceof Error ? err.message : String(err));
      } finally {
        setBusy(false);
      }
    }
  };

  const handleRunQuery = async () => {
    if (!selectedId || !activeIds.has(selectedId) || !query.trim()) return;
    setBusy(true);
    setError(null);
    try {
      await runQueryFor(selectedId, query);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCopy = async (format: "json" | "csv") => {
    if (!result || result.columns.length === 0) return;
    const text =
      format === "json"
        ? JSON.stringify(
            result.rows.map((row) =>
              Object.fromEntries(result.columns.map((c, i) => [c, row[i]]))
            ),
            null,
            2
          )
        : [
            result.columns.map(csvEscape).join(","),
            ...result.rows.map((row) => row.map(csvEscape).join(",")),
          ].join("\n");
    try {
      await navigator.clipboard.writeText(text);
      setCopied(format);
      window.setTimeout(() => setCopied(null), 1500);
    } catch {
      setError("Clipboard permission denied.");
    }
  };

  const activeMeta = selectedConn ? ENGINE_META[selectedConn.engine] : null;

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-slate-50 text-slate-800 transition-colors duration-200 dark:bg-slate-950 dark:text-slate-100">
      <header className="flex h-14 shrink-0 items-center justify-between border-b border-slate-200 bg-white px-4 shadow-xs transition-colors duration-200 dark:border-slate-800 dark:bg-slate-900">
        <div className="flex items-center gap-3">
          <div className="flex h-9 w-9 items-center justify-center rounded-2xl bg-gradient-to-br from-indigo-500 via-sky-500 to-emerald-400 text-white shadow-sm">
            <Database className="h-5 w-5" />
          </div>
          <div className="leading-tight">
            <div className="flex items-center gap-2">
              <span className="text-sm font-extrabold tracking-tight text-slate-800 dark:text-white">
                OmniDB
              </span>
              <span className="rounded-full bg-indigo-100 px-2 py-0.5 text-[10px] font-bold text-indigo-700 dark:bg-indigo-500/20 dark:text-indigo-300">
                v2.0
              </span>
            </div>
            <p className="text-[11px] text-slate-400">
              Friendly Universal Database Studio
            </p>
          </div>

          {selectedConn && activeMeta && (
            <div className="ml-3 hidden items-center gap-2 rounded-full border border-slate-200 bg-slate-50 px-3 py-1 text-xs md:flex dark:border-slate-700 dark:bg-slate-800/80">
              <span
                className={`h-2 w-2 rounded-full ${
                  isConnected ? "bg-emerald-500" : "bg-slate-400"
                }`}
              />
              <span className="font-semibold text-slate-700 dark:text-slate-200">
                {selectedConn.name}
              </span>
              <span
                className={`rounded-full border px-2 py-0.5 text-[10px] font-semibold ${activeMeta.badge}`}
              >
                {activeMeta.emoji} {activeMeta.label}
              </span>
            </div>
          )}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={handleQuickDemo}
            className="inline-flex items-center gap-1.5 rounded-full bg-gradient-to-r from-amber-400 to-orange-400 px-3.5 py-1.5 text-xs font-bold text-slate-900 shadow-sm transition hover:brightness-105 active:scale-95 disabled:opacity-50"
          >
            <Sparkles className="h-3.5 w-3.5" />
            Demo SQLite
          </button>

          <button
            type="button"
            onClick={() =>
              setTheme((prev) => (prev === "light" ? "dark" : "light"))
            }
            aria-label="Toggle color theme"
            className="inline-flex items-center gap-1.5 rounded-full border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-700 transition hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200 dark:hover:bg-slate-700"
          >
            {theme === "light" ? (
              <>
                <Sun className="h-3.5 w-3.5 text-amber-500" />
                <span>Light</span>
              </>
            ) : (
              <>
                <Moon className="h-3.5 w-3.5 text-sky-300" />
                <span>Dark</span>
              </>
            )}
          </button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <Sidebar
          connections={connections}
          activeIds={activeIds}
          selectedId={selectedId}
          schema={schema}
          busy={busy}
          modalOpen={modalOpen}
          onSetModalOpen={setModalOpen}
          onSelect={handleSelect}
          onCreate={handleCreate}
          onDelete={handleDelete}
          onConnect={handleConnect}
          onDisconnect={handleDisconnect}
          onRefreshSchema={() => selectedId && loadSchema(selectedId)}
          onPickTable={handlePickTable}
        />

        <main className="flex min-w-0 flex-1 flex-col">
          <QueryEditor
            query={query}
            engine={selectedConn?.engine}
            theme={theme}
            canRun={isConnected && query.trim().length > 0}
            busy={busy}
            piiBlur={piiBlur}
            lastResult={result}
            onChange={setQuery}
            onRun={handleRunQuery}
            onTogglePiiBlur={() => setPiiBlur((prev) => !prev)}
          />

          {error && (
            <div className="flex items-center justify-between gap-2 border-b border-rose-200 bg-rose-50 px-4 py-2 text-xs text-rose-700 dark:border-rose-800/70 dark:bg-rose-950/60 dark:text-rose-200">
              <span className="truncate font-medium">{error}</span>
              <button
                type="button"
                onClick={() => setError(null)}
                className="rounded-full p-0.5 hover:bg-rose-200/60 dark:hover:bg-rose-900"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          )}

          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-slate-50/90 px-4 py-2 dark:border-slate-800 dark:bg-slate-900/60">
            <div className="flex items-center gap-1 rounded-full border border-slate-200 bg-white p-0.5 dark:border-slate-700 dark:bg-slate-950">
              <button
                type="button"
                onClick={() => setView("table")}
                className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold transition ${
                  view === "table"
                    ? "bg-indigo-500 text-white shadow-xs"
                    : "text-slate-500 hover:text-slate-700 dark:text-slate-400 dark:hover:text-slate-200"
                }`}
              >
                <Table className="h-3.5 w-3.5" />
                Table
              </button>
              <button
                type="button"
                onClick={() => setView("json")}
                className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold transition ${
                  view === "json"
                    ? "bg-indigo-500 text-white shadow-xs"
                    : "text-slate-500 hover:text-slate-700 dark:text-slate-400 dark:hover:text-slate-200"
                }`}
              >
                <Braces className="h-3.5 w-3.5" />
                JSON Tree
              </button>
            </div>

            {result && result.columns.length > 0 && (
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => handleCopy("csv")}
                  className="inline-flex items-center gap-1 rounded-full border border-slate-200 bg-white px-2.5 py-1 text-[11px] font-semibold text-slate-600 transition hover:border-indigo-300 hover:text-indigo-600 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300 dark:hover:border-indigo-500/50 dark:hover:text-indigo-300"
                >
                  {copied === "csv" ? (
                    <Check className="h-3 w-3 text-emerald-500" />
                  ) : (
                    <Copy className="h-3 w-3" />
                  )}
                  {copied === "csv" ? "Copied!" : "Copy CSV"}
                </button>
                <button
                  type="button"
                  onClick={() => handleCopy("json")}
                  className="inline-flex items-center gap-1 rounded-full border border-slate-200 bg-white px-2.5 py-1 text-[11px] font-semibold text-slate-600 transition hover:border-indigo-300 hover:text-indigo-600 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-300 dark:hover:border-indigo-500/50 dark:hover:text-indigo-300"
                >
                  {copied === "json" ? (
                    <Check className="h-3 w-3 text-emerald-500" />
                  ) : (
                    <Copy className="h-3 w-3" />
                  )}
                  {copied === "json" ? "Copied!" : "Copy JSON"}
                </button>
              </div>
            )}
          </div>

          <div className="min-h-0 flex-1 bg-slate-50 dark:bg-slate-950">
            {!result ? (
              <div className="flex h-full items-center justify-center p-6">
                <div className="max-w-lg rounded-3xl border border-slate-200 bg-white p-8 text-center shadow-sm dark:border-slate-800 dark:bg-slate-900/70">
                  <div className="mx-auto flex h-14 w-14 items-center justify-center rounded-2xl bg-gradient-to-br from-sky-400 via-indigo-500 to-emerald-400 text-2xl text-white shadow-md">
                    ✨
                  </div>
                  <h2 className="mt-4 text-lg font-extrabold text-slate-800 dark:text-white">
                    {isConnected
                      ? "Ready to run your query!"
                      : "Welcome to OmniDB!"}
                  </h2>
                  <p className="mt-1.5 text-sm text-slate-500 dark:text-slate-400">
                    {isConnected
                      ? "Write SQL or click any table's play button in the sidebar to see live rows."
                      : "Connect your favorite database or launch an instant SQLite playground with sample data."}
                  </p>
                  {!isConnected && (
                    <div className="mt-5 flex flex-wrap items-center justify-center gap-2.5">
                      <button
                        type="button"
                        disabled={busy}
                        onClick={handleQuickDemo}
                        className="inline-flex items-center gap-1.5 rounded-full bg-gradient-to-r from-amber-400 to-orange-400 px-5 py-2 text-xs font-bold text-slate-900 shadow-sm transition hover:brightness-105 active:scale-95"
                      >
                        <Sparkles className="h-3.5 w-3.5" />
                        Try Demo SQLite
                      </button>
                      <button
                        type="button"
                        onClick={() => setModalOpen(true)}
                        className="inline-flex items-center gap-1.5 rounded-full bg-indigo-500 px-5 py-2 text-xs font-semibold text-white shadow-sm transition hover:bg-indigo-600 active:scale-95"
                      >
                        <Plus className="h-3.5 w-3.5" />
                        New Connection
                      </button>
                    </div>
                  )}
                </div>
              </div>
            ) : view === "table" ? (
              <DataTable result={result} piiBlur={piiBlur} />
            ) : (
              <JsonTree result={result} piiBlur={piiBlur} />
            )}
          </div>
        </main>
      </div>
    </div>
  );
}

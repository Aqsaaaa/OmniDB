import { useCallback, useEffect, useState } from "react";
import {
  Braces,
  Check,
  Columns3,
  Copy,
  FileCode2,
  Plus,
  RefreshCw,
  ShieldCheck,
  Table,
  Table2,
  X,
} from "lucide-react";
import {
  CONN_COLOR_STYLES,
  ConnectionLauncher,
  ENGINE_META,
} from "./components/ConnectionLauncher";
import { DataTable } from "./components/DataTable";
import { JsonTree } from "./components/JsonTree";
import { QueryEditor } from "./components/QueryEditor";
import { Sidebar } from "./components/Sidebar";
import { TableStructureView } from "./components/TableStructureView";
import { api } from "./services/api";
import type {
  ConnectionColor,
  ConnectionConfig,
  CreateConnectionPayload,
  DatabaseEngine,
  QueryHistoryItem,
  SavedQuery,
  SchemaInfo,
  WorkspaceTab,
} from "./types";

type ThemeMode = "light" | "dark";

const THEME_KEY = "omnidb-theme";
const COLORS_KEY = "omnidb-conn-colors";
const SAVED_KEY = "omnidb-saved-queries";
const HISTORY_KEY = "omnidb-query-history";

function readStorage<T>(key: string, fallback: T): T {
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function writeStorage(key: string, value: unknown) {
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // ignore storage errors
  }
}

function makeId() {
  return `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
}

function buildTableQuery(
  engine: DatabaseEngine,
  tableName: string,
  limit: number
): string {
  if (engine === "mongo_db") {
    return JSON.stringify(
      { collection: tableName, action: "find", limit },
      null,
      2
    );
  }
  return `SELECT * FROM ${tableName} LIMIT ${limit};`;
}

function csvEscape(val: unknown): string {
  const s = val === null || val === undefined ? "" : String(val);
  if (/[",\n]/.test(s)) return `"${s.replace(/"/g, '""')}"`;
  return s;
}

function makeSqlTab(index: number, query = "SELECT 1 AS status;", title?: string): WorkspaceTab {
  return {
    id: makeId(),
    title: title ?? `Query #${index}`,
    kind: "sql",
    query,
    result: null,
    resultView: "table",
    error: null,
  };
}

export default function App() {
  const [theme, setTheme] = useState<ThemeMode>(() => {
    try {
      const saved = window.localStorage.getItem(THEME_KEY);
      if (saved === "light" || saved === "dark") return saved;
    } catch {
      // ignore
    }
    return "light";
  });
  const [connColors, setConnColors] = useState<Record<string, ConnectionColor>>(
    () => readStorage(COLORS_KEY, {})
  );
  const [savedQueries, setSavedQueries] = useState<SavedQuery[]>(() =>
    readStorage(SAVED_KEY, [])
  );
  const [history, setHistory] = useState<QueryHistoryItem[]>(() =>
    readStorage(HISTORY_KEY, [])
  );

  const [connections, setConnections] = useState<ConnectionConfig[]>([]);
  const [activeIds, setActiveIds] = useState<Set<string>>(new Set());
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [showLauncher, setShowLauncher] = useState(true);
  const [schema, setSchema] = useState<SchemaInfo | null>(null);
  const [tabs, setTabs] = useState<WorkspaceTab[]>([makeSqlTab(1)]);
  const [activeTabId, setActiveTabId] = useState<string>("");
  const [tabCounter, setTabCounter] = useState(2);
  const [piiBlur, setPiiBlur] = useState(false);
  const [busy, setBusy] = useState(false);
  const [launcherError, setLauncherError] = useState<string | null>(null);
  const [copied, setCopied] = useState<"json" | "csv" | null>(null);

  useEffect(() => {
    if (!activeTabId && tabs.length > 0) {
      setActiveTabId(tabs[0].id);
    }
  }, [activeTabId, tabs]);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", theme === "dark");
    try {
      window.localStorage.setItem(THEME_KEY, theme);
    } catch {
      // ignore
    }
  }, [theme]);

  useEffect(() => writeStorage(COLORS_KEY, connColors), [connColors]);
  useEffect(() => writeStorage(SAVED_KEY, savedQueries), [savedQueries]);
  useEffect(() => writeStorage(HISTORY_KEY, history), [history]);

  const selectedConn = connections.find((c) => c.id === selectedId);
  const isConnected = selectedId ? activeIds.has(selectedId) : false;
  const activeTab = tabs.find((t) => t.id === activeTabId) ?? tabs[0];

  const refreshConnections = useCallback(async () => {
    const data = await api.listConnections();
    setConnections(data.connections);
    setActiveIds(new Set(data.active_ids));
  }, []);

  const loadSchema = useCallback(async (id: string) => {
    try {
      const next = await api.getSchema(id);
      setSchema(next);
    } catch {
      setSchema(null);
    }
  }, []);

  useEffect(() => {
    refreshConnections().catch((err) => setLauncherError(String(err)));
  }, [refreshConnections]);

  const updateTab = useCallback(
    (id: string, updater: (tab: WorkspaceTab) => WorkspaceTab) => {
      setTabs((prev) => prev.map((t) => (t.id === id ? updater(t) : t)));
    },
    []
  );

  const pushHistory = useCallback(
    (query: string, durationMs: number, rowCount: number, error?: string) => {
      const entry: QueryHistoryItem = {
        id: makeId(),
        query: query.trim(),
        executedAt: new Date().toLocaleTimeString([], {
          hour: "2-digit",
          minute: "2-digit",
          second: "2-digit",
        }),
        durationMs,
        rowCount,
        error,
      };
      setHistory((prev) => [entry, ...prev].slice(0, 50));
    },
    []
  );

  const executeIntoTab = useCallback(
    async (connId: string, tabId: string, sql: string) => {
      setBusy(true);
      const started = performance.now();
      try {
        // Keep server-side pii_blur false so UI PII Shield toggles instantly.
        const res = await api.executeQuery(connId, sql, false);
        updateTab(tabId, (t) => ({ ...t, result: res, error: null }));
        pushHistory(sql, res.execution_time_ms, res.rows.length);
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        updateTab(tabId, (t) => ({ ...t, error: msg }));
        pushHistory(sql, Math.round(performance.now() - started), 0, msg);
      } finally {
        setBusy(false);
      }
    },
    [pushHistory, updateTab]
  );

  const handleConnect = async (id: string) => {
    setBusy(true);
    setLauncherError(null);
    try {
      await api.connect(id);
      await refreshConnections();
      setSelectedId(id);
      await loadSchema(id);
      setShowLauncher(false);
      if (tabs.length === 0) {
        const fresh = makeSqlTab(1);
        setTabs([fresh]);
        setActiveTabId(fresh.id);
      }
    } catch (err) {
      setLauncherError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSaveConnection = async (
    payload: CreateConnectionPayload,
    color: ConnectionColor,
    connectNow: boolean
  ) => {
    setBusy(true);
    setLauncherError(null);
    try {
      const created = await api.createConnection(payload);
      setConnColors((prev) => ({ ...prev, [created.id]: color }));
      await refreshConnections();
      if (connectNow) {
        await handleConnect(created.id);
      }
    } catch (err) {
      setLauncherError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleDeleteConnection = async (id: string) => {
    setBusy(true);
    setLauncherError(null);
    try {
      await api.deleteConnection(id);
      if (selectedId === id) {
        setSelectedId(null);
        setSchema(null);
        setShowLauncher(true);
      }
      await refreshConnections();
    } catch (err) {
      setLauncherError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleQuickDemo = async () => {
    setBusy(true);
    setLauncherError(null);
    try {
      const demo = await api.createConnection({
        name: "Demo Playground",
        engine: "sqlite",
        file_path: ":memory:",
      });
      setConnColors((prev) => ({ ...prev, [demo.id]: "amber" }));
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
      const usersRes = await api.executeQuery(demo.id, "SELECT * FROM users;", false);
      const demoTab: WorkspaceTab = {
        id: makeId(),
        title: "users",
        kind: "table",
        tableName: "users",
        subView: "data",
        limit: 100,
        result: usersRes,
        resultView: "table",
        error: null,
      };
      const sqlTab = makeSqlTab(
        1,
        "SELECT u.full_name, o.item, o.total\nFROM users u\nJOIN orders o ON o.user_id = u.id;"
      );
      setTabs([demoTab, sqlTab]);
      setActiveTabId(demoTab.id);
      setTabCounter(2);
      setShowLauncher(false);
    } catch (err) {
      setLauncherError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleOpenSqlTab = (query = "SELECT 1 AS status;", title?: string) => {
    const next = makeSqlTab(tabCounter, query, title);
    setTabCounter((c) => c + 1);
    setTabs((prev) => [...prev, next]);
    setActiveTabId(next.id);
  };

  const handleOpenTable = async (
    tableName: string,
    subView: "data" | "structure"
  ) => {
    if (!selectedConn || !selectedId) return;
    const existing = tabs.find(
      (t) => t.kind === "table" && t.tableName === tableName
    );
    if (existing) {
      setActiveTabId(existing.id);
      updateTab(existing.id, (t) =>
        t.kind === "table" ? { ...t, subView } : t
      );
      if (subView === "data" && existing.result === null) {
        const sql = buildTableQuery(
          selectedConn.engine,
          tableName,
          existing.kind === "table" ? existing.limit : 100
        );
        await executeIntoTab(selectedId, existing.id, sql);
      }
      return;
    }

    const newTab: WorkspaceTab = {
      id: makeId(),
      title: tableName,
      kind: "table",
      tableName,
      subView,
      limit: 100,
      result: null,
      resultView: selectedConn.engine === "mongo_db" ? "json" : "table",
      error: null,
    };
    setTabs((prev) => [...prev, newTab]);
    setActiveTabId(newTab.id);
    if (subView === "data") {
      await executeIntoTab(
        selectedId,
        newTab.id,
        buildTableQuery(selectedConn.engine, tableName, 100)
      );
    }
  };

  const handleCloseTab = (id: string) => {
    setTabs((prev) => {
      if (prev.length === 1) {
        const replacement = makeSqlTab(tabCounter);
        setTabCounter((c) => c + 1);
        setActiveTabId(replacement.id);
        return [replacement];
      }
      const idx = prev.findIndex((t) => t.id === id);
      const next = prev.filter((t) => t.id !== id);
      if (activeTabId === id) {
        setActiveTabId(next[Math.max(0, idx - 1)].id);
      }
      return next;
    });
  };

  const handleSaveQuery = (name: string) => {
    if (!selectedConn || !activeTab || activeTab.kind !== "sql") return;
    const item: SavedQuery = {
      id: makeId(),
      name,
      query: activeTab.query,
      engine: selectedConn.engine,
      createdAt: new Date().toISOString(),
    };
    setSavedQueries((prev) => [item, ...prev]);
  };

  const handleCopy = async (format: "json" | "csv") => {
    const result = activeTab?.result;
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
      // ignore clipboard errors
    }
  };

  const toggleTheme = () =>
    setTheme((prev) => (prev === "light" ? "dark" : "light"));

  if (showLauncher || !selectedConn || !isConnected) {
    return (
      <ConnectionLauncher
        connections={connections}
        activeIds={activeIds}
        connColors={connColors}
        theme={theme}
        busy={busy}
        error={launcherError}
        onDismissError={() => setLauncherError(null)}
        onToggleTheme={toggleTheme}
        onQuickDemo={handleQuickDemo}
        onConnect={handleConnect}
        onDelete={handleDeleteConnection}
        onSaveConnection={handleSaveConnection}
        onReturnToWorkspace={
          selectedConn && isConnected ? () => setShowLauncher(false) : undefined
        }
      />
    );
  }

  const connColor = connColors[selectedConn.id] ?? "amber";
  const colorStyle = CONN_COLOR_STYLES[connColor];
  const engineMeta = ENGINE_META[selectedConn.engine];
  const activeTableMeta =
    activeTab?.kind === "table"
      ? schema?.tables.find((t) => t.name === activeTab.tableName)
      : undefined;

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-zinc-50 text-zinc-800 dark:bg-zinc-950 dark:text-zinc-100">
      <div className="flex min-h-0 flex-1 overflow-hidden">
        <Sidebar
          connection={selectedConn}
          color={connColor}
          schema={schema}
          savedQueries={savedQueries}
          history={history}
          theme={theme}
          piiBlur={piiBlur}
          onToggleTheme={toggleTheme}
          onTogglePiiBlur={() => setPiiBlur((prev) => !prev)}
          onOpenConnections={() => setShowLauncher(true)}
          onRefreshSchema={() => loadSchema(selectedConn.id)}
          onOpenTable={handleOpenTable}
          onOpenSavedQuery={(item) => handleOpenSqlTab(item.query, item.name)}
          onDeleteSavedQuery={(id) =>
            setSavedQueries((prev) => prev.filter((q) => q.id !== id))
          }
          onOpenHistoryQuery={(q) => handleOpenSqlTab(q)}
          onClearHistory={() => setHistory([])}
        />

        <main className="flex min-w-0 flex-1 flex-col bg-white dark:bg-zinc-950">
          {/* Beekeeper Multi-Tab Bar */}
          <div className="flex h-10 shrink-0 items-center overflow-x-auto border-b border-zinc-200 bg-zinc-100 px-1 dark:border-zinc-800 dark:bg-zinc-900">
            {tabs.map((tab) => {
              const isActive = tab.id === activeTab?.id;
              return (
                <div
                  key={tab.id}
                  onClick={() => setActiveTabId(tab.id)}
                  className={`group flex h-full shrink-0 cursor-pointer items-center gap-2 border-r border-zinc-200 px-3 text-xs transition dark:border-zinc-800 ${
                    isActive
                      ? "border-b-2 border-b-amber-500 bg-white font-semibold text-zinc-900 dark:bg-zinc-950 dark:text-white"
                      : "border-b-2 border-b-transparent text-zinc-500 hover:bg-zinc-200/50 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800/70 dark:hover:text-zinc-200"
                  }`}
                >
                  {tab.kind === "table" ? (
                    <Table2 className="h-3.5 w-3.5 text-amber-500" />
                  ) : (
                    <FileCode2 className="h-3.5 w-3.5 text-sky-500" />
                  )}
                  <span className="max-w-36 truncate">{tab.title}</span>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      handleCloseTab(tab.id);
                    }}
                    aria-label={`Close ${tab.title}`}
                    className="rounded p-0.5 text-zinc-400 opacity-60 hover:bg-zinc-200 hover:text-zinc-700 hover:opacity-100 dark:hover:bg-zinc-700 dark:hover:text-zinc-100"
                  >
                    <X className="h-3 w-3" />
                  </button>
                </div>
              );
            })}
            <button
              type="button"
              onClick={() => handleOpenSqlTab("")}
              title="New SQL tab"
              className="mx-1 flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-zinc-500 transition hover:bg-zinc-200/80 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-white"
            >
              <Plus className="h-4 w-4" />
            </button>
          </div>

          {/* Active Tab Content */}
          {activeTab?.kind === "sql" ? (
            <QueryEditor
              query={activeTab.query}
              engine={selectedConn.engine}
              theme={theme}
              busy={busy}
              piiBlur={piiBlur}
              onChange={(val) =>
                updateTab(activeTab.id, (t) =>
                  t.kind === "sql" ? { ...t, query: val } : t
                )
              }
              onRun={() => {
                if (!activeTab.query.trim()) return;
                executeIntoTab(selectedConn.id, activeTab.id, activeTab.query);
              }}
              onSaveQuery={handleSaveQuery}
              onTogglePiiBlur={() => setPiiBlur((prev) => !prev)}
            />
          ) : activeTab?.kind === "table" ? (
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-200 bg-zinc-50 px-3 py-1.5 dark:border-zinc-800 dark:bg-zinc-900">
              <div className="flex items-center gap-1 rounded-md border border-zinc-200 bg-white p-0.5 dark:border-zinc-700 dark:bg-zinc-950">
                <button
                  type="button"
                  onClick={() =>
                    updateTab(activeTab.id, (t) =>
                      t.kind === "table" ? { ...t, subView: "data" } : t
                    )
                  }
                  className={`inline-flex items-center gap-1 rounded px-2.5 py-1 text-[11px] font-semibold transition ${
                    activeTab.subView === "data"
                      ? "bg-amber-500 text-zinc-950"
                      : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-100"
                  }`}
                >
                  <Table className="h-3 w-3" />
                  Data
                </button>
                <button
                  type="button"
                  onClick={() =>
                    updateTab(activeTab.id, (t) =>
                      t.kind === "table" ? { ...t, subView: "structure" } : t
                    )
                  }
                  className={`inline-flex items-center gap-1 rounded px-2.5 py-1 text-[11px] font-semibold transition ${
                    activeTab.subView === "structure"
                      ? "bg-amber-500 text-zinc-950"
                      : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-100"
                  }`}
                >
                  <Columns3 className="h-3 w-3" />
                  Structure
                </button>
              </div>

              <div className="flex items-center gap-2 text-[11px]">
                {activeTab.subView === "data" && (
                  <label className="flex items-center gap-1 text-zinc-500 dark:text-zinc-400">
                    Limit
                    <select
                      value={activeTab.limit}
                      onChange={(e) => {
                        const nextLimit = Number(e.target.value);
                        updateTab(activeTab.id, (t) =>
                          t.kind === "table" ? { ...t, limit: nextLimit } : t
                        );
                        executeIntoTab(
                          selectedConn.id,
                          activeTab.id,
                          buildTableQuery(
                            selectedConn.engine,
                            activeTab.tableName,
                            nextLimit
                          )
                        );
                      }}
                      className="rounded border border-zinc-200 bg-white px-1.5 py-0.5 text-[11px] text-zinc-700 outline-none dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-200"
                    >
                      <option value={100}>100</option>
                      <option value={500}>500</option>
                      <option value={1000}>1000</option>
                    </select>
                  </label>
                )}
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => {
                    loadSchema(selectedConn.id);
                    if (activeTab.subView === "data") {
                      executeIntoTab(
                        selectedConn.id,
                        activeTab.id,
                        buildTableQuery(
                          selectedConn.engine,
                          activeTab.tableName,
                          activeTab.limit
                        )
                      );
                    }
                  }}
                  className="inline-flex items-center gap-1 rounded border border-zinc-200 bg-white px-2.5 py-1 font-semibold text-zinc-600 hover:border-amber-400 hover:text-amber-700 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300"
                >
                  <RefreshCw className="h-3 w-3" />
                  Refresh
                </button>
                <button
                  type="button"
                  onClick={() =>
                    handleOpenSqlTab(
                      buildTableQuery(
                        selectedConn.engine,
                        activeTab.tableName,
                        activeTab.limit
                      ),
                      `${activeTab.tableName}.sql`
                    )
                  }
                  className="inline-flex items-center gap-1 rounded border border-zinc-200 bg-white px-2.5 py-1 font-semibold text-zinc-600 hover:border-amber-400 hover:text-amber-700 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300"
                >
                  <FileCode2 className="h-3 w-3" />
                  Open in SQL
                </button>
              </div>
            </div>
          ) : null}

          {activeTab?.error && (
            <div className="flex items-center justify-between gap-2 border-b border-rose-200 bg-rose-50 px-4 py-2 text-xs text-rose-700 dark:border-rose-800/70 dark:bg-rose-950/60 dark:text-rose-200">
              <span className="truncate font-medium">{activeTab.error}</span>
              <button
                type="button"
                onClick={() =>
                  updateTab(activeTab.id, (t) => ({ ...t, error: null }))
                }
                className="rounded p-0.5 hover:bg-rose-200/60 dark:hover:bg-rose-900"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          )}

          {/* Result Toolbar (hidden in table Structure mode) */}
          {activeTab &&
            !(activeTab.kind === "table" && activeTab.subView === "structure") && (
              <div className="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-200 bg-zinc-50/70 px-3 py-1 dark:border-zinc-800 dark:bg-zinc-900/50">
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    onClick={() =>
                      updateTab(activeTab.id, (t) => ({
                        ...t,
                        resultView: "table",
                      }))
                    }
                    className={`inline-flex items-center gap-1 rounded px-2 py-0.5 text-[11px] font-semibold ${
                      activeTab.resultView === "table"
                        ? "bg-zinc-200 text-zinc-900 dark:bg-zinc-800 dark:text-white"
                        : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
                    }`}
                  >
                    <Table className="h-3 w-3" />
                    Table
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      updateTab(activeTab.id, (t) => ({
                        ...t,
                        resultView: "json",
                      }))
                    }
                    className={`inline-flex items-center gap-1 rounded px-2 py-0.5 text-[11px] font-semibold ${
                      activeTab.resultView === "json"
                        ? "bg-zinc-200 text-zinc-900 dark:bg-zinc-800 dark:text-white"
                        : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
                    }`}
                  >
                    <Braces className="h-3 w-3" />
                    JSON
                  </button>
                  {activeTab.result && (
                    <span className="ml-2 text-[11px] text-zinc-500 dark:text-zinc-400">
                      {activeTab.result.rows.length} rows ·{" "}
                      {activeTab.result.execution_time_ms} ms
                    </span>
                  )}
                </div>

                {activeTab.result && activeTab.result.columns.length > 0 && (
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => handleCopy("csv")}
                      className="inline-flex items-center gap-1 rounded border border-zinc-200 bg-white px-2 py-0.5 text-[11px] font-medium text-zinc-600 hover:border-amber-400 hover:text-amber-700 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300"
                    >
                      {copied === "csv" ? (
                        <Check className="h-3 w-3 text-emerald-500" />
                      ) : (
                        <Copy className="h-3 w-3" />
                      )}
                      {copied === "csv" ? "Copied" : "CSV"}
                    </button>
                    <button
                      type="button"
                      onClick={() => handleCopy("json")}
                      className="inline-flex items-center gap-1 rounded border border-zinc-200 bg-white px-2 py-0.5 text-[11px] font-medium text-zinc-600 hover:border-amber-400 hover:text-amber-700 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300"
                    >
                      {copied === "json" ? (
                        <Check className="h-3 w-3 text-emerald-500" />
                      ) : (
                        <Copy className="h-3 w-3" />
                      )}
                      {copied === "json" ? "Copied" : "JSON"}
                    </button>
                  </div>
                )}
              </div>
            )}

          {/* Result / Structure Body */}
          <div className="min-h-0 flex-1 bg-white dark:bg-zinc-950">
            {activeTab?.kind === "table" && activeTab.subView === "structure" ? (
              <TableStructureView table={activeTableMeta} />
            ) : !activeTab?.result ? (
              <div className="flex h-full items-center justify-center p-6 text-xs text-zinc-400">
                {busy
                  ? "Running query..."
                  : "Press Run (Ctrl+Enter) to view results."}
              </div>
            ) : activeTab.resultView === "table" ? (
              <DataTable result={activeTab.result} piiBlur={piiBlur} />
            ) : (
              <JsonTree result={activeTab.result} piiBlur={piiBlur} />
            )}
          </div>
        </main>
      </div>

      {/* Beekeeper Bottom Status Bar */}
      <footer className="flex h-7 shrink-0 items-center justify-between border-t border-zinc-200 bg-zinc-100 px-3 text-[11px] text-zinc-600 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-400">
        <div className="flex items-center gap-2.5">
          <span className="inline-flex items-center gap-1.5 font-semibold text-zinc-800 dark:text-zinc-200">
            <span className={`h-2 w-2 rounded-full ${colorStyle.dot}`} />
            {selectedConn.name}
          </span>
          <span>
            {engineMeta.emoji} {engineMeta.label}
          </span>
          {activeTab?.result && (
            <span className="hidden text-zinc-500 sm:inline">
              {activeTab.result.rows.length} rows ·{" "}
              {activeTab.result.affected_rows} affected ·{" "}
              {activeTab.result.execution_time_ms} ms
            </span>
          )}
        </div>

        <div className="flex items-center gap-3">
          {piiBlur && (
            <span className="inline-flex items-center gap-1 font-semibold text-amber-600 dark:text-amber-300">
              <ShieldCheck className="h-3 w-3" />
              PII Shield ON
            </span>
          )}
          <button
            type="button"
            onClick={() => setShowLauncher(true)}
            className="font-semibold text-zinc-600 hover:text-amber-600 dark:text-zinc-300 dark:hover:text-amber-400"
          >
            Connections
          </button>
        </div>
      </footer>
    </div>
  );
}

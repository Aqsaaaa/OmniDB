import { useMemo, useState } from "react";
import {
  Bookmark,
  ChevronDown,
  ChevronRight,
  Clock,
  Columns3,
  Database,
  FileCode2,
  Hexagon,
  History,
  KeyRound,
  Link2,
  LogOut,
  Moon,
  RefreshCw,
  Search,
  ShieldCheck,
  ShieldOff,
  Sun,
  Table2,
  Trash2,
  X,
} from "lucide-react";
import type {
  ConnectionColor,
  ConnectionConfig,
  QueryHistoryItem,
  SavedQuery,
  SchemaInfo,
} from "../types";
import { CONN_COLOR_STYLES, ENGINE_META } from "./ConnectionLauncher";

type RailPanel = "entities" | "saved" | "history";

interface SidebarProps {
  connection: ConnectionConfig;
  color: ConnectionColor;
  schema: SchemaInfo | null;
  savedQueries: SavedQuery[];
  history: QueryHistoryItem[];
  theme: "light" | "dark";
  piiBlur: boolean;
  onToggleTheme: () => void;
  onTogglePiiBlur: () => void;
  onOpenConnections: () => void;
  onRefreshSchema: () => void;
  onOpenTable: (tableName: string, subView: "data" | "structure") => void;
  onOpenSavedQuery: (item: SavedQuery) => void;
  onDeleteSavedQuery: (id: string) => void;
  onOpenHistoryQuery: (query: string) => void;
  onClearHistory: () => void;
}

export function Sidebar({
  connection,
  color,
  schema,
  savedQueries,
  history,
  theme,
  piiBlur,
  onToggleTheme,
  onTogglePiiBlur,
  onOpenConnections,
  onRefreshSchema,
  onOpenTable,
  onOpenSavedQuery,
  onDeleteSavedQuery,
  onOpenHistoryQuery,
  onClearHistory,
}: SidebarProps) {
  const [panel, setPanel] = useState<RailPanel>("entities");
  const [collapsed, setCollapsed] = useState(false);
  const [search, setSearch] = useState("");
  const [expandedTables, setExpandedTables] = useState<Set<string>>(new Set());

  const meta = ENGINE_META[connection.engine];
  const colorStyle = CONN_COLOR_STYLES[color];
  const needle = search.trim().toLowerCase();

  const tables = useMemo(
    () =>
      (schema?.tables ?? []).filter(
        (t) =>
          !needle ||
          t.name.toLowerCase().includes(needle) ||
          t.columns.some((c) => c.name.toLowerCase().includes(needle))
      ),
    [schema, needle]
  );

  const filteredSaved = useMemo(
    () =>
      savedQueries.filter(
        (q) =>
          !needle ||
          q.name.toLowerCase().includes(needle) ||
          q.query.toLowerCase().includes(needle)
      ),
    [savedQueries, needle]
  );

  const filteredHistory = useMemo(
    () => history.filter((h) => !needle || h.query.toLowerCase().includes(needle)),
    [history, needle]
  );

  const selectRail = (target: RailPanel) => {
    if (panel === target && !collapsed) {
      setCollapsed(true);
    } else {
      setPanel(target);
      setCollapsed(false);
    }
  };

  const toggleTable = (name: string) => {
    setExpandedTables((prev) => {
      const next = new Set(prev);
      if (next.has(name)) next.delete(name);
      else next.add(name);
      return next;
    });
  };

  return (
    <div className="flex h-full shrink-0 select-none">
      {/* Beekeeper Left Icon Rail */}
      <nav className="flex w-12 flex-col items-center justify-between border-r border-zinc-200 bg-zinc-100 py-2.5 dark:border-zinc-800 dark:bg-zinc-950">
        <div className="flex flex-col items-center gap-1.5">
          <button
            type="button"
            onClick={onOpenConnections}
            title="OmniDB Studio — Switch connection"
            className="relative mb-2 flex h-8 w-8 items-center justify-center rounded-lg bg-amber-500 text-zinc-950 shadow-2xs transition hover:bg-amber-400"
          >
            <Hexagon className="h-5 w-5 fill-amber-400 stroke-zinc-950" />
            <Database className="absolute h-2.5 w-2.5 text-zinc-950" />
          </button>

          <button
            type="button"
            onClick={() => selectRail("entities")}
            title="Tables & Collections"
            className={`flex h-9 w-9 items-center justify-center rounded-lg transition ${
              panel === "entities" && !collapsed
                ? "bg-amber-100 text-amber-700 dark:bg-amber-500/20 dark:text-amber-300"
                : "text-zinc-500 hover:bg-zinc-200/70 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            }`}
          >
            <Table2 className="h-4 w-4" />
          </button>

          <button
            type="button"
            onClick={() => selectRail("saved")}
            title="Saved Queries"
            className={`flex h-9 w-9 items-center justify-center rounded-lg transition ${
              panel === "saved" && !collapsed
                ? "bg-amber-100 text-amber-700 dark:bg-amber-500/20 dark:text-amber-300"
                : "text-zinc-500 hover:bg-zinc-200/70 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            }`}
          >
            <Bookmark className="h-4 w-4" />
          </button>

          <button
            type="button"
            onClick={() => selectRail("history")}
            title="Query History"
            className={`flex h-9 w-9 items-center justify-center rounded-lg transition ${
              panel === "history" && !collapsed
                ? "bg-amber-100 text-amber-700 dark:bg-amber-500/20 dark:text-amber-300"
                : "text-zinc-500 hover:bg-zinc-200/70 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            }`}
          >
            <History className="h-4 w-4" />
          </button>
        </div>

        <div className="flex flex-col items-center gap-1.5">
          <button
            type="button"
            onClick={onTogglePiiBlur}
            title={`PII Shield: ${piiBlur ? "ON" : "OFF"}`}
            className={`flex h-9 w-9 items-center justify-center rounded-lg transition ${
              piiBlur
                ? "bg-amber-500/20 text-amber-600 dark:text-amber-300"
                : "text-zinc-500 hover:bg-zinc-200/70 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            }`}
          >
            {piiBlur ? (
              <ShieldCheck className="h-4 w-4" />
            ) : (
              <ShieldOff className="h-4 w-4" />
            )}
          </button>

          <button
            type="button"
            onClick={onToggleTheme}
            title={`Switch to ${theme === "light" ? "Dark" : "Light"} mode`}
            className="flex h-9 w-9 items-center justify-center rounded-lg text-zinc-500 transition hover:bg-zinc-200/70 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
          >
            {theme === "light" ? (
              <Sun className="h-4 w-4 text-amber-500" />
            ) : (
              <Moon className="h-4 w-4 text-amber-300" />
            )}
          </button>

          <button
            type="button"
            onClick={onOpenConnections}
            title="Connections"
            className="flex h-9 w-9 items-center justify-center rounded-lg text-zinc-500 transition hover:bg-rose-100 hover:text-rose-600 dark:text-zinc-400 dark:hover:bg-rose-500/20 dark:hover:text-rose-300"
          >
            <LogOut className="h-4 w-4" />
          </button>
        </div>
      </nav>

      {/* Collapsible Context Sidebar */}
      {!collapsed && (
        <aside className="flex w-64 flex-col border-r border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-900">
          {/* Colored Connection Strip */}
          <div className={`h-1 w-full shrink-0 ${colorStyle.bar}`} />
          <div className="flex items-center justify-between border-b border-zinc-200 px-3 py-2.5 dark:border-zinc-800">
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <span className={`h-2 w-2 shrink-0 rounded-full ${colorStyle.dot}`} />
                <p className="truncate text-xs font-bold text-zinc-800 dark:text-zinc-100">
                  {connection.name}
                </p>
              </div>
              <p className="mt-0.5 truncate text-[10px] text-zinc-500 dark:text-zinc-400">
                {meta.emoji} {meta.label}
                {schema?.database ? ` · ${schema.database}` : ""}
              </p>
            </div>
            {panel === "entities" && (
              <button
                type="button"
                onClick={onRefreshSchema}
                title="Refresh schema"
                className="rounded p-1 text-zinc-400 transition hover:bg-zinc-100 hover:text-amber-600 dark:hover:bg-zinc-800 dark:hover:text-amber-300"
              >
                <RefreshCw className="h-3.5 w-3.5" />
              </button>
            )}
            {panel === "history" && history.length > 0 && (
              <button
                type="button"
                onClick={onClearHistory}
                title="Clear history"
                className="rounded p-1 text-zinc-400 transition hover:bg-rose-50 hover:text-rose-600 dark:hover:bg-rose-500/20 dark:hover:text-rose-300"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            )}
          </div>

          <div className="border-b border-zinc-100 px-2.5 py-2 dark:border-zinc-800/80">
            <div className="relative">
              <Search className="pointer-events-none absolute left-2.5 top-1/2 h-3 w-3 -translate-y-1/2 text-zinc-400" />
              <input
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder={
                  panel === "entities"
                    ? "Filter tables..."
                    : panel === "saved"
                    ? "Filter saved queries..."
                    : "Filter history..."
                }
                className="w-full rounded-md border border-zinc-200 bg-zinc-50 py-1 pl-7 pr-6 text-[11px] text-zinc-700 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-200"
              />
              {search && (
                <button
                  type="button"
                  onClick={() => setSearch("")}
                  className="absolute right-1.5 top-1/2 -translate-y-1/2 rounded p-0.5 text-zinc-400 hover:text-zinc-600 dark:hover:text-zinc-200"
                >
                  <X className="h-3 w-3" />
                </button>
              )}
            </div>
          </div>

          <div className="flex-1 overflow-y-auto px-2 py-2">
            {panel === "entities" && (
              <>
                <p className="mb-1.5 px-1.5 text-[10px] font-bold uppercase tracking-wider text-zinc-400">
                  {connection.engine === "mongo_db" ? "Collections" : "Tables"} (
                  {tables.length})
                </p>
                {tables.length === 0 ? (
                  <p className="px-2 py-3 text-[11px] text-zinc-400">
                    No entities found.
                  </p>
                ) : (
                  <ul className="space-y-0.5">
                    {tables.map((table) => {
                      const isOpen = expandedTables.has(table.name);
                      return (
                        <li key={`${table.schema ?? "default"}.${table.name}`}>
                          <div className="group flex items-center gap-0.5 rounded-md px-1 py-1 hover:bg-amber-50 dark:hover:bg-zinc-800/80">
                            <button
                              type="button"
                              onClick={() => toggleTable(table.name)}
                              className="rounded p-0.5 text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
                            >
                              {isOpen ? (
                                <ChevronDown className="h-3 w-3" />
                              ) : (
                                <ChevronRight className="h-3 w-3" />
                              )}
                            </button>
                            <button
                              type="button"
                              onClick={() => onOpenTable(table.name, "data")}
                              className="flex min-w-0 flex-1 items-center gap-1.5 text-left text-xs text-zinc-700 group-hover:text-zinc-950 dark:text-zinc-200 dark:group-hover:text-white"
                            >
                              <Table2 className="h-3.5 w-3.5 shrink-0 text-amber-500" />
                              <span className="truncate font-medium">
                                {table.name}
                              </span>
                            </button>
                            <button
                              type="button"
                              onClick={() => onOpenTable(table.name, "structure")}
                              title="View table structure"
                              className="rounded p-1 text-zinc-400 opacity-0 transition hover:bg-amber-100 hover:text-amber-700 group-hover:opacity-100 dark:hover:bg-amber-500/20 dark:hover:text-amber-300"
                            >
                              <Columns3 className="h-3 w-3" />
                            </button>
                          </div>

                          {isOpen && (
                            <ul className="ml-5 space-y-0.5 border-l border-zinc-200 py-1 pl-2 dark:border-zinc-800">
                              {table.columns.map((col) => (
                                <li
                                  key={col.name}
                                  className="flex items-center justify-between gap-2 py-0.5 text-[11px]"
                                >
                                  <span className="flex min-w-0 items-center gap-1 font-mono text-zinc-600 dark:text-zinc-300">
                                    {col.is_primary_key && (
                                      <KeyRound className="h-2.5 w-2.5 shrink-0 text-amber-500" />
                                    )}
                                    {!col.is_primary_key && col.foreign_key_table && (
                                      <Link2 className="h-2.5 w-2.5 shrink-0 text-indigo-500" />
                                    )}
                                    <span className="truncate">{col.name}</span>
                                  </span>
                                  <span className="shrink-0 text-[9px] uppercase text-zinc-400">
                                    {col.data_type || "any"}
                                  </span>
                                </li>
                              ))}
                            </ul>
                          )}
                        </li>
                      );
                    })}
                  </ul>
                )}
              </>
            )}

            {panel === "saved" && (
              <>
                <p className="mb-1.5 px-1.5 text-[10px] font-bold uppercase tracking-wider text-zinc-400">
                  Saved Queries ({filteredSaved.length})
                </p>
                {filteredSaved.length === 0 ? (
                  <p className="px-2 py-3 text-[11px] text-zinc-400">
                    Click "Save" in a SQL tab to bookmark queries here.
                  </p>
                ) : (
                  <ul className="space-y-1">
                    {filteredSaved.map((item) => (
                      <li
                        key={item.id}
                        className="group flex items-center justify-between gap-1 rounded-md border border-transparent px-2 py-1.5 hover:border-zinc-200 hover:bg-zinc-50 dark:hover:border-zinc-700 dark:hover:bg-zinc-800/70"
                      >
                        <button
                          type="button"
                          onClick={() => onOpenSavedQuery(item)}
                          className="min-w-0 flex-1 text-left"
                        >
                          <div className="flex items-center gap-1.5">
                            <FileCode2 className="h-3.5 w-3.5 shrink-0 text-amber-500" />
                            <span className="truncate text-xs font-medium text-zinc-800 dark:text-zinc-100">
                              {item.name}
                            </span>
                          </div>
                          <p className="mt-0.5 truncate font-mono text-[10px] text-zinc-400">
                            {item.query}
                          </p>
                        </button>
                        <button
                          type="button"
                          onClick={() => onDeleteSavedQuery(item.id)}
                          className="rounded p-1 text-zinc-400 opacity-0 transition hover:bg-rose-50 hover:text-rose-600 group-hover:opacity-100 dark:hover:bg-rose-500/20 dark:hover:text-rose-300"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
              </>
            )}

            {panel === "history" && (
              <>
                <p className="mb-1.5 px-1.5 text-[10px] font-bold uppercase tracking-wider text-zinc-400">
                  Recent History ({filteredHistory.length})
                </p>
                {filteredHistory.length === 0 ? (
                  <p className="px-2 py-3 text-[11px] text-zinc-400">
                    Executed queries appear here automatically.
                  </p>
                ) : (
                  <ul className="space-y-1">
                    {filteredHistory.map((item) => (
                      <li key={item.id}>
                        <button
                          type="button"
                          onClick={() => onOpenHistoryQuery(item.query)}
                          className="w-full rounded-md border border-transparent px-2 py-1.5 text-left transition hover:border-zinc-200 hover:bg-zinc-50 dark:hover:border-zinc-700 dark:hover:bg-zinc-800/70"
                        >
                          <p className="truncate font-mono text-[11px] text-zinc-700 dark:text-zinc-200">
                            {item.query}
                          </p>
                          <div className="mt-1 flex items-center gap-2 text-[10px] text-zinc-400">
                            <span className="inline-flex items-center gap-0.5">
                              <Clock className="h-2.5 w-2.5" />
                              {item.executedAt}
                            </span>
                            {item.error ? (
                              <span className="rounded bg-rose-100 px-1 text-rose-600 dark:bg-rose-500/20 dark:text-rose-300">
                                err
                              </span>
                            ) : (
                              <span>
                                {item.rowCount}r · {item.durationMs}ms
                              </span>
                            )}
                          </div>
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
              </>
            )}
          </div>
        </aside>
      )}
    </div>
  );
}

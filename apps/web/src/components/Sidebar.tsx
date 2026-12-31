import { useMemo, useState, type FormEvent } from "react";
import {
  ChevronDown,
  ChevronRight,
  KeyRound,
  Link2,
  Play,
  Plug,
  PlugZap,
  Plus,
  RefreshCw,
  Search,
  Table2,
  Trash2,
  X,
} from "lucide-react";
import type {
  ConnectionConfig,
  CreateConnectionPayload,
  DatabaseEngine,
  SchemaInfo,
} from "../types";

export const ENGINE_META: Record<
  DatabaseEngine,
  { label: string; emoji: string; badge: string; cardActive: string; hint: string }
> = {
  sqlite: {
    label: "SQLite",
    emoji: "🪶",
    badge:
      "bg-sky-100 text-sky-700 border-sky-200 dark:bg-sky-500/20 dark:text-sky-300 dark:border-sky-500/30",
    cardActive:
      "border-sky-400 bg-sky-50 text-sky-900 ring-2 ring-sky-200 dark:border-sky-400 dark:bg-sky-500/15 dark:text-sky-100 dark:ring-sky-500/30",
    hint: "Local file or :memory:",
  },
  maria_db: {
    label: "MariaDB",
    emoji: "🦭",
    badge:
      "bg-amber-100 text-amber-700 border-amber-200 dark:bg-amber-500/20 dark:text-amber-300 dark:border-amber-500/30",
    cardActive:
      "border-amber-400 bg-amber-50 text-amber-900 ring-2 ring-amber-200 dark:border-amber-400 dark:bg-amber-500/15 dark:text-amber-100 dark:ring-amber-500/30",
    hint: "MySQL-compatible",
  },
  my_sql: {
    label: "MySQL",
    emoji: "🐬",
    badge:
      "bg-orange-100 text-orange-700 border-orange-200 dark:bg-orange-500/20 dark:text-orange-300 dark:border-orange-500/30",
    cardActive:
      "border-orange-400 bg-orange-50 text-orange-900 ring-2 ring-orange-200 dark:border-orange-400 dark:bg-orange-500/15 dark:text-orange-100 dark:ring-orange-500/30",
    hint: "Port 3306 default",
  },
  postgres: {
    label: "Postgres",
    emoji: "🐘",
    badge:
      "bg-indigo-100 text-indigo-700 border-indigo-200 dark:bg-indigo-500/20 dark:text-indigo-300 dark:border-indigo-500/30",
    cardActive:
      "border-indigo-400 bg-indigo-50 text-indigo-900 ring-2 ring-indigo-200 dark:border-indigo-400 dark:bg-indigo-500/15 dark:text-indigo-100 dark:ring-indigo-500/30",
    hint: "Port 5432 default",
  },
  mongo_db: {
    label: "MongoDB",
    emoji: "🍃",
    badge:
      "bg-emerald-100 text-emerald-700 border-emerald-200 dark:bg-emerald-500/20 dark:text-emerald-300 dark:border-emerald-500/30",
    cardActive:
      "border-emerald-400 bg-emerald-50 text-emerald-900 ring-2 ring-emerald-200 dark:border-emerald-400 dark:bg-emerald-500/15 dark:text-emerald-100 dark:ring-emerald-500/30",
    hint: "Document collections",
  },
};

const DEFAULT_PORTS: Record<DatabaseEngine, string> = {
  sqlite: "",
  maria_db: "3306",
  my_sql: "3306",
  postgres: "5432",
  mongo_db: "27017",
};

interface SidebarProps {
  connections: ConnectionConfig[];
  activeIds: Set<string>;
  selectedId: string | null;
  schema: SchemaInfo | null;
  busy: boolean;
  modalOpen: boolean;
  onSetModalOpen: (open: boolean) => void;
  onSelect: (id: string) => void;
  onCreate: (payload: CreateConnectionPayload) => Promise<void>;
  onDelete: (id: string) => void;
  onConnect: (id: string) => void;
  onDisconnect: (id: string) => void;
  onRefreshSchema: () => void;
  onPickTable: (tableName: string, runNow?: boolean) => void;
}

export function Sidebar({
  connections,
  activeIds,
  selectedId,
  schema,
  busy,
  modalOpen,
  onSetModalOpen,
  onSelect,
  onCreate,
  onDelete,
  onConnect,
  onDisconnect,
  onRefreshSchema,
  onPickTable,
}: SidebarProps) {
  const [search, setSearch] = useState("");
  const [expandedTables, setExpandedTables] = useState<Set<string>>(new Set());

  const [name, setName] = useState("");
  const [engine, setEngine] = useState<DatabaseEngine>("sqlite");
  const [host, setHost] = useState("127.0.0.1");
  const [port, setPort] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [database, setDatabase] = useState("");
  const [filePath, setFilePath] = useState(":memory:");
  const [uri, setUri] = useState("");

  const needle = search.trim().toLowerCase();

  const filteredConnections = useMemo(
    () =>
      connections.filter(
        (c) =>
          !needle ||
          c.name.toLowerCase().includes(needle) ||
          ENGINE_META[c.engine].label.toLowerCase().includes(needle)
      ),
    [connections, needle]
  );

  const filteredTables = useMemo(
    () =>
      (schema?.tables ?? []).filter(
        (t) =>
          !needle ||
          t.name.toLowerCase().includes(needle) ||
          t.columns.some((col) => col.name.toLowerCase().includes(needle))
      ),
    [schema, needle]
  );

  const toggleTable = (key: string) => {
    setExpandedTables((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const resetForm = () => {
    setName("");
    setEngine("sqlite");
    setHost("127.0.0.1");
    setPort("");
    setUsername("");
    setPassword("");
    setDatabase("");
    setFilePath(":memory:");
    setUri("");
  };

  const handleEngineChange = (next: DatabaseEngine) => {
    setEngine(next);
    setPort(DEFAULT_PORTS[next]);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    const payload: CreateConnectionPayload = {
      name: name.trim(),
      engine,
      host: host.trim() || undefined,
      port: port.trim() ? Number(port.trim()) : undefined,
      username: username.trim() || undefined,
      password: password || undefined,
      database: database.trim() || undefined,
      file_path: engine === "sqlite" ? filePath.trim() || ":memory:" : undefined,
      uri: uri.trim() || undefined,
    };
    await onCreate(payload);
    resetForm();
    onSetModalOpen(false);
  };

  return (
    <aside className="flex h-full w-80 shrink-0 flex-col border-r border-slate-200 bg-white transition-colors duration-200 dark:border-slate-800 dark:bg-slate-900">
      <div className="space-y-3 border-b border-slate-200 p-4 dark:border-slate-800">
        <div className="flex items-center justify-between">
          <p className="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            Workspace
          </p>
          <button
            type="button"
            onClick={() => onSetModalOpen(true)}
            className="inline-flex items-center gap-1 rounded-full bg-indigo-500 px-3 py-1.5 text-xs font-semibold text-white shadow-sm transition hover:bg-indigo-600 active:scale-95"
          >
            <Plus className="h-3.5 w-3.5" />
            New Connection
          </button>
        </div>

        <div className="relative">
          <Search className="pointer-events-none absolute left-3 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-400" />
          <input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filter connections or tables..."
            className="w-full rounded-xl border border-slate-200 bg-slate-50 py-2 pl-9 pr-8 text-xs text-slate-700 outline-none transition placeholder:text-slate-400 focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950/70 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:bg-slate-950 dark:focus:ring-indigo-500/20"
          />
          {search && (
            <button
              type="button"
              onClick={() => setSearch("")}
              className="absolute right-2.5 top-1/2 -translate-y-1/2 rounded-full p-0.5 text-slate-400 hover:bg-slate-200 hover:text-slate-600 dark:hover:bg-slate-800 dark:hover:text-slate-200"
            >
              <X className="h-3 w-3" />
            </button>
          )}
        </div>
      </div>

      <div className="flex-1 overflow-y-auto px-3 py-4">
        <div className="mb-2 flex items-center justify-between px-1">
          <p className="text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            Connections
          </p>
          <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] font-semibold text-slate-500 dark:bg-slate-800 dark:text-slate-400">
            {filteredConnections.length}
          </span>
        </div>

        {filteredConnections.length === 0 ? (
          <div className="rounded-2xl border border-dashed border-slate-300 bg-slate-50/80 p-4 text-center dark:border-slate-700 dark:bg-slate-950/40">
            <p className="text-xs font-medium text-slate-600 dark:text-slate-300">
              {search ? "No matching connections" : "No connections yet"}
            </p>
            <p className="mt-1 text-[11px] text-slate-400">
              {search
                ? "Try a different keyword."
                : "Add a database or launch Demo SQLite!"}
            </p>
          </div>
        ) : (
          <ul className="space-y-2.5">
            {filteredConnections.map((conn) => {
              const isActive = activeIds.has(conn.id);
              const isSelected = selectedId === conn.id;
              const meta = ENGINE_META[conn.engine];
              return (
                <li
                  key={conn.id}
                  className={`rounded-2xl border p-3 transition ${
                    isSelected
                      ? "border-indigo-300 bg-indigo-50/70 shadow-sm dark:border-indigo-500/50 dark:bg-indigo-500/10"
                      : "border-slate-200 bg-white hover:border-slate-300 hover:shadow-sm dark:border-slate-800 dark:bg-slate-950/50 dark:hover:border-slate-700"
                  }`}
                >
                  <button
                    type="button"
                    onClick={() => onSelect(conn.id)}
                    className="flex w-full items-center justify-between gap-2 text-left"
                  >
                    <span className="flex min-w-0 items-center gap-2">
                      <span
                        className={`h-2.5 w-2.5 shrink-0 rounded-full ${
                          isActive
                            ? "bg-emerald-500 ring-4 ring-emerald-100 dark:ring-emerald-500/20"
                            : "bg-slate-300 dark:bg-slate-600"
                        }`}
                      />
                      <span className="truncate text-xs font-semibold text-slate-800 dark:text-slate-100">
                        {conn.name}
                      </span>
                    </span>
                    <span
                      className={`inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-semibold ${meta.badge}`}
                    >
                      <span>{meta.emoji}</span>
                      {meta.label}
                    </span>
                  </button>

                  <div className="mt-2.5 flex items-center gap-1.5">
                    {isActive ? (
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => onDisconnect(conn.id)}
                        className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-xl bg-amber-50 px-2.5 py-1.5 text-[11px] font-semibold text-amber-700 transition hover:bg-amber-100 disabled:opacity-50 dark:bg-amber-500/15 dark:text-amber-300 dark:hover:bg-amber-500/25"
                      >
                        <PlugZap className="h-3.5 w-3.5" />
                        Disconnect
                      </button>
                    ) : (
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => onConnect(conn.id)}
                        className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-xl bg-emerald-500 px-2.5 py-1.5 text-[11px] font-semibold text-white shadow-sm transition hover:bg-emerald-600 disabled:opacity-50"
                      >
                        <Plug className="h-3.5 w-3.5" />
                        Connect
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => onDelete(conn.id)}
                      aria-label={`Delete ${conn.name}`}
                      className="inline-flex items-center justify-center rounded-xl border border-slate-200 bg-white p-1.5 text-slate-400 transition hover:border-rose-200 hover:bg-rose-50 hover:text-rose-600 disabled:opacity-50 dark:border-slate-700 dark:bg-slate-900 dark:hover:border-rose-500/40 dark:hover:bg-rose-500/15 dark:hover:text-rose-300"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        )}

        <div className="mt-6 flex items-center justify-between px-1">
          <div className="flex items-center gap-2">
            <p className="text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
              Schema Explorer
            </p>
            {schema && (
              <span className="rounded-full bg-sky-100 px-2 py-0.5 text-[10px] font-semibold text-sky-700 dark:bg-sky-500/20 dark:text-sky-300">
                {filteredTables.length}
              </span>
            )}
          </div>
          {selectedId && activeIds.has(selectedId) && (
            <button
              type="button"
              onClick={onRefreshSchema}
              title="Refresh schema"
              className="rounded-lg p-1 text-slate-400 transition hover:bg-slate-100 hover:text-indigo-600 dark:hover:bg-slate-800 dark:hover:text-indigo-300"
            >
              <RefreshCw className="h-3.5 w-3.5" />
            </button>
          )}
        </div>

        <div className="mt-2 space-y-1.5">
          {!schema ? (
            <p className="rounded-xl bg-slate-50 px-3 py-2.5 text-xs text-slate-400 dark:bg-slate-950/40">
              Connect to browse tables & columns.
            </p>
          ) : filteredTables.length === 0 ? (
            <p className="rounded-xl bg-slate-50 px-3 py-2.5 text-xs text-slate-400 dark:bg-slate-950/40">
              No tables or collections found.
            </p>
          ) : (
            filteredTables.map((table) => {
              const key = `${table.schema ?? "default"}.${table.name}`;
              const isOpen = expandedTables.has(key);
              return (
                <div
                  key={key}
                  className="overflow-hidden rounded-xl border border-slate-200/80 bg-slate-50/70 dark:border-slate-800 dark:bg-slate-950/40"
                >
                  <div className="flex items-center gap-1 px-2 py-1.5">
                    <button
                      type="button"
                      onClick={() => toggleTable(key)}
                      aria-label={`Toggle columns for ${table.name}`}
                      className="rounded p-0.5 text-slate-400 hover:bg-slate-200/70 hover:text-slate-600 dark:hover:bg-slate-800 dark:hover:text-slate-200"
                    >
                      {isOpen ? (
                        <ChevronDown className="h-3.5 w-3.5" />
                      ) : (
                        <ChevronRight className="h-3.5 w-3.5" />
                      )}
                    </button>
                    <button
                      type="button"
                      onClick={() => onPickTable(table.name, false)}
                      className="flex min-w-0 flex-1 items-center gap-1.5 text-left text-xs font-medium text-slate-700 hover:text-indigo-600 dark:text-slate-200 dark:hover:text-indigo-300"
                    >
                      <Table2 className="h-3.5 w-3.5 shrink-0 text-sky-500 dark:text-sky-400" />
                      <span className="truncate">{table.name}</span>
                    </button>
                    <span className="rounded-full bg-white px-1.5 py-0.5 text-[10px] font-medium text-slate-400 shadow-xs dark:bg-slate-800">
                      {table.columns.length}c
                    </span>
                    <button
                      type="button"
                      onClick={() => onPickTable(table.name, true)}
                      title={`Preview ${table.name}`}
                      className="rounded-lg p-1 text-emerald-600 transition hover:bg-emerald-100 dark:text-emerald-400 dark:hover:bg-emerald-500/20"
                    >
                      <Play className="h-3 w-3 fill-current" />
                    </button>
                  </div>

                  {isOpen && (
                    <ul className="space-y-0.5 border-t border-slate-200/70 bg-white px-3 py-2 dark:border-slate-800 dark:bg-slate-900/70">
                      {table.columns.map((col) => (
                        <li
                          key={col.name}
                          className="flex items-center justify-between gap-2 rounded px-1 py-0.5 text-[11px]"
                        >
                          <span className="flex min-w-0 items-center gap-1.5 font-mono text-slate-700 dark:text-slate-300">
                            {col.is_primary_key && (
                              <KeyRound className="h-3 w-3 shrink-0 text-amber-500" />
                            )}
                            {!col.is_primary_key && col.foreign_key_table && (
                              <Link2 className="h-3 w-3 shrink-0 text-indigo-500" />
                            )}
                            <span className="truncate">{col.name}</span>
                          </span>
                          <span className="shrink-0 text-[10px] uppercase text-slate-400">
                            {col.foreign_key_table
                              ? `→ ${col.foreign_key_table}`
                              : col.data_type || "any"}
                          </span>
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              );
            })
          )}
        </div>
      </div>

      {modalOpen && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-sm dark:bg-black/70">
          <form
            onSubmit={handleSubmit}
            className="w-full max-w-lg rounded-3xl border border-slate-200 bg-white p-6 shadow-2xl dark:border-slate-700 dark:bg-slate-900"
          >
            <div className="mb-5 flex items-start justify-between">
              <div>
                <h2 className="text-lg font-bold text-slate-800 dark:text-slate-100">
                  Add a New Database
                </h2>
                <p className="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
                  Pick an engine and enter your connection details.
                </p>
              </div>
              <button
                type="button"
                onClick={() => onSetModalOpen(false)}
                className="rounded-full p-1.5 text-slate-400 transition hover:bg-slate-100 hover:text-slate-600 dark:hover:bg-slate-800 dark:hover:text-slate-100"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="space-y-4 text-xs">
              <div>
                <span className="mb-2 block font-semibold text-slate-600 dark:text-slate-300">
                  Choose Engine
                </span>
                <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
                  {(Object.keys(ENGINE_META) as DatabaseEngine[]).map((key) => {
                    const meta = ENGINE_META[key];
                    const selected = engine === key;
                    return (
                      <button
                        key={key}
                        type="button"
                        onClick={() => handleEngineChange(key)}
                        className={`flex flex-col items-start rounded-2xl border p-2.5 text-left transition ${
                          selected
                            ? meta.cardActive
                            : "border-slate-200 bg-slate-50 text-slate-700 hover:border-slate-300 hover:bg-white dark:border-slate-700 dark:bg-slate-950/60 dark:text-slate-300 dark:hover:border-slate-600"
                        }`}
                      >
                        <span className="text-base">{meta.emoji}</span>
                        <span className="mt-1 text-xs font-bold">
                          {meta.label}
                        </span>
                        <span className="text-[10px] opacity-75">
                          {meta.hint}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <label className="block">
                <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                  Connection Name
                </span>
                <input
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="My Local Project"
                  className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                />
              </label>

              {engine === "sqlite" ? (
                <label className="block">
                  <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                    File Path
                  </span>
                  <input
                    value={filePath}
                    onChange={(e) => setFilePath(e.target.value)}
                    placeholder=":memory: or /path/to/app.db"
                    className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 font-mono text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                  />
                </label>
              ) : (
                <>
                  <div className="grid grid-cols-3 gap-2.5">
                    <label className="col-span-2 block">
                      <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                        Host
                      </span>
                      <input
                        value={host}
                        onChange={(e) => setHost(e.target.value)}
                        className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                      />
                    </label>
                    <label className="block">
                      <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                        Port
                      </span>
                      <input
                        value={port}
                        onChange={(e) => setPort(e.target.value)}
                        className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                      />
                    </label>
                  </div>

                  <div className="grid grid-cols-2 gap-2.5">
                    <label className="block">
                      <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                        Username
                      </span>
                      <input
                        value={username}
                        onChange={(e) => setUsername(e.target.value)}
                        className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                      />
                    </label>
                    <label className="block">
                      <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                        Password
                      </span>
                      <input
                        type="password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                      />
                    </label>
                  </div>

                  <label className="block">
                    <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                      Database
                    </span>
                    <input
                      value={database}
                      onChange={(e) => setDatabase(e.target.value)}
                      className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                    />
                  </label>
                </>
              )}

              <label className="block">
                <span className="mb-1 block font-semibold text-slate-600 dark:text-slate-300">
                  URI (optional)
                </span>
                <input
                  value={uri}
                  onChange={(e) => setUri(e.target.value)}
                  placeholder="Overrides host/port/file path"
                  className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 font-mono text-slate-800 outline-none transition focus:border-indigo-400 focus:bg-white focus:ring-2 focus:ring-indigo-100 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:focus:border-indigo-500 dark:focus:ring-indigo-500/20"
                />
              </label>
            </div>

            <div className="mt-6 flex justify-end gap-2">
              <button
                type="button"
                onClick={() => onSetModalOpen(false)}
                className="rounded-full bg-slate-100 px-4 py-2 text-xs font-semibold text-slate-600 transition hover:bg-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:hover:bg-slate-700"
              >
                Cancel
              </button>
              <button
                type="submit"
                className="rounded-full bg-indigo-500 px-5 py-2 text-xs font-semibold text-white shadow-sm transition hover:bg-indigo-600 active:scale-95"
              >
                Save Connection
              </button>
            </div>
          </form>
        </div>
      )}
    </aside>
  );
}

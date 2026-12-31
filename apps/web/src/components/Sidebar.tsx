import { useState, type FormEvent } from "react";
import {
  Database,
  Plug,
  PlugZap,
  Plus,
  RefreshCw,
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

const ENGINE_LABELS: Record<DatabaseEngine, string> = {
  sqlite: "SQLite",
  maria_db: "MariaDB",
  my_sql: "MySQL",
  postgres: "Postgres",
  mongo_db: "MongoDB",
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
  onSelect: (id: string) => void;
  onCreate: (payload: CreateConnectionPayload) => Promise<void>;
  onDelete: (id: string) => void;
  onConnect: (id: string) => void;
  onDisconnect: (id: string) => void;
  onRefreshSchema: () => void;
  onPickTable: (tableName: string) => void;
}

export function Sidebar({
  connections,
  activeIds,
  selectedId,
  schema,
  busy,
  onSelect,
  onCreate,
  onDelete,
  onConnect,
  onDisconnect,
  onRefreshSchema,
  onPickTable,
}: SidebarProps) {
  const [modalOpen, setModalOpen] = useState(false);
  const [name, setName] = useState("");
  const [engine, setEngine] = useState<DatabaseEngine>("sqlite");
  const [host, setHost] = useState("127.0.0.1");
  const [port, setPort] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [database, setDatabase] = useState("");
  const [filePath, setFilePath] = useState(":memory:");
  const [uri, setUri] = useState("");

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
    setModalOpen(false);
  };

  return (
    <aside className="flex h-full w-72 shrink-0 flex-col border-r border-slate-800 bg-slate-900">
      <div className="flex items-center justify-between border-b border-slate-800 px-4 py-3">
        <div className="flex items-center gap-2">
          <Database className="h-5 w-5 text-emerald-400" />
          <div>
            <h1 className="text-sm font-semibold tracking-tight text-slate-100">
              OmniDB
            </h1>
            <p className="text-[11px] text-slate-500">v2.0 WebGUI</p>
          </div>
        </div>
        <button
          type="button"
          onClick={() => setModalOpen(true)}
          className="inline-flex items-center gap-1 rounded-md bg-emerald-600 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-emerald-500"
        >
          <Plus className="h-3.5 w-3.5" />
          New
        </button>
      </div>

      <div className="flex-1 overflow-y-auto px-3 py-3">
        <p className="mb-2 px-1 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
          Connections
        </p>

        {connections.length === 0 ? (
          <p className="px-1 text-xs italic text-slate-500">
            No connections yet.
          </p>
        ) : (
          <ul className="space-y-2">
            {connections.map((conn) => {
              const isActive = activeIds.has(conn.id);
              const isSelected = selectedId === conn.id;
              return (
                <li
                  key={conn.id}
                  className={`rounded-lg border p-2.5 transition ${
                    isSelected
                      ? "border-emerald-500/50 bg-slate-800/90"
                      : "border-slate-800 bg-slate-950/50 hover:border-slate-700"
                  }`}
                >
                  <button
                    type="button"
                    onClick={() => onSelect(conn.id)}
                    className="flex w-full items-center justify-between text-left"
                  >
                    <span className="flex items-center gap-2 truncate text-xs font-medium text-slate-100">
                      <span
                        className={`h-2 w-2 shrink-0 rounded-full ${
                          isActive ? "bg-emerald-400" : "bg-slate-600"
                        }`}
                      />
                      <span className="truncate">{conn.name}</span>
                    </span>
                    <span className="ml-2 shrink-0 rounded bg-slate-800 px-1.5 py-0.5 text-[10px] font-medium text-slate-300">
                      {ENGINE_LABELS[conn.engine]}
                    </span>
                  </button>

                  <div className="mt-2 flex items-center gap-1.5">
                    {isActive ? (
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => onDisconnect(conn.id)}
                        className="inline-flex flex-1 items-center justify-center gap-1 rounded bg-slate-800 px-2 py-1 text-[11px] text-slate-200 hover:bg-slate-700 disabled:opacity-50"
                      >
                        <PlugZap className="h-3 w-3 text-amber-400" />
                        Disconnect
                      </button>
                    ) : (
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => onConnect(conn.id)}
                        className="inline-flex flex-1 items-center justify-center gap-1 rounded bg-emerald-600/20 px-2 py-1 text-[11px] text-emerald-300 hover:bg-emerald-600/30 disabled:opacity-50"
                      >
                        <Plug className="h-3 w-3" />
                        Connect
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => onDelete(conn.id)}
                      aria-label={`Delete ${conn.name}`}
                      className="inline-flex items-center justify-center rounded bg-slate-800 p-1 text-slate-400 hover:bg-rose-500/20 hover:text-rose-300 disabled:opacity-50"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        )}

        <div className="mt-5 flex items-center justify-between px-1">
          <p className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
            Schema
          </p>
          {selectedId && activeIds.has(selectedId) && (
            <button
              type="button"
              onClick={onRefreshSchema}
              title="Refresh schema"
              className="rounded p-1 text-slate-400 hover:bg-slate-800 hover:text-slate-100"
            >
              <RefreshCw className="h-3.5 w-3.5" />
            </button>
          )}
        </div>

        <div className="mt-2 space-y-1">
          {!schema ? (
            <p className="px-1 text-xs italic text-slate-500">
              Connect to browse tables.
            </p>
          ) : schema.tables.length === 0 ? (
            <p className="px-1 text-xs italic text-slate-500">
              No tables or collections found.
            </p>
          ) : (
            schema.tables.map((table) => (
              <button
                key={`${table.schema ?? "default"}.${table.name}`}
                type="button"
                onClick={() => onPickTable(table.name)}
                className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-xs text-slate-300 hover:bg-slate-800 hover:text-white"
              >
                <Table2 className="h-3.5 w-3.5 shrink-0 text-sky-400" />
                <span className="truncate">{table.name}</span>
                <span className="ml-auto text-[10px] text-slate-500">
                  {table.columns.length}c
                </span>
              </button>
            ))
          )}
        </div>
      </div>

      {modalOpen && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
          <form
            onSubmit={handleSubmit}
            className="w-full max-w-md rounded-xl border border-slate-700 bg-slate-900 p-5 shadow-2xl"
          >
            <div className="mb-4 flex items-center justify-between">
              <h2 className="text-base font-semibold text-slate-100">
                New Database Connection
              </h2>
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="rounded p-1 text-slate-400 hover:bg-slate-800 hover:text-slate-100"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="space-y-3 text-xs">
              <label className="block">
                <span className="mb-1 block text-slate-400">Name</span>
                <input
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="Local SQLite"
                  className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                />
              </label>

              <label className="block">
                <span className="mb-1 block text-slate-400">Engine</span>
                <select
                  value={engine}
                  onChange={(e) =>
                    handleEngineChange(e.target.value as DatabaseEngine)
                  }
                  className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                >
                  {(Object.keys(ENGINE_LABELS) as DatabaseEngine[]).map(
                    (key) => (
                      <option key={key} value={key}>
                        {ENGINE_LABELS[key]}
                      </option>
                    )
                  )}
                </select>
              </label>

              {engine === "sqlite" ? (
                <label className="block">
                  <span className="mb-1 block text-slate-400">File Path</span>
                  <input
                    value={filePath}
                    onChange={(e) => setFilePath(e.target.value)}
                    placeholder=":memory: or /path/to/app.db"
                    className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                  />
                </label>
              ) : (
                <>
                  <div className="grid grid-cols-3 gap-2">
                    <label className="col-span-2 block">
                      <span className="mb-1 block text-slate-400">Host</span>
                      <input
                        value={host}
                        onChange={(e) => setHost(e.target.value)}
                        className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                      />
                    </label>
                    <label className="block">
                      <span className="mb-1 block text-slate-400">Port</span>
                      <input
                        value={port}
                        onChange={(e) => setPort(e.target.value)}
                        className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                      />
                    </label>
                  </div>

                  <div className="grid grid-cols-2 gap-2">
                    <label className="block">
                      <span className="mb-1 block text-slate-400">
                        Username
                      </span>
                      <input
                        value={username}
                        onChange={(e) => setUsername(e.target.value)}
                        className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                      />
                    </label>
                    <label className="block">
                      <span className="mb-1 block text-slate-400">
                        Password
                      </span>
                      <input
                        type="password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                      />
                    </label>
                  </div>

                  <label className="block">
                    <span className="mb-1 block text-slate-400">Database</span>
                    <input
                      value={database}
                      onChange={(e) => setDatabase(e.target.value)}
                      className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                    />
                  </label>
                </>
              )}

              <label className="block">
                <span className="mb-1 block text-slate-400">
                  URI (optional)
                </span>
                <input
                  value={uri}
                  onChange={(e) => setUri(e.target.value)}
                  placeholder="Overrides host/port/file path"
                  className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-emerald-500"
                />
              </label>
            </div>

            <div className="mt-5 flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="rounded-md bg-slate-800 px-3 py-1.5 text-xs font-medium text-slate-300 hover:bg-slate-700"
              >
                Cancel
              </button>
              <button
                type="submit"
                className="rounded-md bg-emerald-600 px-4 py-1.5 text-xs font-medium text-white hover:bg-emerald-500"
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


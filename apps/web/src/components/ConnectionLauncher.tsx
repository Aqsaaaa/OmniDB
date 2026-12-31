import { useMemo, useState, type FormEvent } from "react";
import {
  Database,
  Hexagon,
  Moon,
  Plug,
  Search,
  Sparkles,
  Sun,
  Trash2,
  X,
} from "lucide-react";
import type {
  ConnectionColor,
  ConnectionConfig,
  CreateConnectionPayload,
  DatabaseEngine,
} from "../types";

export const ENGINE_META: Record<
  DatabaseEngine,
  { label: string; emoji: string; badge: string; hint: string }
> = {
  sqlite: {
    label: "SQLite",
    emoji: "🪶",
    badge:
      "bg-sky-100 text-sky-700 border-sky-200 dark:bg-sky-500/15 dark:text-sky-300 dark:border-sky-500/30",
    hint: "File or :memory:",
  },
  maria_db: {
    label: "MariaDB",
    emoji: "🦭",
    badge:
      "bg-amber-100 text-amber-800 border-amber-200 dark:bg-amber-500/15 dark:text-amber-300 dark:border-amber-500/30",
    hint: "Port 3306",
  },
  my_sql: {
    label: "MySQL",
    emoji: "🐬",
    badge:
      "bg-orange-100 text-orange-700 border-orange-200 dark:bg-orange-500/15 dark:text-orange-300 dark:border-orange-500/30",
    hint: "Port 3306",
  },
  postgres: {
    label: "Postgres",
    emoji: "🐘",
    badge:
      "bg-indigo-100 text-indigo-700 border-indigo-200 dark:bg-indigo-500/15 dark:text-indigo-300 dark:border-indigo-500/30",
    hint: "Port 5432",
  },
  mongo_db: {
    label: "MongoDB",
    emoji: "🍃",
    badge:
      "bg-emerald-100 text-emerald-700 border-emerald-200 dark:bg-emerald-500/15 dark:text-emerald-300 dark:border-emerald-500/30",
    hint: "Port 27017",
  },
};

export const CONN_COLOR_STYLES: Record<
  ConnectionColor,
  { bar: string; dot: string; ring: string; label: string }
> = {
  amber: {
    bar: "bg-amber-500",
    dot: "bg-amber-500",
    ring: "ring-amber-400/60",
    label: "Honey",
  },
  emerald: {
    bar: "bg-emerald-500",
    dot: "bg-emerald-500",
    ring: "ring-emerald-400/60",
    label: "Mint",
  },
  sky: {
    bar: "bg-sky-500",
    dot: "bg-sky-500",
    ring: "ring-sky-400/60",
    label: "Sky",
  },
  indigo: {
    bar: "bg-indigo-500",
    dot: "bg-indigo-500",
    ring: "ring-indigo-400/60",
    label: "Indigo",
  },
  rose: {
    bar: "bg-rose-500",
    dot: "bg-rose-500",
    ring: "ring-rose-400/60",
    label: "Rose",
  },
  violet: {
    bar: "bg-violet-500",
    dot: "bg-violet-500",
    ring: "ring-violet-400/60",
    label: "Violet",
  },
};

const DEFAULT_PORTS: Record<DatabaseEngine, string> = {
  sqlite: "",
  maria_db: "3306",
  my_sql: "3306",
  postgres: "5432",
  mongo_db: "27017",
};

interface ConnectionLauncherProps {
  connections: ConnectionConfig[];
  activeIds: Set<string>;
  connColors: Record<string, ConnectionColor>;
  theme: "light" | "dark";
  busy: boolean;
  error: string | null;
  onDismissError: () => void;
  onToggleTheme: () => void;
  onQuickDemo: () => void;
  onConnect: (id: string) => void;
  onDelete: (id: string) => void;
  onSaveConnection: (
    payload: CreateConnectionPayload,
    color: ConnectionColor,
    connectNow: boolean
  ) => Promise<void>;
  onReturnToWorkspace?: () => void;
}

export function ConnectionLauncher({
  connections,
  activeIds,
  connColors,
  theme,
  busy,
  error,
  onDismissError,
  onToggleTheme,
  onQuickDemo,
  onConnect,
  onDelete,
  onSaveConnection,
  onReturnToWorkspace,
}: ConnectionLauncherProps) {
  const [search, setSearch] = useState("");
  const [name, setName] = useState("");
  const [engine, setEngine] = useState<DatabaseEngine>("sqlite");
  const [host, setHost] = useState("127.0.0.1");
  const [port, setPort] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [database, setDatabase] = useState("");
  const [filePath, setFilePath] = useState(":memory:");
  const [uri, setUri] = useState("");
  const [color, setColor] = useState<ConnectionColor>("amber");

  const filtered = useMemo(() => {
    const needle = search.trim().toLowerCase();
    return connections.filter(
      (c) =>
        !needle ||
        c.name.toLowerCase().includes(needle) ||
        ENGINE_META[c.engine].label.toLowerCase().includes(needle)
    );
  }, [connections, search]);

  const handleEngineChange = (next: DatabaseEngine) => {
    setEngine(next);
    setPort(DEFAULT_PORTS[next]);
  };

  const buildPayload = (): CreateConnectionPayload => ({
    name: name.trim(),
    engine,
    host: host.trim() || undefined,
    port: port.trim() ? Number(port.trim()) : undefined,
    username: username.trim() || undefined,
    password: password || undefined,
    database: database.trim() || undefined,
    file_path: engine === "sqlite" ? filePath.trim() || ":memory:" : undefined,
    uri: uri.trim() || undefined,
  });

  const submitForm = async (connectNow: boolean) => {
    if (!name.trim()) return;
    await onSaveConnection(buildPayload(), color, connectNow);
    setName("");
    setPassword("");
    setUri("");
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    await submitForm(true);
  };

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-zinc-50 text-zinc-800 transition-colors duration-150 dark:bg-zinc-950 dark:text-zinc-100">
      <header className="flex h-12 shrink-0 items-center justify-between border-b border-zinc-200 bg-white px-5 dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-center gap-2.5">
          <div className="relative flex h-7 w-7 items-center justify-center rounded-lg bg-amber-500 text-zinc-950 shadow-xs">
            <Hexagon className="h-5 w-5 fill-amber-400 stroke-zinc-950" />
            <Database className="absolute h-2.5 w-2.5 text-zinc-950" />
          </div>
          <span className="text-sm font-bold tracking-tight text-zinc-900 dark:text-white">
            OmniDB Studio
          </span>
          <span className="rounded bg-amber-100 px-1.5 py-0.5 text-[10px] font-bold text-amber-800 dark:bg-amber-500/20 dark:text-amber-300">
            v2.0
          </span>
        </div>

        <div className="flex items-center gap-2">
          {onReturnToWorkspace && (
            <button
              type="button"
              onClick={onReturnToWorkspace}
              className="rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-xs font-medium text-zinc-700 hover:bg-zinc-100 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-200 dark:hover:bg-zinc-700"
            >
              Back to Workspace
            </button>
          )}
          <button
            type="button"
            onClick={onToggleTheme}
            className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-1.5 text-xs font-semibold text-zinc-700 transition hover:bg-zinc-100 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-200 dark:hover:bg-zinc-700"
          >
            {theme === "light" ? (
              <>
                <Sun className="h-3.5 w-3.5 text-amber-500" />
                Light
              </>
            ) : (
              <>
                <Moon className="h-3.5 w-3.5 text-amber-300" />
                Dark
              </>
            )}
          </button>
        </div>
      </header>

      {error && (
        <div className="flex items-center justify-between border-b border-rose-200 bg-rose-50 px-5 py-2 text-xs text-rose-700 dark:border-rose-800/70 dark:bg-rose-950/60 dark:text-rose-200">
          <span className="truncate font-medium">{error}</span>
          <button
            type="button"
            onClick={onDismissError}
            className="rounded p-0.5 hover:bg-rose-200/60 dark:hover:bg-rose-900"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      )}

      <div className="flex min-h-0 flex-1 overflow-hidden">
        {/* Left column: Saved Connections */}
        <aside className="flex w-80 shrink-0 flex-col border-r border-zinc-200 bg-zinc-100/70 dark:border-zinc-800 dark:bg-zinc-900/70">
          <div className="space-y-3 border-b border-zinc-200 p-4 dark:border-zinc-800">
            <button
              type="button"
              disabled={busy}
              onClick={onQuickDemo}
              className="flex w-full items-center justify-center gap-2 rounded-lg bg-amber-500 px-3 py-2 text-xs font-bold text-zinc-950 shadow-xs transition hover:bg-amber-400 active:scale-[0.99] disabled:opacity-50"
            >
              <Sparkles className="h-4 w-4" />
              Quick Demo SQLite
            </button>

            <div className="relative">
              <Search className="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-zinc-400" />
              <input
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Search saved connections..."
                className="w-full rounded-lg border border-zinc-200 bg-white py-1.5 pl-8 pr-3 text-xs text-zinc-800 outline-none focus:border-amber-500 dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
              />
            </div>
          </div>

          <div className="flex-1 overflow-y-auto p-3">
            <p className="mb-2 px-1 text-[10px] font-bold uppercase tracking-wider text-zinc-500 dark:text-zinc-400">
              Saved Connections ({filtered.length})
            </p>
            {filtered.length === 0 ? (
              <div className="rounded-xl border border-dashed border-zinc-300 p-5 text-center dark:border-zinc-700">
                <p className="text-xs font-medium text-zinc-600 dark:text-zinc-300">
                  No saved connections yet
                </p>
                <p className="mt-1 text-[11px] text-zinc-400">
                  Create one on the right or try Demo SQLite.
                </p>
              </div>
            ) : (
              <ul className="space-y-2">
                {filtered.map((conn) => {
                  const meta = ENGINE_META[conn.engine];
                  const cColor = connColors[conn.id] ?? "amber";
                  const style = CONN_COLOR_STYLES[cColor];
                  const isActive = activeIds.has(conn.id);
                  return (
                    <li
                      key={conn.id}
                      className="group relative flex overflow-hidden rounded-lg border border-zinc-200 bg-white shadow-2xs transition hover:border-amber-400 dark:border-zinc-800 dark:bg-zinc-900 dark:hover:border-amber-500/70"
                    >
                      <div className={`w-1.5 shrink-0 ${style.bar}`} />
                      <div className="flex min-w-0 flex-1 items-center justify-between gap-2 px-3 py-2.5">
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => onConnect(conn.id)}
                          className="min-w-0 flex-1 text-left"
                        >
                          <div className="flex items-center gap-1.5">
                            <span className="truncate text-xs font-semibold text-zinc-800 group-hover:text-amber-600 dark:text-zinc-100 dark:group-hover:text-amber-400">
                              {conn.name}
                            </span>
                            {isActive && (
                              <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-500" />
                            )}
                          </div>
                          <div className="mt-1 flex items-center gap-1.5">
                            <span
                              className={`inline-flex items-center gap-1 rounded border px-1.5 py-0.5 text-[10px] font-semibold ${meta.badge}`}
                            >
                              {meta.emoji} {meta.label}
                            </span>
                            <span className="truncate text-[10px] text-zinc-400">
                              {conn.file_path ?? conn.host ?? conn.uri ?? "local"}
                            </span>
                          </div>
                        </button>
                        <button
                          type="button"
                          onClick={() => onDelete(conn.id)}
                          aria-label={`Delete ${conn.name}`}
                          className="rounded p-1 text-zinc-400 opacity-0 transition hover:bg-rose-50 hover:text-rose-600 group-hover:opacity-100 dark:hover:bg-rose-500/20 dark:hover:text-rose-300"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        </aside>

        {/* Right column: Inline New Connection Studio Form */}
        <main className="flex flex-1 items-start justify-center overflow-y-auto p-6 lg:p-10">
          <form
            onSubmit={handleSubmit}
            className="w-full max-w-2xl rounded-2xl border border-zinc-200 bg-white p-6 shadow-sm dark:border-zinc-800 dark:bg-zinc-900"
          >
            <div className="flex items-start justify-between border-b border-zinc-100 pb-4 dark:border-zinc-800">
              <div>
                <h1 className="text-xl font-extrabold tracking-tight text-zinc-900 dark:text-white">
                  New Connection
                </h1>
                <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
                  Connect to SQLite, MariaDB, MySQL, PostgreSQL, or MongoDB.
                  Credentials are stored securely via OS Keychain.
                </p>
              </div>
              <div className="flex items-center gap-1.5 pt-1">
                {(Object.keys(CONN_COLOR_STYLES) as ConnectionColor[]).map(
                  (key) => {
                    const st = CONN_COLOR_STYLES[key];
                    const selected = color === key;
                    return (
                      <button
                        key={key}
                        type="button"
                        onClick={() => setColor(key)}
                        title={`${st.label} tag`}
                        className={`h-4 w-4 rounded-full transition ${st.dot} ${
                          selected
                            ? `scale-110 ring-2 ring-offset-2 dark:ring-offset-zinc-900 ${st.ring}`
                            : "opacity-55 hover:opacity-100"
                        }`}
                      />
                    );
                  }
                )}
              </div>
            </div>

            <div className="mt-5 space-y-4 text-xs">
              <div>
                <span className="mb-2 block font-semibold text-zinc-600 dark:text-zinc-300">
                  Connection Type
                </span>
                <div className="grid grid-cols-2 gap-2 sm:grid-cols-5">
                  {(Object.keys(ENGINE_META) as DatabaseEngine[]).map((key) => {
                    const meta = ENGINE_META[key];
                    const selected = engine === key;
                    return (
                      <button
                        key={key}
                        type="button"
                        onClick={() => handleEngineChange(key)}
                        className={`flex flex-col items-center rounded-xl border px-2 py-3 text-center transition ${
                          selected
                            ? "border-amber-500 bg-amber-50 text-amber-900 ring-2 ring-amber-200 dark:border-amber-400 dark:bg-amber-500/15 dark:text-amber-100 dark:ring-amber-500/25"
                            : "border-zinc-200 bg-zinc-50 text-zinc-600 hover:border-zinc-300 hover:bg-white dark:border-zinc-700 dark:bg-zinc-950/60 dark:text-zinc-300 dark:hover:border-zinc-600"
                        }`}
                      >
                        <span className="text-lg">{meta.emoji}</span>
                        <span className="mt-1 font-bold">{meta.label}</span>
                        <span className="text-[10px] opacity-70">
                          {meta.hint}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <label className="block">
                <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                  Connection Name
                </span>
                <input
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="e.g. Local Dev Database"
                  className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                />
              </label>

              {engine === "sqlite" ? (
                <label className="block">
                  <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                    Database File Path
                  </span>
                  <input
                    value={filePath}
                    onChange={(e) => setFilePath(e.target.value)}
                    placeholder=":memory: or /path/to/database.sqlite"
                    className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 font-mono text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                  />
                </label>
              ) : (
                <>
                  <div className="grid grid-cols-3 gap-3">
                    <label className="col-span-2 block">
                      <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                        Host
                      </span>
                      <input
                        value={host}
                        onChange={(e) => setHost(e.target.value)}
                        className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                      />
                    </label>
                    <label className="block">
                      <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                        Port
                      </span>
                      <input
                        value={port}
                        onChange={(e) => setPort(e.target.value)}
                        className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                      />
                    </label>
                  </div>

                  <div className="grid grid-cols-2 gap-3">
                    <label className="block">
                      <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                        Username
                      </span>
                      <input
                        value={username}
                        onChange={(e) => setUsername(e.target.value)}
                        className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                      />
                    </label>
                    <label className="block">
                      <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                        Password
                      </span>
                      <input
                        type="password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                      />
                    </label>
                  </div>

                  <label className="block">
                    <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                      Default Database
                    </span>
                    <input
                      value={database}
                      onChange={(e) => setDatabase(e.target.value)}
                      className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                    />
                  </label>
                </>
              )}

              <label className="block">
                <span className="mb-1 block font-semibold text-zinc-600 dark:text-zinc-300">
                  Connection URI (optional)
                </span>
                <input
                  value={uri}
                  onChange={(e) => setUri(e.target.value)}
                  placeholder="Overrides host, port, and file path"
                  className="w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 font-mono text-zinc-900 outline-none focus:border-amber-500 focus:bg-white dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100"
                />
              </label>
            </div>

            <div className="mt-6 flex items-center justify-end gap-2.5 border-t border-zinc-100 pt-4 dark:border-zinc-800">
              <button
                type="button"
                disabled={busy || !name.trim()}
                onClick={() => submitForm(false)}
                className="rounded-lg border border-zinc-200 bg-white px-4 py-2 text-xs font-semibold text-zinc-700 transition hover:bg-zinc-100 disabled:opacity-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-200 dark:hover:bg-zinc-700"
              >
                Save Only
              </button>
              <button
                type="submit"
                disabled={busy || !name.trim()}
                className="inline-flex items-center gap-1.5 rounded-lg bg-amber-500 px-5 py-2 text-xs font-bold text-zinc-950 shadow-xs transition hover:bg-amber-400 active:scale-[0.99] disabled:opacity-50"
              >
                <Plug className="h-3.5 w-3.5" />
                Save & Connect
              </button>
            </div>
          </form>
        </main>
      </div>
    </div>
  );
}

import { useState, type FormEvent } from "react";
import { KeyRound, Play, ShieldCheck, X } from "lucide-react";
import type { Dictionary } from "../i18n";
import { api } from "../services/api";
import type {
  CreateConnectionPayload,
  DatabaseEngine,
  StartedLocalEngine,
} from "../types";

interface ConnectionModalProps {
  open: boolean;
  t: Dictionary;
  onClose: () => void;
  onSave: (payload: CreateConnectionPayload, connectNow: boolean) => Promise<void>;
  onAutoStarted: (started: StartedLocalEngine) => Promise<void>;
}

const DRIVERS: { id: DatabaseEngine; label: string; port: string }[] = [
  { id: "postgres", label: "PostgreSQL", port: "5432" },
  { id: "maria_db", label: "MariaDB", port: "3306" },
  { id: "mongo_db", label: "MongoDB", port: "27017" },
  { id: "sqlite", label: "SQLite", port: "" },
];

export function ConnectionModal({
  open,
  t,
  onClose,
  onSave,
  onAutoStarted,
}: ConnectionModalProps) {
  const [engine, setEngine] = useState<DatabaseEngine>("postgres");
  const [name, setName] = useState("");
  const [host, setHost] = useState("127.0.0.1");
  const [port, setPort] = useState("5432");
  const [username, setUsername] = useState("postgres");
  const [password, setPassword] = useState("");
  const [database, setDatabase] = useState("");
  const [filePath, setFilePath] = useState(":memory:");
  const [uri, setUri] = useState("");
  const [testing, setTesting] = useState(false);
  const [startingLocal, setStartingLocal] = useState(false);
  const [status, setStatus] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  if (!open) return null;

  const pickEngine = (next: DatabaseEngine, defaultPort: string) => {
    setEngine(next);
    setPort(defaultPort);
    setUsername((prev) => {
      if (prev === "" || prev === "postgres" || prev === "root" || prev === "omnidb_admin") {
        if (next === "postgres") return "postgres";
        if (next === "maria_db" || next === "my_sql") return "root";
        return "";
      }
      return prev;
    });
    setError(null);
    setStatus(null);
  };

  const buildPayload = (): CreateConnectionPayload => ({
    name: name.trim() || `${engine}_local`,
    engine,
    host: engine === "sqlite" ? undefined : host.trim() || undefined,
    port: engine === "sqlite" ? undefined : port.trim() ? Number(port.trim()) : undefined,
    username: engine === "sqlite" ? undefined : username.trim() || undefined,
    password: engine === "sqlite" ? undefined : password || undefined,
    database: engine === "sqlite" ? undefined : database.trim() || undefined,
    file_path: engine === "sqlite" ? filePath.trim() || ":memory:" : undefined,
    uri: uri.trim() || undefined,
  });

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);
    setStatus(null);
    try {
      await onSave(buildPayload(), true);
      setName("");
      setPassword("");
      setUri("");
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setError(null);
    setStatus(null);
    try {
      await api.testConnection(buildPayload());
      setStatus(t.connModal.testOk);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setTesting(false);
    }
  };

  const trimmedHost = host.trim().toLowerCase();
  const trimmedUri = uri.trim().toLowerCase();
  const isLocalHost =
    trimmedHost === "" ||
    trimmedHost === "127.0.0.1" ||
    trimmedHost === "localhost" ||
    trimmedUri.includes("127.0.0.1") ||
    trimmedUri.includes("localhost");
  const showAutoStart =
    engine !== "sqlite" &&
    isLocalHost &&
    error !== null &&
    error.toLowerCase().includes("connection refused");

  const activeDriverLabel =
    DRIVERS.find((d) => d.id === engine)?.label ?? engine;

  const handleAutoStart = async () => {
    setStartingLocal(true);
    setError(null);
    try {
      const targetPort = port.trim() ? Number(port.trim()) : undefined;
      const started = await api.startLocalEngine(engine, targetPort, true);
      await onAutoStarted(started);
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setStartingLocal(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-5 backdrop-blur-[1px]">
      <div
        role="dialog"
        aria-modal="true"
        className="w-full max-w-xl overflow-hidden rounded-xl border border-omni-outline-variant bg-omni-surface-lowest shadow-xl"
      >
        <header className="flex items-center justify-between gap-3 border-b border-omni-outline-variant bg-omni-surface-low px-6 py-4">
          <div className="flex items-center gap-3">
            <span className="flex h-9 w-9 items-center justify-center rounded-md bg-omni-primary text-omni-on-primary">
              <KeyRound className="h-[18px] w-[18px]" />
            </span>
            <div>
              <h2 className="font-headline text-lg font-semibold text-omni-on-surface">
                {t.connModal.title}
              </h2>
              <p className="text-xs text-omni-on-surface-variant">
                {t.connModal.subtitle}
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label={t.connModal.cancel}
            className="flex h-8 w-8 items-center justify-center rounded-md text-omni-on-surface-variant hover:bg-omni-surface-container"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <form onSubmit={handleSubmit} className="flex flex-col gap-4 p-6">
          <div className="flex flex-col gap-1.5">
            <span className="text-xs font-medium text-omni-on-surface">
              {t.connModal.chooseDriver}
            </span>
            <div className="grid grid-cols-4 gap-2">
              {DRIVERS.map((drv) => {
                const active = engine === drv.id;
                return (
                  <button
                    key={drv.id}
                    type="button"
                    onClick={() => pickEngine(drv.id, drv.port)}
                    className={`rounded-md border px-2 py-2 text-xs font-semibold transition-colors ${
                      active
                        ? "border-omni-primary bg-omni-primary text-omni-on-primary"
                        : "border-omni-outline-variant bg-omni-surface-low text-omni-on-surface hover:bg-omni-surface-container"
                    }`}
                  >
                    {drv.label}
                  </button>
                );
              })}
            </div>
          </div>

          <label className="flex flex-col gap-1">
            <span className="text-xs font-medium text-omni-on-surface">
              {t.connModal.nameLabel}
            </span>
            <input
              required
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="staging_ap_southeast"
              className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
            />
          </label>

          {engine === "sqlite" ? (
            <label className="flex flex-col gap-1">
              <span className="text-xs font-medium text-omni-on-surface">
                {t.connModal.filePathLabel}
              </span>
              <input
                type="text"
                value={filePath}
                onChange={(e) => setFilePath(e.target.value)}
                placeholder=":memory: / ./omnidb.db"
                className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
              />
            </label>
          ) : (
            <>
              <div className="grid grid-cols-3 gap-3">
                <label className="col-span-2 flex flex-col gap-1">
                  <span className="text-xs font-medium text-omni-on-surface">
                    {t.connModal.hostLabel}
                  </span>
                  <input
                    type="text"
                    value={host}
                    onChange={(e) => setHost(e.target.value)}
                    className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                  />
                </label>
                <label className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-omni-on-surface">
                    {t.connModal.portLabel}
                  </span>
                  <input
                    type="text"
                    value={port}
                    onChange={(e) => setPort(e.target.value)}
                    className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs tabular-nums text-omni-on-surface outline-none focus:border-omni-primary"
                  />
                </label>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <label className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-omni-on-surface">
                    {t.connModal.userLabel}
                  </span>
                  <input
                    type="text"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                  />
                </label>
                <label className="flex flex-col gap-1">
                  <span className="text-xs font-medium text-omni-on-surface">
                    {t.connModal.passLabel}
                  </span>
                  <input
                    type="password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    placeholder="••••••••••••"
                    className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                  />
                </label>
              </div>

              <label className="flex flex-col gap-1">
                <span className="text-xs font-medium text-omni-on-surface">
                  {t.connModal.dbLabel}
                </span>
                <input
                  type="text"
                  value={database}
                  onChange={(e) => setDatabase(e.target.value)}
                  className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
                />
              </label>
            </>
          )}

          <label className="flex flex-col gap-1">
            <span className="text-xs font-medium text-omni-on-surface">
              {t.connModal.uriLabel}
            </span>
            <input
              type="text"
              value={uri}
              onChange={(e) => setUri(e.target.value)}
              placeholder="postgres://user:pass@host:5432/db"
              className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-2 font-mono text-xs text-omni-on-surface outline-none focus:border-omni-primary"
            />
          </label>

          <div className="flex items-center gap-2 rounded-md bg-omni-success-container px-3 py-2 text-omni-on-success-container">
            <ShieldCheck className="h-4 w-4 shrink-0" />
            <span className="text-xs">{t.connModal.securityNotice}</span>
          </div>

          {status && (
            <div className="rounded-md bg-omni-success-container px-3 py-2 text-xs font-semibold text-omni-on-success-container">
              {status}
            </div>
          )}
          {error && (
            <div className="flex flex-col gap-2 rounded-md bg-omni-error-container px-3 py-2 text-xs font-medium text-omni-on-error-container">
              <span className="whitespace-pre-wrap">{error}</span>
              {showAutoStart && (
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-omni-error/20 pt-2">
                  <span>{t.connModal.autoStartPrompt(activeDriverLabel)}</span>
                  <button
                    type="button"
                    disabled={startingLocal}
                    onClick={handleAutoStart}
                    className="inline-flex items-center gap-1.5 rounded-md bg-omni-primary px-3 py-1.5 text-xs font-semibold text-omni-on-primary hover:bg-omni-primary-hover disabled:opacity-50"
                  >
                    <Play className="h-3 w-3 fill-current" />
                    {startingLocal
                      ? t.connModal.startingBtn
                      : t.connModal.autoStartBtn(activeDriverLabel)}
                  </button>
                </div>
              )}
            </div>
          )}

          <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-omni-outline-variant pt-4">
            <button
              type="button"
              disabled={testing}
              onClick={handleTest}
              className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-container disabled:opacity-50"
            >
              {testing ? t.connModal.testingBtn : t.connModal.testBtn}
            </button>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={onClose}
                className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-container"
              >
                {t.connModal.cancel}
              </button>
              <button
                type="submit"
                className="rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
              >
                {t.connModal.saveKeychain}
              </button>
            </div>
          </footer>
        </form>
      </div>
    </div>
  );
}


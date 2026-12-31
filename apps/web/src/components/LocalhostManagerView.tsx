import { useCallback, useEffect, useState } from "react";
import { Download, Play, RefreshCw, Square, Terminal } from "lucide-react";
import type { Dictionary } from "../i18n";
import { api } from "../services/api";
import type { DatabaseEngine, LocalEngineSummary, StartedLocalEngine } from "../types";

interface LocalhostManagerViewProps {
  t: Dictionary;
  onOpenConnModal: () => void;
  onEngineConnected: (started: StartedLocalEngine) => Promise<void>;
}

export function LocalhostManagerView({
  t,
  onOpenConnModal,
  onEngineConnected,
}: LocalhostManagerViewProps) {
  const [engines, setEngines] = useState<LocalEngineSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [busyEngine, setBusyEngine] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadEngines = useCallback(async () => {
    setLoading(true);
    try {
      const list = await api.listLocalEngines();
      setEngines(list);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadEngines();
  }, [loadEngines]);

  const handleStart = async (engine: DatabaseEngine, serviceId: string) => {
    setBusyEngine(serviceId);
    setError(null);
    setNotice(null);
    try {
      const started = await api.startLocalEngine(engine, undefined, true);
      await loadEngines();
      if (started.connected) {
        setNotice(
          `${started.connection.name} :${started.service.port} connected!`
        );
        await onEngineConnected(started);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusyEngine(null);
    }
  };

  const handleStop = async (serviceId: string) => {
    setBusyEngine(serviceId);
    setError(null);
    setNotice(null);
    try {
      await api.stopService(serviceId);
      await loadEngines();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusyEngine(null);
    }
  };

  return (
    <div className="flex flex-col gap-6 p-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="font-headline text-lg font-semibold text-omni-on-surface">
            {t.localhost.heading}
          </h2>
          <p className="text-[13px] text-omni-on-surface-variant">
            {t.localhost.subtitle}
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={loading}
            onClick={loadEngines}
            className="inline-flex items-center gap-1.5 rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low disabled:opacity-50"
          >
            <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
            {t.localhost.scanPorts}
          </button>
          <button
            type="button"
            onClick={onOpenConnModal}
            className="inline-flex items-center gap-2 rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
          >
            <Download className="h-4 w-4" />
            <span>{t.localhost.downloadNew}</span>
          </button>
        </div>
      </div>

      {notice && (
        <div className="rounded-md bg-omni-success-container px-4 py-2 text-xs font-semibold text-omni-on-success-container">
          {notice}
        </div>
      )}
      {error && (
        <div className="whitespace-pre-wrap rounded-md bg-omni-error-container px-4 py-2 font-mono text-xs text-omni-on-error-container">
          {error}
        </div>
      )}

      {/* Live Engine Cards Grid */}
      <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        {engines.map((eng) => {
          const isBusy = busyEngine === eng.service_id;
          const isSqlite = eng.engine === "sqlite";
          let badgeClass = "bg-omni-surface-container text-omni-on-surface-variant";
          let badgeLabel = t.localhost.sleeping;

          if (!eng.installed) {
            badgeClass = "bg-omni-error-container text-omni-on-error-container";
            badgeLabel = t.localhost.notInstalled;
          } else if (eng.running) {
            badgeClass = "bg-omni-success-container text-omni-on-success-container";
            badgeLabel = t.localhost.active;
          } else if (isSqlite) {
            badgeClass = "bg-omni-success-container text-omni-on-success-container";
            badgeLabel = t.localhost.ready;
          } else if (!eng.port_available) {
            badgeClass = "bg-omni-warning-container text-omni-on-warning-container";
            badgeLabel = t.localhost.portBusy;
          }

          return (
            <article
              key={eng.service_id}
              className="flex h-full flex-col justify-between gap-4 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4"
            >
              <div className="flex flex-col gap-2">
                <header className="flex items-start justify-between gap-2">
                  <div>
                    <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
                      {eng.display_name}
                    </h3>
                    <p className="font-mono text-xs tabular-nums text-omni-on-surface-variant">
                      {isSqlite
                        ? "Embedded • Zero-Port"
                        : eng.running
                        ? `127.0.0.1:${eng.running_port ?? eng.default_port} • PID ${eng.pid ?? "-"}`
                        : `127.0.0.1:${eng.default_port} • ${
                            eng.port_available
                              ? t.localhost.freePort
                              : t.localhost.portBusy
                          }`}
                    </p>
                  </div>
                  <span className={`rounded-sm px-2 py-0.5 text-xs font-semibold ${badgeClass}`}>
                    {badgeLabel}
                  </span>
                </header>
                <p className="truncate font-mono text-[11px] text-omni-on-surface-variant">
                  {isSqlite
                    ? t.localhost.embeddedDesc
                    : eng.binary_path ?? t.localhost.notInstalled}
                </p>
              </div>

              <footer className="flex items-center justify-end gap-2 border-t border-omni-outline-variant pt-3">
                {eng.running && !isSqlite ? (
                  <>
                    <button
                      type="button"
                      disabled={isBusy}
                      onClick={() => handleStart(eng.engine, eng.service_id)}
                      className="inline-flex items-center gap-1 rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-1 text-xs font-medium text-omni-on-surface hover:bg-omni-surface-low"
                    >
                      <Terminal className="h-3.5 w-3.5" />
                      {t.localhost.openInQuery}
                    </button>
                    <button
                      type="button"
                      disabled={isBusy}
                      onClick={() => handleStop(eng.service_id)}
                      className="inline-flex items-center gap-1 rounded-md bg-omni-error px-3 py-1 text-xs font-medium text-white hover:opacity-90 disabled:opacity-50"
                    >
                      <Square className="h-3 w-3 fill-current" />
                      {t.localhost.stop}
                    </button>
                  </>
                ) : (
                  <button
                    type="button"
                    disabled={isBusy || !eng.installed}
                    onClick={() => handleStart(eng.engine, eng.service_id)}
                    className="inline-flex items-center gap-1.5 rounded-md bg-omni-primary px-3 py-1.5 text-xs font-semibold text-omni-on-primary hover:bg-omni-primary-hover disabled:opacity-50"
                  >
                    <Play className="h-3.5 w-3.5 fill-current" />
                    {isBusy
                      ? t.localhost.startingEngine
                      : isSqlite
                      ? t.localhost.openDbFile
                      : t.localhost.startAndConnect}
                  </button>
                )}
              </footer>
            </article>
          );
        })}
      </section>
    </div>
  );
}

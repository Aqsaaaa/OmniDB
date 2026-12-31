import { useEffect, useState } from "react";
import { Download } from "lucide-react";
import type { Dictionary } from "../i18n";
import { api } from "../services/api";
import type { ManagedServiceInfo } from "../types";

interface LocalhostManagerViewProps {
  t: Dictionary;
  onOpenConnModal: () => void;
}

interface EngineCardState {
  id: string;
  name: string;
  port: number;
  altPort?: number;
  pid?: number;
  status: "active" | "sleep" | "conflict" | "ready";
  desc: string;
}

export function LocalhostManagerView({ t, onOpenConnModal }: LocalhostManagerViewProps) {
  const [liveServices, setLiveServices] = useState<ManagedServiceInfo[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [downloadingPg, setDownloadingPg] = useState(false);
  const [pgInstalled, setPgInstalled] = useState(false);
  const [engines, setEngines] = useState<EngineCardState[]>([
    {
      id: "pg",
      name: "PostgreSQL 16.4",
      port: 5432,
      pid: 18420,
      status: "active",
      desc: "kargo-billing/.env • RAM 48.2 MB",
    },
    {
      id: "maria",
      name: "MariaDB 11.4 LTS",
      port: 3306,
      status: "sleep",
      desc: "Binary 142 MB • MariaDB → PostgreSQL",
    },
    {
      id: "mongo",
      name: "MongoDB 7.0.12",
      port: 27017,
      altPort: 27018,
      pid: 9104,
      status: "conflict",
      desc: "TcpListener: 27017 busy (PID 9104)",
    },
    {
      id: "sqlite",
      name: "SQLite 3.45.3",
      port: 0,
      status: "ready",
      desc: "Embedded • Zero-Port",
    },
  ]);

  useEffect(() => {
    api
      .listServices()
      .then(setLiveServices)
      .catch(() => setLiveServices([]));
  }, []);

  const updateEngine = (id: string, patch: Partial<EngineCardState>) => {
    setEngines((prev) => prev.map((e) => (e.id === id ? { ...e, ...patch } : e)));
  };

  const handleDownloadPg = () => {
    setDownloadingPg(true);
    window.setTimeout(() => {
      setDownloadingPg(false);
      setPgInstalled(true);
    }, 900);
  };

  const handleStopLive = async (id: string) => {
    try {
      await api.stopService(id);
      const next = await api.listServices();
      setLiveServices(next);
    } catch {
      // ignore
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
            onClick={() => setNotice(t.localhost.portsScannedMsg)}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.localhost.scanPorts}
          </button>
          <button
            type="button"
            onClick={handleDownloadPg}
            className="inline-flex items-center gap-2 rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
          >
            <Download className="h-4 w-4" />
            <span>{t.localhost.downloadNew}</span>
          </button>
        </div>
      </div>

      {notice && (
        <div className="rounded-md bg-omni-warning-container px-4 py-2 text-xs font-medium text-omni-on-warning-container">
          {notice}
        </div>
      )}

      {/* Engine Cards Grid */}
      <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        {engines.map((eng) => {
          const badgeClass =
            eng.status === "active" || eng.status === "ready"
              ? "bg-omni-success-container text-omni-on-success-container"
              : eng.status === "conflict"
              ? "bg-omni-warning-container text-omni-on-warning-container"
              : "bg-omni-surface-container text-omni-on-surface-variant";
          const badgeLabel =
            eng.status === "active"
              ? t.localhost.active
              : eng.status === "conflict"
              ? t.localhost.portConflict
              : eng.status === "ready"
              ? t.localhost.ready
              : t.localhost.sleeping;

          return (
            <article
              key={eng.id}
              className="flex h-full flex-col justify-between gap-4 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-4"
            >
              <div className="flex flex-col gap-2">
                <header className="flex items-start justify-between gap-2">
                  <div>
                    <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
                      {eng.name}
                    </h3>
                    <p className="font-mono text-xs tabular-nums text-omni-on-surface-variant">
                      {eng.port === 0
                        ? "Embedded • Zero-Port"
                        : `127.0.0.1:${eng.port} • ${
                            eng.pid
                              ? `PID ${eng.pid}`
                              : t.localhost.freePort
                          }`}
                    </p>
                  </div>
                  <span className={`rounded-sm px-2 py-0.5 text-xs font-semibold ${badgeClass}`}>
                    {badgeLabel}
                  </span>
                </header>
                <p className="text-[13px] text-omni-on-surface-variant">
                  {eng.id === "sqlite" ? t.localhost.embeddedDesc : eng.desc}
                </p>
              </div>

              <footer className="flex items-center justify-end gap-2 border-t border-omni-outline-variant pt-3">
                {eng.status === "active" && (
                  <>
                    <button
                      type="button"
                      onClick={() => updateEngine(eng.id, { pid: Math.floor(15000 + Math.random() * 4000) })}
                      className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-1 text-xs font-medium text-omni-on-surface hover:bg-omni-surface-low"
                    >
                      {t.localhost.restart}
                    </button>
                    <button
                      type="button"
                      onClick={() => updateEngine(eng.id, { status: "sleep", pid: undefined })}
                      className="rounded-md bg-omni-error px-3 py-1 text-xs font-medium text-white hover:opacity-90"
                    >
                      {t.localhost.stop}
                    </button>
                  </>
                )}
                {eng.status === "sleep" && (
                  <button
                    type="button"
                    onClick={() => updateEngine(eng.id, { status: "active", pid: Math.floor(15000 + Math.random() * 4000) })}
                    className="rounded-md bg-omni-primary px-3 py-1 text-xs font-medium text-omni-on-primary hover:bg-omni-primary-hover"
                  >
                    {t.localhost.start}
                  </button>
                )}
                {eng.status === "conflict" && eng.altPort && (
                  <button
                    type="button"
                    onClick={() =>
                      updateEngine(eng.id, {
                        port: eng.altPort,
                        status: "active",
                        pid: 19244,
                        desc: `Moved to port ${eng.altPort}`,
                      })
                    }
                    className="rounded-md bg-omni-primary px-3 py-1 text-xs font-medium text-omni-on-primary hover:bg-omni-primary-hover"
                  >
                    {t.localhost.useAltPort(eng.altPort)}
                  </button>
                )}
                {eng.status === "ready" && (
                  <button
                    type="button"
                    onClick={onOpenConnModal}
                    className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-1 text-xs font-medium text-omni-on-surface hover:bg-omni-surface-low"
                  >
                    {t.localhost.openDbFile}
                  </button>
                )}
              </footer>
            </article>
          );
        })}
      </section>

      {/* Live backend ProcessManager table */}
      {liveServices.length > 0 && (
        <section className="flex flex-col gap-2">
          <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
            {t.localhost.liveServices}
          </h3>
          <div className="overflow-x-auto rounded-lg border border-omni-outline-variant bg-omni-surface-lowest">
            <table className="w-full border-collapse text-left text-xs">
              <thead className="border-b border-omni-outline-variant bg-omni-surface-low font-mono text-omni-on-surface-variant">
                <tr>
                  <th className="px-4 py-2">ID</th>
                  <th className="px-4 py-2">{t.localhost.colEngine}</th>
                  <th className="px-4 py-2">Port / PID</th>
                  <th className="px-4 py-2 text-right">{t.localhost.colAction}</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-omni-outline-variant font-mono">
                {liveServices.map((svc) => (
                  <tr key={svc.id}>
                    <td className="px-4 py-2">{svc.id}</td>
                    <td className="px-4 py-2">{svc.engine}</td>
                    <td className="px-4 py-2 tabular-nums">
                      :{svc.port} / {svc.pid ?? "-"}
                    </td>
                    <td className="px-4 py-2 text-right">
                      <button
                        type="button"
                        onClick={() => handleStopLive(svc.id)}
                        className="rounded-sm bg-omni-error px-2.5 py-1 font-body text-xs text-white"
                      >
                        {t.localhost.stop}
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}

      {/* On-Demand Binary Downloader Catalog */}
      <section className="flex flex-col gap-2">
        <h3 className="font-headline text-[15px] font-semibold text-omni-on-surface">
          {t.localhost.catalogTitle}
        </h3>
        <div className="overflow-x-auto rounded-lg border border-omni-outline-variant bg-omni-surface-lowest">
          <table className="w-full border-collapse text-left">
            <thead className="border-b border-omni-outline-variant bg-omni-surface-low">
              <tr>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.localhost.colEngine}
                </th>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.localhost.colVersion}
                </th>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.localhost.colSize}
                </th>
                <th className="px-4 py-2 font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.localhost.colStatus}
                </th>
                <th className="px-4 py-2 text-right font-mono text-xs font-medium text-omni-on-surface-variant">
                  {t.localhost.colAction}
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-omni-outline-variant">
              <tr>
                <td className="px-4 py-2.5 text-[13px]">PostgreSQL</td>
                <td className="px-4 py-2.5 font-mono text-xs tabular-nums">17.1</td>
                <td className="px-4 py-2.5 font-mono text-xs tabular-nums">164 MB</td>
                <td
                  className={`px-4 py-2.5 text-xs ${
                    pgInstalled ? "text-omni-success" : "text-omni-on-surface-variant"
                  }`}
                >
                  {pgInstalled ? t.localhost.installedValid : t.localhost.availableDownload}
                </td>
                <td className="px-4 py-2.5 text-right">
                  {pgInstalled ? (
                    <span className="font-mono text-xs text-omni-on-surface-variant">
                      ~/.omnidb/bin
                    </span>
                  ) : (
                    <button
                      type="button"
                      disabled={downloadingPg}
                      onClick={handleDownloadPg}
                      className="rounded-sm bg-omni-primary px-3 py-1 text-xs font-medium text-omni-on-primary hover:bg-omni-primary-hover disabled:opacity-50"
                    >
                      {downloadingPg ? t.localhost.downloading : t.localhost.download}
                    </button>
                  )}
                </td>
              </tr>
              <tr>
                <td className="px-4 py-2.5 text-[13px]">MariaDB LTS</td>
                <td className="px-4 py-2.5 font-mono text-xs tabular-nums">11.4.3</td>
                <td className="px-4 py-2.5 font-mono text-xs tabular-nums">142 MB</td>
                <td className="px-4 py-2.5 text-xs text-omni-success">
                  {t.localhost.installedValid}
                </td>
                <td className="px-4 py-2.5 text-right font-mono text-xs text-omni-on-surface-variant">
                  ~/.omnidb/bin
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}


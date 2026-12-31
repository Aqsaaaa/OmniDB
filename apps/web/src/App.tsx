import { useCallback, useEffect, useState } from "react";
import { Globe, Moon, Sparkles, Sun } from "lucide-react";
import { ConnectionModal } from "./components/ConnectionModal";
import { DestructiveQueryModal } from "./components/DestructiveQueryModal";
import { ErdSqlMakerView } from "./components/ErdSqlMakerView";
import { LocalhostManagerView } from "./components/LocalhostManagerView";
import { MigratorDiffView } from "./components/MigratorDiffView";
import { QueryWorkspaceView } from "./components/QueryWorkspaceView";
import { Sidebar } from "./components/Sidebar";
import { TRANSLATIONS, loadLocale, saveLocale, type Locale } from "./i18n";
import { api } from "./services/api";
import type {
  ActiveSection,
  ConnectionConfig,
  CreateConnectionPayload,
  ProjectEnvConfig,
  QueryResult,
  SchemaInfo,
  SnapshotMetadata,
  StartedLocalEngine,
} from "./types";
import { detectDestructiveSql, type DestructiveReason } from "./utils/pii";

type ThemeMode = "light" | "dark";

const THEME_KEY = "omnidb-theme";

export default function App() {
  const [locale, setLocale] = useState<Locale>(loadLocale);
  const [theme, setTheme] = useState<ThemeMode>(() => {
    try {
      const saved = window.localStorage.getItem(THEME_KEY);
      if (saved === "light" || saved === "dark") return saved;
    } catch {
      // ignore
    }
    return "light";
  });

  const t = TRANSLATIONS[locale];

  const [activeSection, setActiveSection] = useState<ActiveSection>("query");
  const [migratorTab, setMigratorTab] = useState<"export" | "diff">("export");
  const [connections, setConnections] = useState<ConnectionConfig[]>([]);
  const [activeIds, setActiveIds] = useState<Set<string>>(new Set());
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [selectedTable, setSelectedTable] = useState<string | null>(null);
  const [schema, setSchema] = useState<SchemaInfo | null>(null);
  const [query, setQuery] = useState(
    "SELECT id, full_name, email, phone, event_type, total_idr\nFROM orders\nLIMIT 25;"
  );
  const [result, setResult] = useState<QueryResult | null>(null);
  const [piiBlur, setPiiBlur] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [connModalOpen, setConnModalOpen] = useState(false);
  const [projects, setProjects] = useState<ProjectEnvConfig[]>([]);
  const [projectBusy, setProjectBusy] = useState(false);
  const [projectError, setProjectError] = useState<string | null>(null);
  const [snapshots, setSnapshots] = useState<SnapshotMetadata[]>([]);
  const [pendingDestructive, setPendingDestructive] = useState<{
    sql: string;
    reason: DestructiveReason;
  } | null>(null);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", theme === "dark");
    try {
      window.localStorage.setItem(THEME_KEY, theme);
    } catch {
      // ignore
    }
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = locale;
    saveLocale(locale);
  }, [locale]);

  const selectedConn = connections.find((c) => c.id === selectedId);
  const isConnected = selectedId ? activeIds.has(selectedId) : false;
  const activeProject = projects.find((p) => p.active) ?? null;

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

  const refreshSnapshots = useCallback(async () => {
    try {
      const list = await api.listSnapshots();
      setSnapshots(list);
    } catch {
      // ignore initial snapshot list error
    }
  }, []);

  const refreshProjects = useCallback(async () => {
    try {
      const list = await api.listProjects();
      setProjects(list);
    } catch {
      // ignore initial workspace project list error
    }
  }, []);

  useEffect(() => {
    refreshConnections().catch((err) => setError(String(err)));
    refreshSnapshots();
    refreshProjects();
  }, [refreshConnections, refreshSnapshots, refreshProjects]);

  const handleScanProject = async (path: string) => {
    setProjectBusy(true);
    setProjectError(null);
    try {
      await api.scanProject(path);
      await refreshProjects();
    } catch (err) {
      setProjectError(err instanceof Error ? err.message : String(err));
    } finally {
      setProjectBusy(false);
    }
  };

  const handleActivateProject = async (id: string) => {
    setProjectBusy(true);
    setProjectError(null);
    try {
      const res = await api.activateProject(id);
      await refreshProjects();
      await refreshConnections();
      setSelectedId(res.started.connection.id);
      if (res.started.connected) {
        await loadSchema(res.started.connection.id);
      }
      setNotice(t.sidebar.projectActivated(res.project.project_name));
    } catch (err) {
      setProjectError(err instanceof Error ? err.message : String(err));
    } finally {
      setProjectBusy(false);
    }
  };

  const nextSnapId = `snap_${String(snapshots.length + 1).padStart(3, "0")}`;

  const executeQueryRaw = async (
    connId: string,
    sql: string,
    autoSnapshot = false
  ) => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      // Keep server-side pii_blur false so the UI PII toggle is instant.
      const res = await api.executeQuery(connId, sql, false, autoSnapshot);
      setResult(res);
      const upper = sql.toUpperCase();
      const hasDdl =
        upper.includes("CREATE ") ||
        upper.includes("ALTER ") ||
        upper.includes("DROP ") ||
        upper.includes("USE ");
      if (autoSnapshot || hasDdl) {
        await loadSchema(connId);
      }
      if (autoSnapshot) {
        await refreshSnapshots();
        if (res.snapshot) {
          setNotice(t.query.snapshotCreated(res.snapshot.id));
        }
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleTakeSnapshot = async () => {
    if (!selectedId || !isConnected) return;
    setBusy(true);
    setError(null);
    try {
      const meta = await api.createSnapshot(selectedId, "Manual snapshot", query);
      await refreshSnapshots();
      setNotice(t.query.snapshotCreated(meta.id));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRollback = async (snapshotId: string) => {
    if (!selectedId || !isConnected) return;
    setBusy(true);
    setError(null);
    try {
      const report = await api.rollbackSnapshot(selectedId, snapshotId);
      await loadSchema(selectedId);
      setNotice(
        `#${report.snapshot_id} restored (${report.tables_restored}t / ${report.rows_restored}r)`
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRunQuery = async () => {
    if (!selectedId || !isConnected || !query.trim()) return;
    const reason = detectDestructiveSql(query);
    if (reason) {
      setPendingDestructive({ sql: query, reason });
      return;
    }
    await executeQueryRaw(selectedId, query, false);
  };

  const handleConfirmDestructive = async () => {
    if (!pendingDestructive || !selectedId) return;
    const sql = pendingDestructive.sql;
    setPendingDestructive(null);
    await executeQueryRaw(selectedId, sql, true);
  };

  const handleSaveConnection = async (
    payload: CreateConnectionPayload,
    connectNow: boolean
  ) => {
    const created = await api.createConnection(payload);
    await refreshConnections();
    setSelectedId(created.id);
    if (connectNow) {
      await api.connect(created.id);
      await refreshConnections();
      await loadSchema(created.id);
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
        setSelectedTable(null);
      }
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
        setSelectedTable(null);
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

  const handleQuickDemo = async () => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const demo = await api.createConnection({
        name: "pg_demo_local",
        engine: "sqlite",
        file_path: ":memory:",
      });
      await api.connect(demo.id);
      await api.executeQuery(
        demo.id,
        "CREATE TABLE users (id INTEGER PRIMARY KEY, full_name TEXT, email TEXT, phone TEXT, event_type TEXT, total_idr INTEGER);",
        false
      );
      await api.executeQuery(
        demo.id,
        "CREATE TABLE invoices (id INTEGER PRIMARY KEY, user_id INTEGER, total_idr INTEGER, FOREIGN KEY (user_id) REFERENCES users(id));",
        false
      );
      await api.executeQuery(
        demo.id,
        "INSERT INTO users VALUES (9041, 'Nadia Putri', 'nadia.putri@kargo.id', '+62 812-8834-9012', 'ORDER_PAID', 2450000), (9042, 'Bagas Pratama', 'bagas.p@logistik.co.id', '+62 811-7721-4410', 'ORDER_PAID', 1890000), (9043, 'Siti Rahmawati', 'siti.r@nusantara.id', '+62 813-9901-3309', 'INVOICE_SYNC', 4120000), (9044, 'Dimas Wijaya', 'dimas@armada.id', '+62 818-5512-7821', 'ORDER_PAID', 975000);",
        false
      );
      await api.executeQuery(
        demo.id,
        "INSERT INTO invoices VALUES (1, 9041, 2450000), (2, 9042, 1890000);",
        false
      );
      await refreshConnections();
      setSelectedId(demo.id);
      await loadSchema(demo.id);
      const starter =
        "SELECT id, full_name, email, phone, event_type, total_idr\nFROM users\nLIMIT 25;";
      setQuery(starter);
      const res = await api.executeQuery(demo.id, starter, false);
      setResult(res);
      setActiveSection("query");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleOpenInEditor = (sql: string) => {
    setQuery(sql);
    setActiveSection("query");
  };

  const handleLocalEngineConnected = async (started: StartedLocalEngine) => {
    await refreshConnections();
    setSelectedId(started.connection.id);
    if (started.connected) {
      await loadSchema(started.connection.id);
      setActiveSection("query");
      setError(null);
      setNotice(
        `${started.connection.name} (127.0.0.1:${started.service.port}) connected!`
      );
    }
  };

  const selectedHost = (selectedConn?.host ?? "").trim().toLowerCase();
  const selectedUri = (selectedConn?.uri ?? "").trim().toLowerCase();
  const canAutoStartLocal =
    selectedConn !== undefined &&
    selectedConn.engine !== "sqlite" &&
    error !== null &&
    error.toLowerCase().includes("connection refused") &&
    (selectedHost === "" ||
      selectedHost === "127.0.0.1" ||
      selectedHost === "localhost" ||
      selectedUri.includes("127.0.0.1") ||
      selectedUri.includes("localhost"));

  const engineDisplayName = (eng: ConnectionConfig["engine"]) => {
    switch (eng) {
      case "postgres":
        return "PostgreSQL";
      case "maria_db":
        return "MariaDB";
      case "my_sql":
        return "MySQL";
      case "mongo_db":
        return "MongoDB";
      case "sqlite":
        return "SQLite";
    }
  };

  const handleAutoStartSelectedLocal = async () => {
    if (!selectedConn || selectedConn.engine === "sqlite") return;
    setBusy(true);
    setError(null);
    try {
      const started = await api.startLocalEngine(
        selectedConn.engine,
        selectedConn.port ?? undefined,
        true
      );
      await handleLocalEngineConnected(started);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const sectionTitle =
    activeSection === "query"
      ? t.nav.query
      : activeSection === "localhost"
      ? t.nav.localhost
      : activeSection === "erd"
      ? t.nav.erd
      : t.nav.migrator;

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-omni-surface text-omni-on-surface">
      <Sidebar
        t={t}
        activeSection={activeSection}
        onSelectSection={setActiveSection}
        connections={connections}
        activeIds={activeIds}
        selectedId={selectedId}
        selectedTable={selectedTable}
        schema={schema}
        onSelectConnection={async (id) => {
          if (id !== selectedId) {
            setSelectedTable(null);
          }
          setSelectedId(id);
          if (activeIds.has(id)) await loadSchema(id);
          else setSchema(null);
        }}
        onConnect={handleConnect}
        onDisconnect={handleDisconnect}
        onDelete={handleDelete}
        onOpenConnModal={() => setConnModalOpen(true)}
        onSelectDatabase={async (db) => {
          if (!selectedId || !isConnected) return;
          if (selectedConn?.engine === "maria_db" || selectedConn?.engine === "my_sql") {
            const safeDb = db.replace(/`/g, "``");
            setBusy(true);
            setError(null);
            try {
              await api.executeQuery(selectedId, `USE \`${safeDb}\`;`, false, false);
              await loadSchema(selectedId);
            } catch (err) {
              setError(err instanceof Error ? err.message : String(err));
            } finally {
              setBusy(false);
            }
          }
        }}
        onPickTable={(tableName, dbName) => {
          setSelectedTable(dbName ? `${dbName}.${tableName}` : tableName);
          const isMysqlFamily =
            selectedConn?.engine === "maria_db" || selectedConn?.engine === "my_sql";
          const target =
            isMysqlFamily && dbName && dbName !== schema?.database
              ? `\`${dbName.replace(/`/g, "``")}\`.\`${tableName.replace(/`/g, "``")}\``
              : tableName;
          const sql =
            selectedConn?.engine === "mongo_db"
              ? JSON.stringify({ collection: tableName, action: "find", limit: 25 }, null, 2)
              : `SELECT * FROM ${target} LIMIT 25;`;
          setQuery(sql);
          if (selectedId && isConnected) executeQueryRaw(selectedId, sql);
        }}
        projects={projects}
        projectBusy={projectBusy}
        projectError={projectError}
        onScanProject={handleScanProject}
        onActivateProject={handleActivateProject}
        migratorTab={migratorTab}
        onSelectMigratorTab={setMigratorTab}
      />

      <div className="flex min-w-0 flex-1 flex-col">
        {/* Shared Header */}
        <header className="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-omni-outline-variant bg-omni-surface-lowest px-6">
          <div className="flex min-w-0 items-center gap-3">
            <h1 className="truncate font-headline text-[15px] font-semibold text-omni-on-surface">
              {sectionTitle}
            </h1>
            {activeProject && (
              <span className="hidden rounded-sm bg-omni-success-container px-2 py-0.5 font-mono text-[11px] font-semibold text-omni-on-success-container sm:inline-flex">
                {activeProject.project_name}/.env
              </span>
            )}
          </div>

          <div className="flex shrink-0 items-center gap-2.5">
            <span className="hidden font-mono text-xs tabular-nums text-omni-on-surface-variant md:inline">
              {selectedConn
                ? `${selectedConn.name}${selectedConn.port ? ` :${selectedConn.port}` : ""}`
                : t.header.noActiveConn}
            </span>

            <span className="inline-flex items-center rounded-full bg-omni-surface-variant px-2.5 py-1 font-mono text-[11px] font-semibold tabular-nums text-omni-on-surface-variant">
              {t.header.snapshots(snapshots.length)}
            </span>

            {!isConnected && (
              <button
                type="button"
                onClick={handleQuickDemo}
                className="hidden items-center gap-1 rounded-sm bg-omni-primary px-2.5 py-1 text-[11px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover lg:inline-flex"
              >
                <Sparkles className="h-3 w-3" />
                {t.header.demoSqlite}
              </button>
            )}

            {/* Offline Language Toggle (ID | EN) */}
            <button
              type="button"
              onClick={() => setLocale((prev) => (prev === "id" ? "en" : "id"))}
              title="Toggle language (Offline ID / EN)"
              className="inline-flex items-center gap-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 font-mono text-[11px] font-semibold text-omni-on-surface hover:bg-omni-surface-container"
            >
              <Globe className="h-3 w-3 text-omni-primary" />
              {locale.toUpperCase()}
            </button>

            {/* Light / Dark Mode Toggle */}
            <button
              type="button"
              onClick={() => setTheme((prev) => (prev === "light" ? "dark" : "light"))}
              title={theme === "light" ? t.nav.darkMode : t.nav.lightMode}
              className="inline-flex items-center gap-1 rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-1 text-[11px] font-semibold text-omni-on-surface hover:bg-omni-surface-container"
            >
              {theme === "light" ? (
                <Sun className="h-3.5 w-3.5 text-omni-warning" />
              ) : (
                <Moon className="h-3.5 w-3.5 text-omni-primary" />
              )}
              <span className="hidden sm:inline">
                {theme === "light" ? t.nav.lightMode : t.nav.darkMode}
              </span>
            </button>
          </div>
        </header>

        <main className="min-h-0 flex-1 overflow-y-auto">
          {activeSection === "query" && (
            <QueryWorkspaceView
              t={t}
              theme={theme}
              engine={selectedConn?.engine}
              query={query}
              onChangeQuery={setQuery}
              result={result}
              busy={busy}
              connected={isConnected}
              piiBlur={piiBlur}
              onTogglePiiBlur={() => setPiiBlur((v) => !v)}
              onRun={handleRunQuery}
              onTakeSnapshot={handleTakeSnapshot}
              onInstantRollback={handleRollback}
              onQuickDemo={handleQuickDemo}
              snapshots={snapshots}
              error={error}
              notice={notice}
              onAutoStartLocal={canAutoStartLocal ? handleAutoStartSelectedLocal : undefined}
              autoStartLabel={selectedConn ? engineDisplayName(selectedConn.engine) : undefined}
            />
          )}
          {activeSection === "localhost" && (
            <LocalhostManagerView
              t={t}
              onOpenConnModal={() => setConnModalOpen(true)}
              onEngineConnected={handleLocalEngineConnected}
            />
          )}
          {activeSection === "erd" && (
            <ErdSqlMakerView
              t={t}
              schema={schema}
              onOpenInEditor={handleOpenInEditor}
            />
          )}
          {activeSection === "migrator" && (
            <MigratorDiffView t={t} onOpenInEditor={handleOpenInEditor} />
          )}
        </main>
      </div>

      <ConnectionModal
        open={connModalOpen}
        t={t}
        onClose={() => setConnModalOpen(false)}
        onSave={handleSaveConnection}
        onAutoStarted={handleLocalEngineConnected}
      />

      <DestructiveQueryModal
        open={pendingDestructive !== null}
        t={t}
        connectionName={selectedConn?.name ?? "local"}
        sql={pendingDestructive?.sql ?? ""}
        reason={pendingDestructive?.reason ?? "DELETE_NO_WHERE"}
        nextSnapshotId={nextSnapId}
        snapshots={snapshots}
        onCancel={() => setPendingDestructive(null)}
        onConfirm={handleConfirmDestructive}
        onRollback={(id) => {
          setPendingDestructive(null);
          handleRollback(id);
        }}
      />
    </div>
  );
}

import { useEffect, useState } from "react";
import {
  ArrowLeftRight,
  ChevronDown,
  ChevronRight,
  Database,
  FileCode2,
  FolderOpen,
  GitFork,
  KeyRound,
  Plus,
  Server,
  Table2,
  Terminal,
  Trash2,
} from "lucide-react";
import type { Dictionary } from "../i18n";
import type {
  ActiveSection,
  ConnectionConfig,
  DatabaseEngine,
  ProjectEnvConfig,
  SchemaInfo,
} from "../types";

interface SidebarProps {
  t: Dictionary;
  activeSection: ActiveSection;
  onSelectSection: (section: ActiveSection) => void;
  connections: ConnectionConfig[];
  activeIds: Set<string>;
  selectedId: string | null;
  selectedTable: string | null;
  schema: SchemaInfo | null;
  onSelectConnection: (id: string) => void;
  onConnect: (id: string) => void;
  onDisconnect: (id: string) => void;
  onDelete: (id: string) => void;
  onOpenConnModal: () => void;
  onSelectDatabase: (db: string) => void;
  onPickTable: (tableName: string, dbName?: string) => void;
  projects: ProjectEnvConfig[];
  projectBusy: boolean;
  projectError: string | null;
  onScanProject: (path: string) => void;
  onActivateProject: (id: string) => void;
  migratorTab: "export" | "diff";
  onSelectMigratorTab: (tab: "export" | "diff") => void;
}

function projectEngineLabel(engine: DatabaseEngine, port: number): string {
  const portPart = port > 0 ? ` :${port}` : "";
  switch (engine) {
    case "postgres":
      return `PostgreSQL${portPart}`;
    case "maria_db":
      return `MariaDB${portPart}`;
    case "my_sql":
      return `MySQL${portPart}`;
    case "mongo_db":
      return `MongoDB${portPart}`;
    case "sqlite":
      return "SQLite";
  }
}

function engineMetaLabel(conn: ConnectionConfig): string {
  const port = conn.port ? `:${conn.port}` : ".db";
  switch (conn.engine) {
    case "postgres":
      return `PostgreSQL • ${port}`;
    case "maria_db":
      return `MariaDB • ${port}`;
    case "my_sql":
      return `MySQL • ${port}`;
    case "mongo_db":
      return `MongoDB • ${port}`;
    case "sqlite":
      return `SQLite • ${conn.file_path ?? ".db"}`;
  }
}

export function Sidebar({
  t,
  activeSection,
  onSelectSection,
  connections,
  activeIds,
  selectedId,
  selectedTable,
  schema,
  onSelectConnection,
  onConnect,
  onDisconnect,
  onDelete,
  onOpenConnModal,
  onSelectDatabase,
  onPickTable,
  projects,
  projectBusy,
  projectError,
  onScanProject,
  onActivateProject,
  migratorTab,
  onSelectMigratorTab,
}: SidebarProps) {
  const [scanPath, setScanPath] = useState("");
  const [expandedDbs, setExpandedDbs] = useState<Set<string>>(new Set());

  useEffect(() => {
    if (!schema) {
      setExpandedDbs(new Set());
      return;
    }
    const dbNames = Array.from(
      new Set([
        ...(schema.databases ?? []),
        ...schema.tables
          .map((tbl) => tbl.schema)
          .filter((s): s is string => Boolean(s)),
      ])
    );
    const defaultDb =
      schema.database && dbNames.includes(schema.database)
        ? schema.database
        : dbNames.find((db) => schema.tables.some((tbl) => tbl.schema === db)) ??
          dbNames[0] ??
          schema.database ??
          "";
    if (defaultDb) {
      setExpandedDbs((prev) => {
        if (prev.has(defaultDb)) return prev;
        const next = new Set(prev);
        next.add(defaultDb);
        return next;
      });
    }
  }, [selectedId, schema?.database, schema?.databases?.length]);
  const fks =
    schema?.tables.flatMap((tbl) =>
      tbl.columns
        .filter((c) => c.foreign_key_table)
        .map((c) => `${tbl.name}.${c.name} → ${c.foreign_key_table}.${c.foreign_key_column ?? "id"}`)
    ) ?? [];

  const navItems: { id: ActiveSection; label: string; icon: typeof Terminal }[] = [
    { id: "query", label: t.nav.query, icon: Terminal },
    { id: "localhost", label: t.nav.localhost, icon: Server },
    { id: "erd", label: t.nav.erd, icon: GitFork },
    { id: "migrator", label: t.nav.migrator, icon: ArrowLeftRight },
  ];

  return (
    <div className="flex h-full shrink-0">
      {/* Compact Icon Rail (64px) */}
      <aside className="flex w-16 shrink-0 flex-col items-center justify-between border-r border-omni-outline-variant bg-omni-surface-lowest py-4">
        <div className="flex flex-col items-center gap-6">
          <div
            className="flex h-10 w-10 items-center justify-center rounded-md bg-omni-primary font-headline text-[15px] font-bold text-omni-on-primary"
            title="OmniDB v2.0"
          >
            OD
          </div>
          <nav aria-label="Main navigation" className="flex flex-col items-center gap-2">
            {navItems.map((item) => {
              const Icon = item.icon;
              const active = activeSection === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => onSelectSection(item.id)}
                  title={item.label}
                  aria-label={item.label}
                  aria-current={active ? "page" : undefined}
                  className={`flex h-10 w-10 items-center justify-center rounded-md transition-colors duration-100 ${
                    active
                      ? "bg-omni-primary text-omni-on-primary"
                      : "text-omni-on-surface-variant hover:bg-omni-surface-low hover:text-omni-on-surface"
                  }`}
                >
                  <Icon className="h-[18px] w-[18px]" />
                </button>
              );
            })}
          </nav>
        </div>

        <div className="flex flex-col items-center gap-2">
          <span className="rounded-sm bg-omni-surface-variant px-1.5 py-1 font-mono text-[10px] font-semibold text-omni-on-surface-variant">
            WEB
          </span>
          <button
            type="button"
            onClick={onOpenConnModal}
            title={t.nav.keychain}
            aria-label={t.nav.keychain}
            className="flex h-10 w-10 items-center justify-center rounded-md text-omni-on-surface-variant transition-colors hover:bg-omni-surface-low hover:text-omni-on-surface"
          >
            <KeyRound className="h-[18px] w-[18px]" />
          </button>
        </div>
      </aside>

      {/* Collapsible Secondary Contextual Drawer (240px) */}
      <aside className="flex w-60 shrink-0 flex-col gap-4 overflow-y-auto border-r border-omni-outline-variant bg-omni-surface-low p-3">
        {activeSection === "query" && (
          <>
            <div className="flex items-center justify-between">
              <span className="font-headline text-[13px] font-semibold text-omni-on-surface">
                {t.sidebar.universalConnections}
              </span>
              <button
                type="button"
                onClick={onOpenConnModal}
                aria-label={t.sidebar.addConnection}
                title={t.sidebar.addConnection}
                className="flex h-7 w-7 items-center justify-center rounded-md border border-omni-outline-variant bg-omni-surface-lowest text-omni-on-surface-variant hover:text-omni-on-surface"
              >
                <Plus className="h-4 w-4" />
              </button>
            </div>

            {connections.length === 0 ? (
              <p className="rounded-md border border-dashed border-omni-outline-variant p-3 text-xs text-omni-on-surface-variant">
                {t.sidebar.noConnections}
              </p>
            ) : (
              <ul className="flex flex-col gap-1.5">
                {connections.map((conn) => {
                  const isActive = activeIds.has(conn.id);
                  const isSelected = selectedId === conn.id;
                  const Icon =
                    conn.engine === "mongo_db"
                      ? FileCode2
                      : conn.engine === "sqlite"
                      ? FolderOpen
                      : Database;
                  return (
                    <li key={conn.id}>
                      <div
                        onClick={() => onSelectConnection(conn.id)}
                        className={`group cursor-pointer rounded-md border px-2 py-2 transition-colors ${
                          isSelected
                            ? "border-omni-primary bg-omni-surface-lowest"
                            : "border-transparent hover:bg-omni-surface-container"
                        }`}
                      >
                        <div className="flex items-center justify-between gap-1.5">
                          <div className="flex min-w-0 items-center gap-2">
                            <Icon
                              className={`h-4 w-4 shrink-0 ${
                                isSelected
                                  ? "text-omni-primary"
                                  : "text-omni-on-surface-variant"
                              }`}
                            />
                            <div className="flex min-w-0 flex-col">
                              <span className="truncate font-mono text-xs text-omni-on-surface">
                                {conn.name}
                              </span>
                              <span className="truncate text-[11px] text-omni-on-surface-variant">
                                {engineMetaLabel(conn)}
                              </span>
                            </div>
                          </div>
                          {isActive && (
                            <span
                              className="h-2 w-2 shrink-0 rounded-full bg-omni-success"
                              aria-label={t.sidebar.connected}
                            />
                          )}
                        </div>
                        <div className="mt-1.5 flex items-center justify-between gap-1 pt-1">
                          {isActive ? (
                            <button
                              type="button"
                              onClick={(e) => {
                                e.stopPropagation();
                                onDisconnect(conn.id);
                              }}
                              className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-2 py-0.5 text-[10px] font-semibold text-omni-on-surface-variant hover:text-omni-on-surface"
                            >
                              {t.sidebar.disconnect}
                            </button>
                          ) : (
                            <button
                              type="button"
                              onClick={(e) => {
                                e.stopPropagation();
                                onConnect(conn.id);
                              }}
                              className="rounded-sm bg-omni-primary px-2 py-0.5 text-[10px] font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
                            >
                              {t.sidebar.connect}
                            </button>
                          )}
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              onDelete(conn.id);
                            }}
                            aria-label={t.sidebar.deleteConn}
                            className="rounded p-0.5 text-omni-on-surface-variant opacity-60 hover:text-omni-error hover:opacity-100"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </div>

                        {isSelected && isActive && schema && (() => {
                          const dbList = Array.from(
                            new Set([
                              ...(schema.databases ?? []),
                              ...schema.tables
                                .map((tbl) => tbl.schema)
                                .filter((s): s is string => Boolean(s)),
                            ])
                          );
                          const effectiveDbs =
                            dbList.length > 0
                              ? dbList
                              : [schema.database || conn.name];

                          return (
                            <div
                              onClick={(e) => e.stopPropagation()}
                              className="mt-2 flex flex-col gap-1 border-t border-omni-outline-variant pt-2"
                            >
                              {effectiveDbs.map((db) => {
                                const dbTables = schema.tables.filter((tbl) =>
                                  tbl.schema ? tbl.schema === db : effectiveDbs.length === 1
                                );
                                const isExpanded = expandedDbs.has(db);
                                const isActiveDb = schema.database === db;

                                return (
                                  <div key={db} className="flex flex-col gap-0.5">
                                    <button
                                      type="button"
                                      onClick={() => {
                                        const willExpand = !isExpanded;
                                        setExpandedDbs((prev) => {
                                          const next = new Set(prev);
                                          if (willExpand) next.add(db);
                                          else next.delete(db);
                                          return next;
                                        });
                                        if (
                                          willExpand &&
                                          (conn.engine === "maria_db" ||
                                            conn.engine === "my_sql") &&
                                          db !== schema.database
                                        ) {
                                          onSelectDatabase(db);
                                        }
                                      }}
                                      className={`flex w-full items-center justify-between gap-1 rounded px-1.5 py-1 text-left font-mono text-[11px] transition-colors ${
                                        isActiveDb
                                          ? "bg-omni-surface-variant/60 font-semibold text-omni-on-surface"
                                          : "text-omni-on-surface-variant hover:bg-omni-surface-container hover:text-omni-on-surface"
                                      }`}
                                    >
                                      <span className="flex min-w-0 items-center gap-1">
                                        {isExpanded ? (
                                          <ChevronDown className="h-3.5 w-3.5 shrink-0" />
                                        ) : (
                                          <ChevronRight className="h-3.5 w-3.5 shrink-0" />
                                        )}
                                        <Database className="h-3 w-3 shrink-0 opacity-75" />
                                        <span className="truncate">{db}</span>
                                      </span>
                                      <span className="shrink-0 text-[10px] tabular-nums opacity-70">
                                        {dbTables.length}
                                      </span>
                                    </button>

                                    {isExpanded && (
                                      <div className="ml-2.5 flex flex-col gap-0.5 border-l border-omni-outline-variant pl-2">
                                        {dbTables.length === 0 ? (
                                          <span className="px-1.5 py-1 text-[10px] italic text-omni-on-surface-variant">
                                            {t.sidebar.noTables}
                                          </span>
                                        ) : (
                                          dbTables.map((tbl) => {
                                            const tableKey = `${db}.${tbl.name}`;
                                            const isTblSelected = selectedTable === tableKey;
                                            return (
                                              <button
                                                key={tableKey}
                                                type="button"
                                                onClick={() => onPickTable(tbl.name, db)}
                                                className={`flex w-full items-center justify-between gap-1 rounded px-1.5 py-1 text-left font-mono text-[11px] transition-colors ${
                                                  isTblSelected
                                                    ? "border border-omni-primary/40 bg-omni-primary/15 font-semibold text-omni-primary"
                                                    : "border border-transparent text-omni-on-surface-variant hover:bg-omni-surface-container hover:text-omni-on-surface"
                                                }`}
                                              >
                                                <span className="flex min-w-0 items-center gap-1.5">
                                                  <Table2 className="h-3 w-3 shrink-0 opacity-80" />
                                                  <span className="truncate">{tbl.name}</span>
                                                </span>
                                                <span className="shrink-0 text-[10px] tabular-nums opacity-70">
                                                  {tbl.columns.length}c
                                                </span>
                                              </button>
                                            );
                                          })
                                        )}
                                      </div>
                                    )}
                                  </div>
                                );
                              })}
                            </div>
                          );
                        })()}
                      </div>
                    </li>
                  );
                })}
              </ul>
            )}
          </>
        )}

        {activeSection === "localhost" && (
          <>
            <div className="flex items-center justify-between">
              <span className="font-headline text-[13px] font-semibold text-omni-on-surface">
                {t.sidebar.projectAutoBoot}
              </span>
              <span className="rounded-sm bg-omni-success-container px-1.5 py-0.5 font-mono text-[11px] font-semibold text-omni-on-success-container">
                .env
              </span>
            </div>
            <p className="text-xs text-omni-on-surface-variant">
              {t.sidebar.autoBootDesc}
            </p>
            <form
              onSubmit={(e) => {
                e.preventDefault();
                if (scanPath.trim()) {
                  onScanProject(scanPath.trim());
                }
              }}
              className="flex flex-col gap-1.5"
            >
              <input
                type="text"
                value={scanPath}
                onChange={(e) => setScanPath(e.target.value)}
                placeholder={t.sidebar.scanPathPlaceholder}
                className="w-full rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-2.5 py-1.5 font-mono text-[11px] text-omni-on-surface outline-none focus:border-omni-primary"
              />
              <button
                type="submit"
                disabled={projectBusy || !scanPath.trim()}
                className="w-full rounded-md bg-omni-primary px-2.5 py-1.5 text-xs font-semibold text-omni-on-primary hover:bg-omni-primary-hover disabled:opacity-50"
              >
                {projectBusy ? t.sidebar.scanning : t.sidebar.scanEnvBtn}
              </button>
            </form>
            {projectError && (
              <p className="rounded-md border border-omni-error/40 bg-omni-error-container px-2.5 py-1.5 text-[11px] text-omni-on-error-container">
                {projectError}
              </p>
            )}
            {projects.length === 0 ? (
              <p className="rounded-md border border-dashed border-omni-outline-variant p-2.5 text-xs text-omni-on-surface-variant">
                {t.sidebar.noProjects}
              </p>
            ) : (
              <ul className="flex flex-col gap-2">
                {projects.map((proj) => (
                  <li key={proj.id}>
                    <button
                      type="button"
                      disabled={projectBusy}
                      onClick={() => onActivateProject(proj.id)}
                      className={`flex w-full flex-col gap-1 rounded-md border p-2.5 text-left transition-colors disabled:opacity-60 ${
                        proj.active
                          ? "border-omni-primary bg-omni-surface-lowest"
                          : "border-omni-outline-variant bg-omni-surface-lowest hover:bg-omni-surface-container"
                      }`}
                    >
                      <div className="flex items-center justify-between gap-1">
                        <span className="truncate font-mono text-xs text-omni-on-surface">
                          {proj.project_name}
                        </span>
                        <span
                          className={`shrink-0 rounded-sm px-1.5 py-0.5 text-[10px] font-semibold ${
                            proj.active
                              ? "bg-omni-success-container text-omni-on-success-container"
                              : "bg-omni-surface-container text-omni-on-surface-variant"
                          }`}
                        >
                          {proj.active ? t.sidebar.statusActive : t.sidebar.statusSleep}
                        </span>
                      </div>
                      <span className="truncate font-mono text-[11px] text-omni-on-surface-variant">
                        {proj.env_path}
                      </span>
                      <span className="text-[11px] text-omni-on-surface-variant">
                        {projectEngineLabel(proj.engine, proj.port)}
                        {proj.database ? ` • ${proj.database}` : ""}
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </>
        )}

        {activeSection === "erd" && (
          <>
            <div className="flex items-center justify-between">
              <span className="font-headline text-[13px] font-semibold text-omni-on-surface">
                {t.sidebar.schemaRelations}
              </span>
              <span className="font-mono text-[11px] text-omni-on-surface-variant">
                {schema?.database ?? "public"}
              </span>
            </div>
            <ul className="flex flex-col gap-1 font-mono text-xs">
              {(schema?.tables.length
                ? schema.tables.map((tbl) => ({
                    name: tbl.name,
                    tag: tbl.columns.some((c) => c.foreign_key_table) ? "FK" : "PK",
                  }))
                : [
                    { name: "users", tag: "PK" },
                    { name: "invoices", tag: "FK" },
                    { name: "payments", tag: "FK" },
                  ]
              ).map((entry) => (
                <li
                  key={entry.name}
                  className="flex items-center justify-between rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-2 py-1"
                >
                  <span>{entry.name}</span>
                  <span
                    className={`font-semibold ${
                      entry.tag === "PK" ? "text-omni-primary" : "text-omni-warning"
                    }`}
                  >
                    {entry.tag}
                  </span>
                </li>
              ))}
            </ul>
            <div className="flex flex-col gap-1 border-t border-omni-outline-variant pt-3">
              <span className="text-[11px] font-semibold uppercase tracking-wide text-omni-on-surface-variant">
                {t.sidebar.detectedFks}
              </span>
              {(fks.length
                ? fks
                : [
                    "invoices.user_id → users.id",
                    "payments.invoice_id → invoices.id",
                  ]
              ).map((fk) => (
                <p key={fk} className="font-mono text-[11px] text-omni-on-surface-variant">
                  {fk}
                </p>
              ))}
            </div>
          </>
        )}

        {activeSection === "migrator" && (
          <>
            <span className="font-headline text-[13px] font-semibold text-omni-on-surface">
              {t.sidebar.migrationPipeline}
            </span>
            <ul className="flex flex-col gap-1.5">
              <li>
                <button
                  type="button"
                  onClick={() => onSelectMigratorTab("export")}
                  className={`w-full rounded-md border px-2.5 py-2 text-left text-xs font-medium ${
                    migratorTab === "export"
                      ? "border-omni-primary bg-omni-surface-lowest text-omni-on-surface"
                      : "border-omni-outline-variant bg-omni-surface-lowest text-omni-on-surface-variant"
                  }`}
                >
                  {t.sidebar.pipeExport}
                </button>
              </li>
              <li>
                <button
                  type="button"
                  onClick={() => onSelectMigratorTab("diff")}
                  className={`w-full rounded-md border px-2.5 py-2 text-left text-xs font-medium ${
                    migratorTab === "diff"
                      ? "border-omni-primary bg-omni-surface-lowest text-omni-on-surface"
                      : "border-omni-outline-variant bg-omni-surface-lowest text-omni-on-surface-variant"
                  }`}
                >
                  {t.sidebar.pipeDiff}
                </button>
              </li>
            </ul>
            <div className="flex flex-col gap-2 border-t border-omni-outline-variant pt-3">
              <span className="text-[11px] font-semibold uppercase tracking-wide text-omni-on-surface-variant">
                {t.sidebar.safeExportOrder}
              </span>
              <ol className="flex flex-col gap-1 font-mono text-xs text-omni-on-surface-variant">
                <li>1. CREATE TABLE (DDL)</li>
                <li>2. INSERT DATA (Batch)</li>
                <li>3. INDEX &amp; FOREIGN KEY</li>
              </ol>
            </div>
          </>
        )}
      </aside>
    </div>
  );
}

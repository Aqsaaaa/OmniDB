import { useState } from "react";
import {
  Check,
  Copy,
  Eye,
  EyeOff,
  GitMerge,
  History,
  Play,
  Shield,
  Sparkles,
} from "lucide-react";
import type { Dictionary } from "../i18n";
import type { DatabaseEngine, QueryResult, SnapshotMetadata } from "../types";
import { formatSqlBasic } from "../utils/pii";
import { DataTable } from "./DataTable";
import { JsonTree } from "./JsonTree";
import { QueryEditor } from "./QueryEditor";

interface QueryWorkspaceViewProps {
  t: Dictionary;
  theme: "light" | "dark";
  engine?: DatabaseEngine;
  query: string;
  onChangeQuery: (val: string) => void;
  result: QueryResult | null;
  busy: boolean;
  connected: boolean;
  piiBlur: boolean;
  onTogglePiiBlur: () => void;
  onRun: () => void;
  onTakeSnapshot: () => void;
  onInstantRollback: (id: string) => void;
  onQuickDemo: () => void;
  snapshots: SnapshotMetadata[];
  error: string | null;
  notice: string | null;
  onAutoStartLocal?: () => void;
  autoStartLabel?: string;
}

function csvEscape(val: unknown): string {
  const s = val === null || val === undefined ? "" : String(val);
  if (/[",\n]/.test(s)) return `"${s.replace(/"/g, '""')}"`;
  return s;
}

export function QueryWorkspaceView({
  t,
  theme,
  engine,
  query,
  onChangeQuery,
  result,
  busy,
  connected,
  piiBlur,
  onTogglePiiBlur,
  onRun,
  onTakeSnapshot,
  onInstantRollback,
  onQuickDemo,
  snapshots,
  error,
  notice,
  onAutoStartLocal,
  autoStartLabel,
}: QueryWorkspaceViewProps) {
  const [resultTab, setResultTab] = useState<"table" | "json" | "snapshots">("table");
  const [copied, setCopied] = useState<"csv" | "json" | null>(null);

  const latestSnap = snapshots[0];
  const rowCount = result?.rows.length ?? 0;

  const handleCopy = async (format: "csv" | "json") => {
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

  return (
    <div className="flex flex-col gap-4 p-6">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={!connected || busy || !query.trim()}
            onClick={onRun}
            className="inline-flex items-center justify-center gap-2 rounded-md bg-omni-primary px-4 py-2 text-[13px] font-semibold text-omni-on-primary transition-colors hover:bg-omni-primary-hover disabled:opacity-50"
          >
            <Play className="h-4 w-4 fill-current" />
            <span>{busy ? t.query.running : t.query.run}</span>
          </button>
          <button
            type="button"
            onClick={() => onChangeQuery(formatSqlBasic(query))}
            className="inline-flex items-center justify-center gap-2 rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface transition-colors hover:bg-omni-surface-low"
          >
            {t.query.formatSql}
          </button>
          <button
            type="button"
            onClick={onTakeSnapshot}
            className="inline-flex items-center justify-center gap-2 rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-4 py-2 text-[13px] font-semibold text-omni-on-surface transition-colors hover:bg-omni-surface-low"
          >
            <History className="h-4 w-4 text-omni-warning" />
            <span>{t.query.takeSnapshot}</span>
          </button>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <span className="inline-flex items-center gap-1.5 rounded-md bg-omni-surface-variant px-2.5 py-1.5 text-xs font-semibold text-omni-on-surface-variant">
            <GitMerge className="h-3.5 w-3.5" />
            <span>{t.query.duckDbBadge}</span>
          </span>
          <button
            type="button"
            aria-pressed={piiBlur}
            onClick={onTogglePiiBlur}
            className={`inline-flex items-center gap-1.5 rounded-md border border-omni-outline-variant px-3 py-1.5 text-xs font-semibold transition-colors ${
              piiBlur
                ? "bg-omni-warning-container text-omni-on-warning-container"
                : "bg-omni-surface-lowest text-omni-on-surface-variant hover:bg-omni-surface-low"
            }`}
          >
            {piiBlur ? (
              <EyeOff className="h-3.5 w-3.5" />
            ) : (
              <Eye className="h-3.5 w-3.5" />
            )}
            <span>{piiBlur ? t.query.piiActive : t.query.piiInactive}</span>
          </button>
        </div>
      </div>

      {/* Time-Travel Snapshot Alert Banner */}
      {latestSnap && (
        <section className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-omni-outline-variant bg-omni-warning-container px-4 py-3 text-omni-on-warning-container">
          <div className="flex items-center gap-2.5">
            <Shield className="h-5 w-5 shrink-0" />
            <div className="flex flex-col">
              <span className="font-headline text-[13px] font-semibold">
                {t.query.snapshotReady(latestSnap.id)}
              </span>
              <span className="text-xs">
                {t.query.snapshotDesc(latestSnap.label)}
              </span>
            </div>
          </div>
          <button
            type="button"
            onClick={() => onInstantRollback(latestSnap.id)}
            className="rounded-md border border-omni-outline-variant bg-omni-surface-lowest px-3 py-1 text-xs font-medium text-omni-on-surface hover:bg-omni-surface-low"
          >
            {t.query.instantRollback}
          </button>
        </section>
      )}

      {notice && (
        <div className="rounded-md bg-omni-success-container px-4 py-2 text-xs font-semibold text-omni-on-success-container">
          {notice}
        </div>
      )}

      {/* SQL / Cross-DB Query Editor */}
      <QueryEditor
        query={query}
        language={engine === "mongo_db" ? "json" : "sql"}
        theme={theme}
        fileName={engine === "mongo_db" ? "mongo_command.json" : "cross_db_join.sql"}
        subtitle={t.query.dialectSub}
        onChange={onChangeQuery}
        onRun={onRun}
      />

      {/* Results Panel */}
      <section className="flex flex-col gap-2">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-1 rounded-md border border-omni-outline-variant bg-omni-surface-low p-1">
            <button
              type="button"
              onClick={() => setResultTab("table")}
              className={`rounded-sm px-3 py-1 text-xs font-medium transition-colors ${
                resultTab === "table"
                  ? "bg-omni-surface-lowest text-omni-on-surface"
                  : "text-omni-on-surface-variant hover:text-omni-on-surface"
              }`}
            >
              {t.query.tabTable(rowCount)}
            </button>
            <button
              type="button"
              onClick={() => setResultTab("json")}
              className={`rounded-sm px-3 py-1 text-xs font-medium transition-colors ${
                resultTab === "json"
                  ? "bg-omni-surface-lowest text-omni-on-surface"
                  : "text-omni-on-surface-variant hover:text-omni-on-surface"
              }`}
            >
              {t.query.tabJson}
            </button>
            <button
              type="button"
              onClick={() => setResultTab("snapshots")}
              className={`rounded-sm px-3 py-1 text-xs font-medium transition-colors ${
                resultTab === "snapshots"
                  ? "bg-omni-surface-lowest text-omni-on-surface"
                  : "text-omni-on-surface-variant hover:text-omni-on-surface"
              }`}
            >
              {t.query.tabSnapshots}
            </button>
          </div>

          <div className="flex items-center gap-2">
            {result && (
              <span className="font-mono text-xs tabular-nums text-omni-on-surface-variant">
                {result.execution_time_ms} ms • {rowCount} {t.query.rowsUnit}
              </span>
            )}
            {result && result.columns.length > 0 && resultTab !== "snapshots" && (
              <>
                <button
                  type="button"
                  onClick={() => handleCopy("csv")}
                  className="inline-flex items-center gap-1 rounded-sm border border-omni-outline-variant bg-omni-surface-lowest px-2 py-1 text-[11px] font-medium text-omni-on-surface-variant hover:text-omni-on-surface"
                >
                  {copied === "csv" ? (
                    <Check className="h-3 w-3 text-omni-success" />
                  ) : (
                    <Copy className="h-3 w-3" />
                  )}
                  {copied === "csv" ? t.query.copied : t.query.copyCsv}
                </button>
                <button
                  type="button"
                  onClick={() => handleCopy("json")}
                  className="inline-flex items-center gap-1 rounded-sm border border-omni-outline-variant bg-omni-surface-lowest px-2 py-1 text-[11px] font-medium text-omni-on-surface-variant hover:text-omni-on-surface"
                >
                  {copied === "json" ? (
                    <Check className="h-3 w-3 text-omni-success" />
                  ) : (
                    <Copy className="h-3 w-3" />
                  )}
                  {copied === "json" ? t.query.copied : t.query.copyJson}
                </button>
              </>
            )}
          </div>
        </div>

        {resultTab === "snapshots" ? (
          <div className="divide-y divide-omni-outline-variant rounded-lg border border-omni-outline-variant bg-omni-surface-lowest">
            {snapshots.length === 0 ? (
              <p className="p-6 text-center text-xs text-omni-on-surface-variant">
                {t.query.noSnapshots}
              </p>
            ) : (
              snapshots.map((snap) => (
                <div
                  key={snap.id}
                  className="flex flex-wrap items-center justify-between gap-2 px-4 py-3 text-xs"
                >
                  <div className="flex min-w-0 items-center gap-3">
                    <span className="font-mono font-semibold text-omni-primary">
                      #{snap.id}
                    </span>
                    <span className="truncate font-medium text-omni-on-surface">
                      {snap.label}
                    </span>
                    <span className="font-mono text-[11px] text-omni-on-surface-variant">
                      {snap.created_at} • {snap.tables_captured}t / {snap.rows_captured}r • {snap.size_bytes} B
                    </span>
                  </div>
                  <button
                    type="button"
                    onClick={() => onInstantRollback(snap.id)}
                    className="rounded-sm border border-omni-outline-variant bg-omni-surface-low px-3 py-1 text-[11px] font-semibold text-omni-on-surface hover:bg-omni-surface-container"
                  >
                    {t.destructiveModal.rollback}
                  </button>
                </div>
              ))
            )}
          </div>
        ) : !result ? (
          <div className="flex flex-col items-center justify-center gap-3 rounded-lg border border-omni-outline-variant bg-omni-surface-lowest p-8 text-center">
            <p className="max-w-md text-xs text-omni-on-surface-variant">
              {connected ? t.query.emptyPrompt : t.query.emptyDemoHint}
            </p>
            {!connected && (
              <button
                type="button"
                onClick={onQuickDemo}
                className="inline-flex items-center gap-1.5 rounded-md bg-omni-primary px-4 py-2 text-xs font-semibold text-omni-on-primary hover:bg-omni-primary-hover"
              >
                <Sparkles className="h-3.5 w-3.5" />
                {t.header.demoSqlite}
              </button>
            )}
          </div>
        ) : resultTab === "table" ? (
          <DataTable
            result={result}
            piiBlur={piiBlur}
            stmtSuccessLabel={t.query.stmtSuccess}
          />
        ) : (
          <JsonTree result={result} piiBlur={piiBlur} />
        )}
      </section>

      {error && (
        <div className="flex max-h-36 flex-col gap-2 overflow-y-auto rounded-md bg-omni-error-container px-4 py-2.5 text-xs font-medium text-omni-on-error-container">
          <span className="whitespace-pre-wrap font-mono">{error}</span>
          {onAutoStartLocal && autoStartLabel && (
            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-omni-error/20 pt-2">
              <span>{t.connModal.autoStartPrompt(autoStartLabel)}</span>
              <button
                type="button"
                disabled={busy}
                onClick={onAutoStartLocal}
                className="inline-flex items-center gap-1.5 rounded-md bg-omni-primary px-3 py-1.5 text-xs font-semibold text-omni-on-primary hover:bg-omni-primary-hover disabled:opacity-50"
              >
                <Play className="h-3 w-3 fill-current" />
                {busy
                  ? t.connModal.startingBtn
                  : t.connModal.autoStartBtn(autoStartLabel)}
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}


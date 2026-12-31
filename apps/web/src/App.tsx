import { useCallback, useEffect, useState } from "react";
import { Braces, Table } from "lucide-react";
import { DataTable } from "./components/DataTable";
import { JsonTree } from "./components/JsonTree";
import { QueryEditor } from "./components/QueryEditor";
import { Sidebar } from "./components/Sidebar";
import { api } from "./services/api";
import type {
  ConnectionConfig,
  CreateConnectionPayload,
  QueryResult,
  SchemaInfo,
} from "./types";

type ResultView = "table" | "json";

export default function App() {
  const [connections, setConnections] = useState<ConnectionConfig[]>([]);
  const [activeIds, setActiveIds] = useState<Set<string>>(new Set());
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [schema, setSchema] = useState<SchemaInfo | null>(null);
  const [query, setQuery] = useState("SELECT 1 AS status;");
  const [result, setResult] = useState<QueryResult | null>(null);
  const [view, setView] = useState<ResultView>("table");
  const [piiBlur, setPiiBlur] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selectedConn = connections.find((c) => c.id === selectedId);
  const isConnected = selectedId ? activeIds.has(selectedId) : false;

  const refreshConnections = useCallback(async () => {
    const data = await api.listConnections();
    setConnections(data.connections);
    setActiveIds(new Set(data.active_ids));
  }, []);

  const loadSchema = useCallback(async (id: string) => {
    try {
      const nextSchema = await api.getSchema(id);
      setSchema(nextSchema);
    } catch {
      setSchema(null);
    }
  }, []);

  useEffect(() => {
    refreshConnections().catch((err) => setError(String(err)));
  }, [refreshConnections]);

  const handleCreate = async (payload: CreateConnectionPayload) => {
    setBusy(true);
    setError(null);
    try {
      const created = await api.createConnection(payload);
      await refreshConnections();
      setSelectedId(created.id);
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
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSelect = async (id: string) => {
    setSelectedId(id);
    if (activeIds.has(id)) {
      await loadSchema(id);
    } else {
      setSchema(null);
    }
  };

  const handlePickTable = (tableName: string) => {
    if (selectedConn?.engine === "mongo_db") {
      setQuery(
        JSON.stringify(
          { collection: tableName, action: "find", limit: 100 },
          null,
          2
        )
      );
      setView("json");
    } else {
      setQuery(`SELECT * FROM ${tableName} LIMIT 100;`);
    }
  };

  const handleRunQuery = async () => {
    if (!selectedId || !activeIds.has(selectedId) || !query.trim()) return;
    setBusy(true);
    setError(null);
    try {
      // Pass false so the UI can toggle PII Blur instantly without re-running the query;
      // server-side masking remains available via the API `pii_blur` field.
      const res = await api.executeQuery(selectedId, query, false);
      setResult(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-slate-950 text-slate-100">
      <Sidebar
        connections={connections}
        activeIds={activeIds}
        selectedId={selectedId}
        schema={schema}
        busy={busy}
        onSelect={handleSelect}
        onCreate={handleCreate}
        onDelete={handleDelete}
        onConnect={handleConnect}
        onDisconnect={handleDisconnect}
        onRefreshSchema={() => selectedId && loadSchema(selectedId)}
        onPickTable={handlePickTable}
      />

      <main className="flex min-w-0 flex-1 flex-col">
        <QueryEditor
          query={query}
          engine={selectedConn?.engine}
          canRun={isConnected && query.trim().length > 0}
          busy={busy}
          piiBlur={piiBlur}
          lastResult={result}
          onChange={setQuery}
          onRun={handleRunQuery}
          onTogglePiiBlur={() => setPiiBlur((prev) => !prev)}
        />

        {error && (
          <div className="border-b border-rose-800/70 bg-rose-950/60 px-4 py-2 text-xs text-rose-200">
            {error}
          </div>
        )}

        <div className="flex items-center justify-between border-b border-slate-800 bg-slate-900/50 px-4 py-1.5">
          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() => setView("table")}
              className={`inline-flex items-center gap-1.5 rounded px-2.5 py-1 text-xs font-medium ${
                view === "table"
                  ? "bg-slate-800 text-white"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <Table className="h-3.5 w-3.5" />
              Table
            </button>
            <button
              type="button"
              onClick={() => setView("json")}
              className={`inline-flex items-center gap-1.5 rounded px-2.5 py-1 text-xs font-medium ${
                view === "json"
                  ? "bg-slate-800 text-white"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <Braces className="h-3.5 w-3.5" />
              JSON Tree
            </button>
          </div>

          <span className="text-[11px] text-slate-500">
            {selectedConn
              ? `${selectedConn.name} (${isConnected ? "connected" : "disconnected"})`
              : "No active connection"}
          </span>
        </div>

        <div className="min-h-0 flex-1 bg-slate-950">
          {!result ? (
            <div className="flex h-full items-center justify-center p-6 text-sm text-slate-500">
              {isConnected
                ? "Run a query (Ctrl+Enter) to inspect results."
                : "Create or connect a database in the sidebar to begin."}
            </div>
          ) : view === "table" ? (
            <DataTable result={result} piiBlur={piiBlur} />
          ) : (
            <JsonTree result={result} piiBlur={piiBlur} />
          )}
        </div>
      </main>
    </div>
  );
}

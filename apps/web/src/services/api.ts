import type {
  ActivateProjectResult,
  ConnectionConfig,
  ConnectionsResponse,
  CreateConnectionPayload,
  DatabaseEngine,
  InstallStatusResponse,
  LocalEngineSummary,
  ManagedServiceInfo,
  ProjectEnvConfig,
  QueryWithSnapshotResult,
  RollbackReport,
  SchemaInfo,
  SnapshotMetadata,
  StartedLocalEngine,
} from "../types";

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    headers: {
      "Content-Type": "application/json",
      ...init?.headers,
    },
    ...init,
  });

  if (res.status === 204) {
    return undefined as T;
  }

  const text = await res.text();
  const data = text ? JSON.parse(text) : null;

  if (!res.ok) {
    const message =
      data && typeof data === "object" && "error" in data
        ? String((data as { error: unknown }).error)
        : `HTTP ${res.status}`;
    throw new Error(message);
  }
  return data as T;
}

export const api = {
  health: () => request<{ status: string; version: string }>("/api/health"),

  listConnections: () => request<ConnectionsResponse>("/api/connections"),

  createConnection: (payload: CreateConnectionPayload) =>
    request<ConnectionConfig>("/api/connections", {
      method: "POST",
      body: JSON.stringify(payload),
    }),

  testConnection: (payload: CreateConnectionPayload) =>
    request<{ ok: boolean }>("/api/connections/test", {
      method: "POST",
      body: JSON.stringify(payload),
    }),

  deleteConnection: (id: string) =>
    request<void>(`/api/connections/${encodeURIComponent(id)}`, {
      method: "DELETE",
    }),

  connect: (id: string) =>
    request<{ connected: boolean; id: string }>(
      `/api/connections/${encodeURIComponent(id)}/connect`,
      { method: "POST" }
    ),

  disconnect: (id: string) =>
    request<{ connected: boolean; id: string }>(
      `/api/connections/${encodeURIComponent(id)}/disconnect`,
      { method: "POST" }
    ),

  getSchema: (id: string) =>
    request<SchemaInfo>(`/api/connections/${encodeURIComponent(id)}/schema`),

  executeQuery: (
    id: string,
    query: string,
    piiBlur: boolean,
    autoSnapshot = false
  ) =>
    request<QueryWithSnapshotResult>(
      `/api/connections/${encodeURIComponent(id)}/query`,
      {
        method: "POST",
        body: JSON.stringify({
          query,
          pii_blur: piiBlur,
          auto_snapshot: autoSnapshot,
        }),
      }
    ),

  listSnapshots: (connectionId?: string) =>
    request<SnapshotMetadata[]>(
      connectionId
        ? `/api/snapshots?connection_id=${encodeURIComponent(connectionId)}`
        : "/api/snapshots"
    ),

  createSnapshot: (
    connectionId: string,
    label: string,
    sql: string,
    targetTable?: string
  ) =>
    request<SnapshotMetadata>(
      `/api/connections/${encodeURIComponent(connectionId)}/snapshots`,
      {
        method: "POST",
        body: JSON.stringify({ label, sql, target_table: targetTable }),
      }
    ),

  rollbackSnapshot: (connectionId: string, snapshotId: string) =>
    request<RollbackReport>(
      `/api/connections/${encodeURIComponent(connectionId)}/snapshots/${encodeURIComponent(snapshotId)}/rollback`,
      { method: "POST" }
    ),

  listServices: () => request<ManagedServiceInfo[]>("/api/local/services"),

  listLocalEngines: () => request<LocalEngineSummary[]>("/api/local/engines"),

  installLocalEngine: (engine: DatabaseEngine) =>
    request<{ started: boolean; engine: DatabaseEngine }>("/api/local/install", {
      method: "POST",
      body: JSON.stringify({ engine }),
    }),

  getInstallStatus: () => request<InstallStatusResponse>("/api/local/install/status"),

  clearInstallLogs: () =>
    request<{ cleared: boolean }>("/api/local/logs/clear", {
      method: "POST",
    }),

  startLocalEngine: (
    engine: DatabaseEngine,
    port?: number,
    autoConnect = true
  ) =>
    request<StartedLocalEngine>("/api/local/start", {
      method: "POST",
      body: JSON.stringify({ engine, port, auto_connect: autoConnect }),
    }),

  stopService: (id: string) =>
    request<{ stopped: boolean; id: string }>(
      `/api/local/stop/${encodeURIComponent(id)}`,
      { method: "POST" }
    ),

  listProjects: () => request<ProjectEnvConfig[]>("/api/workspace/projects"),

  scanProject: (path: string) =>
    request<ProjectEnvConfig>("/api/workspace/scan", {
      method: "POST",
      body: JSON.stringify({ path }),
    }),

  activateProject: (id: string) =>
    request<ActivateProjectResult>("/api/workspace/activate", {
      method: "POST",
      body: JSON.stringify({ id }),
    }),
};

export function connectWs(
  onMessage: (payload: unknown) => void,
  onStatus?: (open: boolean) => void
): WebSocket {
  const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
  const ws = new WebSocket(`${protocol}//${window.location.host}/api/ws`);
  ws.addEventListener("open", () => onStatus?.(true));
  ws.addEventListener("close", () => onStatus?.(false));
  ws.addEventListener("message", (event) => {
    try {
      onMessage(JSON.parse(String(event.data)));
    } catch {
      onMessage(event.data);
    }
  });
  return ws;
}


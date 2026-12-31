import type {
  ConnectionConfig,
  ConnectionsResponse,
  CreateConnectionPayload,
  DatabaseEngine,
  LocalEngineSummary,
  ManagedServiceInfo,
  QueryResult,
  SchemaInfo,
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

  executeQuery: (id: string, query: string, piiBlur: boolean) =>
    request<QueryResult>(`/api/connections/${encodeURIComponent(id)}/query`, {
      method: "POST",
      body: JSON.stringify({ query, pii_blur: piiBlur }),
    }),

  listServices: () => request<ManagedServiceInfo[]>("/api/local/services"),

  listLocalEngines: () => request<LocalEngineSummary[]>("/api/local/engines"),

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


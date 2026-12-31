export type DatabaseEngine =
  | "sqlite"
  | "maria_db"
  | "my_sql"
  | "postgres"
  | "mongo_db";

export interface ConnectionConfig {
  id: string;
  name: string;
  engine: DatabaseEngine;
  host?: string | null;
  port?: number | null;
  username?: string | null;
  database?: string | null;
  file_path?: string | null;
  uri?: string | null;
}

export interface CreateConnectionPayload {
  name: string;
  engine: DatabaseEngine;
  host?: string;
  port?: number;
  username?: string;
  password?: string;
  database?: string;
  file_path?: string;
  uri?: string;
}

export interface ColumnInfo {
  name: string;
  data_type: string;
  nullable: boolean;
  is_primary_key: boolean;
  foreign_key_table?: string | null;
  foreign_key_column?: string | null;
}

export interface TableInfo {
  schema?: string | null;
  name: string;
  kind: string;
  columns: ColumnInfo[];
}

export interface SchemaInfo {
  database?: string | null;
  tables: TableInfo[];
}

export interface QueryResult {
  columns: string[];
  rows: unknown[][];
  affected_rows: number;
  execution_time_ms: number;
  pii_columns: number[];
}

export interface ConnectionsResponse {
  connections: ConnectionConfig[];
  active_ids: string[];
}

export interface ManagedServiceInfo {
  id: string;
  engine: DatabaseEngine;
  port: number;
  pid?: number | null;
  status: string | { failed: string };
  data_dir?: string | null;
}

export type ConnectionColor =
  | "amber"
  | "emerald"
  | "sky"
  | "indigo"
  | "rose"
  | "violet";

export type ResultViewMode = "table" | "json";

export type WorkspaceTab =
  | {
      id: string;
      title: string;
      kind: "sql";
      query: string;
      result: QueryResult | null;
      resultView: ResultViewMode;
      error: string | null;
    }
  | {
      id: string;
      title: string;
      kind: "table";
      tableName: string;
      subView: "data" | "structure";
      limit: number;
      result: QueryResult | null;
      resultView: ResultViewMode;
      error: string | null;
    };

export interface SavedQuery {
  id: string;
  name: string;
  query: string;
  engine: DatabaseEngine;
  createdAt: string;
}

export interface QueryHistoryItem {
  id: string;
  query: string;
  executedAt: string;
  durationMs: number;
  rowCount: number;
  error?: string;
}

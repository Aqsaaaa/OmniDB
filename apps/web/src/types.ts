export type DatabaseEngine =
  | "sqlite"
  | "maria_db"
  | "my_sql"
  | "postgres"
  | "mongo_db";

export type ActiveSection = "query" | "localhost" | "erd" | "migrator";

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

export interface SnapshotRecord {
  id: string;
  connectionName: string;
  label: string;
  sql: string;
  createdAt: string;
  sizeLabel: string;
}

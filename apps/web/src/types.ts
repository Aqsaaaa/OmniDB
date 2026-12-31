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
  databases?: string[];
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

export interface LocalEngineSummary {
  service_id: string;
  engine: DatabaseEngine;
  display_name: string;
  binary_path?: string | null;
  installed: boolean;
  default_port: number;
  port_available: boolean;
  running: boolean;
  running_port?: number | null;
  pid?: number | null;
  platform_label?: string;
  download_version?: string;
}

export type InstallStatus =
  | "idle"
  | "downloading"
  | "extracting"
  | "done"
  | "failed";

export interface InstallProgress {
  engine: DatabaseEngine;
  status: InstallStatus;
  downloaded_bytes: number;
  total_bytes?: number | null;
  percent?: number | null;
  target_path?: string | null;
  error?: string | null;
}

export interface InstallLogEntry {
  timestamp: string;
  engine: string;
  level: string;
  message: string;
}

export interface InstallStatusResponse {
  progress: InstallProgress[];
  logs: InstallLogEntry[];
}

export interface StartedLocalEngine {
  service: ManagedServiceInfo;
  connection: ConnectionConfig;
  connected: boolean;
}

export interface SnapshotMetadata {
  id: string;
  connection_id: string;
  engine: DatabaseEngine;
  label: string;
  trigger_sql: string;
  created_at: string;
  tables_captured: number;
  rows_captured: number;
  size_bytes: number;
}

export interface RollbackReport {
  snapshot_id: string;
  tables_restored: number;
  rows_restored: number;
}

export interface QueryWithSnapshotResult extends QueryResult {
  snapshot?: SnapshotMetadata;
}

export interface ProjectEnvConfig {
  id: string;
  project_name: string;
  project_dir: string;
  env_path: string;
  engine: DatabaseEngine;
  host: string;
  port: number;
  database: string;
  username: string;
  active: boolean;
}

export interface ActivateProjectResult {
  project: ProjectEnvConfig;
  started: StartedLocalEngine;
}

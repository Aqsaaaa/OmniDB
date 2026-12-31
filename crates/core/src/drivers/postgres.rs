use std::collections::HashMap;
use std::str::FromStr;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::Value;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgRow};
use sqlx::{Column, Connection, PgConnection, PgPool, Row, TypeInfo, ValueRef};

use crate::drivers::{
    split_sql_statements, strip_leading_sql_comments, ColumnInfo, ConnectionConfig,
    DatabaseDriver, DatabaseEngine, QueryResult, SchemaInfo, TableInfo,
};
use crate::error::{OmniError, Result};
use crate::security::pii::detect_pii_columns;

pub struct PostgresDriver {
    pool: PgPool,
    database: Option<String>,
}

impl PostgresDriver {
    pub async fn connect(config: &ConnectionConfig) -> Result<Self> {
        let host = config
            .host
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("127.0.0.1");
        let port = config.port.unwrap_or(5432);
        let username = config
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("postgres");
        let database = config
            .database
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let (opts, target) = if let Some(uri) = config.uri.as_deref().filter(|s| !s.trim().is_empty())
        {
            let trimmed = uri.trim();
            let parsed = PgConnectOptions::from_str(trimmed)
                .map_err(|e| OmniError::Connection(e.to_string()))?;
            (parsed, trimmed.to_string())
        } else {
            let mut opts = PgConnectOptions::new()
                .host(host)
                .port(port)
                .username(username);
            if let Some(pw) = config.password.as_deref() {
                opts = opts.password(pw);
            }
            if let Some(db) = database {
                opts = opts.database(db);
            }
            (opts, format!("{host}:{port}"))
        };

        // Direct probe surfaces real TCP/auth/TLS errors immediately instead of sqlx's generic pool timeout.
        let timeout_dur = Duration::from_secs(8);
        let probe = tokio::time::timeout(timeout_dur, PgConnection::connect_with(&opts))
            .await
            .map_err(|_| {
                OmniError::Connection(format!(
                    "timed out connecting to PostgreSQL at {target} after 8s — check host, port, firewall, or ensure server is running"
                ))
            })?
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        let _ = probe.close().await;

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(timeout_dur)
            .connect_with(opts)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;

        Ok(Self {
            pool,
            database: database.map(str::to_string),
        })
    }
}

fn is_row_returning_pg(query: &str) -> bool {
    let upper = strip_leading_sql_comments(query).to_ascii_uppercase();
    upper.starts_with("SELECT")
        || upper.starts_with("SHOW")
        || upper.starts_with("EXPLAIN")
        || upper.starts_with("WITH")
        || upper.starts_with("VALUES")
        || upper.contains(" RETURNING ")
        || upper.ends_with(" RETURNING *")
}

async fn execute_pg_script(pool: &PgPool, query: &str) -> Result<QueryResult> {
    let start = Instant::now();
    let statements = split_sql_statements(query);
    if statements.is_empty() {
        return Ok(QueryResult::empty(0, 0));
    }

    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| OmniError::Connection(e.to_string()))?;
    let mut total_affected = 0u64;
    let mut last_result: Option<QueryResult> = None;

    for stmt in statements {
        if is_row_returning_pg(&stmt) {
            let rows = sqlx::Executor::fetch_all(&mut *conn, sqlx::query(&stmt))
                .await
                .map_err(|e| OmniError::Query(e.to_string()))?;

            let columns: Vec<String> = rows
                .first()
                .map(|r| r.columns().iter().map(|c| c.name().to_string()).collect())
                .unwrap_or_default();
            let pii_columns = detect_pii_columns(&columns);
            let data_rows: Vec<Vec<Value>> = rows
                .iter()
                .map(|row| (0..columns.len()).map(|i| decode_cell(row, i)).collect())
                .collect();

            last_result = Some(QueryResult {
                columns,
                rows: data_rows,
                affected_rows: total_affected,
                execution_time_ms: start.elapsed().as_millis() as u64,
                pii_columns,
            });
        } else {
            let res = sqlx::Executor::execute(&mut *conn, sqlx::raw_sql(&stmt))
                .await
                .map_err(|e| OmniError::Query(e.to_string()))?;
            total_affected += res.rows_affected();
        }
    }

    let elapsed = start.elapsed().as_millis() as u64;
    Ok(match last_result {
        Some(mut res) => {
            res.affected_rows = total_affected;
            res.execution_time_ms = elapsed;
            res
        }
        None => QueryResult::empty(total_affected, elapsed),
    })
}

fn decode_cell(row: &PgRow, idx: usize) -> Value {
    let raw = match row.try_get_raw(idx) {
        Ok(val) => val,
        Err(_) => return Value::Null,
    };
    if raw.is_null() {
        return Value::Null;
    }
    let type_name = raw.type_info().name().to_ascii_uppercase();
    match type_name.as_str() {
        "BOOL" => row
            .try_get::<bool, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "INT2" => row
            .try_get::<i16, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "INT4" => row
            .try_get::<i32, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "INT8" => row
            .try_get::<i64, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "FLOAT4" => row
            .try_get::<f32, _>(idx)
            .ok()
            .and_then(|v| serde_json::Number::from_f64(v as f64))
            .map(Value::Number)
            .unwrap_or(Value::Null),
        "FLOAT8" => row
            .try_get::<f64, _>(idx)
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        "JSON" | "JSONB" => row.try_get::<Value, _>(idx).unwrap_or(Value::Null),
        "BYTEA" => row
            .try_get::<Vec<u8>, _>(idx)
            .map(|bytes| {
                let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                Value::String(format!("0x{hex}"))
            })
            .unwrap_or(Value::Null),
        _ => {
            if let Ok(s) = row.try_get::<String, _>(idx) {
                Value::String(s)
            } else if let Ok(v) = row.try_get::<Value, _>(idx) {
                v
            } else if let Ok(i) = row.try_get::<i64, _>(idx) {
                Value::from(i)
            } else if let Ok(f) = row.try_get::<f64, _>(idx) {
                serde_json::Number::from_f64(f)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            } else if let Ok(b) = row.try_get::<bool, _>(idx) {
                Value::from(b)
            } else {
                Value::Null
            }
        }
    }
}

#[async_trait]
impl DatabaseDriver for PostgresDriver {
    fn engine(&self) -> DatabaseEngine {
        DatabaseEngine::Postgres
    }

    async fn ping(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        Ok(())
    }

    async fn execute_query(&self, query: &str) -> Result<QueryResult> {
        execute_pg_script(&self.pool, query).await
    }

    async fn list_schema(&self) -> Result<SchemaInfo> {
        let table_rows = sqlx::query(
            "SELECT table_schema, table_name, table_type \
             FROM information_schema.tables \
             WHERE table_schema NOT IN ('pg_catalog', 'information_schema') \
             ORDER BY table_schema, table_name",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| OmniError::Query(e.to_string()))?;

        let col_rows = sqlx::query(
            "SELECT table_schema, table_name, column_name, data_type, is_nullable \
             FROM information_schema.columns \
             WHERE table_schema NOT IN ('pg_catalog', 'information_schema') \
             ORDER BY table_schema, table_name, ordinal_position",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| OmniError::Query(e.to_string()))?;

        let pk_rows = sqlx::query(
            "SELECT tc.table_schema, tc.table_name, kcu.column_name \
             FROM information_schema.table_constraints tc \
             JOIN information_schema.key_column_usage kcu \
               ON tc.constraint_name = kcu.constraint_name \
              AND tc.table_schema = kcu.table_schema \
             WHERE tc.constraint_type = 'PRIMARY KEY'",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let fk_rows = sqlx::query(
            "SELECT tc.table_schema, tc.table_name, kcu.column_name, \
                    ccu.table_name AS foreign_table_name, ccu.column_name AS foreign_column_name \
             FROM information_schema.table_constraints tc \
             JOIN information_schema.key_column_usage kcu \
               ON tc.constraint_name = kcu.constraint_name \
              AND tc.table_schema = kcu.table_schema \
             JOIN information_schema.constraint_column_usage ccu \
               ON ccu.constraint_name = tc.constraint_name \
              AND ccu.table_schema = tc.table_schema \
             WHERE tc.constraint_type = 'FOREIGN KEY'",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let mut pk_set: HashMap<(String, String, String), bool> = HashMap::new();
        for r in pk_rows {
            let s: String = r.get("table_schema");
            let t: String = r.get("table_name");
            let c: String = r.get("column_name");
            pk_set.insert((s, t, c), true);
        }

        let mut fk_map: HashMap<(String, String, String), (String, String)> = HashMap::new();
        for r in fk_rows {
            let s: String = r.get("table_schema");
            let t: String = r.get("table_name");
            let c: String = r.get("column_name");
            let ft: String = r.get("foreign_table_name");
            let fc: String = r.get("foreign_column_name");
            fk_map.insert((s, t, c), (ft, fc));
        }

        let mut cols_by_table: HashMap<(String, String), Vec<ColumnInfo>> = HashMap::new();
        for c in col_rows {
            let s: String = c.get("table_schema");
            let t: String = c.get("table_name");
            let col_name: String = c.get("column_name");
            let data_type: String = c.get("data_type");
            let nullable: String = c.get("is_nullable");
            let key = (s.clone(), t.clone(), col_name.clone());
            let fk = fk_map.get(&key);

            cols_by_table.entry((s, t)).or_default().push(ColumnInfo {
                name: col_name,
                data_type,
                nullable: nullable.eq_ignore_ascii_case("YES"),
                is_primary_key: pk_set.contains_key(&key),
                foreign_key_table: fk.map(|f| f.0.clone()),
                foreign_key_column: fk.map(|f| f.1.clone()),
            });
        }

        let tables = table_rows
            .into_iter()
            .map(|t| {
                let schema: String = t.get("table_schema");
                let name: String = t.get("table_name");
                let kind: String = t.get("table_type");
                let columns = cols_by_table
                    .remove(&(schema.clone(), name.clone()))
                    .unwrap_or_default();
                TableInfo {
                    schema: Some(schema),
                    name,
                    kind: kind.to_ascii_lowercase(),
                    columns,
                }
            })
            .collect();

        let databases: Vec<String> = sqlx::query_scalar::<_, String>(
            "SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_else(|_| self.database.clone().into_iter().collect());

        Ok(SchemaInfo {
            database: self.database.clone(),
            databases,
            tables,
        })
    }

    async fn close(&self) -> Result<()> {
        self.pool.close().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::mysql::MySqlDriver;
    use std::net::TcpListener;

    fn unused_loopback_port() -> u16 {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.local_addr().unwrap().port()
    }

    #[tokio::test]
    async fn postgres_and_mysql_fail_fast_without_generic_pool_timeout() {
        let port = unused_loopback_port();

        let pg_cfg = ConnectionConfig {
            id: "pg-test".into(),
            name: "pg".into(),
            engine: DatabaseEngine::Postgres,
            host: Some("127.0.0.1".into()),
            port: Some(port),
            username: Some("postgres".into()),
            password: None,
            database: Some("postgres".into()),
            file_path: None,
            uri: None,
        };
        let t0 = Instant::now();
        let pg_err = PostgresDriver::connect(&pg_cfg).await.err().unwrap().to_string();
        assert!(t0.elapsed() < Duration::from_secs(3), "pg took {:?}", t0.elapsed());
        assert!(!pg_err.contains("pool timed out"), "unexpected pg err: {pg_err}");

        let my_cfg = ConnectionConfig {
            id: "my-test".into(),
            name: "my".into(),
            engine: DatabaseEngine::MariaDb,
            host: Some("127.0.0.1".into()),
            port: Some(port),
            username: Some("root".into()),
            password: None,
            database: None,
            file_path: None,
            uri: None,
        };
        let t1 = Instant::now();
        let my_err = MySqlDriver::connect(&my_cfg).await.err().unwrap().to_string();
        assert!(t1.elapsed() < Duration::from_secs(3), "mysql took {:?}", t1.elapsed());
        assert!(!my_err.contains("pool timed out"), "unexpected mysql err: {my_err}");
    }
}


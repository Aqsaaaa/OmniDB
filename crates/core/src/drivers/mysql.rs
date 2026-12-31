use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::Value;
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions, MySqlRow};
use sqlx::{Column, Connection, MySqlConnection, MySqlPool, Row, TypeInfo, ValueRef};
use tokio::sync::RwLock;

use crate::drivers::{
    split_sql_statements, strip_leading_sql_comments, ColumnInfo, ConnectionConfig,
    DatabaseDriver, DatabaseEngine, QueryResult, SchemaInfo, TableInfo,
};
use crate::error::{OmniError, Result};
use crate::security::pii::detect_pii_columns;

pub struct MySqlDriver {
    pool: MySqlPool,
    engine: DatabaseEngine,
    active_database: Arc<RwLock<Option<String>>>,
}

fn parse_db_from_uri(uri: &str) -> Option<String> {
    let without_scheme = uri.split_once("://").map(|(_, r)| r).unwrap_or(uri);
    let without_query = without_scheme.split('?').next().unwrap_or(without_scheme);
    let (_, db) = without_query.split_once('/')?;
    let trimmed = db.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn parse_use_database(stmt: &str) -> Option<String> {
    let cleaned = strip_leading_sql_comments(stmt).trim();
    if cleaned.len() < 4 || !cleaned[..4].eq_ignore_ascii_case("USE ") {
        return None;
    }
    let rest = cleaned[4..].trim().trim_end_matches(';').trim();
    if rest.is_empty() {
        return None;
    }
    let token = if rest.starts_with('`') {
        rest.trim_start_matches('`')
            .split('`')
            .next()
            .unwrap_or("")
    } else if rest.starts_with('"') {
        rest.trim_start_matches('"')
            .split('"')
            .next()
            .unwrap_or("")
    } else {
        rest.split_whitespace().next().unwrap_or("")
    };
    let name = token.trim();
    (!name.is_empty()).then(|| name.to_string())
}

impl MySqlDriver {
    pub async fn connect(config: &ConnectionConfig) -> Result<Self> {
        let host = config
            .host
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("127.0.0.1");
        let port = config.port.unwrap_or(3306);
        let username = config
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("root");
        let database = config
            .database
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let (opts, target) = if let Some(uri) = config.uri.as_deref().filter(|s| !s.trim().is_empty())
        {
            let trimmed = uri.trim();
            let parsed = MySqlConnectOptions::from_str(trimmed)
                .map_err(|e| OmniError::Connection(e.to_string()))?;
            (parsed, trimmed.to_string())
        } else {
            let mut opts = MySqlConnectOptions::new()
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
        let probe = tokio::time::timeout(timeout_dur, MySqlConnection::connect_with(&opts))
            .await
            .map_err(|_| {
                OmniError::Connection(format!(
                    "timed out connecting to MySQL/MariaDB at {target} after 8s — check host, port, firewall, or ensure server is running"
                ))
            })?
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        let _ = probe.close().await;

        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(timeout_dur)
            .connect_with(opts)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;

        let initial_db = database
            .map(str::to_string)
            .or_else(|| config.uri.as_deref().and_then(parse_db_from_uri));

        Ok(Self {
            pool,
            engine: config.engine,
            active_database: Arc::new(RwLock::new(initial_db)),
        })
    }
}

fn is_row_returning_mysql(query: &str) -> bool {
    let upper = strip_leading_sql_comments(query).to_ascii_uppercase();
    upper.starts_with("SELECT")
        || upper.starts_with("SHOW")
        || upper.starts_with("DESCRIBE")
        || upper.starts_with("DESC ")
        || upper.starts_with("EXPLAIN")
        || upper.starts_with("WITH")
}

async fn execute_mysql_script(
    pool: &MySqlPool,
    active_database: &Arc<RwLock<Option<String>>>,
    query: &str,
) -> Result<QueryResult> {
    let start = Instant::now();
    let statements = split_sql_statements(query);
    if statements.is_empty() {
        return Ok(QueryResult::empty(0, 0));
    }

    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| OmniError::Connection(e.to_string()))?;

    if let Some(db) = active_database.read().await.clone() {
        let use_sql = format!("USE `{}`", db.replace('`', "``"));
        let _ = sqlx::Executor::execute(&mut *conn, sqlx::raw_sql(&use_sql)).await;
    }

    let mut total_affected = 0u64;
    let mut last_result: Option<QueryResult> = None;

    for stmt in statements {
        if is_row_returning_mysql(&stmt) {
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
            if let Some(new_db) = parse_use_database(&stmt) {
                *active_database.write().await = Some(new_db);
            }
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

fn decode_cell(row: &MySqlRow, idx: usize) -> Value {
    let raw = match row.try_get_raw(idx) {
        Ok(val) => val,
        Err(_) => return Value::Null,
    };
    if raw.is_null() {
        return Value::Null;
    }
    let type_name = raw.type_info().name().to_ascii_uppercase();
    match type_name.as_str() {
        "BOOLEAN" | "BOOL" => row
            .try_get::<bool, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "TINYINT" | "SMALLINT" | "MEDIUMINT" | "INT" | "BIGINT" => row
            .try_get::<i64, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "TINYINT UNSIGNED" | "SMALLINT UNSIGNED" | "MEDIUMINT UNSIGNED" | "INT UNSIGNED"
        | "BIGINT UNSIGNED" => row
            .try_get::<u64, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "FLOAT" | "DOUBLE" => row
            .try_get::<f64, _>(idx)
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        "JSON" => row
            .try_get::<Value, _>(idx)
            .unwrap_or(Value::Null),
        "BINARY" | "VARBINARY" | "TINYBLOB" | "BLOB" | "MEDIUMBLOB" | "LONGBLOB" => row
            .try_get::<Vec<u8>, _>(idx)
            .map(|bytes| {
                let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                Value::String(format!("0x{hex}"))
            })
            .unwrap_or(Value::Null),
        _ => {
            if let Ok(s) = row.try_get::<String, _>(idx) {
                Value::String(s)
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
impl DatabaseDriver for MySqlDriver {
    fn engine(&self) -> DatabaseEngine {
        self.engine
    }

    async fn ping(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        Ok(())
    }

    async fn execute_query(&self, query: &str) -> Result<QueryResult> {
        execute_mysql_script(&self.pool, &self.active_database, query).await
    }

    async fn list_schema(&self) -> Result<SchemaInfo> {
        let databases: Vec<String> = sqlx::query_scalar::<_, String>(
            "SELECT SCHEMA_NAME FROM information_schema.SCHEMATA \
             WHERE SCHEMA_NAME NOT IN ('information_schema', 'mysql', 'performance_schema', 'sys') \
             ORDER BY SCHEMA_NAME",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let active_db = self.active_database.read().await.clone();

        let (table_rows, col_rows, fk_rows) = if let Some(ref db) = active_db {
            let tables = sqlx::query(
                "SELECT TABLE_SCHEMA, TABLE_NAME, TABLE_TYPE FROM information_schema.TABLES \
                 WHERE TABLE_SCHEMA = ? ORDER BY TABLE_NAME",
            )
            .bind(db)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| OmniError::Query(e.to_string()))?;

            let cols = sqlx::query(
                "SELECT TABLE_SCHEMA, TABLE_NAME, COLUMN_NAME, DATA_TYPE, IS_NULLABLE, COLUMN_KEY \
                 FROM information_schema.COLUMNS \
                 WHERE TABLE_SCHEMA = ? \
                 ORDER BY TABLE_NAME, ORDINAL_POSITION",
            )
            .bind(db)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| OmniError::Query(e.to_string()))?;

            let fks = sqlx::query(
                "SELECT TABLE_SCHEMA, TABLE_NAME, COLUMN_NAME, REFERENCED_TABLE_NAME, REFERENCED_COLUMN_NAME \
                 FROM information_schema.KEY_COLUMN_USAGE \
                 WHERE TABLE_SCHEMA = ? AND REFERENCED_TABLE_NAME IS NOT NULL",
            )
            .bind(db)
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default();

            (tables, cols, fks)
        } else {
            let tables = sqlx::query(
                "SELECT TABLE_SCHEMA, TABLE_NAME, TABLE_TYPE FROM information_schema.TABLES \
                 WHERE TABLE_SCHEMA NOT IN ('information_schema', 'mysql', 'performance_schema', 'sys') \
                 ORDER BY TABLE_SCHEMA, TABLE_NAME",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| OmniError::Query(e.to_string()))?;

            let cols = sqlx::query(
                "SELECT TABLE_SCHEMA, TABLE_NAME, COLUMN_NAME, DATA_TYPE, IS_NULLABLE, COLUMN_KEY \
                 FROM information_schema.COLUMNS \
                 WHERE TABLE_SCHEMA NOT IN ('information_schema', 'mysql', 'performance_schema', 'sys') \
                 ORDER BY TABLE_SCHEMA, TABLE_NAME, ORDINAL_POSITION",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| OmniError::Query(e.to_string()))?;

            let fks = sqlx::query(
                "SELECT TABLE_SCHEMA, TABLE_NAME, COLUMN_NAME, REFERENCED_TABLE_NAME, REFERENCED_COLUMN_NAME \
                 FROM information_schema.KEY_COLUMN_USAGE \
                 WHERE TABLE_SCHEMA NOT IN ('information_schema', 'mysql', 'performance_schema', 'sys') \
                   AND REFERENCED_TABLE_NAME IS NOT NULL",
            )
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default();

            (tables, cols, fks)
        };

        let mut fk_map: HashMap<(String, String, String), (String, String)> = HashMap::new();
        for fk in fk_rows {
            let s: String = fk.get("TABLE_SCHEMA");
            let t: String = fk.get("TABLE_NAME");
            let c: String = fk.get("COLUMN_NAME");
            let rt: String = fk.get("REFERENCED_TABLE_NAME");
            let rc: String = fk.get("REFERENCED_COLUMN_NAME");
            fk_map.insert((s, t, c), (rt, rc));
        }

        let mut cols_by_table: HashMap<(String, String), Vec<ColumnInfo>> = HashMap::new();
        for c in col_rows {
            let s_name: String = c.get("TABLE_SCHEMA");
            let t_name: String = c.get("TABLE_NAME");
            let col_name: String = c.get("COLUMN_NAME");
            let data_type: String = c.get("DATA_TYPE");
            let nullable: String = c.get("IS_NULLABLE");
            let key: String = c.get("COLUMN_KEY");
            let fk = fk_map.get(&(s_name.clone(), t_name.clone(), col_name.clone()));

            cols_by_table
                .entry((s_name, t_name))
                .or_default()
                .push(ColumnInfo {
                    name: col_name,
                    data_type,
                    nullable: nullable.eq_ignore_ascii_case("YES"),
                    is_primary_key: key.eq_ignore_ascii_case("PRI"),
                    foreign_key_table: fk.map(|f| f.0.clone()),
                    foreign_key_column: fk.map(|f| f.1.clone()),
                });
        }

        let tables = table_rows
            .into_iter()
            .map(|t| {
                let schema_name: String = t.get("TABLE_SCHEMA");
                let name: String = t.get("TABLE_NAME");
                let kind: String = t.get("TABLE_TYPE");
                let columns = cols_by_table
                    .remove(&(schema_name.clone(), name.clone()))
                    .unwrap_or_default();
                TableInfo {
                    schema: Some(schema_name),
                    name,
                    kind: kind.to_ascii_lowercase(),
                    columns,
                }
            })
            .collect();

        Ok(SchemaInfo {
            database: active_db,
            databases,
            tables,
        })
    }

    async fn close(&self) -> Result<()> {
        self.pool.close().await;
        Ok(())
    }
}


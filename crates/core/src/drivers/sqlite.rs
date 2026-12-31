use std::collections::HashMap;
use std::str::FromStr;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::Value;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteRow};
use sqlx::{Column, Row, SqlitePool, TypeInfo, ValueRef};

use crate::drivers::{
    ColumnInfo, ConnectionConfig, DatabaseDriver, DatabaseEngine, QueryResult, SchemaInfo,
    TableInfo,
};
use crate::error::{OmniError, Result};
use crate::security::pii::detect_pii_columns;

pub struct SqliteDriver {
    pool: SqlitePool,
    database: Option<String>,
}

impl SqliteDriver {
    pub async fn connect(config: &ConnectionConfig) -> Result<Self> {
        let target = config
            .uri
            .as_deref()
            .or(config.file_path.as_deref())
            .or(config.database.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                OmniError::InvalidInput("sqlite connection requires file_path, uri, or database".into())
            })?;

        let opts = if target == ":memory:" {
            SqliteConnectOptions::new()
                .in_memory(true)
                .create_if_missing(true)
        } else if target.starts_with("sqlite:") {
            SqliteConnectOptions::from_str(target)
                .map_err(|e| OmniError::Connection(e.to_string()))?
                .create_if_missing(true)
        } else {
            SqliteConnectOptions::new()
                .filename(target)
                .create_if_missing(true)
        };

        let max_conns = if target == ":memory:" { 1 } else { 5 };
        let pool = SqlitePoolOptions::new()
            .max_connections(max_conns)
            .acquire_timeout(Duration::from_secs(8))
            .connect_with(opts)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;

        Ok(Self {
            pool,
            database: Some(target.to_string()),
        })
    }
}

fn is_row_returning_sql(query: &str) -> bool {
    let trimmed = query.trim_start();
    let upper = trimmed.to_ascii_uppercase();
    upper.starts_with("SELECT")
        || upper.starts_with("PRAGMA")
        || upper.starts_with("EXPLAIN")
        || upper.starts_with("WITH")
        || upper.starts_with("VALUES")
        || upper.contains(" RETURNING ")
        || upper.ends_with(" RETURNING *")
}

fn decode_cell(row: &SqliteRow, idx: usize) -> Value {
    let raw = match row.try_get_raw(idx) {
        Ok(val) => val,
        Err(_) => return Value::Null,
    };
    if raw.is_null() {
        return Value::Null;
    }
    let type_name = raw.type_info().name().to_ascii_uppercase();
    match type_name.as_str() {
        "INTEGER" => row
            .try_get::<i64, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "REAL" => row
            .try_get::<f64, _>(idx)
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        "BOOLEAN" => row
            .try_get::<bool, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null),
        "BLOB" => row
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
            } else if let Ok(bytes) = row.try_get::<Vec<u8>, _>(idx) {
                let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                Value::String(format!("0x{hex}"))
            } else {
                Value::Null
            }
        }
    }
}

fn quote_sqlite_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

#[async_trait]
impl DatabaseDriver for SqliteDriver {
    fn engine(&self) -> DatabaseEngine {
        DatabaseEngine::Sqlite
    }

    async fn ping(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        Ok(())
    }

    async fn execute_query(&self, query: &str) -> Result<QueryResult> {
        let start = Instant::now();
        if is_row_returning_sql(query) {
            let rows = sqlx::query(query)
                .fetch_all(&self.pool)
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

            Ok(QueryResult {
                columns,
                rows: data_rows,
                affected_rows: 0,
                execution_time_ms: start.elapsed().as_millis() as u64,
                pii_columns,
            })
        } else {
            let res = sqlx::query(query)
                .execute(&self.pool)
                .await
                .map_err(|e| OmniError::Query(e.to_string()))?;
            Ok(QueryResult::empty(
                res.rows_affected(),
                start.elapsed().as_millis() as u64,
            ))
        }
    }

    async fn list_schema(&self) -> Result<SchemaInfo> {
        let table_rows = sqlx::query(
            "SELECT name, type FROM sqlite_master \
             WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%' \
             ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| OmniError::Query(e.to_string()))?;

        let mut tables = Vec::with_capacity(table_rows.len());
        for t in table_rows {
            let name: String = t.get("name");
            let kind: String = t.get("type");
            let quoted = quote_sqlite_ident(&name);

            let fk_rows = sqlx::query(&format!("PRAGMA foreign_key_list({quoted})"))
                .fetch_all(&self.pool)
                .await
                .unwrap_or_default();
            let mut fk_map: HashMap<String, (String, String)> = HashMap::new();
            for fk in fk_rows {
                let from_col: String = fk.get("from");
                let ref_table: String = fk.get("table");
                let ref_col: String = fk.get("to");
                fk_map.insert(from_col, (ref_table, ref_col));
            }

            let col_rows = sqlx::query(&format!("PRAGMA table_info({quoted})"))
                .fetch_all(&self.pool)
                .await
                .map_err(|e| OmniError::Query(e.to_string()))?;

            let columns = col_rows
                .into_iter()
                .map(|c| {
                    let col_name: String = c.get("name");
                    let data_type: String = c.get("type");
                    let notnull: i64 = c.get("notnull");
                    let pk: i64 = c.get("pk");
                    let fk = fk_map.get(&col_name);
                    ColumnInfo {
                        name: col_name,
                        data_type,
                        nullable: notnull == 0 && pk == 0,
                        is_primary_key: pk > 0,
                        foreign_key_table: fk.map(|f| f.0.clone()),
                        foreign_key_column: fk.map(|f| f.1.clone()),
                    }
                })
                .collect();

            tables.push(TableInfo {
                schema: None,
                name,
                kind,
                columns,
            });
        }

        Ok(SchemaInfo {
            database: self.database.clone(),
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
    use serde_json::json;

    #[tokio::test]
    async fn executes_crud_detects_pii_and_lists_schema() {
        let cfg = ConnectionConfig {
            id: "mem".into(),
            name: "Memory".into(),
            engine: DatabaseEngine::Sqlite,
            host: None,
            port: None,
            username: None,
            password: None,
            database: None,
            file_path: Some(":memory:".into()),
            uri: None,
        };
        let driver = SqliteDriver::connect(&cfg).await.unwrap();
        driver.ping().await.unwrap();

        driver
            .execute_query(
                "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT)",
            )
            .await
            .unwrap();
        driver
            .execute_query(
                "CREATE TABLE orders (id INTEGER PRIMARY KEY, user_id INTEGER, FOREIGN KEY (user_id) REFERENCES users(id))",
            )
            .await
            .unwrap();
        let inserted = driver
            .execute_query("INSERT INTO users (id, name, email) VALUES (1, 'Budi', 'budi@example.com')")
            .await
            .unwrap();
        assert_eq!(inserted.affected_rows, 1);

        let res = driver
            .execute_query("SELECT id, name, email FROM users")
            .await
            .unwrap();
        assert_eq!(res.columns, vec!["id", "name", "email"]);
        assert_eq!(res.rows, vec![vec![json!(1), json!("Budi"), json!("budi@example.com")]]);
        assert_eq!(res.pii_columns, vec![2]);

        let schema = driver.list_schema().await.unwrap();
        assert_eq!(schema.tables.len(), 2);
        let orders = schema.tables.iter().find(|t| t.name == "orders").unwrap();
        let user_id_col = orders.columns.iter().find(|c| c.name == "user_id").unwrap();
        assert_eq!(user_id_col.foreign_key_table.as_deref(), Some("users"));
        assert_eq!(user_id_col.foreign_key_column.as_deref(), Some("id"));

        driver.close().await.unwrap();
    }
}


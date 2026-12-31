use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::drivers::{DatabaseDriver, DatabaseEngine, TableInfo};
use crate::error::{OmniError, Result};

const MAX_ROWS_PER_TABLE: usize = 5_000;

/// Kind of destructive SQL statement flagged before execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DestructiveKind {
    Drop,
    Truncate,
    DeleteWithoutWhere,
    UpdateWithoutWhere,
}

/// Detection metadata returned when a SQL query risks irreversible data loss.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DestructiveQueryInfo {
    pub kind: DestructiveKind,
    pub badge: String,
    pub target_table: Option<String>,
    pub statement: String,
}

/// Public summary of a captured Time-Travel Snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    pub id: String,
    pub connection_id: String,
    pub engine: DatabaseEngine,
    pub label: String,
    pub trigger_sql: String,
    pub created_at: String,
    pub tables_captured: usize,
    pub rows_captured: usize,
    pub size_bytes: usize,
}

/// Summary returned after restoring a database from a snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackReport {
    pub snapshot_id: String,
    pub tables_restored: usize,
    pub rows_restored: usize,
}

#[derive(Debug, Clone)]
struct TableSnapshot {
    name: String,
    create_ddl: Option<String>,
    columns: Vec<String>,
    rows: Vec<Vec<Value>>,
}

#[derive(Debug, Clone)]
struct SnapshotData {
    meta: SnapshotMetadata,
    tables: Vec<TableSnapshot>,
}

fn strip_sql_comments(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '-' && chars[i + 1] == '-' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if i + 1 < chars.len() && chars[i] == '/' && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn clean_ident_token(raw: &str) -> String {
    let cleaned = raw
        .trim()
        .trim_end_matches(';')
        .trim_matches(|c| matches!(c, '"' | '`' | '[' | ']'));
    cleaned
        .rsplit('.')
        .next()
        .unwrap_or(cleaned)
        .trim_matches(|c| matches!(c, '"' | '`' | '[' | ']'))
        .to_string()
}

fn extract_table_after<'a>(tokens: &[&'a str], start_idx: usize) -> Option<String> {
    let mut idx = start_idx;
    while idx < tokens.len() {
        let up = tokens[idx].to_ascii_uppercase();
        if matches!(up.as_str(), "IF" | "EXISTS" | "TABLE" | "ONLY") {
            idx += 1;
            continue;
        }
        return Some(clean_ident_token(tokens[idx]));
    }
    None
}

/// Detects `DROP`, `TRUNCATE`, `DELETE FROM` without `WHERE`, and `UPDATE` without `WHERE`.
pub fn detect_destructive_query(sql: &str) -> Option<DestructiveQueryInfo> {
    let stripped = strip_sql_comments(sql);
    for stmt in stripped.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let tokens: Vec<&str> = stmt.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        let first = tokens[0].to_ascii_uppercase();
        let upper_all = stmt.to_ascii_uppercase();

        if first == "DROP" && tokens.len() >= 2 {
            let obj = tokens[1].to_ascii_uppercase();
            if matches!(obj.as_str(), "TABLE" | "VIEW" | "INDEX" | "SCHEMA" | "DATABASE") {
                let target_table = (obj == "TABLE")
                    .then(|| extract_table_after(&tokens, 2))
                    .flatten();
                return Some(DestructiveQueryInfo {
                    kind: DestructiveKind::Drop,
                    badge: format!("DROP {obj}"),
                    target_table,
                    statement: stmt.to_string(),
                });
            }
        } else if first == "TRUNCATE" {
            let target_table = extract_table_after(&tokens, 1);
            return Some(DestructiveQueryInfo {
                kind: DestructiveKind::Truncate,
                badge: "TRUNCATE TABLE".to_string(),
                target_table,
                statement: stmt.to_string(),
            });
        } else if first == "DELETE"
            && tokens
                .get(1)
                .is_some_and(|t| t.eq_ignore_ascii_case("FROM"))
            && !upper_all.contains(" WHERE ")
            && !upper_all.contains("\nWHERE ")
            && !upper_all.ends_with(" WHERE")
        {
            let target_table = extract_table_after(&tokens, 2);
            return Some(DestructiveQueryInfo {
                kind: DestructiveKind::DeleteWithoutWhere,
                badge: "DELETE WITHOUT WHERE".to_string(),
                target_table,
                statement: stmt.to_string(),
            });
        } else if first == "UPDATE"
            && upper_all.contains(" SET ")
            && !upper_all.contains(" WHERE ")
            && !upper_all.contains("\nWHERE ")
        {
            let target_table = extract_table_after(&tokens, 1);
            return Some(DestructiveQueryInfo {
                kind: DestructiveKind::UpdateWithoutWhere,
                badge: "UPDATE WITHOUT WHERE".to_string(),
                target_table,
                statement: stmt.to_string(),
            });
        }
    }
    None
}

fn quote_ident(engine: DatabaseEngine, ident: &str) -> String {
    match engine {
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => {
            format!("`{}`", ident.replace('`', "``"))
        }
        _ => format!("\"{}\"", ident.replace('"', "\"\"")),
    }
}

fn sql_literal(val: &Value) -> String {
    match val {
        Value::Null => "NULL".to_string(),
        Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => format!("'{}'", s.replace('\'', "''")),
        other => format!("'{}'", other.to_string().replace('\'', "''")),
    }
}

fn build_create_ddl(engine: DatabaseEngine, table: &TableInfo) -> String {
    let cols: Vec<String> = table
        .columns
        .iter()
        .map(|col| {
            let mut def = format!(
                "{} {}",
                quote_ident(engine, &col.name),
                if col.data_type.trim().is_empty() {
                    "TEXT"
                } else {
                    col.data_type.as_str()
                }
            );
            if col.is_primary_key {
                def.push_str(" PRIMARY KEY");
            }
            if !col.nullable && !col.is_primary_key {
                def.push_str(" NOT NULL");
            }
            def
        })
        .collect();
    format!(
        "CREATE TABLE IF NOT EXISTS {} ({});",
        quote_ident(engine, &table.name),
        cols.join(", ")
    )
}

/// In-memory Time-Travel Snapshot store supporting auto-snapshot and 1-click rollback.
// ponytail: snapshots live in memory for MVP -> persist compressed snapshots (zstd) on disk under ~/.local/share/omnidb/snapshots
#[derive(Clone, Default)]
pub struct SnapshotManager {
    snapshots: Arc<RwLock<Vec<SnapshotData>>>,
}

impl SnapshotManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Captures DDL and up to `MAX_ROWS_PER_TABLE` rows per selected table.
    pub async fn capture(
        &self,
        connection_id: &str,
        driver: &dyn DatabaseDriver,
        label: &str,
        trigger_sql: &str,
        target_table: Option<&str>,
    ) -> Result<SnapshotMetadata> {
        let engine = driver.engine();
        if engine == DatabaseEngine::MongoDb {
            return Err(OmniError::UnsupportedEngine(
                "snapshot rollback currently supports SQL drivers only".into(),
            ));
        }

        let schema = driver.list_schema().await?;
        let selected_tables: Vec<&TableInfo> = schema
            .tables
            .iter()
            .filter(|t| t.kind.eq_ignore_ascii_case("table") || t.kind.eq_ignore_ascii_case("base table"))
            .filter(|t| match target_table {
                Some(target) => t.name.eq_ignore_ascii_case(target),
                None => true,
            })
            .collect();

        let mut captured_tables = Vec::with_capacity(selected_tables.len());
        let mut total_rows = 0usize;
        let mut total_bytes = 0usize;

        for tbl in selected_tables {
            let create_ddl = if engine == DatabaseEngine::Sqlite {
                let escaped = tbl.name.replace('\'', "''");
                let ddl_q = format!(
                    "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = '{escaped}'"
                );
                driver
                    .execute_query(&ddl_q)
                    .await
                    .ok()
                    .and_then(|r| r.rows.first().and_then(|row| row.first().cloned()))
                    .and_then(|v| v.as_str().map(str::to_string))
            } else {
                Some(build_create_ddl(engine, tbl))
            };

            let data_q = format!(
                "SELECT * FROM {} LIMIT {MAX_ROWS_PER_TABLE}",
                quote_ident(engine, &tbl.name)
            );
            let res = driver.execute_query(&data_q).await?;
            total_rows += res.rows.len();
            total_bytes += serde_json::to_vec(&res.rows).map(|b| b.len()).unwrap_or(0);
            if let Some(ddl) = &create_ddl {
                total_bytes += ddl.len();
            }

            captured_tables.push(TableSnapshot {
                name: tbl.name.clone(),
                create_ddl,
                columns: if res.columns.is_empty() {
                    tbl.columns.iter().map(|c| c.name.clone()).collect()
                } else {
                    res.columns
                },
                rows: res.rows,
            });
        }

        let mut store = self.snapshots.write().await;
        let id = format!("snap_{:03}", store.len() + 1);
        let meta = SnapshotMetadata {
            id,
            connection_id: connection_id.to_string(),
            engine,
            label: if label.trim().is_empty() {
                "Manual snapshot".to_string()
            } else {
                label.trim().to_string()
            },
            trigger_sql: trigger_sql.to_string(),
            created_at: {
                let secs = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let h = (secs / 3600) % 24;
                let m = (secs / 60) % 60;
                let s = secs % 60;
                format!("{h:02}:{m:02}:{s:02} UTC")
            },
            tables_captured: captured_tables.len(),
            rows_captured: total_rows,
            size_bytes: total_bytes,
        };
        store.push(SnapshotData {
            meta: meta.clone(),
            tables: captured_tables,
        });
        Ok(meta)
    }

    /// Returns snapshots newest-first, optionally filtered by connection ID.
    pub async fn list(&self, connection_id: Option<&str>) -> Vec<SnapshotMetadata> {
        let store = self.snapshots.read().await;
        store
            .iter()
            .rev()
            .filter(|s| match connection_id {
                Some(id) => s.meta.connection_id == id,
                None => true,
            })
            .map(|s| s.meta.clone())
            .collect()
    }

    /// Restores captured tables and rows from `snapshot_id` onto `driver`.
    pub async fn rollback(
        &self,
        snapshot_id: &str,
        driver: &dyn DatabaseDriver,
    ) -> Result<RollbackReport> {
        let snap = {
            let store = self.snapshots.read().await;
            store
                .iter()
                .find(|s| s.meta.id == snapshot_id)
                .cloned()
                .ok_or_else(|| OmniError::NotFound(format!("snapshot '{snapshot_id}'")))?
        };

        let engine = driver.engine();
        let mut tables_restored = 0usize;
        let mut rows_restored = 0usize;

        for tbl in &snap.tables {
            if let Some(ddl) = &tbl.create_ddl {
                let safe_ddl = if ddl.to_ascii_uppercase().contains("IF NOT EXISTS") {
                    ddl.clone()
                } else {
                    ddl.replacen("CREATE TABLE ", "CREATE TABLE IF NOT EXISTS ", 1)
                };
                driver.execute_query(&safe_ddl).await?;
            }

            let quoted_table = quote_ident(engine, &tbl.name);
            driver
                .execute_query(&format!("DELETE FROM {quoted_table};"))
                .await?;

            if !tbl.columns.is_empty() {
                let quoted_cols = tbl
                    .columns
                    .iter()
                    .map(|c| quote_ident(engine, c))
                    .collect::<Vec<_>>()
                    .join(", ");
                for row in &tbl.rows {
                    let values = row.iter().map(sql_literal).collect::<Vec<_>>().join(", ");
                    let insert = format!(
                        "INSERT INTO {quoted_table} ({quoted_cols}) VALUES ({values});"
                    );
                    driver.execute_query(&insert).await?;
                    rows_restored += 1;
                }
            }
            tables_restored += 1;
        }

        Ok(RollbackReport {
            snapshot_id: snapshot_id.to_string(),
            tables_restored,
            rows_restored,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::{ConnectionConfig, sqlite::SqliteDriver};
    use serde_json::json;

    async fn memory_sqlite() -> SqliteDriver {
        let cfg = ConnectionConfig {
            id: "snap-test".into(),
            name: "Snap Test".into(),
            engine: DatabaseEngine::Sqlite,
            host: None,
            port: None,
            username: None,
            password: None,
            database: None,
            file_path: Some(":memory:".into()),
            uri: None,
        };
        SqliteDriver::connect(&cfg).await.unwrap()
    }

    #[test]
    fn detects_destructive_queries_and_ignores_safe_where() {
        let del = detect_destructive_query("DELETE FROM users;").unwrap();
        assert_eq!(del.kind, DestructiveKind::DeleteWithoutWhere);
        assert_eq!(del.target_table.as_deref(), Some("users"));

        let tr = detect_destructive_query("-- wipe\nTRUNCATE TABLE \"public\".\"invoices\";").unwrap();
        assert_eq!(tr.kind, DestructiveKind::Truncate);
        assert_eq!(tr.target_table.as_deref(), Some("invoices"));

        let dr = detect_destructive_query("DROP TABLE IF EXISTS logs;").unwrap();
        assert_eq!(dr.kind, DestructiveKind::Drop);
        assert_eq!(dr.target_table.as_deref(), Some("logs"));

        assert!(detect_destructive_query("DELETE FROM users WHERE id = 1;").is_none());
        assert!(detect_destructive_query("UPDATE users SET role = 'admin' WHERE id = 1;").is_none());
        assert!(detect_destructive_query("SELECT * FROM users;").is_none());
    }

    #[tokio::test]
    async fn auto_snapshots_and_rolls_back_delete_without_where() {
        let driver = memory_sqlite().await;
        driver
            .execute_query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT);")
            .await
            .unwrap();
        driver
            .execute_query("INSERT INTO users VALUES (1, 'Alya'), (2, 'Budi');")
            .await
            .unwrap();

        let mgr = SnapshotManager::new();
        let meta = mgr
            .capture("snap-test", &driver, "Before DELETE", "DELETE FROM users;", Some("users"))
            .await
            .unwrap();
        assert_eq!(meta.tables_captured, 1);
        assert_eq!(meta.rows_captured, 2);

        driver.execute_query("DELETE FROM users;").await.unwrap();
        let after_del = driver.execute_query("SELECT * FROM users;").await.unwrap();
        assert!(after_del.rows.is_empty());

        let report = mgr.rollback(&meta.id, &driver).await.unwrap();
        assert_eq!(report.tables_restored, 1);
        assert_eq!(report.rows_restored, 2);

        let restored = driver
            .execute_query("SELECT id, name FROM users ORDER BY id;")
            .await
            .unwrap();
        assert_eq!(
            restored.rows,
            vec![vec![json!(1), json!("Alya")], vec![json!(2), json!("Budi")]]
        );
    }

    #[tokio::test]
    async fn auto_snapshots_and_rolls_back_drop_table() {
        let driver = memory_sqlite().await;
        driver
            .execute_query("CREATE TABLE orders (id INTEGER PRIMARY KEY, item TEXT);")
            .await
            .unwrap();
        driver
            .execute_query("INSERT INTO orders VALUES (10, 'License');")
            .await
            .unwrap();

        let mgr = SnapshotManager::new();
        let meta = mgr
            .capture("snap-test", &driver, "Before DROP", "DROP TABLE orders;", Some("orders"))
            .await
            .unwrap();
        driver.execute_query("DROP TABLE orders;").await.unwrap();
        assert!(driver.execute_query("SELECT * FROM orders;").await.is_err());

        mgr.rollback(&meta.id, &driver).await.unwrap();
        let restored = driver.execute_query("SELECT id, item FROM orders;").await.unwrap();
        assert_eq!(restored.rows, vec![vec![json!(10), json!("License")]]);
    }
}

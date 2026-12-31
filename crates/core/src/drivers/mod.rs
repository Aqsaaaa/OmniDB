pub mod mongo;
pub mod mysql;
pub mod postgres;
pub mod sqlite;

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Result;

/// Supported database engines across OmniDB clients and local manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseEngine {
    Sqlite,
    MariaDb,
    MySql,
    Postgres,
    MongoDb,
}

impl std::fmt::Display for DatabaseEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::Sqlite => "sqlite",
            Self::MariaDb => "maria_db",
            Self::MySql => "my_sql",
            Self::Postgres => "postgres",
            Self::MongoDb => "mongo_db",
        };
        f.write_str(label)
    }
}

/// User-supplied connection parameters for any supported database engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    pub id: String,
    pub name: String,
    pub engine: DatabaseEngine,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
    pub database: Option<String>,
    pub file_path: Option<String>,
    pub uri: Option<String>,
}

/// Column metadata returned by schema inspection (used by sidebar, ERD, and diff).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub is_primary_key: bool,
    pub foreign_key_table: Option<String>,
    pub foreign_key_column: Option<String>,
}

/// Table or collection metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub schema: Option<String>,
    pub name: String,
    pub kind: String,
    pub columns: Vec<ColumnInfo>,
}

/// Complete schema snapshot for an active connection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaInfo {
    pub database: Option<String>,
    #[serde(default)]
    pub databases: Vec<String>,
    pub tables: Vec<TableInfo>,
}

/// Normalized result returned by every database driver.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub affected_rows: u64,
    pub execution_time_ms: u64,
    pub pii_columns: Vec<usize>,
}

impl QueryResult {
    pub fn empty(affected_rows: u64, execution_time_ms: u64) -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            affected_rows,
            execution_time_ms,
            pii_columns: Vec::new(),
        }
    }
}

/// Universal async contract implemented by SQL and NoSQL drivers.
#[async_trait]
pub trait DatabaseDriver: Send + Sync {
    fn engine(&self) -> DatabaseEngine;
    async fn ping(&self) -> Result<()>;
    async fn execute_query(&self, query: &str) -> Result<QueryResult>;
    async fn list_schema(&self) -> Result<SchemaInfo>;
    async fn close(&self) -> Result<()>;
}

/// Instantiate and connect a driver matching `config.engine`.
pub async fn connect_driver(config: &ConnectionConfig) -> Result<Arc<dyn DatabaseDriver>> {
    match config.engine {
        DatabaseEngine::Sqlite => Ok(Arc::new(sqlite::SqliteDriver::connect(config).await?)),
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => {
            Ok(Arc::new(mysql::MySqlDriver::connect(config).await?))
        }
        DatabaseEngine::Postgres => Ok(Arc::new(postgres::PostgresDriver::connect(config).await?)),
        DatabaseEngine::MongoDb => Ok(Arc::new(mongo::MongoDriver::connect(config).await?)),
    }
}

/// Strip leading whitespace and SQL comments (`-- ...`, `# ...`, `/* ... */`).
pub fn strip_leading_sql_comments(sql: &str) -> &str {
    let mut s = sql;
    loop {
        s = s.trim_start();
        if let Some(rest) = s.strip_prefix("--") {
            s = rest.split_once('\n').map(|(_, after)| after).unwrap_or("");
        } else if let Some(rest) = s.strip_prefix('#') {
            s = rest.split_once('\n').map(|(_, after)| after).unwrap_or("");
        } else if let Some(rest) = s.strip_prefix("/*") {
            s = rest.split_once("*/").map(|(_, after)| after).unwrap_or("");
        } else {
            return s;
        }
    }
}

fn match_dollar_tag(bytes: &[u8], start: usize) -> Option<&[u8]> {
    if bytes.get(start) != Some(&b'$') {
        return None;
    }
    let mut j = start + 1;
    while j < bytes.len() {
        let b = bytes[j];
        if b == b'$' {
            return Some(&bytes[start..=j]);
        }
        if b.is_ascii_alphanumeric() || b == b'_' {
            j += 1;
        } else {
            return None;
        }
    }
    None
}

/// Split a SQL script into individual statements on `;` outside quotes,
/// dollar-quoted blocks, and comments. Empty/comment-only chunks are omitted.
pub fn split_sql_statements(sql: &str) -> Vec<String> {
    let bytes = sql.as_bytes();
    let mut stmts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        match bytes[i] {
            b';' => {
                let chunk = sql[start..i].trim();
                if !strip_leading_sql_comments(chunk).is_empty() {
                    stmts.push(chunk.to_string());
                }
                i += 1;
                start = i;
            }
            b'\'' | b'"' => {
                let quote = bytes[i];
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 2;
                    } else if bytes[i] == quote {
                        if bytes.get(i + 1) == Some(&quote) {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
            }
            b'`' => {
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'`' {
                        if bytes.get(i + 1) == Some(&b'`') {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
            }
            b'-' if bytes.get(i + 1) == Some(&b'-') => {
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'#' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(bytes.len());
            }
            b'$' => {
                if let Some(tag) = match_dollar_tag(bytes, i) {
                    let tag_len = tag.len();
                    i += tag_len;
                    while i + tag_len <= bytes.len() {
                        if &bytes[i..i + tag_len] == tag {
                            i += tag_len;
                            break;
                        }
                        i += 1;
                    }
                } else {
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    let tail = sql[start..].trim();
    if !strip_leading_sql_comments(tail).is_empty() {
        stmts.push(tail.to_string());
    }
    stmts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_multi_statement_sql_safely() {
        let script = r#"
-- header comment
CREATE TABLE pelanggan (
  id INT PRIMARY KEY,
  note VARCHAR(50) DEFAULT 'a;b'
);
# hash comment
/* block; comment */
CREATE TABLE pesanan (id INT PRIMARY KEY, pelanggan_id INT);
INSERT INTO pelanggan VALUES (1, 'it''s; ok');
SELECT * FROM pelanggan;
-- trailing comment only
"#;
        let parts = split_sql_statements(script);
        assert_eq!(parts.len(), 4);
        assert!(parts[0].contains("CREATE TABLE pelanggan"));
        assert!(parts[1].contains("CREATE TABLE pesanan"));
        assert!(parts[2].contains("INSERT INTO pelanggan"));
        assert!(parts[3].starts_with("SELECT * FROM pelanggan"));
    }

    #[test]
    fn preserves_semicolons_inside_postgres_dollar_quotes() {
        let script = "CREATE FUNCTION f() RETURNS void AS $$ BEGIN PERFORM 1; PERFORM 2; END; $$ LANGUAGE plpgsql; SELECT 1;";
        let parts = split_sql_statements(script);
        assert_eq!(parts.len(), 2);
        assert!(parts[0].starts_with("CREATE FUNCTION"));
        assert_eq!(parts[1], "SELECT 1");
    }

    #[test]
    fn strips_leading_comments_for_row_detection() {
        let q = "/* c1 */ -- c2\n# c3\n  SELECT 1";
        assert_eq!(strip_leading_sql_comments(q), "SELECT 1");
    }
}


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


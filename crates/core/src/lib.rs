//! OmniDB core engine (shared by native and web server modes).

pub mod drivers;
pub mod error;
pub mod manager;
pub mod security;
pub mod snapshot;
pub mod state;

pub use drivers::{
    ColumnInfo, ConnectionConfig, DatabaseDriver, DatabaseEngine, QueryResult, SchemaInfo,
    TableInfo,
};
pub use error::{OmniError, Result};
pub use snapshot::{
    detect_destructive_query, DestructiveKind, DestructiveQueryInfo, RollbackReport,
    SnapshotManager, SnapshotMetadata,
};
pub use state::AppState;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

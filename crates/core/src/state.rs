use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::RwLock;

use crate::drivers::{connect_driver, ConnectionConfig, DatabaseDriver, QueryResult, SchemaInfo};
use crate::error::{OmniError, Result};
use crate::manager::{BinaryManager, ProcessManager, WorkspaceManager};
use crate::security::keyring::CredentialStore;
use crate::snapshot::{
    detect_destructive_query, RollbackReport, SnapshotManager, SnapshotMetadata,
};

/// Shared runtime state used by both `omnidb-native` and `omnidb-server`.
#[derive(Clone, Default)]
pub struct AppState {
    connections: Arc<RwLock<HashMap<String, ConnectionConfig>>>,
    active_drivers: Arc<RwLock<HashMap<String, Arc<dyn DatabaseDriver>>>>,
    credentials: CredentialStore,
    persistence_path: Option<PathBuf>,
    pub process_manager: ProcessManager,
    pub binary_manager: BinaryManager,
    pub snapshot_manager: SnapshotManager,
    pub workspace_manager: WorkspaceManager,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn default_connections_path() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("omnidb")
            .join("connections.json")
    }

    pub fn with_persistence(path: PathBuf) -> Self {
        let mut initial = HashMap::new();
        if path.is_file() {
            match std::fs::read_to_string(&path) {
                Ok(raw) => match serde_json::from_str::<Vec<ConnectionConfig>>(&raw) {
                    Ok(list) => {
                        for cfg in list {
                            initial.insert(cfg.id.clone(), cfg);
                        }
                    }
                    Err(err) => {
                        eprintln!("warn: failed to parse '{}': {err}", path.display());
                    }
                },
                Err(err) => {
                    eprintln!("warn: failed to read '{}': {err}", path.display());
                }
            }
        }
        Self {
            connections: Arc::new(RwLock::new(initial)),
            persistence_path: Some(path),
            ..Self::default()
        }
    }

    pub fn default_persistent() -> Self {
        Self::with_persistence(Self::default_connections_path())
    }

    fn persist_connections(&self, conns: &HashMap<String, ConnectionConfig>) {
        let Some(path) = &self.persistence_path else {
            return;
        };
        if let Some(parent) = path.parent() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                eprintln!(
                    "warn: failed to create connections dir '{}': {err}",
                    parent.display()
                );
                return;
            }
        }
        let mut list: Vec<&ConnectionConfig> = conns.values().collect();
        list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let json = match serde_json::to_string_pretty(&list) {
            Ok(data) => data,
            Err(err) => {
                eprintln!("warn: failed to serialize connections: {err}");
                return;
            }
        };
        let tmp_path = path.with_extension("json.tmp");
        if let Err(err) = std::fs::write(&tmp_path, json) {
            eprintln!("warn: failed to write '{}': {err}", tmp_path.display());
            return;
        }
        if let Err(err) = std::fs::rename(&tmp_path, path) {
            eprintln!(
                "warn: failed to persist connections to '{}': {err}",
                path.display()
            );
            let _ = std::fs::remove_file(&tmp_path);
        }
    }

    /// Save or update a connection configuration.
    /// Attempts to persist any password in the OS keyring and strip it from in-memory metadata.
    pub async fn add_connection(&self, mut config: ConnectionConfig) -> Result<ConnectionConfig> {
        if config.id.trim().is_empty() {
            return Err(OmniError::InvalidInput("connection id cannot be empty".into()));
        }
        if config.name.trim().is_empty() {
            return Err(OmniError::InvalidInput("connection name cannot be empty".into()));
        }

        if let Some(password) = config.password.as_deref() {
            if !password.is_empty() {
                match self.credentials.store_secret(&config.id, password) {
                    Ok(()) => {
                        // Stored securely in OS keyring; avoid keeping plaintext copy in config.
                        config.password = None;
                    }
                    Err(err) => {
                        // ponytail: fallback keeps password in memory only when OS secret service is unavailable (headless/CI) -> require explicit opt-in encrypted local vault file
                        eprintln!("warn: os keyring unavailable for '{}': {err}", config.id);
                    }
                }
            }
        }

        let mut conns = self.connections.write().await;
        conns.insert(config.id.clone(), config.clone());
        self.persist_connections(&conns);
        Ok(config)
    }

    /// Return saved connections ordered by name.
    pub async fn list_connections(&self) -> Vec<ConnectionConfig> {
        let conns = self.connections.read().await;
        let mut list: Vec<ConnectionConfig> = conns.values().cloned().collect();
        list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        list
    }

    /// Return IDs of currently connected drivers.
    pub async fn active_connection_ids(&self) -> Vec<String> {
        let drivers = self.active_drivers.read().await;
        drivers.keys().cloned().collect()
    }

    /// Remove a connection, close its active driver if open, and delete its stored credential.
    pub async fn remove_connection(&self, id: &str) -> Result<()> {
        let removed = {
            let mut conns = self.connections.write().await;
            let removed = conns.remove(id);
            if removed.is_some() {
                self.persist_connections(&conns);
            }
            removed
        };
        if removed.is_none() {
            return Err(OmniError::NotFound(format!("connection '{id}'")));
        }
        let _ = self.disconnect(id).await;
        let _ = self.credentials.delete_secret(id);
        Ok(())
    }

    /// Establish a live database connection using the saved config and OS keyring secret.
    /// Automatically boots a local zero-sudo MariaDB/MySQL/PostgreSQL instance when
    /// connecting to a stopped localhost port fails with `Connection refused`.
    pub async fn connect(&self, id: &str) -> Result<()> {
        let data_root = crate::manager::local_engine::default_data_root();
        self.connect_with_data_root(id, &data_root).await
    }

    pub(crate) async fn connect_with_data_root(
        &self,
        id: &str,
        data_root: &std::path::Path,
    ) -> Result<()> {
        let mut config = {
            let conns = self.connections.read().await;
            conns
                .get(id)
                .cloned()
                .ok_or_else(|| OmniError::NotFound(format!("connection '{id}'")))?
        };
        if config.password.is_none() {
            if let Ok(Some(secret)) = self.credentials.get_secret(id) {
                config.password = Some(secret);
            }
        }
        let driver = match connect_driver(&config).await {
            Ok(driver) => driver,
            Err(first_err) => {
                let refused = first_err
                    .to_string()
                    .to_ascii_lowercase()
                    .contains("connection refused");
                let target_port = config.port.unwrap_or(match config.engine {
                    crate::drivers::DatabaseEngine::Postgres => 5432,
                    _ => 3306,
                });
                let can_autoboot = refused
                    && is_localhost_connection(&config)
                    && crate::manager::find_binary(self, config.engine).is_some()
                    && crate::manager::is_port_available(target_port);
                if !can_autoboot {
                    return Err(first_err);
                }

                let started = Box::pin(crate::manager::start_local_engine_in(
                    self,
                    config.engine,
                    config.port,
                    false,
                    data_root,
                ))
                .await?;

                let mut retry_cfg = config.clone();
                retry_cfg.port = Some(started.service.port);
                let host_is_local = retry_cfg
                    .host
                    .as_deref()
                    .map(|h| h.trim().is_empty() || h.trim().eq_ignore_ascii_case("localhost"))
                    .unwrap_or(true);
                if host_is_local {
                    retry_cfg.host = Some("127.0.0.1".to_string());
                }

                let mut last_err = first_err;
                let mut connected_driver = None;
                for _ in 0..4 {
                    match connect_driver(&retry_cfg).await {
                        Ok(drv) => {
                            connected_driver = Some(drv);
                            break;
                        }
                        Err(e) => {
                            last_err = e;
                            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                        }
                    }
                }
                match connected_driver {
                    Some(drv) => drv,
                    None => return Err(last_err),
                }
            }
        };
        let mut drivers = self.active_drivers.write().await;
        if let Some(old) = drivers.insert(id.to_string(), driver) {
            let _ = old.close().await;
        }
        Ok(())
    }

    /// Close and drop an active database connection.
    pub async fn disconnect(&self, id: &str) -> Result<()> {
        let driver = {
            let mut drivers = self.active_drivers.write().await;
            drivers.remove(id)
        };
        if let Some(driver) = driver {
            driver.close().await?;
        }
        Ok(())
    }

    async fn get_active_driver(&self, id: &str) -> Result<Arc<dyn DatabaseDriver>> {
        let drivers = self.active_drivers.read().await;
        drivers
            .get(id)
            .cloned()
            .ok_or_else(|| OmniError::Connection(format!("connection '{id}' is not active")))
    }

    /// Execute a query against an active connection.
    pub async fn execute_query(&self, id: &str, query: &str) -> Result<QueryResult> {
        if query.trim().is_empty() {
            return Err(OmniError::InvalidInput("query cannot be empty".into()));
        }
        let driver = self.get_active_driver(id).await?;
        driver.execute_query(query).await
    }

    /// Retrieve schema metadata from an active connection.
    pub async fn list_schema(&self, id: &str) -> Result<SchemaInfo> {
        let driver = self.get_active_driver(id).await?;
        driver.list_schema().await
    }

    /// Capture a Time-Travel Snapshot for an active SQL connection.
    pub async fn create_snapshot(
        &self,
        id: &str,
        label: &str,
        trigger_sql: &str,
        target_table: Option<&str>,
    ) -> Result<SnapshotMetadata> {
        let driver = self.get_active_driver(id).await?;
        self.snapshot_manager
            .capture(id, driver.as_ref(), label, trigger_sql, target_table)
            .await
    }

    /// List captured snapshots newest-first, optionally scoped to one connection.
    pub async fn list_snapshots(&self, connection_id: Option<&str>) -> Vec<SnapshotMetadata> {
        self.snapshot_manager.list(connection_id).await
    }

    /// Restore a previously captured snapshot onto an active connection.
    pub async fn rollback_snapshot(&self, id: &str, snapshot_id: &str) -> Result<RollbackReport> {
        let driver = self.get_active_driver(id).await?;
        self.snapshot_manager
            .rollback(snapshot_id, driver.as_ref())
            .await
    }

    /// Execute a query, automatically capturing a snapshot first if destructive and requested.
    pub async fn execute_query_with_snapshot(
        &self,
        id: &str,
        query: &str,
        auto_snapshot: bool,
    ) -> Result<(QueryResult, Option<SnapshotMetadata>)> {
        if query.trim().is_empty() {
            return Err(OmniError::InvalidInput("query cannot be empty".into()));
        }
        let driver = self.get_active_driver(id).await?;
        let mut created = None;
        if auto_snapshot {
            if let Some(info) = detect_destructive_query(query) {
                if driver.engine() != crate::drivers::DatabaseEngine::MongoDb {
                    let meta = self
                        .snapshot_manager
                        .capture(
                            id,
                            driver.as_ref(),
                            &format!("Auto ({})", info.badge),
                            query,
                            info.target_table.as_deref(),
                        )
                        .await?;
                    created = Some(meta);
                }
            }
        }
        let result = driver.execute_query(query).await?;
        Ok((result, created))
    }
}

fn is_localhost_connection(config: &ConnectionConfig) -> bool {
    if !matches!(
        config.engine,
        crate::drivers::DatabaseEngine::MariaDb
            | crate::drivers::DatabaseEngine::MySql
            | crate::drivers::DatabaseEngine::Postgres
    ) {
        return false;
    }
    if let Some(uri) = config.uri.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let lower = uri.to_ascii_lowercase();
        if !lower.contains("127.0.0.1") && !lower.contains("localhost") {
            return false;
        }
    }
    let host = config.host.as_deref().unwrap_or("").trim();
    host.is_empty() || host == "127.0.0.1" || host.eq_ignore_ascii_case("localhost")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::DatabaseEngine;

    #[tokio::test]
    async fn manages_connection_crud() {
        let state = AppState::new();
        let cfg = ConnectionConfig {
            id: "c1".into(),
            name: "Local Test".into(),
            engine: DatabaseEngine::Sqlite,
            host: None,
            port: None,
            username: None,
            password: None,
            database: None,
            file_path: Some(":memory:".into()),
            uri: None,
        };

        state.add_connection(cfg).await.unwrap();
        let list = state.list_connections().await;
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "c1");

        state.remove_connection("c1").await.unwrap();
        assert!(state.list_connections().await.is_empty());
        assert!(state.remove_connection("missing").await.is_err());
    }

    #[tokio::test]
    async fn auto_boots_local_mariadb_on_connection_refused() {
        let state = AppState::new();
        if crate::manager::find_binary(&state, DatabaseEngine::MariaDb).is_none()
            || std::process::Command::new("which")
                .arg("mariadb-install-db")
                .output()
                .map(|o| !o.status.success())
                .unwrap_or(true)
        {
            return;
        }

        let temp_root =
            std::env::temp_dir().join(format!("omnidb-autoboot-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_root);

        let cfg = ConnectionConfig {
            id: "local-mariadb-root".into(),
            name: "MariaDB Local".into(),
            engine: DatabaseEngine::MariaDb,
            host: Some("127.0.0.1".into()),
            port: Some(33307),
            username: Some("root".into()),
            password: None,
            database: None,
            file_path: None,
            uri: None,
        };
        state.add_connection(cfg).await.unwrap();

        state
            .connect_with_data_root("local-mariadb-root", &temp_root)
            .await
            .unwrap();
        let res = state
            .execute_query("local-mariadb-root", "SELECT 1 AS ok")
            .await
            .unwrap();
        assert_eq!(res.columns, vec!["ok"]);
        assert_eq!(res.rows.len(), 1);

        state.process_manager.shutdown_all().await;
        let _ = std::fs::remove_dir_all(&temp_root);
    }

    #[tokio::test]
    async fn persists_connections_across_restarts_without_plaintext_password() {
        let tmp_dir =
            std::env::temp_dir().join(format!("omnidb-persist-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_dir);
        let path = tmp_dir.join("connections.json");

        let state1 = AppState::with_persistence(path.clone());
        let cfg = ConnectionConfig {
            id: "pg-1".into(),
            name: "Local PG".into(),
            engine: DatabaseEngine::Postgres,
            host: Some("127.0.0.1".into()),
            port: Some(5432),
            username: Some("postgres".into()),
            password: Some("supersecret".into()),
            database: Some("app".into()),
            file_path: None,
            uri: None,
        };
        state1.add_connection(cfg).await.unwrap();

        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("supersecret"));
        assert!(raw.contains("Local PG"));

        let state2 = AppState::with_persistence(path.clone());
        let loaded = state2.list_connections().await;
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, "pg-1");

        state2.remove_connection("pg-1").await.unwrap();
        let state3 = AppState::with_persistence(path);
        assert!(state3.list_connections().await.is_empty());

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}

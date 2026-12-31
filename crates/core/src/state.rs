use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;

use crate::drivers::{connect_driver, ConnectionConfig, DatabaseDriver, QueryResult, SchemaInfo};
use crate::error::{OmniError, Result};

/// Shared runtime state used by both `omnidb-native` and `omnidb-server`.
#[derive(Clone, Default)]
pub struct AppState {
    connections: Arc<RwLock<HashMap<String, ConnectionConfig>>>,
    active_drivers: Arc<RwLock<HashMap<String, Arc<dyn DatabaseDriver>>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Save or update a connection configuration.
    pub async fn add_connection(&self, config: ConnectionConfig) -> Result<ConnectionConfig> {
        if config.id.trim().is_empty() {
            return Err(OmniError::InvalidInput("connection id cannot be empty".into()));
        }
        if config.name.trim().is_empty() {
            return Err(OmniError::InvalidInput("connection name cannot be empty".into()));
        }
        let mut conns = self.connections.write().await;
        conns.insert(config.id.clone(), config.clone());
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

    /// Remove a connection and close its active driver if open.
    pub async fn remove_connection(&self, id: &str) -> Result<()> {
        let removed = {
            let mut conns = self.connections.write().await;
            conns.remove(id)
        };
        if removed.is_none() {
            return Err(OmniError::NotFound(format!("connection '{id}'")));
        }
        let _ = self.disconnect(id).await;
        Ok(())
    }

    /// Establish a live database connection using the saved config.
    pub async fn connect(&self, id: &str) -> Result<()> {
        let config = {
            let conns = self.connections.read().await;
            conns
                .get(id)
                .cloned()
                .ok_or_else(|| OmniError::NotFound(format!("connection '{id}'")))?
        };
        let driver = connect_driver(&config).await?;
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
}


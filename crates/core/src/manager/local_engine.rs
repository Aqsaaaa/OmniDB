use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio::process::Command;

use crate::drivers::{ConnectionConfig, DatabaseEngine};
use crate::error::{OmniError, Result};
use crate::manager::{
    find_available_port, is_port_available, resolve_spec, ManagedServiceInfo, Platform,
    ServiceStatus,
};
use crate::state::AppState;

/// Summary of a locally available or managed database engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalEngineSummary {
    pub service_id: String,
    pub engine: DatabaseEngine,
    pub display_name: String,
    pub binary_path: Option<String>,
    pub installed: bool,
    pub default_port: u16,
    pub port_available: bool,
    pub running: bool,
    pub running_port: Option<u16>,
    pub pid: Option<u32>,
    pub platform_label: String,
    pub download_version: String,
}

/// Payload returned after a local engine starts (and optionally connects).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartedLocalEngine {
    pub service: ManagedServiceInfo,
    pub connection: ConnectionConfig,
    pub connected: bool,
}

fn service_id_for(engine: DatabaseEngine) -> &'static str {
    match engine {
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => "local-mariadb",
        DatabaseEngine::Postgres => "local-postgres",
        DatabaseEngine::MongoDb => "local-mongodb",
        DatabaseEngine::Sqlite => "local-sqlite",
    }
}

fn default_port_for(engine: DatabaseEngine) -> u16 {
    match engine {
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => 3306,
        DatabaseEngine::Postgres => 5432,
        DatabaseEngine::MongoDb => 27017,
        DatabaseEngine::Sqlite => 0,
    }
}

fn display_name_for(engine: DatabaseEngine) -> &'static str {
    match engine {
        DatabaseEngine::MariaDb => "MariaDB",
        DatabaseEngine::MySql => "MySQL",
        DatabaseEngine::Postgres => "PostgreSQL",
        DatabaseEngine::MongoDb => "MongoDB",
        DatabaseEngine::Sqlite => "SQLite",
    }
}

fn candidate_names_for(engine: DatabaseEngine) -> &'static [&'static str] {
    match engine {
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => {
            &["mariadbd", "mariadbd.exe", "mysqld", "mysqld.exe"]
        }
        DatabaseEngine::Postgres => &["postgres", "postgres.exe"],
        DatabaseEngine::MongoDb => &["mongod", "mongod.exe"],
        DatabaseEngine::Sqlite => &["sqlite3", "sqlite3.exe"],
    }
}

fn search_binary_by_names(names: &[&str]) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(path_var) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_var));
    }
    for extra in ["/usr/bin", "/usr/libexec", "/usr/local/bin"] {
        let p = PathBuf::from(extra);
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    for dir in dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Finds an installed binary for `engine` in OmniDB's managed directory or system paths.
pub fn find_binary(state: &AppState, engine: DatabaseEngine) -> Option<PathBuf> {
    if let Some(managed) = state.binary_manager.find_installed_binary(engine) {
        return Some(managed);
    }
    search_binary_by_names(candidate_names_for(engine))
}

fn find_companion(
    state: &AppState,
    engine: DatabaseEngine,
    server_bin: &Path,
    names: &[&str],
) -> Option<PathBuf> {
    if let Some(parent) = server_bin.parent() {
        for name in names {
            let sibling = parent.join(name);
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }
    if let Some(managed) = state.binary_manager.find_companion_binary(engine, names) {
        return Some(managed);
    }
    search_binary_by_names(names)
}

pub(crate) fn default_data_root() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("omnidb")
        .join("data")
}

/// Returns live installation, port, and process status for all supported local engines.
pub async fn detect_local_engines(state: &AppState) -> Vec<LocalEngineSummary> {
    let running_services = state.process_manager.list_services().await;
    let mut summaries = Vec::new();

    for engine in [
        DatabaseEngine::Postgres,
        DatabaseEngine::MariaDb,
        DatabaseEngine::MongoDb,
        DatabaseEngine::Sqlite,
    ] {
        let service_id = service_id_for(engine).to_string();
        let default_port = default_port_for(engine);
        let binary = if engine == DatabaseEngine::Sqlite {
            Some(PathBuf::from("embedded (sqlx)"))
        } else {
            find_binary(state, engine)
        };
        let active = running_services
            .iter()
            .find(|s| s.id == service_id && s.status == ServiceStatus::Running);

        let platform_label = Platform::current().map(|p| p.label()).unwrap_or_default();
        let download_version = Platform::current()
            .ok()
            .and_then(|p| resolve_spec(engine, p).ok())
            .map(|sp| sp.version)
            .unwrap_or_else(|| "system".to_string());

        summaries.push(LocalEngineSummary {
            service_id,
            engine,
            display_name: display_name_for(engine).to_string(),
            installed: engine == DatabaseEngine::Sqlite || binary.is_some(),
            binary_path: binary.map(|p| p.display().to_string()),
            default_port,
            port_available: default_port == 0 || is_port_available(default_port),
            running: active.is_some(),
            running_port: active.map(|s| s.port),
            pid: active.and_then(|s| s.pid),
            platform_label,
            download_version,
        });
    }

    summaries
}

fn read_log_tail(log_path: &Path) -> String {
    match std::fs::read_to_string(log_path) {
        Ok(content) => {
            let lines: Vec<&str> = content.lines().rev().take(12).collect();
            lines.into_iter().rev().collect::<Vec<&str>>().join("\n")
        }
        Err(_) => String::new(),
    }
}

async fn wait_for_tcp_or_exit(
    state: &AppState,
    service_id: &str,
    port: u16,
    log_path: &Path,
    timeout: Duration,
) -> Result<()> {
    let deadline = Instant::now() + timeout;
    loop {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            return Ok(());
        }
        let services = state.process_manager.list_services().await;
        if let Some(svc) = services.iter().find(|s| s.id == service_id) {
            if let ServiceStatus::Failed(reason) = &svc.status {
                let tail = read_log_tail(log_path);
                let suffix = if tail.is_empty() {
                    String::new()
                } else {
                    format!("\n{tail}")
                };
                return Err(OmniError::Process(format!(
                    "local engine '{service_id}' exited early ({reason}){suffix}"
                )));
            }
        }
        if Instant::now() >= deadline {
            let tail = read_log_tail(log_path);
            let suffix = if tail.is_empty() {
                String::new()
            } else {
                format!("\n{tail}")
            };
            return Err(OmniError::Process(format!(
                "timed out waiting for '{service_id}' on 127.0.0.1:{port}{suffix}"
            )));
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Initializes (if needed), starts, and optionally connects a zero-sudo local database engine.
pub async fn start_local_engine(
    state: &AppState,
    engine: DatabaseEngine,
    preferred_port: Option<u16>,
    auto_connect: bool,
) -> Result<StartedLocalEngine> {
    start_local_engine_in(state, engine, preferred_port, auto_connect, &default_data_root()).await
}

pub async fn start_local_engine_in(
    state: &AppState,
    engine: DatabaseEngine,
    preferred_port: Option<u16>,
    auto_connect: bool,
    data_root: &Path,
) -> Result<StartedLocalEngine> {
    let service_id = service_id_for(engine).to_string();

    let (service, connection) = match engine {
        DatabaseEngine::Sqlite => {
            let data_dir = data_root.join("sqlite");
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("omnidb.db");
            let svc = ManagedServiceInfo {
                id: service_id.clone(),
                engine: DatabaseEngine::Sqlite,
                port: 0,
                pid: None,
                status: ServiceStatus::Running,
                data_dir: Some(data_dir),
            };
            let conn = ConnectionConfig {
                id: service_id,
                name: "local_sqlite".to_string(),
                engine: DatabaseEngine::Sqlite,
                host: None,
                port: None,
                username: None,
                password: None,
                database: None,
                file_path: Some(db_path.display().to_string()),
                uri: None,
            };
            (svc, conn)
        }
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => {
            let bin = find_binary(state, engine).ok_or_else(|| {
                OmniError::NotFound("mariadbd/mysqld binary not installed on this system".into())
            })?;
            let data_dir = data_root.join("mariadb");
            let tmp_dir = data_dir.join("tmp");
            std::fs::create_dir_all(&tmp_dir)?;
            let log_path = data_dir.join("server.log");
            let init_sql_path = data_dir.join("init.sql");

            // Reuse existing running managed instance.
            if let Some(existing) = state
                .process_manager
                .list_services()
                .await
                .into_iter()
                .find(|s| s.id == service_id && s.status == ServiceStatus::Running)
            {
                let conn = ConnectionConfig {
                    id: service_id.clone(),
                    name: "local_mariadb".to_string(),
                    engine: DatabaseEngine::MariaDb,
                    host: Some("127.0.0.1".to_string()),
                    port: Some(existing.port),
                    username: Some("omnidb".to_string()),
                    password: Some("omnidb".to_string()),
                    database: Some("omnidb".to_string()),
                    file_path: None,
                    uri: None,
                };
                let connected = if auto_connect {
                    state.add_connection(conn.clone()).await?;
                    state.connect(&conn.id).await.is_ok()
                } else {
                    false
                };
                return Ok(StartedLocalEngine {
                    service: existing,
                    connection: conn,
                    connected,
                });
            }

            if !data_dir.join("mysql").is_dir() {
                let installer = find_companion(
                    state,
                    engine,
                    &bin,
                    &[
                        "mariadb-install-db",
                        "mariadb-install-db.exe",
                        "mysql_install_db",
                        "mysql_install_db.exe",
                    ],
                )
                .ok_or_else(|| {
                    OmniError::NotFound("mariadb-install-db not found on this system".into())
                })?;
                state
                    .binary_manager
                    .log(
                        "maria_db",
                        "info",
                        format!("Initializing MariaDB data dir via {}", installer.display()),
                    )
                    .await;
                let mut init_cmd = Command::new(&installer);
                init_cmd
                    .env("TMPDIR", &tmp_dir)
                    .arg("--no-defaults")
                    .arg(format!("--datadir={}", data_dir.display()))
                    .arg(format!("--tmpdir={}", tmp_dir.display()));
                #[cfg(unix)]
                {
                    init_cmd.arg("--auth-root-authentication-method=normal");
                    if Path::new("/usr/share/mariadb").is_dir() {
                        init_cmd.arg("--basedir=/usr");
                    }
                }
                let output = init_cmd
                    .output()
                    .await
                    .map_err(|e| OmniError::Process(format!("mariadb-install-db failed: {e}")))?;
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(OmniError::Process(format!(
                        "mariadb-install-db exited with {}: {stderr}",
                        output.status
                    )));
                }
            }

            let init_sql = "\
CREATE DATABASE IF NOT EXISTS `omnidb`;\n\
CREATE USER IF NOT EXISTS 'omnidb'@'127.0.0.1' IDENTIFIED BY 'omnidb';\n\
GRANT ALL PRIVILEGES ON *.* TO 'omnidb'@'127.0.0.1' WITH GRANT OPTION;\n\
CREATE USER IF NOT EXISTS 'root'@'127.0.0.1' IDENTIFIED BY '';\n\
GRANT ALL PRIVILEGES ON *.* TO 'root'@'127.0.0.1' WITH GRANT OPTION;\n\
CREATE USER IF NOT EXISTS 'root'@'localhost' IDENTIFIED BY '';\n\
GRANT ALL PRIVILEGES ON *.* TO 'root'@'localhost' WITH GRANT OPTION;\n\
FLUSH PRIVILEGES;\n";
            std::fs::write(&init_sql_path, init_sql)?;

            let port = find_available_port(preferred_port.unwrap_or(3306), 50)?;
            let mut args = vec![
                "--no-defaults".to_string(),
                format!("--datadir={}", data_dir.display()),
                format!("--tmpdir={}", tmp_dir.display()),
                format!("--pid-file={}", data_dir.join("mariadb.pid").display()),
                "--bind-address=127.0.0.1".to_string(),
                format!("--port={port}"),
                format!("--init-file={}", init_sql_path.display()),
                format!("--log-error={}", log_path.display()),
            ];
            #[cfg(unix)]
            args.push(format!("--socket={}", data_dir.join("mariadb.sock").display()));

            state
                .binary_manager
                .log("maria_db", "info", format!("Starting MariaDB on 127.0.0.1:{port}..."))
                .await;
            let svc = state
                .process_manager
                .start_service(&service_id, DatabaseEngine::MariaDb, &bin, &args, port, Some(data_dir))
                .await?;

            wait_for_tcp_or_exit(state, &service_id, port, &log_path, Duration::from_secs(15))
                .await?;
            state
                .binary_manager
                .log("maria_db", "ok", format!("MariaDB ready on 127.0.0.1:{port}"))
                .await;

            let conn = ConnectionConfig {
                id: service_id,
                name: "local_mariadb".to_string(),
                engine: DatabaseEngine::MariaDb,
                host: Some("127.0.0.1".to_string()),
                port: Some(port),
                username: Some("omnidb".to_string()),
                password: Some("omnidb".to_string()),
                database: Some("omnidb".to_string()),
                file_path: None,
                uri: None,
            };
            (svc, conn)
        }
        DatabaseEngine::Postgres => {
            let bin = find_binary(state, engine).ok_or_else(|| {
                OmniError::NotFound("postgres binary not installed on this system".into())
            })?;
            let data_dir = data_root.join("postgres");
            std::fs::create_dir_all(&data_dir)?;
            let log_path = data_dir.join("server.log");

            if let Some(existing) = state
                .process_manager
                .list_services()
                .await
                .into_iter()
                .find(|s| s.id == service_id && s.status == ServiceStatus::Running)
            {
                let conn = ConnectionConfig {
                    id: service_id.clone(),
                    name: "local_postgres".to_string(),
                    engine: DatabaseEngine::Postgres,
                    host: Some("127.0.0.1".to_string()),
                    port: Some(existing.port),
                    username: Some("postgres".to_string()),
                    password: None,
                    database: Some("postgres".to_string()),
                    file_path: None,
                    uri: None,
                };
                let connected = if auto_connect {
                    state.add_connection(conn.clone()).await?;
                    state.connect(&conn.id).await.is_ok()
                } else {
                    false
                };
                return Ok(StartedLocalEngine {
                    service: existing,
                    connection: conn,
                    connected,
                });
            }

            if !data_dir.join("PG_VERSION").is_file() {
                let initdb = find_companion(state, engine, &bin, &["initdb", "initdb.exe"])
                    .ok_or_else(|| {
                        OmniError::NotFound("initdb binary not found on this system".into())
                    })?;
                state
                    .binary_manager
                    .log(
                        "postgres",
                        "info",
                        format!("Initializing PostgreSQL cluster via {}", initdb.display()),
                    )
                    .await;
                let output = Command::new(&initdb)
                    .arg("-D")
                    .arg(&data_dir)
                    .arg("-U")
                    .arg("postgres")
                    .arg("--auth=trust")
                    .arg("--encoding=UTF8")
                    .arg("--no-locale")
                    .output()
                    .await
                    .map_err(|e| OmniError::Process(format!("initdb failed: {e}")))?;
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(OmniError::Process(format!(
                        "initdb exited with {}: {stderr}",
                        output.status
                    )));
                }
            }

            let port = find_available_port(preferred_port.unwrap_or(5432), 50)?;
            let mut args = vec![
                "-D".to_string(),
                data_dir.display().to_string(),
                "-h".to_string(),
                "127.0.0.1".to_string(),
                "-p".to_string(),
                port.to_string(),
            ];
            #[cfg(unix)]
            {
                args.push("-k".to_string());
                args.push(data_dir.display().to_string());
            }

            state
                .binary_manager
                .log("postgres", "info", format!("Starting PostgreSQL on 127.0.0.1:{port}..."))
                .await;
            let svc = state
                .process_manager
                .start_service(&service_id, DatabaseEngine::Postgres, &bin, &args, port, Some(data_dir))
                .await?;

            wait_for_tcp_or_exit(state, &service_id, port, &log_path, Duration::from_secs(15))
                .await?;
            state
                .binary_manager
                .log("postgres", "ok", format!("PostgreSQL ready on 127.0.0.1:{port}"))
                .await;

            let conn = ConnectionConfig {
                id: service_id,
                name: "local_postgres".to_string(),
                engine: DatabaseEngine::Postgres,
                host: Some("127.0.0.1".to_string()),
                port: Some(port),
                username: Some("postgres".to_string()),
                password: None,
                database: Some("postgres".to_string()),
                file_path: None,
                uri: None,
            };
            (svc, conn)
        }
        DatabaseEngine::MongoDb => {
            let bin = find_binary(state, engine).ok_or_else(|| {
                OmniError::NotFound(
                    "mongod binary not installed — install MongoDB or download binary".into(),
                )
            })?;
            let data_dir = data_root.join("mongodb");
            std::fs::create_dir_all(&data_dir)?;
            let log_path = data_dir.join("server.log");

            if let Some(existing) = state
                .process_manager
                .list_services()
                .await
                .into_iter()
                .find(|s| s.id == service_id && s.status == ServiceStatus::Running)
            {
                let conn = ConnectionConfig {
                    id: service_id.clone(),
                    name: "local_mongodb".to_string(),
                    engine: DatabaseEngine::MongoDb,
                    host: Some("127.0.0.1".to_string()),
                    port: Some(existing.port),
                    username: None,
                    password: None,
                    database: Some("admin".to_string()),
                    file_path: None,
                    uri: None,
                };
                let connected = if auto_connect {
                    state.add_connection(conn.clone()).await?;
                    state.connect(&conn.id).await.is_ok()
                } else {
                    false
                };
                return Ok(StartedLocalEngine {
                    service: existing,
                    connection: conn,
                    connected,
                });
            }

            let port = find_available_port(preferred_port.unwrap_or(27017), 50)?;
            let args = vec![
                "--dbpath".to_string(),
                data_dir.display().to_string(),
                "--bind_ip".to_string(),
                "127.0.0.1".to_string(),
                "--port".to_string(),
                port.to_string(),
                "--logpath".to_string(),
                log_path.display().to_string(),
            ];

            let svc = state
                .process_manager
                .start_service(&service_id, DatabaseEngine::MongoDb, &bin, &args, port, Some(data_dir))
                .await?;

            wait_for_tcp_or_exit(state, &service_id, port, &log_path, Duration::from_secs(15))
                .await?;

            let conn = ConnectionConfig {
                id: service_id,
                name: "local_mongodb".to_string(),
                engine: DatabaseEngine::MongoDb,
                host: Some("127.0.0.1".to_string()),
                port: Some(port),
                username: None,
                password: None,
                database: Some("admin".to_string()),
                file_path: None,
                uri: None,
            };
            (svc, conn)
        }
    };

    let mut connected = false;
    if auto_connect {
        state.add_connection(connection.clone()).await?;
        let mut last_err = None;
        for _ in 0..4 {
            match state.connect(&connection.id).await {
                Ok(()) => {
                    connected = true;
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                    tokio::time::sleep(Duration::from_millis(400)).await;
                }
            }
        }
        if !connected {
            if let Some(err) = last_err {
                return Err(err);
            }
        }
    }

    Ok(StartedLocalEngine {
        service,
        connection,
        connected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn detects_all_supported_local_engines() {
        let state = AppState::new();
        let list = detect_local_engines(&state).await;
        assert_eq!(list.len(), 4);
        assert!(list.iter().any(|e| e.engine == DatabaseEngine::Sqlite && e.installed));
    }

    #[tokio::test]
    async fn bootstraps_and_queries_local_mariadb_when_installed() {
        let state = AppState::new();
        if find_binary(&state, DatabaseEngine::MariaDb).is_none()
            || search_binary_by_names(&["mariadb-install-db", "mysql_install_db"]).is_none()
        {
            return;
        }
        let temp_root = std::env::temp_dir().join(format!("omnidb-mariadb-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_root);

        let started = start_local_engine_in(&state, DatabaseEngine::MariaDb, Some(33306), true, &temp_root)
            .await
            .unwrap();
        assert!(started.connected);
        assert!(started.service.port > 0);

        let reused = start_local_engine_in(&state, DatabaseEngine::MariaDb, Some(33306), true, &temp_root)
            .await
            .unwrap();
        assert_eq!(reused.service.port, started.service.port);
        assert!(reused.service.port > 0);
        assert!(reused.connected);

        let res = state
            .execute_query(&started.connection.id, "SELECT 1 AS ok")
            .await
            .unwrap();
        assert_eq!(res.columns, vec!["ok"]);
        assert_eq!(res.rows.len(), 1);

        let multi = state
            .execute_query(
                &started.connection.id,
                "CREATE TABLE multi_a (id INT PRIMARY KEY, name VARCHAR(50)); \
                 CREATE TABLE multi_b (id INT PRIMARY KEY, a_id INT); \
                 INSERT INTO multi_a VALUES (1, 'halo'); \
                 INSERT INTO multi_b VALUES (10, 1); \
                 SELECT multi_a.id, multi_a.name FROM multi_a;",
            )
            .await
            .unwrap();
        assert_eq!(multi.columns, vec!["id", "name"]);
        assert_eq!(multi.rows.len(), 1);

        // Verify server-level connection (database: None) discovers all user DBs and persists USE.
        let srv_cfg = ConnectionConfig {
            id: "mariadb-no-db".into(),
            name: "MariaDB Server".into(),
            engine: DatabaseEngine::MariaDb,
            host: Some("127.0.0.1".into()),
            port: Some(started.service.port),
            username: Some("root".into()),
            password: None,
            database: None,
            file_path: None,
            uri: None,
        };
        state.add_connection(srv_cfg).await.unwrap();
        state.connect("mariadb-no-db").await.unwrap();

        let initial_schema = state.list_schema("mariadb-no-db").await.unwrap();
        assert!(initial_schema.databases.contains(&"omnidb".to_string()));
        assert!(initial_schema.tables.iter().any(|t| t.name == "multi_a"));

        state
            .execute_query(
                "mariadb-no-db",
                "CREATE DATABASE IF NOT EXISTS db_penjualan; \
                 USE db_penjualan; \
                 CREATE TABLE pelanggan (id INT PRIMARY KEY, nama VARCHAR(50)); \
                 INSERT INTO pelanggan VALUES (1, 'Budi');",
            )
            .await
            .unwrap();

        let selected = state
            .execute_query("mariadb-no-db", "SELECT * FROM pelanggan")
            .await
            .unwrap();
        assert_eq!(selected.rows.len(), 1);

        let after_schema = state.list_schema("mariadb-no-db").await.unwrap();
        assert_eq!(after_schema.database.as_deref(), Some("db_penjualan"));
        assert!(after_schema.databases.contains(&"db_penjualan".to_string()));
        assert!(after_schema
            .tables
            .iter()
            .any(|t| t.schema.as_deref() == Some("omnidb") && t.name == "multi_a"));
        assert!(after_schema
            .tables
            .iter()
            .any(|t| t.schema.as_deref() == Some("db_penjualan") && t.name == "pelanggan"));

        state.process_manager.shutdown_all().await;
        let _ = std::fs::remove_dir_all(&temp_root);
    }

    #[tokio::test]
    async fn bootstraps_and_queries_local_postgres_when_installed() {
        let state = AppState::new();
        if find_binary(&state, DatabaseEngine::Postgres).is_none()
            || search_binary_by_names(&["initdb"]).is_none()
        {
            return;
        }
        let temp_root = std::env::temp_dir().join(format!("omnidb-pg-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_root);

        let started = start_local_engine_in(&state, DatabaseEngine::Postgres, Some(35432), true, &temp_root)
            .await
            .unwrap();
        assert!(started.connected);
        assert!(started.service.port > 0);

        let reused = start_local_engine_in(&state, DatabaseEngine::Postgres, Some(35432), true, &temp_root)
            .await
            .unwrap();
        assert_eq!(reused.service.port, started.service.port);
        assert!(reused.service.port > 0);
        assert!(reused.connected);

        let res = state
            .execute_query(&started.connection.id, "SELECT 1 AS ok")
            .await
            .unwrap();
        assert_eq!(res.columns, vec!["ok"]);
        assert_eq!(res.rows.len(), 1);

        let multi = state
            .execute_query(
                &started.connection.id,
                "CREATE TABLE multi_a (id INT PRIMARY KEY, name VARCHAR(50)); \
                 CREATE TABLE multi_b (id INT PRIMARY KEY, a_id INT); \
                 INSERT INTO multi_a VALUES (1, 'halo'); \
                 INSERT INTO multi_b VALUES (10, 1); \
                 SELECT multi_a.id, multi_a.name FROM multi_a;",
            )
            .await
            .unwrap();
        assert_eq!(multi.columns, vec!["id", "name"]);
        assert_eq!(multi.rows.len(), 1);

        state.process_manager.shutdown_all().await;
        let _ = std::fs::remove_dir_all(&temp_root);
    }
}


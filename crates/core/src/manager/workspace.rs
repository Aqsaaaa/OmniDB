use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::drivers::DatabaseEngine;
use crate::error::{OmniError, Result};
use crate::manager::local_engine::{start_local_engine, StartedLocalEngine};
use crate::state::AppState;

/// Parsed database configuration discovered from a project's `.env` file.
/// Passwords are never stored or serialized.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectEnvConfig {
    pub id: String,
    pub project_name: String,
    pub project_dir: String,
    pub env_path: String,
    pub engine: DatabaseEngine,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub active: bool,
}

#[derive(Clone, Default)]
pub struct WorkspaceManager {
    projects: Arc<RwLock<Vec<ProjectEnvConfig>>>,
}

impl WorkspaceManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn register_project(&self, cfg: ProjectEnvConfig) -> ProjectEnvConfig {
        let mut projects = self.projects.write().await;
        if let Some(existing) = projects
            .iter_mut()
            .find(|p| p.id == cfg.id || p.project_dir == cfg.project_dir)
        {
            let keep_active = existing.active;
            *existing = cfg.clone();
            existing.active = keep_active;
            return existing.clone();
        }
        projects.push(cfg.clone());
        cfg
    }

    pub async fn list_projects(&self) -> Vec<ProjectEnvConfig> {
        let projects = self.projects.read().await;
        projects.clone()
    }

    /// Stops running local services belonging to other engines, boots the project's
    /// target local engine, and marks the project active.
    pub async fn activate_project(
        &self,
        state: &AppState,
        project_id: &str,
    ) -> Result<(ProjectEnvConfig, StartedLocalEngine)> {
        let target = {
            let projects = self.projects.read().await;
            projects
                .iter()
                .find(|p| p.id == project_id)
                .cloned()
                .ok_or_else(|| OmniError::NotFound(format!("project '{project_id}'")))?
        };

        let target_service_id = service_id_for(target.engine);
        let running = state.process_manager.list_services().await;
        for svc in running {
            if svc.id != target_service_id
                && matches!(
                    svc.status,
                    crate::manager::ServiceStatus::Running | crate::manager::ServiceStatus::Starting
                )
            {
                let _ = state.process_manager.stop_service(&svc.id).await;
            }
        }

        let port = if target.port > 0 {
            Some(target.port)
        } else {
            None
        };
        let started = start_local_engine(state, target.engine, port, true).await?;

        let mut projects = self.projects.write().await;
        let mut active_cfg = target;
        for p in projects.iter_mut() {
            p.active = p.id == project_id;
            if p.active {
                active_cfg = p.clone();
            }
        }

        Ok((active_cfg, started))
    }
}

fn service_id_for(engine: DatabaseEngine) -> &'static str {
    match engine {
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => "local-mariadb",
        DatabaseEngine::Postgres => "local-postgres",
        DatabaseEngine::MongoDb => "local-mongodb",
        DatabaseEngine::Sqlite => "local-sqlite",
    }
}

fn default_port(engine: DatabaseEngine) -> u16 {
    match engine {
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => 3306,
        DatabaseEngine::Postgres => 5432,
        DatabaseEngine::MongoDb => 27017,
        DatabaseEngine::Sqlite => 0,
    }
}

fn project_id_for(project_dir: &Path) -> String {
    let dir_str = project_dir.to_string_lossy();
    let slug: String = project_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("project")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "project" } else { slug };

    let mut hasher = DefaultHasher::new();
    dir_str.hash(&mut hasher);
    format!("{slug}-{:08x}", hasher.finish() as u32)
}

fn parse_kv_lines(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw_line in content.lines() {
        let mut line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(stripped) = line.strip_prefix("export ") {
            line = stripped.trim();
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() {
            continue;
        }
        let val = strip_quotes_and_comment(v.trim());
        map.insert(key.to_string(), val);
    }
    map
}

fn strip_quotes_and_comment(raw: &str) -> String {
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        return raw[1..raw.len() - 1].to_string();
    }
    // Strip unquoted trailing inline comments preceded by whitespace.
    if let Some(idx) = raw.find(" #") {
        return raw[..idx].trim().to_string();
    }
    raw.to_string()
}

fn engine_from_scheme(scheme: &str) -> Option<DatabaseEngine> {
    match scheme.to_ascii_lowercase().as_str() {
        "postgres" | "postgresql" => Some(DatabaseEngine::Postgres),
        "mariadb" => Some(DatabaseEngine::MariaDb),
        "mysql" => Some(DatabaseEngine::MySql),
        "mongodb" | "mongodb+srv" => Some(DatabaseEngine::MongoDb),
        "sqlite" | "sqlite3" => Some(DatabaseEngine::Sqlite),
        _ => None,
    }
}

fn engine_from_laravel(conn: &str) -> Option<DatabaseEngine> {
    match conn.to_ascii_lowercase().as_str() {
        "pgsql" | "postgres" | "postgresql" => Some(DatabaseEngine::Postgres),
        "mariadb" => Some(DatabaseEngine::MariaDb),
        "mysql" => Some(DatabaseEngine::MySql),
        "mongodb" | "mongo" => Some(DatabaseEngine::MongoDb),
        "sqlite" | "sqlite3" => Some(DatabaseEngine::Sqlite),
        _ => None,
    }
}

struct ParsedUrl {
    engine: DatabaseEngine,
    host: String,
    port: u16,
    database: String,
    username: String,
}

fn parse_db_url(raw: &str) -> Option<ParsedUrl> {
    let (scheme, rest) = raw.split_once(':')?;
    let engine = engine_from_scheme(scheme)?;

    if engine == DatabaseEngine::Sqlite {
        let path = rest.strip_prefix("//").unwrap_or(rest);
        let path = path.split('?').next().unwrap_or(path);
        return Some(ParsedUrl {
            engine,
            host: "local".into(),
            port: 0,
            database: path.to_string(),
            username: String::new(),
        });
    }

    let without_slashes = rest.strip_prefix("//").unwrap_or(rest);
    let without_query = without_slashes
        .split('?')
        .next()
        .unwrap_or(without_slashes);
    let (authority, database) = match without_query.split_once('/') {
        Some((auth, db)) => (auth, db.to_string()),
        None => (without_query, String::new()),
    };

    // Strip credentials; keep only username, drop password immediately.
    let (username, host_port) = match authority.rsplit_once('@') {
        Some((creds, hp)) => {
            let user = creds.split_once(':').map(|(u, _)| u).unwrap_or(creds);
            (user.to_string(), hp)
        }
        None => (String::new(), authority),
    };

    // Handle multi-host URIs (take first host for summary).
    let first_hp = host_port.split(',').next().unwrap_or(host_port);
    let (host, port) = match first_hp.rsplit_once(':') {
        Some((h, p)) => (
            h.trim_matches(|c| c == '[' || c == ']').to_string(),
            p.parse::<u16>().unwrap_or_else(|_| default_port(engine)),
        ),
        None => (first_hp.to_string(), default_port(engine)),
    };

    Some(ParsedUrl {
        engine,
        host: if host.is_empty() {
            "127.0.0.1".into()
        } else {
            host
        },
        port,
        database,
        username,
    })
}

fn make_config(
    project_dir: &Path,
    engine: DatabaseEngine,
    host: String,
    port: u16,
    database: String,
    username: String,
) -> ProjectEnvConfig {
    let project_name = project_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("project")
        .to_string();
    let env_path = project_dir.join(".env").to_string_lossy().to_string();
    ProjectEnvConfig {
        id: project_id_for(project_dir),
        project_name,
        project_dir: project_dir.to_string_lossy().to_string(),
        env_path,
        engine,
        host,
        port,
        database,
        username,
        active: false,
    }
}

/// Parses `.env` content into a `ProjectEnvConfig` without storing passwords.
pub fn parse_env_content(content: &str, project_dir: &Path) -> Option<ProjectEnvConfig> {
    let env = parse_kv_lines(content);

    for key in ["DATABASE_URL", "DB_URL"] {
        if let Some(url) = env.get(key) {
            if let Some(parsed) = parse_db_url(url) {
                return Some(make_config(
                    project_dir,
                    parsed.engine,
                    parsed.host,
                    parsed.port,
                    parsed.database,
                    parsed.username,
                ));
            }
        }
    }

    for key in ["MONGODB_URI", "MONGO_URL", "MONGO_URI"] {
        if let Some(url) = env.get(key) {
            if let Some(parsed) = parse_db_url(url) {
                return Some(make_config(
                    project_dir,
                    parsed.engine,
                    parsed.host,
                    parsed.port,
                    parsed.database,
                    parsed.username,
                ));
            }
        }
    }

    if let Some(conn) = env.get("DB_CONNECTION") {
        if let Some(engine) = engine_from_laravel(conn) {
            let port = env
                .get("DB_PORT")
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or_else(|| default_port(engine));
            let host = env
                .get("DB_HOST")
                .cloned()
                .unwrap_or_else(|| {
                    if engine == DatabaseEngine::Sqlite {
                        "local".into()
                    } else {
                        "127.0.0.1".into()
                    }
                });
            return Some(make_config(
                project_dir,
                engine,
                host,
                port,
                env.get("DB_DATABASE").cloned().unwrap_or_default(),
                env.get("DB_USERNAME").cloned().unwrap_or_default(),
            ));
        }
    }

    if let Some(host) = env.get("PGHOST") {
        let port = env
            .get("PGPORT")
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(5432);
        return Some(make_config(
            project_dir,
            DatabaseEngine::Postgres,
            host.clone(),
            port,
            env.get("PGDATABASE").cloned().unwrap_or_default(),
            env.get("PGUSER").cloned().unwrap_or_default(),
        ));
    }

    if let Some(host) = env.get("MYSQL_HOST") {
        let port = env
            .get("MYSQL_PORT")
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(3306);
        return Some(make_config(
            project_dir,
            DatabaseEngine::MySql,
            host.clone(),
            port,
            env.get("MYSQL_DATABASE").cloned().unwrap_or_default(),
            env.get("MYSQL_USER").cloned().unwrap_or_default(),
        ));
    }

    None
}

/// Scans `<project_dir>/.env` and returns the discovered database configuration.
pub fn scan_project_dir(project_dir: &Path) -> Result<ProjectEnvConfig> {
    let env_file = project_dir.join(".env");
    if !env_file.is_file() {
        return Err(OmniError::NotFound(format!(
            ".env file not found in '{}'",
            project_dir.display()
        )));
    }
    let content = std::fs::read_to_string(&env_file)?;
    parse_env_content(&content, project_dir).ok_or_else(|| {
        OmniError::InvalidInput(format!(
            "no recognized database variables found in '{}'",
            env_file.display()
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_laravel_mariadb_env() {
        let content = r#"
# Laravel config
APP_NAME=OmniShop
DB_CONNECTION=mariadb
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=omnishop
DB_USERNAME=root
DB_PASSWORD=supersecret
"#;
        let cfg = parse_env_content(content, Path::new("/tmp/omnishop")).unwrap();
        assert_eq!(cfg.project_name, "omnishop");
        assert_eq!(cfg.engine, DatabaseEngine::MariaDb);
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 3306);
        assert_eq!(cfg.database, "omnishop");
        assert_eq!(cfg.username, "root");
        let json = serde_json::to_string(&cfg).unwrap();
        assert!(!json.contains("supersecret"));
    }

    #[test]
    fn parses_postgres_database_url_without_password() {
        let content = r#"export DATABASE_URL="postgresql://alice:topsecret@localhost:5433/analytics?sslmode=disable""#;
        let cfg = parse_env_content(content, Path::new("/work/analytics-api")).unwrap();
        assert_eq!(cfg.engine, DatabaseEngine::Postgres);
        assert_eq!(cfg.host, "localhost");
        assert_eq!(cfg.port, 5433);
        assert_eq!(cfg.database, "analytics");
        assert_eq!(cfg.username, "alice");
        let json = serde_json::to_string(&cfg).unwrap();
        assert!(!json.contains("topsecret"));
    }

    #[test]
    fn parses_mongodb_uri() {
        let content = "MONGODB_URI='mongodb://admin:pw@127.0.0.1:27017/events?authSource=admin'";
        let cfg = parse_env_content(content, Path::new("/work/events")).unwrap();
        assert_eq!(cfg.engine, DatabaseEngine::MongoDb);
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 27017);
        assert_eq!(cfg.database, "events");
        assert_eq!(cfg.username, "admin");
        let json = serde_json::to_string(&cfg).unwrap();
        assert!(!json.contains("pw"));
    }

    #[test]
    fn parses_sqlite_env() {
        let content = "DATABASE_URL=sqlite:./storage/dev.sqlite # local dev";
        let cfg = parse_env_content(content, Path::new("/work/notes")).unwrap();
        assert_eq!(cfg.engine, DatabaseEngine::Sqlite);
        assert_eq!(cfg.port, 0);
        assert_eq!(cfg.database, "./storage/dev.sqlite");
    }

    #[test]
    fn scans_project_dir_with_env_file() {
        let tmp = std::env::temp_dir().join(format!("omnidb-ws-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join(".env"),
            "DB_CONNECTION=pgsql\nDB_HOST=127.0.0.1\nDB_PORT=5432\nDB_DATABASE=app\nDB_USERNAME=pg\n",
        )
        .unwrap();

        let cfg = scan_project_dir(&tmp).unwrap();
        assert_eq!(cfg.engine, DatabaseEngine::Postgres);
        assert_eq!(cfg.database, "app");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}


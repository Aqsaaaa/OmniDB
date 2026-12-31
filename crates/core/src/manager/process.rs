use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

use crate::drivers::DatabaseEngine;
use crate::error::{OmniError, Result};

/// Runtime status of a locally managed database process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    Stopped,
    Starting,
    Running,
    Failed(String),
}

/// Serializable summary of a managed local database service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagedServiceInfo {
    pub id: String,
    pub engine: DatabaseEngine,
    pub port: u16,
    pub pid: Option<u32>,
    pub status: ServiceStatus,
    pub data_dir: Option<PathBuf>,
}

struct RunningProcess {
    info: ManagedServiceInfo,
    child: Child,
}

/// Returns `true` when `127.0.0.1:port` can be bound immediately.
pub fn is_port_available(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// Finds the first free loopback TCP port starting from `preferred`.
pub fn find_available_port(preferred: u16, max_tries: u16) -> Result<u16> {
    for offset in 0..max_tries {
        let Some(candidate) = preferred.checked_add(offset) else {
            break;
        };
        if candidate > 0 && is_port_available(candidate) {
            return Ok(candidate);
        }
    }
    Err(OmniError::Process(format!(
        "no available port found in range {preferred}..+{}",
        max_tries
    )))
}

/// Manages child database server processes with port conflict checks and anti-zombie shutdown.
#[derive(Clone, Default)]
pub struct ProcessManager {
    processes: Arc<Mutex<HashMap<String, RunningProcess>>>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawn a local database process, auto-picking a free port if `preferred_port` is occupied.
    pub async fn start_service(
        &self,
        id: impl Into<String>,
        engine: DatabaseEngine,
        binary_path: &Path,
        args: &[String],
        preferred_port: u16,
        data_dir: Option<PathBuf>,
    ) -> Result<ManagedServiceInfo> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(OmniError::InvalidInput("service id cannot be empty".into()));
        }

        let mut procs = self.processes.lock().await;
        if let Some(existing) = procs.get_mut(&id) {
            if matches!(existing.child.try_wait(), Ok(None)) {
                return Err(OmniError::Process(format!(
                    "service '{id}' is already running on port {}",
                    existing.info.port
                )));
            }
            procs.remove(&id);
        }

        let port = if preferred_port == 0 {
            0
        } else if is_port_available(preferred_port) {
            preferred_port
        } else {
            find_available_port(preferred_port, 50)?
        };

        let mut cmd = Command::new(binary_path);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);

        let child = cmd.spawn().map_err(|e| {
            OmniError::Process(format!(
                "failed to spawn '{}' ({}): {e}",
                id,
                binary_path.display()
            ))
        })?;
        let pid = child.id();
        let info = ManagedServiceInfo {
            id: id.clone(),
            engine,
            port,
            pid,
            status: ServiceStatus::Running,
            data_dir,
        };
        procs.insert(
            id,
            RunningProcess {
                info: info.clone(),
                child,
            },
        );
        Ok(info)
    }

    /// Return current status of all registered services, polling child exit states.
    pub async fn list_services(&self) -> Vec<ManagedServiceInfo> {
        let mut procs = self.processes.lock().await;
        let mut out = Vec::with_capacity(procs.len());
        for proc in procs.values_mut() {
            match proc.child.try_wait() {
                Ok(Some(status)) => {
                    proc.info.pid = None;
                    proc.info.status = if status.success() {
                        ServiceStatus::Stopped
                    } else {
                        ServiceStatus::Failed(format!("exited with status {status}"))
                    };
                }
                Ok(None) => {
                    proc.info.status = ServiceStatus::Running;
                }
                Err(e) => {
                    proc.info.status = ServiceStatus::Failed(e.to_string());
                }
            }
            out.push(proc.info.clone());
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    /// Gracefully stop and reap a single managed service (prevents zombie processes).
    pub async fn stop_service(&self, id: &str) -> Result<()> {
        let mut running = {
            let mut procs = self.processes.lock().await;
            procs
                .remove(id)
                .ok_or_else(|| OmniError::NotFound(format!("service '{id}'")))?
        };
        terminate_and_reap(&mut running.child).await;
        Ok(())
    }

    /// Stop and reap every managed service cleanly.
    pub async fn shutdown_all(&self) {
        let entries: Vec<RunningProcess> = {
            let mut procs = self.processes.lock().await;
            procs.drain().map(|(_, p)| p).collect()
        };
        for mut running in entries {
            terminate_and_reap(&mut running.child).await;
        }
    }
}

async fn terminate_and_reap(child: &mut Child) {
    if matches!(child.try_wait(), Ok(Some(_))) {
        return;
    }
    #[cfg(unix)]
    if let Some(pid) = child.id() {
        // ponytail: shell out to kill -TERM for graceful shutdown without adding nix crate -> use nix::sys::signal::kill if finer control is needed
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if tokio::time::timeout(Duration::from_secs(3), child.wait())
            .await
            .is_ok()
        {
            return;
        }
    }
    let _ = child.start_kill();
    let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_port_availability_and_skips_occupied_port() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let occupied = listener.local_addr().unwrap().port();
        assert!(!is_port_available(occupied));

        let found = find_available_port(occupied, 20).unwrap();
        assert_ne!(found, occupied);
        assert!(found > occupied && found < occupied + 20);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn spawns_lists_and_stops_managed_process() {
        let mgr = ProcessManager::new();
        let args = vec!["10".to_string()];
        let info = mgr
            .start_service(
                "test-sleep",
                DatabaseEngine::Sqlite,
                Path::new("sleep"),
                &args,
                0,
                None,
            )
            .await
            .unwrap();
        assert_eq!(info.status, ServiceStatus::Running);
        assert!(info.pid.is_some());

        let list = mgr.list_services().await;
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "test-sleep");

        mgr.stop_service("test-sleep").await.unwrap();
        assert!(mgr.list_services().await.is_empty());
    }
}


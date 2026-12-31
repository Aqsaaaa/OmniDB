use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::sync::RwLock;

use crate::drivers::DatabaseEngine;
use crate::error::{OmniError, Result};

const MAX_LOG_ENTRIES: usize = 500;

/// Supported operating systems for on-demand database binaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetOs {
    Linux,
    MacOs,
    Windows,
}

/// Supported CPU architectures for on-demand database binaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetArch {
    X86_64,
    Aarch64,
}

/// Detected or target host platform tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Platform {
    pub os: TargetOs,
    pub arch: TargetArch,
}

impl Platform {
    pub fn current() -> Result<Self> {
        let os = match std::env::consts::OS {
            "linux" => TargetOs::Linux,
            "macos" => TargetOs::MacOs,
            "windows" => TargetOs::Windows,
            other => {
                return Err(OmniError::Download(format!(
                    "unsupported operating system: {other}"
                )));
            }
        };
        let arch = match std::env::consts::ARCH {
            "x86_64" => TargetArch::X86_64,
            "aarch64" => TargetArch::Aarch64,
            other => {
                return Err(OmniError::Download(format!(
                    "unsupported cpu architecture: {other}"
                )));
            }
        };
        Ok(Self { os, arch })
    }

    pub fn label(self) -> String {
        let os_slug = match self.os {
            TargetOs::Linux => "linux",
            TargetOs::MacOs => "macos",
            TargetOs::Windows => "windows",
        };
        let arch_slug = match self.arch {
            TargetArch::X86_64 => "x86_64",
            TargetArch::Aarch64 => "aarch64",
        };
        format!("{os_slug}-{arch_slug}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveFormat {
    TarGz,
    Zip,
    RawBinary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallStatus {
    Idle,
    Downloading,
    Extracting,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallLogEntry {
    pub timestamp: String,
    pub engine: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallProgress {
    pub engine: DatabaseEngine,
    pub status: InstallStatus,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<f32>,
    pub target_path: Option<String>,
    pub error: Option<String>,
}

/// Download metadata for a database engine binary on a specific platform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinarySpec {
    pub engine: DatabaseEngine,
    pub version: String,
    pub url: String,
    pub binary_filename: String,
    pub archive_format: ArchiveFormat,
    pub platform_label: String,
}

pub type ProgressCallback = Box<dyn Fn(u64, Option<u64>) + Send + Sync>;

fn utc_hms() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let day_secs = secs % 86_400;
    let h = day_secs / 3_600;
    let m = (day_secs % 3_600) / 60;
    let s = day_secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

/// Resolves the official portable download URL and executable filename for an engine and platform.
pub fn resolve_spec(engine: DatabaseEngine, platform: Platform) -> Result<BinarySpec> {
    let platform_label = platform.label();
    let (version, url, binary_filename, archive_format) = match (engine, platform.os, platform.arch) {
        (DatabaseEngine::Sqlite, _, _) => (
            "embedded",
            String::new(),
            if platform.os == TargetOs::Windows {
                "sqlite3.exe"
            } else {
                "sqlite3"
            },
            ArchiveFormat::RawBinary,
        ),
        (DatabaseEngine::Postgres, TargetOs::Linux, TargetArch::X86_64) => (
            "17.2.0",
            "https://github.com/theseus-rs/postgresql-binaries/releases/download/17.2.0/postgresql-17.2.0-x86_64-unknown-linux-gnu.tar.gz".into(),
            "postgres",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::Postgres, TargetOs::Linux, TargetArch::Aarch64) => (
            "17.2.0",
            "https://github.com/theseus-rs/postgresql-binaries/releases/download/17.2.0/postgresql-17.2.0-aarch64-unknown-linux-gnu.tar.gz".into(),
            "postgres",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::Postgres, TargetOs::MacOs, TargetArch::Aarch64) => (
            "17.2.0",
            "https://github.com/theseus-rs/postgresql-binaries/releases/download/17.2.0/postgresql-17.2.0-aarch64-apple-darwin.tar.gz".into(),
            "postgres",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::Postgres, TargetOs::MacOs, TargetArch::X86_64) => (
            "17.2.0",
            "https://github.com/theseus-rs/postgresql-binaries/releases/download/17.2.0/postgresql-17.2.0-x86_64-apple-darwin.tar.gz".into(),
            "postgres",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::Postgres, TargetOs::Windows, TargetArch::X86_64) => (
            "17.2-1",
            "https://get.enterprisedb.com/postgresql/postgresql-17.2-1-windows-x64-binaries.zip".into(),
            "postgres.exe",
            ArchiveFormat::Zip,
        ),
        (DatabaseEngine::Postgres, TargetOs::Windows, TargetArch::Aarch64) => {
            return Err(OmniError::Download(
                "No official portable PostgreSQL archive for windows-aarch64; install PostgreSQL manually or use x64 emulation.".into(),
            ));
        }
        (DatabaseEngine::MariaDb | DatabaseEngine::MySql, TargetOs::Linux, TargetArch::X86_64) => (
            "11.4.5",
            "https://archive.mariadb.org/mariadb-11.4.5/bintar-linux-systemd-x86_64/mariadb-11.4.5-linux-systemd-x86_64.tar.gz".into(),
            "mariadbd",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MariaDb | DatabaseEngine::MySql, TargetOs::Windows, TargetArch::X86_64) => (
            "11.4.5",
            "https://archive.mariadb.org/mariadb-11.4.5/winx64-packages/mariadb-11.4.5-winx64.zip".into(),
            "mariadbd.exe",
            ArchiveFormat::Zip,
        ),
        (DatabaseEngine::MariaDb | DatabaseEngine::MySql, TargetOs::MacOs, TargetArch::Aarch64) => (
            "8.4.3",
            "https://downloads.mysql.com/archives/get/p/23/file/mysql-8.4.3-macos14-arm64.tar.gz".into(),
            "mysqld",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MariaDb | DatabaseEngine::MySql, TargetOs::MacOs, TargetArch::X86_64) => (
            "8.4.3",
            "https://downloads.mysql.com/archives/get/p/23/file/mysql-8.4.3-macos14-x86_64.tar.gz".into(),
            "mysqld",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MariaDb | DatabaseEngine::MySql, TargetOs::Linux, TargetArch::Aarch64) => {
            return Err(OmniError::Download(
                "No portable MariaDB/MySQL tarball available for linux-aarch64; install via system package manager (e.g. apt/dnf install mariadb-server).".into(),
            ));
        }
        (DatabaseEngine::MariaDb | DatabaseEngine::MySql, TargetOs::Windows, TargetArch::Aarch64) => {
            return Err(OmniError::Download(
                "No portable MariaDB/MySQL archive available for windows-aarch64; install MariaDB x64 manually.".into(),
            ));
        }
        (DatabaseEngine::MongoDb, TargetOs::Linux, TargetArch::X86_64) => (
            "8.0.4",
            "https://fastdl.mongodb.org/linux/mongodb-linux-x86_64-ubuntu2204-8.0.4.tgz".into(),
            "mongod",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MongoDb, TargetOs::Linux, TargetArch::Aarch64) => (
            "8.0.4",
            "https://fastdl.mongodb.org/linux/mongodb-linux-aarch64-ubuntu2204-8.0.4.tgz".into(),
            "mongod",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MongoDb, TargetOs::MacOs, TargetArch::Aarch64) => (
            "8.0.4",
            "https://fastdl.mongodb.org/osx/mongodb-macos-arm64-8.0.4.tgz".into(),
            "mongod",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MongoDb, TargetOs::MacOs, TargetArch::X86_64) => (
            "8.0.4",
            "https://fastdl.mongodb.org/osx/mongodb-macos-x86_64-8.0.4.tgz".into(),
            "mongod",
            ArchiveFormat::TarGz,
        ),
        (DatabaseEngine::MongoDb, TargetOs::Windows, TargetArch::X86_64) => (
            "8.0.4",
            "https://fastdl.mongodb.org/windows/mongodb-windows-x86_64-8.0.4.zip".into(),
            "mongod.exe",
            ArchiveFormat::Zip,
        ),
        (DatabaseEngine::MongoDb, TargetOs::Windows, TargetArch::Aarch64) => {
            return Err(OmniError::Download(
                "No portable MongoDB archive available for windows-aarch64.".into(),
            ));
        }
    };

    Ok(BinarySpec {
        engine,
        version: version.to_string(),
        url,
        binary_filename: binary_filename.to_string(),
        archive_format,
        platform_label,
    })
}

fn search_in_dir_tree(root: &Path, candidate_names: &[&str]) -> Option<PathBuf> {
    if !root.is_dir() {
        return None;
    }
    for name in candidate_names {
        let direct = root.join(name);
        if direct.is_file() {
            return Some(direct);
        }
        let in_bin = root.join("bin").join(name);
        if in_bin.is_file() {
            return Some(in_bin);
        }
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let sub = entry.path();
            if !sub.is_dir() {
                continue;
            }
            for name in candidate_names {
                let in_sub_bin = sub.join("bin").join(name);
                if in_sub_bin.is_file() {
                    return Some(in_sub_bin);
                }
                let in_sub = sub.join(name);
                if in_sub.is_file() {
                    return Some(in_sub);
                }
            }
        }
    }
    None
}

async fn extract_archive(archive: &Path, dest: &Path, format: ArchiveFormat) -> Result<String> {
    match format {
        ArchiveFormat::TarGz => {
            let out = Command::new("tar")
                .arg("-xzf")
                .arg(archive)
                .arg("-C")
                .arg(dest)
                .output()
                .await
                .map_err(|e| OmniError::Download(format!("failed to run tar: {e}")))?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr);
                return Err(OmniError::Download(format!(
                    "tar extraction failed ({}): {}",
                    out.status,
                    stderr.trim()
                )));
            }
            Ok("tar -xzf".into())
        }
        ArchiveFormat::Zip => {
            #[cfg(windows)]
            {
                let script = format!(
                    "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                    archive.display().to_string().replace('\'', "''"),
                    dest.display().to_string().replace('\'', "''")
                );
                let out = Command::new("powershell")
                    .args(["-NoProfile", "-Command", &script])
                    .output()
                    .await
                    .map_err(|e| {
                        OmniError::Download(format!("failed to run PowerShell Expand-Archive: {e}"))
                    })?;
                if !out.status.success() {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    return Err(OmniError::Download(format!(
                        "Expand-Archive failed ({}): {}",
                        out.status,
                        stderr.trim()
                    )));
                }
                Ok("Expand-Archive".into())
            }
            #[cfg(not(windows))]
            {
                let unzip_res = Command::new("unzip")
                    .arg("-o")
                    .arg("-q")
                    .arg(archive)
                    .arg("-d")
                    .arg(dest)
                    .output()
                    .await;
                if let Ok(out) = unzip_res {
                    if out.status.success() {
                        return Ok("unzip".into());
                    }
                }
                let out = Command::new("tar")
                    .arg("-xf")
                    .arg(archive)
                    .arg("-C")
                    .arg(dest)
                    .output()
                    .await
                    .map_err(|e| OmniError::Download(format!("failed to extract zip: {e}")))?;
                if !out.status.success() {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    return Err(OmniError::Download(format!(
                        "zip extraction failed ({}): {}",
                        out.status,
                        stderr.trim()
                    )));
                }
                Ok("tar -xf".into())
            }
        }
        ArchiveFormat::RawBinary => Ok("raw".into()),
    }
}

/// Manages local installation, streaming download, extraction, and live logs of DB engine binaries.
#[derive(Clone)]
pub struct BinaryManager {
    base_dir: PathBuf,
    logs: Arc<RwLock<Vec<InstallLogEntry>>>,
    progress: Arc<RwLock<HashMap<DatabaseEngine, InstallProgress>>>,
}

impl Default for BinaryManager {
    fn default() -> Self {
        let base_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("omnidb")
            .join("binaries");
        Self::new(base_dir)
    }
}

impl BinaryManager {
    pub fn new(base_dir: PathBuf) -> Self {
        Self {
            base_dir,
            logs: Arc::new(RwLock::new(Vec::new())),
            progress: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn base_dir(&self) -> &PathBuf {
        &self.base_dir
    }

    pub fn install_dir(&self, engine: DatabaseEngine, version: &str) -> PathBuf {
        self.base_dir.join(engine.to_string()).join(version)
    }

    pub fn binary_path(&self, engine: DatabaseEngine) -> Result<PathBuf> {
        let spec = resolve_spec(engine, Platform::current()?)?;
        Ok(self
            .install_dir(engine, &spec.version)
            .join(spec.binary_filename))
    }

    /// Locates an installed managed server binary across direct, `bin/`, or `<extracted>/bin/`.
    pub fn find_installed_binary(&self, engine: DatabaseEngine) -> Option<PathBuf> {
        let spec = resolve_spec(engine, Platform::current().ok()?).ok()?;
        let dir = self.install_dir(engine, &spec.version);
        let candidates: &[&str] = match engine {
            DatabaseEngine::MariaDb | DatabaseEngine::MySql => {
                &["mariadbd", "mariadbd.exe", "mysqld", "mysqld.exe"]
            }
            DatabaseEngine::Postgres => &["postgres", "postgres.exe"],
            DatabaseEngine::MongoDb => &["mongod", "mongod.exe"],
            DatabaseEngine::Sqlite => &["sqlite3", "sqlite3.exe"],
        };
        search_in_dir_tree(&dir, candidates)
    }

    /// Locates a companion tool (e.g., `initdb`, `mariadb-install-db`) inside a managed engine dir.
    pub fn find_companion_binary(&self, engine: DatabaseEngine, names: &[&str]) -> Option<PathBuf> {
        let spec = resolve_spec(engine, Platform::current().ok()?).ok()?;
        let dir = self.install_dir(engine, &spec.version);
        search_in_dir_tree(&dir, names)
    }

    pub fn is_installed(&self, engine: DatabaseEngine) -> bool {
        self.find_installed_binary(engine).is_some()
    }

    pub async fn log(&self, engine: &str, level: &str, message: impl Into<String>) {
        let entry = InstallLogEntry {
            timestamp: utc_hms(),
            engine: engine.to_string(),
            level: level.to_string(),
            message: message.into(),
        };
        let mut logs = self.logs.write().await;
        if logs.len() >= MAX_LOG_ENTRIES {
            let drain = logs.len() - MAX_LOG_ENTRIES + 1;
            logs.drain(0..drain);
        }
        logs.push(entry);
    }

    pub async fn logs(&self) -> Vec<InstallLogEntry> {
        self.logs.read().await.clone()
    }

    pub async fn clear_logs(&self) {
        self.logs.write().await.clear();
    }

    pub async fn all_progress(&self) -> Vec<InstallProgress> {
        let map = self.progress.read().await;
        let mut list: Vec<InstallProgress> = map.values().cloned().collect();
        list.sort_by_key(|p| format!("{}", p.engine));
        list
    }

    async fn set_progress(&self, entry: InstallProgress) {
        self.progress.write().await.insert(entry.engine, entry);
    }

    /// Streams, extracts, and registers the official portable archive for the current platform,
    /// recording live progress and log entries for the Log Console.
    pub async fn install_engine(
        &self,
        engine: DatabaseEngine,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf> {
        if engine == DatabaseEngine::Sqlite {
            self.log("sqlite", "ok", "SQLite is embedded via sqlx — no download required.").await;
            return Ok(PathBuf::from("embedded (sqlx)"));
        }

        let eng_key = engine.to_string();
        let platform = Platform::current()?;
        let spec = resolve_spec(engine, platform).inspect_err(|err| {
            let this = self.clone();
            let k = eng_key.clone();
            let m = err.to_string();
            let _ = tokio::spawn(async move {
                this.log(&k, "error", m).await;
            });
        })?;

        let dir = self.install_dir(engine, &spec.version);
        tokio::fs::create_dir_all(&dir).await?;

        let ext_suffix = match spec.archive_format {
            ArchiveFormat::TarGz => ".tar.gz",
            ArchiveFormat::Zip => ".zip",
            ArchiveFormat::RawBinary => "",
        };
        let archive_path = dir.join(format!("download{ext_suffix}.part"));
        let final_archive = dir.join(format!("download{ext_suffix}"));

        self.set_progress(InstallProgress {
            engine,
            status: InstallStatus::Downloading,
            downloaded_bytes: 0,
            total_bytes: None,
            percent: Some(0.0),
            target_path: None,
            error: None,
        })
        .await;
        self.log(
            &eng_key,
            "info",
            format!(
                "Detected platform {}. Downloading {} v{}...",
                spec.platform_label, eng_key, spec.version
            ),
        )
        .await;
        self.log(&eng_key, "info", format!("GET {}", spec.url)).await;

        let res: Result<PathBuf> = async {
            let client = reqwest::Client::builder()
                .user_agent("OmniDB/1.0")
                .build()
                .map_err(|e| OmniError::Download(format!("http client error: {e}")))?;

            let response = client
                .get(&spec.url)
                .send()
                .await
                .map_err(|e| OmniError::Download(format!("request failed: {e}")))?;

            if !response.status().is_success() {
                return Err(OmniError::Download(format!(
                    "HTTP {} for {}",
                    response.status(),
                    spec.url
                )));
            }

            let total = response.content_length();
            if let Some(t) = total {
                self.log(
                    &eng_key,
                    "info",
                    format!("Archive size: {:.1} MB", t as f64 / 1_048_576.0),
                )
                .await;
            }

            let mut downloaded: u64 = 0;
            let mut last_logged_pct: u64 = 0;
            let mut file = tokio::fs::File::create(&archive_path).await?;
            let mut stream = response.bytes_stream();

            while let Some(chunk) = stream.next().await {
                let bytes = chunk.map_err(|e| OmniError::Download(format!("stream error: {e}")))?;
                file.write_all(&bytes).await?;
                downloaded += bytes.len() as u64;

                let pct = total.map(|t| {
                    if t > 0 {
                        ((downloaded as f64 / t as f64) * 100.0).min(100.0) as f32
                    } else {
                        0.0
                    }
                });

                self.set_progress(InstallProgress {
                    engine,
                    status: InstallStatus::Downloading,
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    percent: pct,
                    target_path: None,
                    error: None,
                })
                .await;

                if let Some(cb) = on_progress.as_ref() {
                    cb(downloaded, total);
                }

                if let Some(p) = pct {
                    let bucket = (p as u64 / 10) * 10;
                    if bucket >= last_logged_pct + 10 && bucket <= 100 {
                        last_logged_pct = bucket;
                        self.log(
                            &eng_key,
                            "info",
                            format!(
                                "Downloaded {bucket}% ({:.1} / {:.1} MB)",
                                downloaded as f64 / 1_048_576.0,
                                total.unwrap_or(0) as f64 / 1_048_576.0
                            ),
                        )
                        .await;
                    }
                }
            }
            file.flush().await?;
            drop(file);

            tokio::fs::rename(&archive_path, &final_archive).await?;

            self.set_progress(InstallProgress {
                engine,
                status: InstallStatus::Extracting,
                downloaded_bytes: downloaded,
                total_bytes: total,
                percent: Some(100.0),
                target_path: None,
                error: None,
            })
            .await;

            if spec.archive_format == ArchiveFormat::RawBinary {
                let target_path = dir.join(&spec.binary_filename);
                tokio::fs::rename(&final_archive, &target_path).await?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut perms = std::fs::metadata(&target_path)?.permissions();
                    perms.set_mode(0o755);
                    std::fs::set_permissions(&target_path, perms)?;
                }
                return Ok(target_path);
            }

            self.log(
                &eng_key,
                "info",
                format!("Extracting archive to {}...", dir.display()),
            )
            .await;
            let tool = extract_archive(&final_archive, &dir, spec.archive_format).await?;
            self.log(&eng_key, "info", format!("Extracted using {tool}.")).await;
            let _ = tokio::fs::remove_file(&final_archive).await;

            let target_path = self.find_installed_binary(engine).ok_or_else(|| {
                OmniError::Download(format!(
                    "extracted archive in '{}' but could not find '{}'",
                    dir.display(),
                    spec.binary_filename
                ))
            })?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(parent) = target_path.parent() {
                    if let Ok(entries) = std::fs::read_dir(parent) {
                        for entry in entries.flatten() {
                            let p = entry.path();
                            if p.is_file() {
                                if let Ok(meta) = std::fs::metadata(&p) {
                                    let mut perms = meta.permissions();
                                    perms.set_mode(0o755);
                                    let _ = std::fs::set_permissions(&p, perms);
                                }
                            }
                        }
                    }
                }
            }

            Ok(target_path)
        }
        .await;

        match res {
            Ok(target_path) => {
                let path_str = target_path.display().to_string();
                self.set_progress(InstallProgress {
                    engine,
                    status: InstallStatus::Done,
                    downloaded_bytes: 0,
                    total_bytes: None,
                    percent: Some(100.0),
                    target_path: Some(path_str.clone()),
                    error: None,
                })
                .await;
                self.log(
                    &eng_key,
                    "ok",
                    format!("Installed successfully: {path_str}"),
                )
                .await;
                Ok(target_path)
            }
            Err(err) => {
                let _ = tokio::fs::remove_file(&archive_path).await;
                let msg = err.to_string();
                self.set_progress(InstallProgress {
                    engine,
                    status: InstallStatus::Failed,
                    downloaded_bytes: 0,
                    total_bytes: None,
                    percent: None,
                    target_path: None,
                    error: Some(msg.clone()),
                })
                .await;
                self.log(&eng_key, "error", format!("Install failed: {msg}"))
                    .await;
                Err(err)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_current_platform_and_resolves_supported_engines() {
        let platform = Platform::current().unwrap();
        for engine in [
            DatabaseEngine::Sqlite,
            DatabaseEngine::Postgres,
            DatabaseEngine::MongoDb,
        ] {
            let spec = resolve_spec(engine, platform).unwrap();
            assert!(!spec.version.is_empty());
            assert!(!spec.binary_filename.is_empty());
            if engine != DatabaseEngine::Sqlite {
                assert!(spec.url.starts_with("https://"));
            }
        }
        let maria = resolve_spec(
            DatabaseEngine::MariaDb,
            Platform {
                os: TargetOs::Linux,
                arch: TargetArch::X86_64,
            },
        )
        .unwrap();
        assert!(maria.url.contains("archive.mariadb.org"));
    }

    #[test]
    fn computes_install_dir_and_finds_nested_bin_binary() {
        let temp_base =
            std::env::temp_dir().join(format!("omnidb-binary-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_base);
        let mgr = BinaryManager::new(temp_base.clone());
        let expected_path = mgr.binary_path(DatabaseEngine::MongoDb).unwrap();
        assert!(!mgr.is_installed(DatabaseEngine::MongoDb));

        let nested = expected_path
            .parent()
            .unwrap()
            .join("mongodb-linux-8.0.4")
            .join("bin")
            .join("mongod");
        std::fs::create_dir_all(nested.parent().unwrap()).unwrap();
        std::fs::write(&nested, b"bin").unwrap();
        assert!(mgr.is_installed(DatabaseEngine::MongoDb));
        assert_eq!(
            mgr.find_installed_binary(DatabaseEngine::MongoDb).unwrap(),
            nested
        );

        let _ = std::fs::remove_dir_all(&temp_base);
    }

    #[tokio::test]
    async fn appends_and_clears_install_logs() {
        let mgr = BinaryManager::new(std::env::temp_dir().join("omnidb-log-test"));
        mgr.log("mongo_db", "info", "starting").await;
        mgr.log("mongo_db", "ok", "done").await;
        assert_eq!(mgr.logs().await.len(), 2);
        mgr.clear_logs().await;
        assert!(mgr.logs().await.is_empty());
    }
}

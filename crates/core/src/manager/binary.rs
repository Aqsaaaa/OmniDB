use std::path::PathBuf;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

use crate::drivers::DatabaseEngine;
use crate::error::{OmniError, Result};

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
}

/// Download metadata for a database engine binary on a specific platform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinarySpec {
    pub engine: DatabaseEngine,
    pub version: String,
    pub url: String,
    pub binary_filename: String,
}

pub type ProgressCallback = Box<dyn Fn(u64, Option<u64>) + Send + Sync>;

/// Resolves the default download URL and executable filename for a given engine and platform.
pub fn resolve_spec(engine: DatabaseEngine, platform: Platform) -> Result<BinarySpec> {
    let os_slug = match platform.os {
        TargetOs::Linux => "linux",
        TargetOs::MacOs => "darwin",
        TargetOs::Windows => "windows",
    };
    let arch_slug = match platform.arch {
        TargetArch::X86_64 => "x86_64",
        TargetArch::Aarch64 => "aarch64",
    };
    let ext = match platform.os {
        TargetOs::Windows => ".exe",
        _ => "",
    };

    // ponytail: mirror URLs are placeholders pointing to a configurable OmniDB release bucket -> wire official vendor archives with SHA-256 verification and tar.gz/zip extraction
    let (engine_slug, version, bin_base) = match engine {
        DatabaseEngine::Sqlite => ("sqlite", "3.49.1", "sqlite3"),
        DatabaseEngine::MariaDb | DatabaseEngine::MySql => ("mariadb", "11.4.5", "mariadbd"),
        DatabaseEngine::Postgres => ("postgres", "17.4", "postgres"),
        DatabaseEngine::MongoDb => ("mongodb", "8.0.5", "mongod"),
    };

    let binary_filename = format!("{bin_base}{ext}");
    let url = format!(
        "https://releases.omnidb.local/binaries/{engine_slug}/{version}/{engine_slug}-{version}-{os_slug}-{arch_slug}{ext}"
    );

    Ok(BinarySpec {
        engine,
        version: version.to_string(),
        url,
        binary_filename,
    })
}

/// Manages local installation and streaming download of database engine binaries.
#[derive(Debug, Clone)]
pub struct BinaryManager {
    base_dir: PathBuf,
}

impl Default for BinaryManager {
    fn default() -> Self {
        let base_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("omnidb")
            .join("binaries");
        Self { base_dir }
    }
}

impl BinaryManager {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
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

    pub fn is_installed(&self, engine: DatabaseEngine) -> bool {
        self.binary_path(engine).map(|p| p.is_file()).unwrap_or(false)
    }

    /// Downloads the engine binary for the current platform using a `.part` temp file
    /// and atomic rename once complete.
    pub async fn download(
        &self,
        engine: DatabaseEngine,
        on_progress: Option<ProgressCallback>,
    ) -> Result<PathBuf> {
        let spec = resolve_spec(engine, Platform::current()?)?;
        let dir = self.install_dir(engine, &spec.version);
        tokio::fs::create_dir_all(&dir).await?;

        let target_path = dir.join(&spec.binary_filename);
        let part_path = dir.join(format!("{}.part", spec.binary_filename));

        let client = reqwest::Client::new();
        let response = client
            .get(&spec.url)
            .send()
            .await
            .map_err(|e| OmniError::Download(format!("request failed for {}: {e}", spec.url)))?;

        if !response.status().is_success() {
            return Err(OmniError::Download(format!(
                "download failed with HTTP {} for {}",
                response.status(),
                spec.url
            )));
        }

        let total = response.content_length();
        let mut downloaded: u64 = 0;
        let mut file = tokio::fs::File::create(&part_path).await?;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let bytes = chunk.map_err(|e| OmniError::Download(format!("stream error: {e}")))?;
            file.write_all(&bytes).await?;
            downloaded += bytes.len() as u64;
            if let Some(cb) = on_progress.as_ref() {
                cb(downloaded, total);
            }
        }
        file.flush().await?;
        drop(file);

        // ponytail: archive extraction (tar.gz/zip) deferred -> add flate2/tar/zip extraction when shipping bundled engine archives
        tokio::fs::rename(&part_path, &target_path).await?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&target_path)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&target_path, perms)?;
        }

        Ok(target_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_current_platform_and_resolves_all_engines() {
        let platform = Platform::current().unwrap();
        for engine in [
            DatabaseEngine::Sqlite,
            DatabaseEngine::MariaDb,
            DatabaseEngine::MySql,
            DatabaseEngine::Postgres,
            DatabaseEngine::MongoDb,
        ] {
            let spec = resolve_spec(engine, platform).unwrap();
            assert!(!spec.version.is_empty());
            assert!(spec.url.starts_with("https://"));
            assert!(!spec.binary_filename.is_empty());
        }
    }

    #[test]
    fn computes_install_dir_and_tracks_installed_state() {
        let temp_base = std::env::temp_dir().join(format!(
            "omnidb-binary-test-{}",
            std::process::id()
        ));
        let mgr = BinaryManager::new(temp_base.clone());
        let expected_path = mgr.binary_path(DatabaseEngine::Sqlite).unwrap();
        assert!(!mgr.is_installed(DatabaseEngine::Sqlite));

        std::fs::create_dir_all(expected_path.parent().unwrap()).unwrap();
        std::fs::write(&expected_path, b"bin").unwrap();
        assert!(mgr.is_installed(DatabaseEngine::Sqlite));

        let _ = std::fs::remove_dir_all(&temp_base);
    }
}


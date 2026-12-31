use keyring::{Entry, Error as KeyringError};

use crate::error::{OmniError, Result};

const SERVICE_NAME: &str = "omnidb";

/// Thin wrapper over the OS keychain (`libsecret` / Keychain / Credential Manager).
/// Never prints or logs secret values.
#[derive(Debug, Clone, Default)]
pub struct CredentialStore;

impl CredentialStore {
    pub fn new() -> Self {
        Self
    }

    fn entry(&self, connection_id: &str) -> Result<Entry> {
        Entry::new(SERVICE_NAME, connection_id)
            .map_err(|e| OmniError::Keyring(format!("failed to open keyring entry: {e}")))
    }

    pub fn store_secret(&self, connection_id: &str, secret: &str) -> Result<()> {
        let entry = self.entry(connection_id)?;
        entry
            .set_password(secret)
            .map_err(|e| OmniError::Keyring(format!("failed to store credential: {e}")))
    }

    pub fn get_secret(&self, connection_id: &str) -> Result<Option<String>> {
        let entry = self.entry(connection_id)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(e) => Err(OmniError::Keyring(format!("failed to read credential: {e}"))),
        }
    }

    pub fn delete_secret(&self, connection_id: &str) -> Result<()> {
        let entry = self.entry(connection_id)?;
        match entry.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(e) => Err(OmniError::Keyring(format!("failed to delete credential: {e}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_store_and_handles_missing_entry_without_panicking() {
        let store = CredentialStore::new();
        // In headless CI/sandbox without a Secret Service daemon this returns Err(Keyring),
        // which callers handle gracefully. Ensure no panic and no secret leakage.
        let res = store.get_secret("omnidb-nonexistent-test-key");
        assert!(matches!(res, Ok(None) | Err(OmniError::Keyring(_))));
    }
}


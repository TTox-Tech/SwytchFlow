//! The operating system's keychain, through the one store each platform needs.
//!
//! Every entry keeps the name keyring 3 gave it, so a key saved by an older version still opens.
//! Only a real `NoEntry` may pass as "nothing saved": the caller then makes a new data key. A
//! keychain that is locked or does not answer is an error.

use super::SERVICE;
use keyring_core::{CredentialStore, Entry, Result};
use std::sync::Arc;

#[cfg(target_os = "linux")]
fn entry(name: &str) -> Result<Entry> {
    let store: Arc<CredentialStore> = dbus_secret_service_keyring_store::Store::new()?;
    // keyring 3 wrote this attribute on every entry. Without it a new entry would look different.
    Entry::new_in_store_with_modifiers(&store, SERVICE, name, &std::collections::HashMap::from([("target", "default")]))
}

#[cfg(windows)]
fn entry(name: &str) -> Result<Entry> {
    let store: Arc<CredentialStore> = windows_native_keyring_store::Store::new()?;
    Entry::new_in_store(&store, SERVICE, name)
}

#[cfg(target_os = "macos")]
fn entry(name: &str) -> Result<Entry> {
    let store: Arc<CredentialStore> = apple_native_keyring_store::keychain::Store::new()?;
    Entry::new_in_store(&store, SERVICE, name)
}

pub(super) fn read(name: &str) -> Result<String> {
    entry(name)?.get_password()
}

pub(super) fn write(name: &str, value: &str) -> Result<()> {
    entry(name)?.set_password(value)
}

pub(super) fn delete(name: &str) -> Result<()> {
    entry(name)?.delete_credential()
}

/// These use a real keychain, so they are ignored by default. CI runs them on a machine that is
/// thrown away, after saving `ci-keyring3` the way keyring 3 did; see `ci.yml`.
#[cfg(test)]
mod tests {
    use super::*;
    use keyring_core::Error;

    #[test]
    #[ignore = "writes to this computer's keychain"]
    fn an_entry_from_keyring_3_opens_changes_and_goes() {
        let name = "ci-keyring3";
        assert_eq!(read(name).unwrap(), "saved by keyring 3");
        write(name, "changed").unwrap();
        assert_eq!(read(name).unwrap(), "changed");
        delete(name).unwrap();
        assert!(matches!(read(name), Err(Error::NoEntry)));
    }

    #[test]
    #[ignore = "needs a locked keychain"]
    fn a_locked_keychain_is_not_an_empty_one() {
        let found = read("ci-locked");
        assert!(matches!(&found, Err(e) if !matches!(e, Error::NoEntry)), "{found:?}");
    }
}

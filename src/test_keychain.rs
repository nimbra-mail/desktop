//! The tests' keychain: the engine's secrets (sign-ins, the stores' keys) kept in memory
//! for the run, so no test reads or writes the system's keychain. `folders::sandbox` puts
//! it in place, with the tests' folders.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Every secret kept, by (service, user).
type Items = Arc<Mutex<HashMap<(String, String), Vec<u8>>>>;

struct Builder(Items);

/// One entry of the tests' keychain.
pub(crate) struct Item(Items, (String, String));

impl keyring::credential::CredentialBuilderApi for Builder {
    fn build(
        &self,
        _: Option<&str>,
        service: &str,
        user: &str,
    ) -> keyring::Result<Box<keyring::credential::Credential>> {
        Ok(Box::new(Item(
            self.0.clone(),
            (service.to_string(), user.to_string()),
        )))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl keyring::credential::CredentialApi for Item {
    fn set_secret(&self, secret: &[u8]) -> keyring::Result<()> {
        let mut items = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        items.insert(self.1.clone(), secret.to_vec());
        Ok(())
    }

    fn get_secret(&self) -> keyring::Result<Vec<u8>> {
        let items = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        items.get(&self.1).cloned().ok_or(keyring::Error::NoEntry)
    }

    fn delete_credential(&self) -> keyring::Result<()> {
        let mut items = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        items
            .remove(&self.1)
            .map(|_| ())
            .ok_or(keyring::Error::NoEntry)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Routes every keychain entry made from now on to memory, once a run.
pub fn install() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        keyring::set_default_credential_builder(Box::new(Builder(Items::default())));
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_tests_keychain_is_in_memory() {
        crate::folders::sandbox();
        let entry = keyring::Entry::new("nimbra-tests", "probe").unwrap();
        assert!(entry.get_credential().is::<super::Item>());
    }

    #[test]
    fn a_secret_kept_is_read_back_by_a_later_entry() {
        crate::folders::sandbox();
        let user = "kept-and-read";
        keyring::Entry::new("nimbra-tests", user)
            .unwrap()
            .set_password("secret")
            .unwrap();
        let again = keyring::Entry::new("nimbra-tests", user).unwrap();
        assert_eq!(again.get_password().unwrap(), "secret");
    }
}

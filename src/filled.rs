//! The services filling the slots this one uses (bmo-app-sdk's `docs/slots.md`), found by the slot's name in the
//! account service's list of attachments and called under this service's own key alone.

use std::sync::Arc;

use bmo_app_attach::{Account, Slots};

use crate::settings;

/// The slot of the machines a synced place commands and carries files through.
pub const MACHINES: &str = "agency/machines";
/// The slot a person's Graph token is borrowed from.
pub const PERSON_TOKENS: &str = "common/person-tokens";
/// The slot of the other hosts whose files the office engine opens.
pub const OFFICE_FILES: &str = "common/office-files";

/// The fillers of the slots. With no account service named or no key held, every slot is empty.
#[derive(Clone, Debug, Default)]
pub struct Filled {
  slots: Option<Arc<Slots>>,
  key: Option<String>,
}

impl Filled {
  pub fn new(accounts: &settings::Accounts, key: Option<&str>) -> Self {
    let address = accounts.address.trim();
    let key = key.map(str::to_owned);
    let slots = key
      .as_deref()
      .filter(|_| !address.is_empty())
      .map(|key| Arc::new(Slots::new(Account::new(address, &accounts.token, key))));

    Self { slots, key }
  }

  /// The key a filler is called under.
  pub fn key(&self) -> Option<&str> {
    self.key.as_deref()
  }

  /// The addresses of the services filling `slot`, in the order of their names, with no closing slash; an error is
  /// a list that was never read.
  pub async fn all(&self, slot: &str) -> Result<Vec<String>, String> {
    let Some(slots) = &self.slots else {
      return Ok(Vec::new());
    };
    let filling = slots
      .all(slot)
      .await
      .map_err(|why| format!("who fills {slot} could not be read: {why}"))?;

    Ok(filling.into_iter().map(|one| one.address.trim_end_matches('/').to_owned()).collect())
  }

  /// The first by name of the services filling `slot`, none where nothing does.
  pub async fn first(&self, slot: &str) -> Result<Option<String>, String> {
    Ok(self.all(slot).await?.into_iter().next())
  }
}

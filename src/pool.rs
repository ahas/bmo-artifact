//! The archive's database as this service holds it: the handle on it, and why work on it stopped. Pools,
//! statements and a plan the schema outlived are bmo-app-store's (`docs/layout.md`, "Storage").

use std::sync::{Arc, OnceLock};

use bmo_app_store::{connect_lazy, pool};
use sea_orm::DatabaseConnection;

bmo_app_store::fault!("the archive's database");

impl From<sqlx::Error> for Fault {
  fn from(error: sqlx::Error) -> Self {
    Self::new(format!("the archive's database: {error}"))
  }
}

// The most connections a shell or the server holds on the archive at once.
const CONNECTIONS: u32 = 8;

/// The archive's database as a shell or the server holds it: the address its settings name, opened
/// the first time a statement is asked of it. Clones share the one pool.
#[derive(Clone, Debug)]
pub struct Archive {
  place: String,
  db: Arc<OnceLock<DatabaseConnection>>,
}

impl Archive {
  /// The archive at a PostgreSQL address, not yet opened.
  pub fn new(place: impl Into<String>) -> Self {
    Self {
      place: place.into(),
      db: Arc::default(),
    }
  }

  /// The address it stands at.
  pub fn place(&self) -> &str {
    &self.place
  }

  /// The pool on it, opened on the first ask. The pool connects nothing until its first statement, so
  /// an address that cannot be reached is met there; one that cannot be read is met here.
  pub fn db(&self) -> Result<&DatabaseConnection, Fault> {
    if let Some(db) = self.db.get() {
      return Ok(db);
    }

    let db = connect_lazy(&self.place, pool(CONNECTIONS).min_connections(0))?;

    Ok(self.db.get_or_init(|| db))
  }
}

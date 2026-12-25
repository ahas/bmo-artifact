//! A test's own database on the test server (`docs/layout.md`, "Tests"): this repository's migrator run
//! once per test binary into a template database, and each test handed a copy of it, which the server
//! makes in a fraction of the time a migration takes. A copy is dropped when its test is done, and the
//! test fails if it cannot be.

use bmo_app_store::{connect as opened, pool};
use bmo_app_testing::postgres::{Databases, address_of, drop_apart};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement, Value};

static DATABASES: Databases = Databases::new("bmo_artifact_test_tmpl_", "bmo_artifact_test_copy_");

// A connection to a database of the test server, through the pool the service opens its own by.
async fn connect(database: &str) -> DatabaseConnection {
  opened(&address_of(database), pool(4)).await.expect("the database answers")
}

/// A database of the test's own, dropped when the guard goes.
pub struct Scratch {
  database: String,
  db: DatabaseConnection,
}

impl Scratch {
  /// A copy of this binary's migrated, empty template.
  pub async fn new() -> Scratch {
    let migrated = |name: String| async move {
      let db = connect(&name).await;

      bmo_artifact::store::migration::migrate(&db).await.expect("the template migrates");
      db.close().await.expect("the template's connection closes");
    };

    Self::made(DATABASES.copy(migrated).await).await
  }

  /// A database with nothing in it, not even the migrations' record.
  pub async fn blank() -> Scratch {
    Self::made(DATABASES.blank().await).await
  }

  async fn made(database: String) -> Scratch {
    let db = connect(&database).await;

    Scratch { database, db }
  }

  /// The database's address, as a reader handed one opens it.
  pub fn address(&self) -> String {
    address_of(&self.database)
  }

  pub fn db(&self) -> &DatabaseConnection {
    &self.db
  }

  /// A statement run as written.
  pub async fn run(&self, sql: &str, values: Vec<Value>) {
    self
      .db
      .execute(Statement::from_sql_and_values(DbBackend::Postgres, sql, values))
      .await
      .expect("the statement runs");
  }

  /// A count a statement answers.
  pub async fn count(&self, sql: &str, values: Vec<Value>) -> i64 {
    let row = self
      .db
      .query_one(Statement::from_sql_and_values(DbBackend::Postgres, sql, values))
      .await
      .expect("the statement reads")
      .expect("a row");

    row.try_get_by_index::<i64>(0).expect("a count")
  }
}

impl Drop for Scratch {
  fn drop(&mut self) {
    if let Err(error) = drop_apart(std::mem::take(&mut self.database), None)
      && !std::thread::panicking()
    {
      panic!("the scratch database is dropped: {error}");
    }
  }
}

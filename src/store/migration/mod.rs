//! The document tables' migrations, from the 1.0.0 baseline, run by SeaORM's migrator, which keeps the ones it
//! ran in its own table beside them (`docs/layout.md`, "Storage").

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::DatabaseConnection;

pub mod m20261124_000002_baseline;
pub mod m20261201_000001_owner_units;
pub mod m20261208_000001_relation_writes;
pub mod m20261215_000001_inline_picture;
pub mod m20261216_000001_share_passwords;

/// The table the migrator keeps its record in.
pub const MIGRATIONS_TABLE: &str = "seaql_migrations";

/// The migration that makes the schema whole.
pub const BASELINE: &str = m20261124_000002_baseline::NAME;

/// The record an install from before 1.0.0 holds once every migration of its last release ran. Its schema
/// is the baseline's.
pub const BEFORE: [&str; 12] = [
  "m20261016_000001_documents",
  "m20261017_000001_research_profiles",
  "m20261019_000001_news_briefs",
  "m20261019_000002_drop_news_briefs",
  "m20261020_000001_redesign",
  "m20261020_000002_drop_research_profiles",
  "m20261028_000001_share_notes",
  "m20261113_000001_member_shares",
  "m20261116_000001_owners",
  "m20261121_000001_reads",
  "m20261123_000001_read_times",
  "m20261124_000001_places",
];

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
  fn migrations() -> Vec<Box<dyn MigrationTrait>> {
    vec![
      Box::new(m20261124_000002_baseline::Migration),
      Box::new(m20261201_000001_owner_units::Migration),
      Box::new(m20261208_000001_relation_writes::Migration),
      Box::new(m20261215_000001_inline_picture::Migration),
      Box::new(m20261216_000001_share_passwords::Migration),
    ]
  }
}

/// Every migration a database has not run yet, run on it, after an install from before 1.0.0 is taken as it
/// stands; how many there were.
pub async fn migrate(db: &DatabaseConnection) -> Result<usize, DbErr> {
  bmo_app_store::adopt(db, MIGRATIONS_TABLE, &BEFORE, BASELINE).await?;
  let pending = Migrator::get_pending_migrations(db).await?.len();

  Migrator::up(db, None).await?;

  Ok(pending)
}

//! A document and an import owned by an organisation unit (`docs/artifact.md`, "Owners"): the owning unit's number
//! beside the owning account, at most one of the two on a row.

use sea_orm_migration::prelude::*;

pub const NAME: &str = "m20261201_000001_owner_units";

pub struct Migration;

impl MigrationName for Migration {
  fn name(&self) -> &str {
    NAME
  }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager.get_connection().execute_unprepared(include_str!("owner_units.sql")).await?;
    Ok(())
  }

  async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
    Err(DbErr::Migration(
      "the owning units are not undone; a later migration changes them".into(),
    ))
  }
}

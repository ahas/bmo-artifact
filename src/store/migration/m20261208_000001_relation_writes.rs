//! The relations this service wrote to the account service (`docs/artifact.md`, "Owners"): each document's object, the
//! relation and the subject, so the relations a document no longer calls for are found and removed.

use sea_orm_migration::prelude::*;

pub const NAME: &str = "m20261208_000001_relation_writes";

pub struct Migration;

impl MigrationName for Migration {
  fn name(&self) -> &str {
    NAME
  }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager.get_connection().execute_unprepared(include_str!("relation_writes.sql")).await?;
    Ok(())
  }

  async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
    Err(DbErr::Migration(
      "the relations written are not undone; a later migration changes them".into(),
    ))
  }
}

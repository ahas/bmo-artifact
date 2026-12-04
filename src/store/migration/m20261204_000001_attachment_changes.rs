//! A kept file's time of change (`docs/artifact.md`, "Attachments"): when its bytes were last kept, in epoch
//! milliseconds, none for a file kept before it was written and never replaced since.

use sea_orm_migration::prelude::*;

pub const NAME: &str = "m20261204_000001_attachment_changes";

pub struct Migration;

impl MigrationName for Migration {
  fn name(&self) -> &str {
    NAME
  }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    manager.get_connection().execute_unprepared(include_str!("attachment_changes.sql")).await?;
    Ok(())
  }

  async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
    Err(DbErr::Migration(
      "the attachments' times of change are not undone; a later migration changes them".into(),
    ))
  }
}

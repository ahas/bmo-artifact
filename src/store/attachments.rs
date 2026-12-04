//! The rows of the files a document keeps, `archive_attachments` (`docs/artifact.md`, "Attachments"), read
//! as the API answers them. Its time of keeping is epoch seconds and its time of change epoch milliseconds, both
//! answered in milliseconds.

use sea_orm::{ConnectionTrait, QueryResult};

use super::{all, now_ms, one, run};
use crate::plumbing::refusal::Refusal;
use crate::wire::Attachment;

const COLUMNS: &str = r#""id", "search_id", "name", "type", "media", "bytes", "role", "kept_at" * 1000 AS "created_at",
  COALESCE("changed_at", "kept_at" * 1000) AS "changed_at", "path""#;

/// One kept file's row, with where it stands on the disk.
pub struct Kept {
  pub attachment: Attachment,
  pub path: String,
}

fn kept_of(row: &QueryResult) -> Result<Kept, Refusal> {
  Ok(Kept {
    attachment: Attachment {
      id: row.try_get("", "id")?,
      document_id: row.try_get("", "search_id")?,
      name: row.try_get("", "name")?,
      media_type: row.try_get("", "type")?,
      kind: row.try_get("", "media")?,
      byte_count: row.try_get("", "bytes")?,
      role: row.try_get("", "role")?,
      created_at: row.try_get("", "created_at")?,
      changed_at: row.try_get("", "changed_at")?,
    },
    path: row.try_get("", "path")?,
  })
}

/// A document's files in the order they were kept, after `after` where it is given, at most `limit`, and
/// whether more stand past them.
pub async fn list<C: ConnectionTrait>(
  db: &C,
  document_id: i64,
  after: Option<i64>,
  limit: i64,
) -> Result<(Vec<Kept>, bool), Refusal> {
  let rows = all(
    db,
    &format!(
      r#"SELECT {COLUMNS} FROM "archive_attachments" WHERE "search_id" = $1 AND "id" > $2 ORDER BY "id" LIMIT $3"#
    ),
    vec![document_id.into(), after.unwrap_or(i64::MIN).into(), (limit + 1).into()],
  )
  .await?;
  let mut kept = rows.iter().map(kept_of).collect::<Result<Vec<_>, _>>()?;
  let more = kept.len() as i64 > limit;

  kept.truncate(usize::try_from(limit).unwrap_or(usize::MAX));

  Ok((kept, more))
}

/// One file of a document, none where the document keeps no such file.
pub async fn read<C: ConnectionTrait>(db: &C, document_id: i64, id: i64) -> Result<Option<Kept>, Refusal> {
  one(
    db,
    &format!(r#"SELECT {COLUMNS} FROM "archive_attachments" WHERE "search_id" = $1 AND "id" = $2"#),
    vec![document_id.into(), id.into()],
  )
  .await?
  .as_ref()
  .map(kept_of)
  .transpose()
}

/// A document's file by the name it is kept under, none where it keeps none so named.
pub async fn named<C: ConnectionTrait>(
  db: &C,
  document_id: i64,
  name: &str,
) -> Result<Option<Kept>, Refusal> {
  one(
    db,
    &format!(
      r#"SELECT {COLUMNS} FROM "archive_attachments" WHERE "search_id" = $1 AND "name" = $2 ORDER BY "id" LIMIT 1"#
    ),
    vec![document_id.into(), name.into()],
  )
  .await?
  .as_ref()
  .map(kept_of)
  .transpose()
}

/// A kept file's row as it is written.
pub struct NewAttachment<'a> {
  pub document_id: i64,
  pub media: &'a str,
  pub url: Option<&'a str>,
  pub path: &'a str,
  pub media_type: &'a str,
  pub byte_count: i64,
  pub name: &'a str,
  pub role: Option<&'a str>,
}

/// A kept file's row written: one row per file, so keeping the same file again writes over it. The
/// attachment as the API answers it.
pub async fn insert<C: ConnectionTrait>(db: &C, kept: NewAttachment<'_>) -> Result<Attachment, Refusal> {
  let row = one(
    db,
    &format!(
      r#"INSERT INTO "archive_attachments" ("search_id", "media", "url", "path", "type", "bytes", "name", "place", "kept_at", "role", "changed_at")
         VALUES ($1, $2, $3, $4, $5, $6, $7, NULL, $8, $9, $10)
         ON CONFLICT ("search_id", "path") DO UPDATE SET
           "media" = excluded."media", "url" = excluded."url", "type" = excluded."type", "bytes" = excluded."bytes",
           "name" = excluded."name", "kept_at" = excluded."kept_at", "role" = excluded."role",
           "changed_at" = excluded."changed_at"
         RETURNING {COLUMNS}"#
    ),
    vec![
      kept.document_id.into(),
      kept.media.into(),
      kept.url.map(str::to_owned).into(),
      kept.path.into(),
      kept.media_type.into(),
      kept.byte_count.into(),
      kept.name.into(),
      (now_ms() / 1000).into(),
      kept.role.map(str::to_owned).into(),
      now_ms().into(),
    ],
  )
  .await?
  .ok_or_else(|| Refusal::failed("the attachment's row was not written"))?;

  Ok(kept_of(&row)?.attachment)
}

/// The new bytes a kept file's row is rewritten to name.
pub struct Replacement<'a> {
  pub media: &'a str,
  pub path: &'a str,
  pub media_type: &'a str,
  pub byte_count: i64,
  /// Its new role, none where it keeps the one it has; a role of none is written as no role.
  pub role: Option<Option<&'a str>>,
}

/// A kept file's row rewritten to name new bytes under its own number and name: the address it came from
/// forgotten, its time of keeping kept and its time of change now. The attachment as the API answers it, none
/// where the document keeps no such file.
pub async fn replace<C: ConnectionTrait>(
  db: &C,
  document_id: i64,
  id: i64,
  new: Replacement<'_>,
) -> Result<Option<Attachment>, Refusal> {
  one(
    db,
    &format!(
      r#"UPDATE "archive_attachments"
            SET "media" = $1, "url" = NULL, "path" = $2, "type" = $3, "bytes" = $4,
                "role" = CASE WHEN $5 THEN $6 ELSE "role" END, "changed_at" = $7
          WHERE "search_id" = $8 AND "id" = $9
          RETURNING {COLUMNS}"#
    ),
    vec![
      new.media.into(),
      new.path.into(),
      new.media_type.into(),
      new.byte_count.into(),
      new.role.is_some().into(),
      new.role.flatten().map(str::to_owned).into(),
      now_ms().into(),
      document_id.into(),
      id.into(),
    ],
  )
  .await?
  .as_ref()
  .map(|row| kept_of(row).map(|kept| kept.attachment))
  .transpose()
}

/// The picture kept before the attachments held pictures at `path` forgotten, so settling never copies a file
/// let go of back among the attachments (`docs/artifact.md`, "Where it lives").
pub async fn forget_earlier_picture<C: ConnectionTrait>(
  db: &C,
  document_id: i64,
  path: &str,
) -> Result<(), Refusal> {
  run(
    db,
    r#"DELETE FROM "search_images" WHERE "search_id" = $1 AND "path" = $2"#,
    vec![document_id.into(), path.into()],
  )
  .await?;

  Ok(())
}

/// The first file of a kind a document keeps, by the order it was kept; none where it keeps none.
pub async fn first_of_kind<C: ConnectionTrait>(
  db: &C,
  document_id: i64,
  media: &str,
) -> Result<Option<Kept>, Refusal> {
  one(
    db,
    &format!(
      r#"SELECT {COLUMNS} FROM "archive_attachments" WHERE "search_id" = $1 AND "media" = $2 ORDER BY "id" LIMIT 1"#
    ),
    vec![document_id.into(), media.into()],
  )
  .await?
  .as_ref()
  .map(kept_of)
  .transpose()
}

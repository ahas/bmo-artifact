//! The relations the documents call for and those this service wrote to the account service
//! (`docs/artifact.md`, "Owners"): a document owned by an account or a unit calls for that owner's `owner` relation,
//! and each member or unit it is shared with for a `viewer` relation, on the document's object. What was written is
//! kept in `artifact_relation_writes`, so the relations still to write and those no longer called for are read as
//! the difference of the two.

use sea_orm::{ConnectionTrait, QueryResult};

use super::documents::LEFT_A_DOCUMENT;
use super::{all, run};
use crate::plumbing::refusal::Refusal;

/// The kind of object a document is to the account service.
pub const KIND: &str = "artifact/document";

/// One relation: a subject, `user:<id>` or `unit:<id>`, holding a relation on an object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tuple {
  pub object: String,
  pub relation: String,
  pub subject: String,
}

/// The object a document is to the account service.
pub fn object(id: i64) -> String {
  format!("{KIND}:{id}")
}

/// The document an object of the kind names; none for another kind or a name that is no document's number.
pub fn document_of(object: &str) -> Option<i64> {
  object.strip_prefix(KIND)?.strip_prefix(':')?.parse().ok()
}

// Every relation the documents call for, as rows of (object, relation, subject). An account is named by its number,
// so a key that is no number names no subject.
fn wanted() -> String {
  format!(
    r#"SELECT '{KIND}:' || d."id" AS "object", 'owner' AS "relation", 'user:' || d."owner" AS "subject"
         FROM "searches" d WHERE {LEFT_A_DOCUMENT} AND d."owner" ~ '^[0-9]+$'
       UNION SELECT '{KIND}:' || d."id", 'owner', 'unit:' || d."owner_unit"
         FROM "searches" d WHERE {LEFT_A_DOCUMENT} AND d."owner_unit" IS NOT NULL
       UNION SELECT '{KIND}:' || d."id", 'viewer', 'user:' || m."user_key"
         FROM "artifact_member_shares" m JOIN "searches" d ON d."id" = m."search_id"
        WHERE {LEFT_A_DOCUMENT} AND m."user_key" ~ '^[0-9]+$'
       UNION SELECT '{KIND}:' || d."id", 'viewer', 'unit:' || u."unit_id"
         FROM "artifact_unit_shares" u JOIN "searches" d ON d."id" = u."search_id"
        WHERE {LEFT_A_DOCUMENT}"#
  )
}

const WRITTEN: &str = r#"SELECT "object", "relation", "subject" FROM "artifact_relation_writes""#;

fn tuple_of(row: &QueryResult) -> Result<Tuple, Refusal> {
  Ok(Tuple {
    object: row.try_get("", "object")?,
    relation: row.try_get("", "relation")?,
    subject: row.try_get("", "subject")?,
  })
}

async fn difference(db: &impl ConnectionTrait, sql: String) -> Result<Vec<Tuple>, Refusal> {
  all(db, &sql, Vec::new()).await?.iter().map(tuple_of).collect()
}

/// The relations the documents call for that were not written yet.
pub async fn missing(db: &impl ConnectionTrait) -> Result<Vec<Tuple>, Refusal> {
  difference(db, format!("({}) EXCEPT ({WRITTEN})", wanted())).await
}

/// The relations written that no document calls for any longer.
pub async fn stale(db: &impl ConnectionTrait) -> Result<Vec<Tuple>, Refusal> {
  difference(db, format!("({WRITTEN}) EXCEPT ({})", wanted())).await
}

/// One relation kept as written.
pub async fn written(db: &impl ConnectionTrait, tuple: &Tuple) -> Result<(), Refusal> {
  run(
    db,
    r#"INSERT INTO "artifact_relation_writes" ("object", "relation", "subject") VALUES ($1, $2, $3)
       ON CONFLICT DO NOTHING"#,
    vec![tuple.object.clone().into(), tuple.relation.clone().into(), tuple.subject.clone().into()],
  )
  .await
  .map(drop)
}

/// One relation no longer kept as written.
pub async fn removed(db: &impl ConnectionTrait, tuple: &Tuple) -> Result<(), Refusal> {
  run(
    db,
    r#"DELETE FROM "artifact_relation_writes" WHERE "object" = $1 AND "relation" = $2 AND "subject" = $3"#,
    vec![tuple.object.clone().into(), tuple.relation.clone().into(), tuple.subject.clone().into()],
  )
  .await
  .map(drop)
}

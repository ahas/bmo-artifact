//! Which documents a reader reads, as conditions on a document's row and as what one document holds for it
//! (`docs/artifact.md`, "Owners"; `docs/api.md`, "Readers"): for an account, the documents it owns, those with no
//! owner for the administrator, and those shared with its account or with a unit it stands in or under; for a unit,
//! the documents it owns and those shared with it or a unit above it; for a call naming no owner, the documents a
//! live share link opens.

use sea_orm::ConnectionTrait;

use super::documents::LEFT_A_DOCUMENT;
use super::member_shares::{permission_column, permission_of, shared_with};
use super::{all, one};
use crate::plumbing::refusal::Refusal;
use crate::wire::Permission;

/// What owns a document: an account by its key, or an organisation unit by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner<'a> {
  Account(&'a str),
  Unit(i64),
}

impl<'a> Owner<'a> {
  /// The owning account's key, none for a unit.
  pub fn account(self) -> Option<&'a str> {
    match self {
      Self::Account(key) => Some(key),
      Self::Unit(_) => None,
    }
  }

  /// The owning unit's number, none for an account.
  pub fn unit(self) -> Option<i64> {
    match self {
      Self::Account(_) => None,
      Self::Unit(unit) => Some(unit),
    }
  }

  /// The owner a row keeps in its two columns, none where it keeps neither.
  pub fn of_columns(account: Option<&'a str>, unit: Option<i64>) -> Option<Self> {
    account.map(Self::Account).or(unit.map(Self::Unit))
  }
}

/// A reader as the document tables are read for it.
#[derive(Clone, Copy, Debug)]
pub enum Reader<'a> {
  /// An account.
  Account {
    /// Its account key, empty where the console's call names none.
    key: &'a str,
    /// Whether it is the platform administrator, who keeps the documents with no owner, as the account service
    /// answered it for this call.
    administrator: bool,
    /// The units it stands in or under, as the account service answered them for this call.
    units: &'a [i64],
  },
  /// An organisation unit.
  Unit {
    /// Its number.
    unit: i64,
    /// It and the units above it, as the account service answered them for this call.
    units: &'a [i64],
  },
  /// A call naming no owner, which reads what a live share link opens.
  Keyless,
}

// The condition a document's row, `d`, meets where it has no owner.
const UNOWNED: &str = r#"(d."owner" IS NULL AND d."owner_unit" IS NULL)"#;

impl Reader<'_> {
  /// The account key bound at the placeholder the conditions below are written over; empty for a reader that is no
  /// account, which no member share names.
  pub fn key(&self) -> &str {
    match self {
      Self::Account { key, .. } => key,
      Self::Unit { .. } | Self::Keyless => "",
    }
  }

  /// The condition a document's row, `d`, meets where this reader reaches it wholly: it owns it, or it is the
  /// administrator and the document has no owner. `at` is the placeholder binding the account key.
  fn whole(&self, at: &str) -> String {
    match self {
      Self::Account { administrator, .. } => {
        let unowned = if *administrator { format!(" OR {UNOWNED}") } else { String::new() };

        format!(r#"(d."owner" = {at}{unowned})"#)
      }
      Self::Unit { unit, .. } => format!(r#"(d."owner_unit" = {unit})"#),
      Self::Keyless => "FALSE".to_owned(),
    }
  }

  /// The condition a document's row, `d`, meets where it is shared with a unit this reader stands in or under. The
  /// units are whole numbers the account service answered, so they are written into the statement.
  fn through_unit(&self) -> String {
    let units = match self {
      Self::Account { units, .. } | Self::Unit { units, .. } => *units,
      Self::Keyless => &[],
    };

    if units.is_empty() {
      return "FALSE".to_owned();
    }

    let units = units.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");

    format!(
      r#"EXISTS (SELECT 1 FROM "artifact_unit_shares" u WHERE u."search_id" = d."id" AND u."unit_id" IN ({units}))"#
    )
  }

  /// The condition a document's row, `d`, meets where a live share link opens it to this reader: to a call naming no
  /// owner alone, since an owner reads by its own reach.
  fn through_link(&self) -> &'static str {
    match self {
      Self::Keyless => LINKED,
      Self::Account { .. } | Self::Unit { .. } => "FALSE",
    }
  }

  /// The condition a document's row, `d`, meets where this reader reads it: it reaches it wholly, it is shared with
  /// its account or with a unit it stands in or under, or, for a call naming no owner, a live link opens it.
  pub fn reads(&self, at: &str) -> String {
    format!(
      "({} OR {} OR {} OR {})",
      self.whole(at),
      shared_with(at),
      self.through_unit(),
      self.through_link()
    )
  }

  /// The permission this reader reads a document's row, `d`, under, as a column read beside it: null where it
  /// reaches the document wholly, the member share's where one stands, else `read` where it reads it through a unit
  /// or a link.
  pub fn permission(&self, at: &str) -> String {
    format!(
      "CASE WHEN {} THEN NULL ELSE COALESCE({}, CASE WHEN {} OR {} THEN 'read' END) END",
      self.whole(at),
      permission_column(at),
      self.through_unit(),
      self.through_link()
    )
  }
}

// The condition a document's row, `d`, meets where a live share link opens it: one with no end, or whose end, in epoch
// seconds, is still to come. A link whose time has passed is no live link, swept or not.
const LINKED: &str = r#"EXISTS (SELECT 1 FROM "web_search_shares" l WHERE l."search_id" = d."id"
  AND (l."expires_at" IS NULL OR l."expires_at" > FLOOR(EXTRACT(EPOCH FROM now()))::bigint))"#;

/// What one document holds that decides who reads it: its owner, the permission one account is shared it under,
/// the units it is shared with, and whether a live link opens it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Holding {
  /// The account that owns it, none for a document an account does not own.
  pub owner: Option<String>,
  /// The unit that owns it, none for a document a unit does not own.
  pub owner_unit: Option<i64>,
  /// The permission the account asked for holds through a member share, none where it holds none.
  pub member: Option<Permission>,
  /// The units it is shared with.
  pub units: Vec<i64>,
  /// Whether a live share link opens it.
  pub linked: bool,
}

impl Holding {
  /// Its owner, none for a document with no owner.
  pub fn owned_by(&self) -> Option<Owner<'_>> {
    Owner::of_columns(self.owner.as_deref(), self.owner_unit)
  }
}

/// What one document holds for the account `key`; none where the document does not stand or its row left no
/// document.
pub async fn holding(db: &impl ConnectionTrait, id: i64, key: &str) -> Result<Option<Holding>, Refusal> {
  let Some(row) = one(
    db,
    &format!(
      r#"SELECT d."owner", d."owner_unit", {} AS "permission", {LINKED} AS "linked" FROM "searches" d
          WHERE d."id" = $1 AND {LEFT_A_DOCUMENT}"#,
      permission_column("$2")
    ),
    vec![id.into(), key.into()],
  )
  .await?
  else {
    return Ok(None);
  };
  let units = all(
    db,
    r#"SELECT "unit_id" FROM "artifact_unit_shares" WHERE "search_id" = $1 ORDER BY "id""#,
    vec![id.into()],
  )
  .await?
  .iter()
  .map(|unit| unit.try_get::<i64>("", "unit_id"))
  .collect::<Result<Vec<_>, _>>()?;

  Ok(Some(Holding {
    owner: row.try_get("", "owner")?,
    owner_unit: row.try_get("", "owner_unit")?,
    member: permission_of(row.try_get("", "permission")?),
    units,
    linked: row.try_get("", "linked")?,
  }))
}

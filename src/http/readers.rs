//! Who a call reads for, and which documents that reader reaches (`docs/api.md`, "Readers"; `docs/artifact.md`,
//! "Owners"): an account reader, which reaches wholly the documents it owns, and the administrator those with no
//! owner, and reads alone the documents shared with its account or with a unit it stands in or under; a unit reader,
//! which reaches wholly the documents its unit owns and reads alone those shared with its unit or a unit above it;
//! and a call naming no owner, which reads alone the documents a live share link opens and files and changes nothing.
//! Whether an account is the administrator, and the units a reader stands in, are asked of the account service where
//! they decide the call.

use bmo_console_face::OWNER_KEY_HEADER;

use super::documents::{self, document};
use crate::Refusal;
use crate::plumbing::http::{Call, Credential, Refused, Standing};
use crate::store::documents as rows;
use crate::store::reach::{self, Holding, Owner};
use crate::wire::{OWNER_UNIT_HEADER, Permission};

/// Who a call reads for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reader {
  /// The account a call names in its owner key: the console relaying for any reader, or a caller holding the
  /// service's token acting for one.
  Account(AccountReader),
  /// The organisation unit a caller holding the service's token names in `Owner-Unit`, by its number.
  Unit(i64),
  /// A caller holding the service's token that names no owner: it reads what a live share link opens alone.
  Keyless,
}

/// An account a call reads for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountReader {
  /// Its account key, empty where the console's call names none.
  pub key: String,
}

impl AccountReader {
  /// Whether this account is the platform administrator, as the account service answers it for this call.
  pub async fn administrator(&self, standing: &Standing) -> Result<bool, Refused> {
    Ok(standing.accounts.is_administrator(&self.key).await?)
  }
}

/// How far a reader reaches one document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
  /// Wholly: it reads, changes and shares it.
  Whole,
  /// To read alone, under a permission: through a share or a share link.
  Shared(Permission),
}

impl Reach {
  /// The permission a document is answered with for a reader of this reach: none where it reaches it wholly.
  pub fn permission(self) -> Option<Permission> {
    match self {
      Self::Whole => None,
      Self::Shared(permission) => Some(permission),
    }
  }
}

/// A reader as a list is read for it, with what the account service answered of it for one call: an account's units
/// and whether it is the administrator, a unit's own path.
pub enum Listing {
  Account {
    key: String,
    administrator: bool,
    units: Vec<i64>,
  },
  Unit {
    unit: i64,
    units: Vec<i64>,
  },
  Keyless,
}

impl Listing {
  /// The reader as the document tables are read for it.
  pub fn reader(&self) -> reach::Reader<'_> {
    match self {
      Self::Account {
        key,
        administrator,
        units,
      } => reach::Reader::Account {
        key,
        administrator: *administrator,
        units,
      },
      Self::Unit { unit, units } => reach::Reader::Unit { unit: *unit, units },
      Self::Keyless => reach::Reader::Keyless,
    }
  }
}

/// What a call naming no owner is refused with where it files or changes.
pub fn no_owner() -> Refused {
  Refusal::forbidden(
    "the call names no owner: name the account it acts for in Owner-Key or the unit in Owner-Unit; a call naming \
     neither reads only what a share link opens and files and changes nothing",
  )
  .into()
}

impl Reader {
  /// The reader a call reads for. A caller holding the service's token reads for the account its owner key names,
  /// else for the unit `Owner-Unit` names, else for no owner, and is refused where it names both or a unit that is
  /// no positive whole number; the console always reads for the account its owner key names, and never for a unit.
  pub fn of(call: &Call) -> Result<Self, Refused> {
    let key = call.header(OWNER_KEY_HEADER).filter(|key| !key.is_empty());
    let console = call.request.extensions().get::<Credential>() == Some(&Credential::Console);

    if console {
      return Ok(Self::Account(AccountReader {
        key: key.unwrap_or_default(),
      }));
    }

    let unit = call.header(OWNER_UNIT_HEADER).filter(|unit| !unit.trim().is_empty());

    match (key, unit) {
      (Some(_), Some(_)) => Err(Refused::bad(format!(
        "a call names the account it acts for in {OWNER_KEY_HEADER} or the unit in {OWNER_UNIT_HEADER}, never both"
      ))),
      (Some(key), None) => Ok(Self::Account(AccountReader { key })),
      (None, Some(unit)) => match unit.trim().parse::<i64>() {
        Ok(unit) if unit > 0 => Ok(Self::Unit(unit)),
        _ => Err(Refused::bad(format!(
          "{OWNER_UNIT_HEADER} is a unit's number, a positive whole number, not {unit:?}"
        ))),
      },
      (None, None) => Ok(Self::Keyless),
    }
  }

  /// The account key this reader is read for in the document tables; empty for a reader that is no account.
  pub fn key(&self) -> &str {
    match self {
      Self::Account(account) => &account.key,
      Self::Unit(_) | Self::Keyless => "",
    }
  }

  /// The owner a document this reader files is owned by; refused where the reader names none.
  pub fn owner(&self) -> Result<Owner<'_>, Refused> {
    match self {
      Self::Account(account) if !account.key.is_empty() => Ok(Owner::Account(&account.key)),
      Self::Unit(unit) => Ok(Owner::Unit(*unit)),
      Self::Account(_) | Self::Keyless => Err(no_owner()),
    }
  }

  /// Refused where the reader is not the platform administrator's account, on a route that reaches every document.
  pub async fn every(&self, standing: &Standing) -> Result<(), Refused> {
    match self {
      Self::Account(account) if account.administrator(standing).await? => Ok(()),
      _ => Err(Refusal::forbidden("only the platform administrator's account reaches this route").into()),
    }
  }

  /// What a list is read for: for an account the units the account service answers it stands in or under and
  /// whether it answers it is the administrator, since a list may hold documents with no owner, both asked at once;
  /// for a unit the units it stands under; for a call naming no owner nothing asked.
  pub async fn listing(&self, standing: &Standing) -> Result<Listing, Refused> {
    match self {
      Self::Account(account) => {
        let (units, administrator) = tokio::try_join!(
          standing.accounts.units_of(&account.key),
          standing.accounts.is_administrator(&account.key),
        )?;

        Ok(Listing::Account {
          key: account.key.clone(),
          administrator,
          units,
        })
      }
      Self::Unit(unit) => Ok(Listing::Unit {
        unit: *unit,
        units: standing.accounts.units_of_unit(*unit).await?,
      }),
      Self::Keyless => Ok(Listing::Keyless),
    }
  }

  /// How far this reader reaches one document; a document it does not read is refused as one that does not
  /// stand. The account service is asked whether the reader is the administrator only for a document with no owner,
  /// and the reader's units only where a unit share could decide it.
  pub async fn reach(&self, standing: &Standing, id: i64) -> Result<Reach, Refused> {
    let holding = reach::holding(standing.db().await?, id, self.key())
      .await?
      .ok_or_else(|| documents::absent(id))?;

    match self {
      Self::Account(account) => account_reach(account, standing, id, &holding).await,
      Self::Unit(unit) => {
        if holding.owner_unit == Some(*unit) {
          return Ok(Reach::Whole);
        }

        if !holding.units.is_empty() {
          let standing_in = standing.accounts.units_of_unit(*unit).await?;

          if holding.units.iter().any(|shared| standing_in.contains(shared)) {
            return Ok(Reach::Shared(Permission::Read));
          }
        }

        Err(documents::absent(id))
      }
      Self::Keyless if holding.linked => Ok(Reach::Shared(Permission::Read)),
      Self::Keyless => Err(documents::absent(id)),
    }
  }

  /// Refused where this reader does not reach one document wholly: one it reads alone is forbidden, one it does
  /// not read refused as one that does not stand. A call naming no owner is refused before the document is asked.
  pub async fn keeps(&self, standing: &Standing, id: i64) -> Result<(), Refused> {
    if *self == Self::Keyless {
      return Err(no_owner());
    }

    match self.reach(standing, id).await? {
      Reach::Whole => Ok(()),
      Reach::Shared(_) => Err(
        Refusal::forbidden(format!(
          "this reader reads document {id} alone; only its owner changes or shares it"
        ))
        .into(),
      ),
    }
  }

  /// The document as this reader reads it, with the permission it reads it under where it reads it alone; a
  /// document it does not read reads to it as one that does not stand.
  pub async fn document(&self, standing: &Standing, id: i64) -> Result<rows::Row, Refused> {
    let reach = self.reach(standing, id).await?;
    let mut row = document(standing, id).await?;

    row.document.permission = reach.permission();

    Ok(row)
  }
}

// How far an account reaches one document by what it holds.
async fn account_reach(
  account: &AccountReader,
  standing: &Standing,
  id: i64,
  holding: &Holding,
) -> Result<Reach, Refused> {
  let key = account.key.as_str();

  match holding.owned_by() {
    Some(Owner::Account(owner)) if !key.is_empty() && owner == key => return Ok(Reach::Whole),
    None if account.administrator(standing).await? => return Ok(Reach::Whole),
    _ => {}
  }

  if let Some(permission) = holding.member {
    return Ok(Reach::Shared(permission));
  }

  if !holding.units.is_empty() {
    let standing_in = standing.accounts.units_of(key).await?;

    if holding.units.iter().any(|unit| standing_in.contains(unit)) {
      return Ok(Reach::Shared(Permission::Read));
    }
  }

  Err(documents::absent(id))
}

/// The document the path's `documentId` names, as the call's reader reaches it.
pub async fn reached(call: &mut Call) -> Result<i64, Refused> {
  let id = call.path_id("documentId").await?;

  Reader::of(call)?.reach(call.standing(), id).await?;

  Ok(id)
}

/// The document the path's `documentId` names, which the call's reader reaches wholly.
pub async fn kept(call: &mut Call) -> Result<i64, Refused> {
  let id = call.path_id("documentId").await?;

  Reader::of(call)?.keeps(call.standing(), id).await?;

  Ok(id)
}

//! The storage places (`docs/api.md`, "Storage places"): the kinds of place a screen offers, and a link's value of
//! the delegation chain's storage setting judged by the kind it names and written on the chain in the caller's
//! name.

use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use schemars::generate::SchemaGenerator;

use super::readers::Reader;
use crate::Refusal;
use crate::places::judged;
use crate::plumbing::http::{Call, ConsoleReach, Refused, Route, answer};
use crate::plumbing::openapi::{Operation, json_answer, json_body, text_parameter};
use crate::wire::{
  StorageDelegationInput, StorageEntry, StorageInput, StoragePlaces, StorageRule, StorageView,
};

/// The account a call names, in whose name the chain is asked.
fn account_of(call: &Call) -> Result<String, Refused> {
  match Reader::of(call)? {
    Reader::Account(account) if !account.key.is_empty() => Ok(account.key),
    _ => Err(Refusal::forbidden("a storage setting is read and written in the name of an account").into()),
  }
}

/// The account as the chain knows a person.
fn person_of(call: &Call) -> Result<i64, Refused> {
  account_of(call)?
    .parse()
    .map_err(|_| Refusal::forbidden("the owner key names no account the delegation chain knows").into())
}

/// The unit a link names, none for the platform's.
fn unit_of(link: &str) -> Result<Option<i64>, Refused> {
  if link == "platform" {
    return Ok(None);
  }

  link
    .strip_prefix("unit:")
    .and_then(|id| id.parse().ok())
    .map(Some)
    .ok_or_else(|| Refused::new(StatusCode::BAD_REQUEST, "bad-link", "a link is platform or unit:<id>"))
}

pub struct ListStoragePlaces;

impl Route for ListStoragePlaces {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/storage-places";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, call: Call) -> Result<Response, Refused> {
    Ok(answer(
      StatusCode::OK,
      &StoragePlaces {
        places: call.standing().places.catalogue().await,
      },
    ))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "listStoragePlaces",
      tag: "storage",
      summary: "The kinds of place a document's files may be kept at, each with the settings it takes.",
      parameters: Vec::new(),
      body: None,
      answers: vec![(200, json_answer::<StoragePlaces>(generator))],
      codes: &["unauthorized"],
    }
  }
}

crate::route!(ListStoragePlaces);

pub struct WriteStorage;

impl Route for WriteStorage {
  const METHOD: Method = Method::PUT;
  const PATH: &'static str = "/storage/{link}";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let link = call.path_text("link").await?;
    let asked: StorageInput = call.json().await?;
    let owner = account_of(&call)?;
    let value = match &asked.value {
      Some(value) => Some(judged(value).map_err(Refusal::bad)?),
      None => None,
    };

    if let Some(value) = &value
      && !call.standing().places.serves(value).await
    {
      return Err(Refusal::bad("nothing here serves that kind of place").into());
    }
    let entry = call.standing().accounts.write_storage(&link, value, &owner).await?;

    Ok(answer(
      StatusCode::OK,
      &StorageEntry {
        kind: entry.kind,
        link: entry.link,
        value: entry.value,
        delegation: entry.delegation.key().to_owned(),
        rules: entry
          .rules
          .into_iter()
          .map(|rule| StorageRule {
            who: rule.who,
            value: rule.value,
          })
          .collect(),
        set_by: entry.set_by,
        set_at: entry.set_at,
        locked_by: entry.locked_by,
        writable: entry.writable,
      },
    ))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "writeStorageByLink",
      tag: "storage",
      summary: "Judge a link's storage value by the place it names and write it on the delegation chain in the \
                caller's name.",
      parameters: vec![text_parameter("link", "The chain's link: `platform` or `unit:<id>`.")],
      body: json_body::<StorageInput>(generator),
      answers: vec![(200, json_answer::<StorageEntry>(generator))],
      codes: &[
        "unauthorized",
        "bad-request",
        "bad-link",
        "bad-value",
        "forbidden",
        "not-found",
        "locked",
        "upstream-failed",
      ],
    }
  }
}

crate::route!(WriteStorage);

pub struct ReadStorage;

impl Route for ReadStorage {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/storage/{link}";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let link = call.path_text("link").await?;
    let unit = unit_of(&link)?;
    let person = person_of(&call)?;
    let accounts = &call.standing().accounts;
    let entry = accounts.storage_entry(&link, person).await?;
    let own = entry.get("value").filter(|value| !value.is_null()).cloned();
    let stands = match unit {
      Some(unit) => accounts.storage_of_unit(unit).await?.value,
      None => own.clone(),
    };
    let locked_by = entry["lockedBy"].as_str().map(str::to_owned);
    let locker = locked_by.as_deref().and_then(|lock| lock.strip_prefix("unit:")?.parse().ok());
    let locker_name = match locker {
      Some(unit) => accounts.unit_name(unit).await,
      None => None,
    };

    Ok(answer(
      StatusCode::OK,
      &StorageView {
        places: call.standing().places.catalogue().await,
        own,
        stands,
        delegation: entry["delegation"].as_str().map(str::to_owned),
        writable: entry["writable"].as_bool().unwrap_or(false),
        locked_by,
        locker_name,
      },
    ))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "readStorageByLink",
      tag: "storage",
      summary: "A link's storage setting as the caller stands to it, with the kinds of place it may name.",
      parameters: vec![text_parameter("link", "The chain's link: `platform` or `unit:<id>`.")],
      body: None,
      answers: vec![(200, json_answer::<StorageView>(generator))],
      codes: &["unauthorized", "bad-link", "forbidden", "not-found", "upstream-failed"],
    }
  }
}

crate::route!(ReadStorage);

pub struct WriteStorageDelegation;

impl Route for WriteStorageDelegation {
  const METHOD: Method = Method::PUT;
  const PATH: &'static str = "/storage/{link}/delegation";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let link = call.path_text("link").await?;

    unit_of(&link)?;

    let person = person_of(&call)?;
    let asked: StorageDelegationInput = call.json().await?;

    call
      .standing()
      .accounts
      .write_storage_delegation(&link, person, &asked.delegation)
      .await?;

    Ok(StatusCode::NO_CONTENT.into_response())
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "writeStorageDelegationByLink",
      tag: "storage",
      summary: "Write what the units below a link may do with its storage setting, in the caller's name.",
      parameters: vec![text_parameter("link", "The chain's link: `platform` or `unit:<id>`.")],
      body: json_body::<StorageDelegationInput>(generator),
      answers: vec![(204, None)],
      codes: &[
        "unauthorized",
        "bad-request",
        "bad-link",
        "forbidden",
        "not-found",
        "locked",
        "upstream-failed",
      ],
    }
  }
}

crate::route!(WriteStorageDelegation);

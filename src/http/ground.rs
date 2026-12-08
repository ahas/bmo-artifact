//! `GET /ground` (`docs/api.md`, "The ground"): the standing of the account a call acts for, as the path rule
//! reads it: whether it holds `admin` on the platform, as the account service's relations answer it (「Readers」).
//! The route answers it where a call that names a file of this machine has its ground read and no receiver is named
//! (「The artifact verb」).

use axum::http::{Method, StatusCode};
use axum::response::Response;
use schemars::generate::SchemaGenerator;

use super::readers::Reader;
use crate::plumbing::http::{Call, Refused, Route, answer};
use crate::plumbing::openapi::{Operation, json_answer};
use crate::wire::GroundStanding;

pub struct ReadGround;

impl Route for ReadGround {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/ground";

  async fn answer(&self, call: Call) -> Result<Response, Refused> {
    let standing = match Reader::of(&call)? {
      Reader::Account(account) => GroundStanding {
        account: Some(account.key.clone()),
        administrator: Reader::Account(account).holds_platform(call.standing()).await?,
      },
      // A unit reader and a call naming no owner stand for no account, so no account's standing is answered.
      Reader::Unit(_) | Reader::Keyless => GroundStanding {
        account: None,
        administrator: false,
      },
    };

    Ok(answer(StatusCode::OK, &standing))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "readGround",
      tag: "ground",
      summary: "The standing of the account a call acts for: whether it holds admin on the platform.",
      parameters: Vec::new(),
      body: None,
      answers: vec![(200, json_answer::<GroundStanding>(generator))],
      codes: &["unauthorized"],
    }
  }
}

crate::route!(ReadGround);

//! `GET /room-holdings/{room}` (`docs/api.md`, 「The rooms records name」): how many of the service's records name a
//! room, asked by whoever is about to give the room another number.

use axum::http::{Method, StatusCode};
use axum::response::Response;
use schemars::generate::SchemaGenerator;

use crate::plumbing::http::{Call, Refused, Route, answer};
use crate::plumbing::openapi::{Operation, id_parameter, json_answer};
use crate::store::rooms;
use crate::wire::RoomHeld;

/// The head of the path, which a unit's key is judged on alone.
pub const PREFIX: &str = "/room-holdings/";

pub struct ReadRoomHolding;

impl Route for ReadRoomHolding {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/room-holdings/{room}";

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let room = call.path_text("room").await?;
    let room = room
      .parse::<i64>()
      .map_err(|_| Refused::bad(format!("the room is a chat id, not {room}")))?;
    let rows = rooms::held(call.standing().db()?, room).await?;

    Ok(answer(StatusCode::OK, &RoomHeld { rows }))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "getRoomHoldingsByRoom",
      tag: "rooms",
      summary: "How many of the service's records name the room.",
      parameters: vec![id_parameter("room")],
      body: None,
      answers: vec![(200, json_answer::<RoomHeld>(generator))],
      codes: &["unauthorized", "bad-request", "forbidden"],
    }
  }
}

crate::route!(ReadRoomHolding);

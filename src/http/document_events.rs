//! `GET /documents/{documentId}/events` (`docs/api.md`, "Events"): one document's changes as server-sent events,
//! for whoever reads that document, so a screen showing it follows it as it changes. Each change to the document
//! goes out as the document the reader reads now, and the stream ends once the document is let go of or the reader
//! no longer reads it.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::Arc;

use axum::http::{Method, StatusCode};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use futures_util::{StreamExt, stream};
use schemars::generate::SchemaGenerator;
use serde_json::{Value, json};
use tokio::sync::watch;

use super::events::{KEEP_ALIVE, LOOK_AGAIN, PAGE};
use super::readers::Reader;
use crate::Refusal;
use crate::events::EventKind;
use crate::plumbing::http::{Call, ConsoleReach, Refused, Route, Standing};
use crate::plumbing::openapi::{Operation, header as header_parameter, id_parameter, query};
use crate::store::events;
use crate::wire::{DocumentEventsQuery, Event};

// What a stream carries from one turn to the next.
struct Following {
  standing: Arc<Standing>,
  reader: Reader,
  document: i64,
  newest: watch::Receiver<i64>,
  after: i64,
  ready: VecDeque<Event>,
  ended: bool,
}

impl Following {
  // What an event says to this reader: the document as it reads it now for a document filed or changed, the event's
  // own data otherwise; none where the reader no longer reads the document.
  async fn data(&self, event: &Event) -> Option<Value> {
    match EventKind::named(&event.kind) {
      Some(EventKind::DocumentDeleted) => Some(event.data.clone()),
      Some(EventKind::DocumentCreated | EventKind::DocumentChanged) => {
        let read = self.reader.document(&self.standing, self.document).await.ok()?;

        serde_json::to_value(read.document).ok()
      }
      _ => {
        self.reader.reach(&self.standing, self.document).await.ok()?;

        Some(event.data.clone())
      }
    }
  }
}

async fn next(mut following: Following) -> Option<(Result<SseEvent, Infallible>, Following)> {
  if following.ended {
    return None;
  }

  loop {
    if let Some(event) = following.ready.pop_front() {
      following.after = event.id;

      let data = following.data(&event).await?;

      following.ended = EventKind::named(&event.kind) == Some(EventKind::DocumentDeleted);

      let text = json!({ "id": event.id, "kind": event.kind, "at": event.at, "data": data }).to_string();

      return Some((
        Ok(SseEvent::default().id(event.id.to_string()).event(event.kind).data(text)),
        following,
      ));
    }

    let db = following.standing.db().await.ok()?;

    if let Ok((found, _)) =
      events::of_document(db, following.after, following.document, &EventKind::document_fields(), PAGE)
        .await
      && !found.is_empty()
    {
      following.ready.extend(found);
      continue;
    }

    let _ = tokio::time::timeout(LOOK_AGAIN, following.newest.changed()).await;
  }
}

pub struct FollowDocument;

impl Route for FollowDocument {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/documents/{documentId}/events";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let document = call.path_id("documentId").await?;
    let reader = Reader::of(&call)?;
    let standing = call.shared();

    reader.reach(&standing, document).await?;

    let asked: DocumentEventsQuery = call.query()?;
    let db = standing.db().await?;
    let resumed = match call.header("last-event-id") {
      Some(id) => Some(
        id.trim()
          .parse::<i64>()
          .map_err(|_| Refused::bad("Last-Event-ID is an event's number"))?,
      ),
      None => asked.after,
    };

    events::sweep(db).await?;

    if let (Some(after), Some(oldest)) = (resumed, events::oldest(db).await?)
      && after + 1 < oldest
    {
      return Err(Refusal::new(StatusCode::GONE, "the events after this one are no longer kept").into());
    }

    // A stream opened with no cursor starts at what is kept from now on: the reader has read the document.
    let after = match resumed {
      Some(after) => after,
      None => events::newest(db).await?.unwrap_or(0),
    };
    let stopped = standing.stopped();
    let following = Following {
      newest: standing.events.watch(),
      standing: Arc::clone(&standing),
      reader,
      document,
      after,
      ready: VecDeque::new(),
      ended: false,
    };

    Ok(
      Sse::new(stream::unfold(following, next).take_until(stopped))
        .keep_alive(KeepAlive::new().interval(KEEP_ALIVE))
        .into_response(),
    )
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "listDocumentsEventsByDocumentId",
      tag: "events",
      summary: "One document's changes as server-sent events, for whoever reads it.",
      parameters: [
        vec![id_parameter("documentId")],
        query::<DocumentEventsQuery>(generator),
        vec![header_parameter("Last-Event-ID", "The event to resume after.")],
      ]
      .concat(),
      body: None,
      answers: vec![(200, Some(json!({ "text/event-stream": { "schema": { "type": "string" } } })))],
      codes: &["unauthorized", "bad-request", "not-found", "gone", "upstream-failed"],
    }
  }
}

crate::route!(FollowDocument);

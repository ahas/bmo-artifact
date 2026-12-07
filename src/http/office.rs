//! Office files (`docs/api.md`, "Office files"): which kept files the office engine opens, a file opened in it for
//! a reader, the engine's pages relayed to the browser, and the engine's own WOPI calls for a file's facts and its
//! bytes, under the token it was opened with.

use axum::extract::FromRequestParts;
use axum::extract::ws::WebSocketUpgrade;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use schemars::generate::SchemaGenerator;

use super::documents::{document, locate};
use super::readers::{AccountReader, Reach, Reader};
use crate::Refusal;
use crate::documents::keeper::{Replacing, replace};
use crate::events::EventKind;
use crate::office::Office;
use crate::office::access::{ACCESS_SECONDS, Access};
use crate::office::editor::{admitted, relay, relay_socket, rest_of};
use crate::plumbing::http::{Admission, BODY_LIMIT, Call, ConsoleReach, Refused, Route, Standing, answer};
use crate::plumbing::openapi::{
  Operation, bytes_answer, id_parameter, json_answer, json_body, query, text_parameter,
};
use crate::readings::now_seconds;
use crate::store::attachments;
use crate::wire::{OfficeAccessQuery, OfficeFileInfo, OfficeFormats, OfficeOpening, OfficeSession};

/// The engine, refused where the settings name none.
fn engine(standing: &Standing) -> Result<&Office, Refused> {
  let office = standing.office.as_ref();

  if office.stands() {
    Ok(office)
  } else {
    Err(Refused::new(
      StatusCode::SERVICE_UNAVAILABLE,
      "not-ready",
      "no office engine is set up: office.engine and office.address name none",
    ))
  }
}

/// The kept file one document's attachment names, at its place.
async fn kept_file(
  standing: &Standing,
  id: i64,
  attachment: i64,
) -> Result<(attachments::Kept, crate::places::Located), Refused> {
  let row = document(standing, id).await?;
  let kept = attachments::read(standing.db().await?, id, attachment)
    .await?
    .ok_or_else(|| Refusal::absent(format!("document {id} keeps no attachment {attachment}")))?;
  let at = locate(standing, &row, &kept.path)?;

  Ok((kept, at))
}

pub struct ListOfficeFormats;

impl Route for ListOfficeFormats {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/office/formats";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, call: Call) -> Result<Response, Refused> {
    let formats = call.standing().office.discovery().await.formats();

    Ok(answer(StatusCode::OK, &formats))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "listOfficeFormats",
      tag: "office",
      summary: "The extensions of the office files the office engine changes in place or shows alone.",
      parameters: Vec::new(),
      body: None,
      answers: vec![(200, json_answer::<OfficeFormats>(generator))],
      codes: &["unauthorized"],
    }
  }
}

crate::route!(ListOfficeFormats);

/// The engine's page with the file's WOPI address and the reader's language on it.
fn action(page: &str, source: &str, language: Option<&str>) -> String {
  let joint = if page.ends_with('?') || page.ends_with('&') {
    ""
  } else if page.contains('?') {
    "&"
  } else {
    "?"
  };
  let source = utf8_percent_encode(source, NON_ALPHANUMERIC);
  let language = language
    .filter(|language| {
      !language.is_empty() && language.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
    })
    .map(|language| format!("&lang={language}"))
    .unwrap_or_default();

  format!("{page}{joint}WOPISrc={source}{language}")
}

pub struct OpenOffice;

impl Route for OpenOffice {
  const METHOD: Method = Method::POST;
  const PATH: &'static str = "/documents/{documentId}/attachments/{attachmentId}/office";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let id = call.path_id("documentId").await?;
    let attachment = call.path_id("attachmentId").await?;
    let opening: OfficeOpening = call.json().await?;
    let reader = Reader::of(&call)?;
    let standing = call.standing();
    let reach = reader.reach(standing, id).await?;
    let office = engine(standing)?;
    let (kept, _) = kept_file(standing, id, attachment).await?;
    let discovery = office.discovery().await;
    let actions = discovery.actions(&kept.attachment.name).ok_or_else(|| {
      Refused::bad(format!("{} is no file the office engine opens", kept.attachment.name))
    })?;
    let editable = reach == Reach::Whole && actions.edit.is_some() && !reader.key().is_empty();
    let name = match opening.name.filter(|name| !name.trim().is_empty()) {
      Some(name) => Some(name),
      // A name the screen does not give is the reader's own as the account service knows it; the engine shows it
      // beside their changes, and does without one where none is found.
      None if !reader.key().is_empty() => standing.accounts.name_of(reader.key()).await.ok().flatten(),
      None => None,
    };
    let until = now_seconds() + ACCESS_SECONDS;
    let token = office.key.issue(&Access {
      document: id,
      attachment,
      key: reader.key().to_owned(),
      name,
      write: editable,
      until,
    });

    Ok(answer(
      StatusCode::OK,
      &OfficeSession {
        action: action(
          actions.page().unwrap_or_default(),
          &office.source(id, attachment),
          opening.language.as_deref(),
        ),
        access_token: token,
        access_token_ttl: until * 1000,
        editable,
      },
    ))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "openDocumentsAttachmentsOfficeByDocumentIdAttachmentId",
      tag: "office",
      summary: "Open a kept office file in the office engine: changed in place where the reader reaches the \
        document wholly, else shown alone.",
      parameters: vec![id_parameter("documentId"), id_parameter("attachmentId")],
      body: json_body::<OfficeOpening>(generator),
      answers: vec![(200, json_answer::<OfficeSession>(generator))],
      codes: &["unauthorized", "bad-request", "not-found", "not-ready", "upstream-failed"],
    }
  }
}

crate::route!(OpenOffice);

/// The engine's pages and sockets relayed to a browser.
async fn editor(call: Call) -> Result<Response, Refused> {
  let standing = call.shared();
  let office = engine(&standing)?;
  let (rest, with_query) = rest_of(&call.request)
    .ok_or_else(|| Refused::from(Refusal::absent("the path names no editor page")))?;

  if !admitted(office, &rest, call.request.uri().query()) {
    return Err(Refusal::absent(format!("the office engine's {rest} is not let through")).into());
  }

  let socket = call
    .request
    .headers()
    .get(header::UPGRADE)
    .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket"));

  if socket {
    let (mut parts, _) = call.request.into_parts();
    let upgrade = WebSocketUpgrade::from_request_parts(&mut parts, &())
      .await
      .map_err(|why| Refused::bad(why.body_text()))?;

    return relay_socket(office, upgrade, &with_query, standing.stopped()).await;
  }

  relay(office, call.request, &with_query).await
}

fn editor_operation(id: &'static str, summary: &'static str) -> Operation {
  Operation {
    id,
    tag: "office",
    summary,
    parameters: vec![text_parameter(
      "rest",
      "The engine's own path under its pages' root, with its query.",
    )],
    body: None,
    answers: vec![(200, bytes_answer())],
    codes: &["unauthorized", "not-found", "not-ready", "upstream-failed"],
  }
}

pub struct ReadOfficeEditor;

impl Route for ReadOfficeEditor {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/office/editor/{*rest}";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, call: Call) -> Result<Response, Refused> {
    editor(call).await
  }

  fn operation(&self, _generator: &mut SchemaGenerator) -> Operation {
    editor_operation(
      "readOfficeEditor",
      "The office engine's editor files, and the socket a file is worked over, relayed from the engine.",
    )
  }
}

crate::route!(ReadOfficeEditor);

pub struct PostOfficeEditor;

impl Route for PostOfficeEditor {
  const METHOD: Method = Method::POST;
  const PATH: &'static str = "/office/editor/{*rest}";
  const CONSOLE: ConsoleReach = ConsoleReach::Screen;

  async fn answer(&self, call: Call) -> Result<Response, Refused> {
    editor(call).await
  }

  fn operation(&self, _generator: &mut SchemaGenerator) -> Operation {
    editor_operation(
      "postOfficeEditor",
      "The office engine's editor page opened with a file's token, relayed from the engine.",
    )
  }
}

crate::route!(PostOfficeEditor);

/// The file the path names and what its token opens, refused where the token is missing, wrong, ended or opens
/// another file.
async fn opened(call: &mut Call) -> Result<(i64, i64, Access), Refused> {
  let id = call.path_id("documentId").await?;
  let attachment = call.path_id("attachmentId").await?;
  let asked: OfficeAccessQuery = call.query()?;

  call
    .standing()
    .office
    .key
    .opened(&asked.access_token, now_seconds())
    .filter(|access| access.document == id && access.attachment == attachment)
    .map(|access| (id, attachment, access))
    .ok_or_else(|| {
      Refused::new(StatusCode::UNAUTHORIZED, "unauthorized", "the access token is missing, wrong or ended")
    })
}

fn wopi_parameters(generator: &mut SchemaGenerator) -> Vec<serde_json::Value> {
  [
    vec![id_parameter("documentId"), id_parameter("attachmentId")],
    query::<OfficeAccessQuery>(generator),
  ]
  .concat()
}

pub struct ReadOfficeFile;

impl Route for ReadOfficeFile {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/wopi/documents/{documentId}/attachments/{attachmentId}";
  const ADMISSION: Admission = Admission::Own;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let (id, attachment, access) = opened(&mut call).await?;
    let standing = call.standing();
    let (kept, at) = kept_file(standing, id, attachment).await?;
    let stands = at.exists().await?.ok_or_else(|| {
      Refusal::absent(format!("document {id} keeps no attachment {attachment} at its place"))
    })?;

    Ok(answer(
      StatusCode::OK,
      &OfficeFileInfo {
        base_file_name: kept.attachment.name,
        size: stands.bytes,
        version: stands.version,
        user_id: access.key,
        user_friendly_name: access.name,
        user_can_write: access.write,
        supports_update: access.write,
        supports_locks: false,
        user_can_not_write_relative: true,
        post_message_origin: standing.office.origin().to_owned(),
      },
    ))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "readWopiDocumentsAttachmentsByDocumentIdAttachmentId",
      tag: "office",
      summary: "The office engine's WOPI CheckFileInfo: a kept file's facts, under the token it was opened with.",
      parameters: wopi_parameters(generator),
      body: None,
      answers: vec![(200, json_answer::<OfficeFileInfo>(generator))],
      codes: &["unauthorized", "bad-request", "not-found", "upstream-failed"],
    }
  }
}

crate::route!(ReadOfficeFile);

pub struct ReadOfficeContents;

impl Route for ReadOfficeContents {
  const METHOD: Method = Method::GET;
  const PATH: &'static str = "/wopi/documents/{documentId}/attachments/{attachmentId}/contents";
  const ADMISSION: Admission = Admission::Own;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let (id, attachment, _) = opened(&mut call).await?;
    let (_, at) = kept_file(call.standing(), id, attachment).await?;
    let version = at.exists().await?.map(|stands| stands.version).unwrap_or_default();
    let mut response = at.whole().await?.into_response();
    let headers = response.headers_mut();

    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));

    if let Ok(version) = HeaderValue::from_str(&version) {
      headers.insert("x-wopi-itemversion", version);
    }

    Ok(response)
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "readWopiDocumentsAttachmentsContentsByDocumentIdAttachmentId",
      tag: "office",
      summary: "The office engine's WOPI GetFile: a kept file's bytes, under the token it was opened with.",
      parameters: wopi_parameters(generator),
      body: None,
      answers: vec![(200, bytes_answer())],
      codes: &["unauthorized", "bad-request", "not-found", "upstream-failed"],
    }
  }
}

crate::route!(ReadOfficeContents);

pub struct SaveOfficeContents;

impl Route for SaveOfficeContents {
  const METHOD: Method = Method::POST;
  const PATH: &'static str = "/wopi/documents/{documentId}/attachments/{attachmentId}/contents";
  const ADMISSION: Admission = Admission::Own;

  async fn answer(&self, mut call: Call) -> Result<Response, Refused> {
    let (id, attachment, access) = opened(&mut call).await?;

    if !access.write {
      return Err(Refusal::forbidden(format!("this token shows attachment {attachment} alone")).into());
    }

    // The reader's reach is asked again as the file is saved, so a reach taken away since it was opened saves
    // nothing.
    Reader::Account(AccountReader { key: access.key }).keeps(call.standing(), id).await?;

    let body = std::mem::take(call.request.body_mut());
    let bytes = axum::body::to_bytes(body, BODY_LIMIT)
      .await
      .map_err(|_| Refused::from(Refusal::too_large(format!("the body is over {BODY_LIMIT} bytes"))))?;
    let standing = call.standing();
    let owner = document(standing, id).await?.document;
    let db = standing.db().await?;
    let replaced = replace(
      db,
      &standing.places,
      id,
      attachment,
      Replacing {
        bytes: bytes.to_vec(),
        media_type: None,
        role: None,
      },
    )
    .await?;

    standing
      .events
      .publish(db, EventKind::AttachmentReplaced, owner.scope.as_deref(), &replaced)
      .await?;

    Ok(answer(StatusCode::OK, &serde_json::json!({})))
  }

  fn operation(&self, generator: &mut SchemaGenerator) -> Operation {
    Operation {
      id: "saveWopiDocumentsAttachmentsContentsByDocumentIdAttachmentId",
      tag: "office",
      summary: "The office engine's WOPI PutFile: a kept file's bytes saved under its own number, under a token \
        that changes it.",
      parameters: wopi_parameters(generator),
      body: None,
      answers: vec![(200, None)],
      codes: &["unauthorized", "bad-request", "forbidden", "not-found", "too-large", "upstream-failed"],
    }
  }
}

crate::route!(SaveOfficeContents);

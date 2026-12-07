//! Office files (`docs/artifact.md`, "Office files"; `docs/api.md`, "Office files"): the engine's discovery read
//! down to the office files, a token that opens one file and nothing once forged or ended, the engine's pages let
//! through and relayed, and the engine's WOPI calls for a file's facts and bytes, saving only under a token that
//! changes it.

use crate::support;

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::{Method, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bmo_artifact::office::access::{Access, AccessKey};
use bmo_artifact::office::discovery::Discovery;
use bmo_artifact::office::editor::admitted;
use bmo_artifact::office::{Office, engine};
use bmo_artifact::settings::Settings;
use serde_json::{Value, json};
use support::accounts::Directory;
use support::service::{CALLER, COMPANY, Service};

// The path the engine's pages stand under, at the public address and at the engine alike.
const ROOT: &str = "/bmo/api/artifact/office/editor";
const PUBLIC: &str = "https://console.invalid/bmo/api/artifact/office/editor";
const CALLBACK: &str = "http://127.0.0.1:3230";

// What an engine offers: a word processor's file changed in place, an old presentation shown alone, and a text
// file that is no office file.
const DISCOVERY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<wopi-discovery><net-zone name="external-http">
  <app name="writer"><action default="true" ext="docx" name="edit" urlsrc="http://engine.invalid/browser/abc/cool.html?"/></app>
  <app name="writer-view"><action ext="DOC" name="view" urlsrc="http://engine.invalid/browser/abc/cool.html?"/></app>
  <app name="impress"><action ext="ppt" name="view" urlsrc="http://engine.invalid/browser/abc/cool.html?"/></app>
  <app name="text"><action ext="txt" name="edit" urlsrc="http://engine.invalid/browser/abc/cool.html?"/></app>
  <app name="calc"><action ext="xlsx" name="view" urlsrc="http://engine.invalid/view.html?"/><action ext="xlsx" name="edit" urlsrc="http://engine.invalid/edit.html?"/></app>
</net-zone></wopi-discovery>"#;

fn settings(engine: &str, address: &str) -> Settings {
  let environment = HashMap::from([
    ("BMO_ARTIFACT_OFFICE__ENGINE".to_owned(), engine.to_owned()),
    ("BMO_ARTIFACT_OFFICE__ADDRESS".to_owned(), address.to_owned()),
    ("BMO_ARTIFACT_OFFICE__CALLBACK".to_owned(), CALLBACK.to_owned()),
  ]);

  Settings::read(Path::new(support::ROOT), Some(environment)).expect("the settings read")
}

#[test]
fn the_discovery_keeps_the_office_files_and_tells_which_change_in_place() {
  let discovery = Discovery::read(DISCOVERY).expect("it reads");
  let formats = discovery.formats();

  assert_eq!(formats.edit, ["docx", "xlsx"]);
  assert_eq!(formats.view, ["doc", "ppt"]);
  assert!(discovery.actions("notes.txt").is_none());
  assert_eq!(
    discovery.actions("Report.DOCX").and_then(|actions| actions.page()),
    Some("http://engine.invalid/browser/abc/cool.html?")
  );
  // The editing page is the one a file is opened at where both stand.
  assert_eq!(
    discovery.actions("sheet.xlsx").and_then(|actions| actions.page()),
    Some("http://engine.invalid/edit.html?")
  );
  assert!(Discovery::read("<wopi-discovery>").is_err());
}

#[test]
fn a_token_opens_its_file_until_it_ends_and_nothing_once_forged() {
  let key = AccessKey::of("service-token");
  let access = Access {
    document: 4,
    attachment: 9,
    key: "1".into(),
    name: Some("Tester".into()),
    write: true,
    until: 1_000,
  };
  let token = key.issue(&access);

  assert_eq!(key.opened(&token, 999), Some(access));
  assert_eq!(key.opened(&token, 1_000), None);
  assert_eq!(AccessKey::of("another-token").opened(&token, 999), None);

  let mut forged = token.into_bytes();
  let last = forged.len() - 1;

  forged[last] = if forged[last] == b'A' { b'B' } else { b'A' };
  assert_eq!(key.opened(&String::from_utf8(forged).expect("text"), 999), None);
}

#[test]
fn only_the_editor_and_this_services_own_files_are_let_through() {
  let office = Office::new(&settings("http://127.0.0.1:9980", PUBLIC));
  let own = urlencoding(&format!("{CALLBACK}/wopi/documents/4/attachments/9"));
  let foreign = urlencoding("http://elsewhere.invalid/wopi/documents/4/attachments/9");

  assert!(admitted(&office, "browser/abc/cool.html", None));
  assert!(!admitted(&office, "browser/abc/admin/admin.html", None));
  assert!(!admitted(&office, "browser/abc/%2e%2e/etc", None));
  assert!(!admitted(&office, "browser", None));
  assert!(!admitted(&office, "hosting/discovery", None));
  assert!(admitted(&office, &format!("cool/{own}/ws"), None));
  assert!(!admitted(&office, &format!("cool/{foreign}/ws"), None));
  // The engine's first socket and its clipboard name the file in the query.
  assert!(admitted(&office, "cool/ws", Some(&format!("WOPISrc={own}&compat="))));
  assert!(admitted(&office, "cool/clipboard", Some(&format!("WOPISrc={own}"))));
  assert!(!admitted(&office, "cool/ws", Some(&format!("WOPISrc={foreign}"))));
  assert!(!admitted(&office, "cool/ws", Some(&format!("WOPISrc={own}&WOPISrc={foreign}"))));
  assert!(!admitted(&office, "cool/ws", None));
  assert!(!admitted(&office, "cool/adminws", Some(&format!("WOPISrc={own}"))));
  assert!(!admitted(&office, "cool/convert-to", Some(&format!("WOPISrc={own}"))));
}

fn urlencoding(text: &str) -> String {
  percent_encoding::utf8_percent_encode(text, percent_encoding::NON_ALPHANUMERIC).to_string()
}

#[test]
fn the_engine_runs_under_the_public_path_framed_by_its_origin_and_reading_only_this_service() {
  let arguments = engine::arguments(&settings("http://127.0.0.1:3231", PUBLIC)).expect("arguments");

  for expected in [
    "--network",
    "--port=3231",
    "--o:net.listen=loopback",
    "--o:server_name=console.invalid",
    "--o:net.service_root=/bmo/api/artifact/office/editor",
    "--o:net.frame_ancestors=https://console.invalid",
    "--o:ssl.termination=true",
    "--o:admin_console.enable=false",
  ] {
    assert!(arguments.iter().any(|argument| argument == expected), "{expected} in {arguments:?}");
  }

  assert!(arguments.contains(&format!("aliasgroup1={CALLBACK}")));
  assert!(engine::arguments(&settings("http://127.0.0.1:3231", "")).is_err());
}

// A stand-in engine answering its discovery and its editor's page under the root, every path it is asked written
// down; its address.
async fn stand_in_engine(asked: Arc<Mutex<Vec<String>>>) -> String {
  let app = Router::new().fallback(move |request: axum::extract::Request| {
    let asked = Arc::clone(&asked);

    async move {
      let path = request.uri().path().to_owned();

      asked.lock().expect("the book").push(format!("{} {path}", request.method()));

      match path.strip_prefix(ROOT) {
        Some("/hosting/discovery") => axum::response::Response::new(axum::body::Body::from(DISCOVERY)),
        Some("/browser/abc/cool.html") => axum::response::Response::builder()
          .header("content-type", "text/html")
          .header("set-cookie", "engine=1")
          .body(axum::body::Body::from("<html>editor</html>"))
          .expect("an answer"),
        _ => axum::response::Response::builder()
          .status(StatusCode::NOT_FOUND)
          .body(axum::body::Body::empty())
          .expect("an answer"),
      }
    }
  });
  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a port");
  let address = format!("http://{}", listener.local_addr().expect("an address"));

  tokio::spawn(async move { axum::serve(listener, app).await });
  address
}

async fn service_with_engine(engine: &str) -> Service {
  service_naming(engine, None).await
}

// The service with the caller going by this full name at the account service, where one is given.
async fn service_naming(engine: &str, full_name: Option<&str>) -> Service {
  let directory = Arc::new(Directory::default());

  directory.unit(COMPANY, "Company", None);
  directory.place(CALLER, COMPANY);
  directory.administrator(CALLER);

  if let Some(name) = full_name {
    directory.full_name(CALLER, name);
  }

  Service::with_settings(
    &directory.listening().await,
    &[
      ("BMO_ARTIFACT_OFFICE__ENGINE", engine.to_owned()),
      ("BMO_ARTIFACT_OFFICE__ADDRESS", PUBLIC.to_owned()),
      ("BMO_ARTIFACT_OFFICE__CALLBACK", CALLBACK.to_owned()),
    ],
  )
  .await
}

// A record with a file of this name kept on it; the record's number and the file's.
async fn kept(service: &Service, name: &str, bytes: &[u8]) -> (i64, i64) {
  let id = service
    .call(
      Method::POST,
      "/documents",
      Some(json!({ "kind": "record", "title": "Files", "body": "Words.", "actorName": "tester", "labels": {} })),
    )
    .await
    .json()["id"]
    .as_i64()
    .expect("a record");
  let file = service
    .call(
      Method::POST,
      &format!("/documents/{id}/attachments"),
      Some(
        json!({ "name": name, "mediaType": "application/octet-stream", "content": STANDARD.encode(bytes) }),
      ),
    )
    .await;

  (id, file.json()["id"].as_i64().unwrap_or_else(|| panic!("a file: {}", file.json())))
}

async fn open(service: &Service, id: i64, file: i64) -> Value {
  let opened = service
    .call(
      Method::POST,
      &format!("/documents/{id}/attachments/{file}/office"),
      Some(json!({ "name": "Tester", "language": "ko" })),
    )
    .await;

  assert_eq!(opened.status, StatusCode::OK, "{}", opened.json());
  opened.json()
}

// The name the engine is told for the caller, where the screen opening the file names none.
async fn told_name(full_name: Option<&str>) -> Value {
  let asked = Arc::new(Mutex::new(Vec::new()));
  let service = service_naming(&stand_in_engine(asked).await, full_name).await;
  let (id, file) = kept(&service, "Plan.docx", b"bytes").await;
  let opened = service
    .call(Method::POST, &format!("/documents/{id}/attachments/{file}/office"), Some(json!({})))
    .await;
  let token = opened.json()["accessToken"].as_str().expect("a token").to_owned();
  let address = service.listening().await;
  let info: Value =
    reqwest::get(format!("{address}/wopi/documents/{id}/attachments/{file}?access_token={token}"))
      .await
      .expect("an answer")
      .json()
      .await
      .expect("JSON");

  info["UserFriendlyName"].clone()
}

#[tokio::test]
async fn a_reader_the_screen_names_not_goes_by_their_name_at_the_account_service() {
  assert_eq!(told_name(Some("Tester Person")).await, "Tester Person");
  assert_eq!(told_name(None).await, format!("user-{CALLER}"));
}

#[tokio::test]
async fn a_file_opened_in_the_engine_is_read_and_saved_over_wopi_under_its_token() {
  let asked = Arc::new(Mutex::new(Vec::new()));
  let service = service_with_engine(&stand_in_engine(Arc::clone(&asked)).await).await;
  let formats = service.call(Method::GET, "/office/formats", None).await;

  assert_eq!(formats.json(), json!({ "edit": ["docx", "xlsx"], "view": ["doc", "ppt"] }));

  let (id, file) = kept(&service, "Plan.docx", b"first bytes").await;
  let session = open(&service, id, file).await;
  let source = urlencoding(&format!("{CALLBACK}/wopi/documents/{id}/attachments/{file}"));

  assert_eq!(session["editable"], true);
  assert_eq!(
    session["action"],
    format!("http://engine.invalid/browser/abc/cool.html?WOPISrc={source}&lang=ko")
  );

  let token = session["accessToken"].as_str().expect("a token");
  let address = service.listening().await;
  let client = reqwest::Client::new();
  let wopi = format!("{address}/wopi/documents/{id}/attachments/{file}");
  let info: Value = client
    .get(format!("{wopi}?access_token={token}"))
    .send()
    .await
    .expect("an answer")
    .json()
    .await
    .expect("JSON");

  assert_eq!(info["BaseFileName"], "Plan.docx");
  assert_eq!(info["Size"], 11);
  assert_eq!(info["UserId"], CALLER);
  assert_eq!(info["UserFriendlyName"], "Tester");
  assert_eq!(info["UserCanWrite"], true);
  assert_eq!(info["PostMessageOrigin"], "https://console.invalid");

  let contents = client
    .get(format!("{wopi}/contents?access_token={token}"))
    .send()
    .await
    .expect("an answer");

  assert_eq!(contents.status(), reqwest::StatusCode::OK);
  assert_eq!(contents.bytes().await.expect("bytes").as_ref(), b"first bytes");

  let saved = client
    .post(format!("{wopi}/contents?access_token={token}"))
    .body("changed bytes")
    .send()
    .await
    .expect("an answer");

  assert_eq!(saved.status(), reqwest::StatusCode::OK);

  let reread = client
    .get(format!("{wopi}/contents?access_token={token}"))
    .send()
    .await
    .expect("an answer");

  assert_eq!(reread.bytes().await.expect("bytes").as_ref(), b"changed bytes");
  assert!(
    service.event_kinds().await.iter().any(|kind| kind == "attachment.replaced"),
    "{:?}",
    service.event_kinds().await
  );

  // No token, a token of another file and a forged one open nothing.
  for query in [String::new(), "?access_token=nothing".to_owned()] {
    let refused = client.get(format!("{wopi}/contents{query}")).send().await.expect("an answer");

    assert!(refused.status().is_client_error(), "{query}: {}", refused.status());
  }

  let (_, other) = kept(&service, "Other.docx", b"other").await;
  let elsewhere = client
    .get(format!(
      "{address}/wopi/documents/{id}/attachments/{other}/contents?access_token={token}"
    ))
    .send()
    .await
    .expect("an answer");

  assert_eq!(elsewhere.status(), reqwest::StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_file_the_engine_shows_alone_is_never_saved() {
  let service = service_with_engine(&stand_in_engine(Arc::default()).await).await;
  let (id, file) = kept(&service, "Deck.ppt", b"slides").await;
  let session = open(&service, id, file).await;

  assert_eq!(session["editable"], false);

  let token = session["accessToken"].as_str().expect("a token");
  let address = service.listening().await;
  let wopi = format!("{address}/wopi/documents/{id}/attachments/{file}");
  let client = reqwest::Client::new();
  let refused = client
    .post(format!("{wopi}/contents?access_token={token}"))
    .body("changed")
    .send()
    .await
    .expect("an answer");

  assert_eq!(refused.status(), reqwest::StatusCode::FORBIDDEN);

  let kept = client
    .get(format!("{wopi}/contents?access_token={token}"))
    .send()
    .await
    .expect("an answer");

  assert_eq!(kept.bytes().await.expect("bytes").as_ref(), b"slides");

  // A file that is no office file opens in no engine.
  let (id, text) = self::kept(&service, "notes.txt", b"words").await;
  let opened = service
    .call(Method::POST, &format!("/documents/{id}/attachments/{text}/office"), Some(json!({})))
    .await;

  assert_eq!(opened.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_engines_editor_is_relayed_without_its_cookies_and_its_other_pages_are_not() {
  let asked = Arc::new(Mutex::new(Vec::new()));
  let service = service_with_engine(&stand_in_engine(Arc::clone(&asked)).await).await;
  let page = service.call(Method::GET, "/office/editor/browser/abc/cool.html?lang=ko", None).await;

  assert_eq!(page.status, StatusCode::OK);
  assert_eq!(page.bytes, b"<html>editor</html>");
  assert_eq!(page.header("content-type"), "text/html");
  assert_eq!(page.header("set-cookie"), "");

  // The engine never answers a head, so it is asked as a read.
  let head = service.call(Method::HEAD, "/office/editor/browser/abc/cool.html", None).await;

  assert_eq!(head.status, StatusCode::OK);
  assert!(head.bytes.is_empty());

  for refused in ["/office/editor/browser/abc/admin/admin.html", "/office/editor/hosting/discovery"] {
    assert_eq!(
      service.call(Method::GET, refused, None).await.status,
      StatusCode::NOT_FOUND,
      "{refused}"
    );
  }

  let asked = asked.lock().expect("the book").clone();

  assert_eq!(
    asked,
    [format!("GET {ROOT}/browser/abc/cool.html"), format!("GET {ROOT}/browser/abc/cool.html")]
  );
}

#[tokio::test]
async fn with_no_engine_set_up_no_file_opens_and_no_format_is_offered() {
  let service = Service::new().await;
  let formats = service.call(Method::GET, "/office/formats", None).await;

  assert_eq!(formats.json(), json!({ "edit": [], "view": [] }));

  let (id, file) = kept(&service, "Plan.docx", b"bytes").await;
  let opened = service
    .call(Method::POST, &format!("/documents/{id}/attachments/{file}/office"), Some(json!({})))
    .await;

  assert_eq!(opened.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[test]
fn the_engines_verb_runs_none_and_ends_well_where_the_settings_name_no_engine() {
  let ran = support::cli::cli(&[], &["office-engine"], None);

  assert!(ran.ok, "{} {}", ran.out, ran.err);
  assert!(ran.out.contains("no office engine is set up"), "{}", ran.out);

  let dry = support::cli::cli(
    &[
      ("BMO_ARTIFACT_OFFICE__ENGINE", "http://127.0.0.1:3231".to_owned()),
      ("BMO_ARTIFACT_OFFICE__ADDRESS", PUBLIC.to_owned()),
    ],
    &["office-engine", "--dry-run"],
    None,
  );

  assert!(dry.ok, "{} {}", dry.out, dry.err);
  assert!(dry.out.starts_with("docker run --rm --name bmo-artifact-office"), "{}", dry.out);
}

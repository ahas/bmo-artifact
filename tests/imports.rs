//! A page imported as a caller asks for one (`docs/api.md`, "Imports"; `docs/artifact.md`, "A page imported
//! whole"): answered at once as fetching, read through the page reader, its figures kept or named as not
//! kept, its links made absolute, and filed with its references; or failed with the reader's sentence. Read
//! through the tool host: by whatever fills each slot, and refused where nothing does.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::post;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bmo_artifact::reader::{ABSENT, PageMarkup, Picture, ToolReader};
use serde_json::{Value, json};
use support::pictures::png;
use support::service::Service;

const PAGE: &str = r#"<!doctype html><html><head><title>Head title</title></head><body>
<nav><a href="/menu">Menu</a></nav>
<article>
  <h1>The article</h1>
  <p>Text with a <a href="/local">local link</a> and an <a href="https://other.example/x">outside one</a>.</p>
  <img src="/pic.png" alt="A picture">
  <svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="teal"/></svg>
  <img src="https://gone.example/missing.png" alt="Lost one">
</article>
</body></html>"#;

// The import once it is no longer fetching, asked again until it is, a few hundred times at most.
async fn settled(service: &Service, id: i64) -> Value {
  for _ in 0..500 {
    let import = service.call(Method::GET, &format!("/imports/{id}"), None).await.json();

    if import["state"] != "fetching" {
      return import;
    }

    tokio::time::sleep(Duration::from_millis(10)).await;
  }

  panic!("import {id} is still fetching");
}

// Every change told, read again until the import's own change is among them: its row moves on before the
// task publishes that change, a statement later.
async fn told_events(service: &Service) -> Vec<String> {
  for _ in 0..500 {
    let kinds = service.event_kinds().await;

    if kinds.iter().any(|kind| kind == "import.changed") {
      return kinds;
    }

    tokio::time::sleep(Duration::from_millis(10)).await;
  }

  panic!("the import's change was never told");
}

#[tokio::test]
async fn a_page_is_read_its_figures_kept_and_filed_as_an_import_with_its_references() {
  let service = Service::new().await;

  service.web.pages.lock().expect("the book").insert(
    "https://site.example/a".to_owned(),
    PageMarkup {
      url: "https://site.example/article".to_owned(),
      html: PAGE.to_owned(),
    },
  );
  service.web.pictures.lock().expect("the book").insert(
    "https://site.example/pic.png".to_owned(),
    Picture {
      bytes: png(8, 8, [10, 120, 200]),
      media_type: "image/png".to_owned(),
    },
  );

  let asked = service
    .call(
      Method::POST,
      "/imports",
      Some(json!({ "url": "https://site.example/a", "scope": "team-a", "actorName": "tester" })),
    )
    .await;

  assert_eq!(asked.status, StatusCode::CREATED, "{}", asked.json());
  assert_eq!(
    (asked.json()["state"].as_str(), asked.json()["documentId"].clone()),
    (Some("fetching"), Value::Null)
  );

  let import = settled(&service, asked.json()["id"].as_i64().expect("an id")).await;

  assert_eq!(import["state"], "filed", "{import}");

  let id = import["documentId"].as_i64().expect("a document");
  let document = service.call(Method::GET, &format!("/documents/{id}"), None).await.json();

  assert_eq!(
    (
      document["kind"].as_str(),
      document["title"].as_str(),
      document["scope"].as_str(),
      document["attachmentCount"].as_i64()
    ),
    (Some("import"), Some("The article"), Some("team-a"), Some(2))
  );

  let body =
    String::from_utf8(service.call(Method::GET, &format!("/documents/{id}/content"), None).await.bytes)
      .expect("markdown");

  assert!(body.contains("![figure 1](figure-01.png)"), "{body}");
  assert!(body.contains("![figure 2](figure-02.svg)"), "{body}");
  assert!(body.contains("Figure 3 could not be kept: Lost one"), "{body}");
  assert!(body.contains("(https://site.example/local)"), "{body}");
  assert!(!body.contains("Menu"), "{body}");

  let references: Vec<String> =
    service.call(Method::GET, &format!("/documents/{id}/references"), None).await.json()["items"]
      .as_array()
      .expect("items")
      .iter()
      .map(|item| item["url"].as_str().unwrap_or_default().to_owned())
      .collect();

  assert_eq!(
    references,
    ["https://site.example/article", "https://site.example/a", "https://other.example/x"]
  );
  assert_eq!(
    told_events(&service).await,
    [
      "import.created",
      "document.created",
      "attachment.created",
      "attachment.created",
      "import.changed"
    ]
  );
}

#[tokio::test]
async fn a_page_the_reader_cannot_read_fails_the_import_and_an_address_that_is_no_web_page_is_refused() {
  let service = Service::new().await;
  let asked = service
    .call(
      Method::POST,
      "/imports",
      Some(json!({ "url": "https://nowhere.example/", "actorName": "tester" })),
    )
    .await
    .json();
  let import = settled(&service, asked["id"].as_i64().expect("an id")).await;

  assert_eq!(
    (import["state"].as_str(), import["error"].as_str(), import["documentId"].clone()),
    (Some("failed"), Some("https://nowhere.example/ answered 404"), Value::Null)
  );

  for url in ["file:///etc/hosts", "not an address"] {
    let refused = service
      .call(Method::POST, "/imports", Some(json!({ "url": url, "actorName": "tester" })))
      .await;

    assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{url}");
  }

  assert_eq!(service.call(Method::GET, "/imports/999", None).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_import_whose_stored_state_names_no_state_is_refused_naming_its_id_and_the_word() {
  let service = Service::new().await;
  let asked = service
    .call(
      Method::POST,
      "/imports",
      Some(json!({ "url": "https://nowhere.example/", "actorName": "tester" })),
    )
    .await
    .json();
  let id = asked["id"].as_i64().expect("an id");

  settled(&service, id).await;
  service
    .scratch
    .run(r#"UPDATE "imports" SET "state" = 'lost' WHERE "id" = $1"#, vec![id.into()])
    .await;

  let read = service.call(Method::GET, &format!("/imports/{id}"), None).await;

  assert_eq!(read.status, StatusCode::INTERNAL_SERVER_ERROR, "{}", read.json());

  let why = read.json()["error"].as_str().unwrap_or_default().to_owned();

  assert!(why.contains(&format!("import {id}")) && why.contains("lost"), "{why}");
}

// The tool host on a socket of the test's own: a record of slots, and each call answered by what fills its slot
// while `filled` stands.
async fn host_session(Json(asked): Json<Value>) -> Response {
  let fields: Vec<&str> = asked.as_object().expect("a record").keys().map(String::as_str).collect();

  if fields != ["holderName", "slots", "ttlMs"] {
    return (StatusCode::FORBIDDEN, Json(json!({ "code": "forbidden" }))).into_response();
  }

  Json(json!({ "token": "record-token" })).into_response()
}

async fn host_call(State(filled): State<Arc<AtomicBool>>, Json(asked): Json<Value>) -> Response {
  if !filled.load(Ordering::SeqCst) {
    return (StatusCode::NOT_FOUND, Json(json!({ "code": "unfilled" }))).into_response();
  }

  let address = asked["input"]["address"].clone();
  let result = match asked["slot"].as_str() {
    Some("common/page") if address == "https://site.example/b" => {
      json!({ "structuredContent": { "url": address, "type": "text/html", "html": "<h1>Read through</h1><p>Words.</p><img src=\"/pic.png\">" } })
    }
    Some("web/raster") if address == "https://site.example/pic.png" => {
      let data = STANDARD.encode(png(8, 8, [10, 120, 200]));

      json!({ "content": [{ "type": "image", "data": data, "mimeType": "image/png" }] })
    }
    _ => json!({ "isError": true, "content": [{ "type": "text", "text": "ERROR: HTTP 404" }] }),
  };

  Json(json!({ "result": result })).into_response()
}

#[tokio::test]
async fn an_import_reads_by_what_fills_the_page_slot_and_is_refused_where_nothing_does() {
  let service = Service::new().await;
  let folder = tempfile::tempdir().expect("a folder");
  let socket = folder.path().join("host.sock");
  let listener = tokio::net::UnixListener::bind(&socket).expect("a socket");
  let filled = Arc::new(AtomicBool::new(true));
  let router = Router::new()
    .route("/tool-sessions", post(host_session))
    .route("/tool-calls", post(host_call))
    .with_state(Arc::clone(&filled));

  tokio::spawn(async move { axum::serve(listener, router).await });
  *service.web.through.lock().expect("the reader") =
    Some(Arc::new(ToolReader::new(&socket.display().to_string(), Some("artifact-key"))));

  let import = async || {
    let asked = service
      .call(
        Method::POST,
        "/imports",
        Some(json!({ "url": "https://site.example/b", "actorName": "tester" })),
      )
      .await
      .json();

    settled(&service, asked["id"].as_i64().expect("an id")).await
  };
  let read = import().await;

  assert_eq!(read["state"], "filed", "{read}");

  let document = service
    .call(Method::GET, &format!("/documents/{}", read["documentId"]), None)
    .await
    .json();

  assert_eq!(document["attachmentCount"], 1, "the picture was kept: {document}");

  filled.store(false, Ordering::SeqCst);

  let refused = import().await;

  assert_eq!((refused["state"].as_str(), refused["error"].as_str()), (Some("failed"), Some(ABSENT)));

  let kept = service
    .call(Method::GET, &format!("/documents/{}/content", read["documentId"]), None)
    .await;

  assert_eq!(kept.status, StatusCode::OK);
  assert!(String::from_utf8_lossy(&kept.bytes).contains("Words."));
}

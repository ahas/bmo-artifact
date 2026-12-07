//! The category a document's kept files name (`docs/artifact.md`, "A document's category"): the word a
//! kept file's nature fills where its filer left the category blank, and the word the filer gave, once
//! given, never stood over.

use crate::support;

use axum::http::Method;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bmo_artifact::documents::category;
use serde_json::{Value, json};
use support::service::Service;

fn record(title: &str, labels: Value) -> Value {
  json!({
    "kind": "record",
    "title": title,
    "body": "Words.",
    "scope": "team-a",
    "actorName": "tester",
    "labels": labels,
  })
}

async fn filed(service: &Service, title: &str, labels: Value) -> i64 {
  service.call(Method::POST, "/documents", Some(record(title, labels))).await.json()["id"]
    .as_i64()
    .expect("an id")
}

async fn attach(service: &Service, id: i64, name: &str) {
  service
    .call(
      Method::POST,
      &format!("/documents/{id}/attachments"),
      Some(json!({ "name": name, "mediaType": "application/octet-stream", "content": STANDARD.encode(b"bytes") })),
    )
    .await;
}

async fn category_of(service: &Service, id: i64) -> Value {
  service.call(Method::GET, &format!("/documents/{id}"), None).await.json()["labels"]["category"].clone()
}

#[test]
fn a_kept_files_nature_names_its_category_by_its_extension() {
  for name in [
    "deck.pptx",
    "slides.ppt",
    "show.odp",
    "slideshow.ppsx",
    "macro-deck.pptm",
    "template.potx",
    "outline.otp",
  ] {
    assert_eq!(category::named_by(name), Some("presentation"), "{name} names no presentation");
  }

  for name in ["sheet.xlsx", "books.xls", "tables.ods", "macro-sheet.xlsm", "sheet.xlt"] {
    assert_eq!(category::named_by(name), Some("spreadsheet"), "{name} names no spreadsheet");
  }

  for name in ["memo.docx", "letter.doc", "text.odt", "note.rtf", "form.dotx", "outline.ott"] {
    assert_eq!(category::named_by(name), Some("document"), "{name} names no document");
  }

  // A report is what a filer marks, and no file's nature names one; neither does any other file.
  for name in [
    "report.pdf",
    "notes.txt",
    "plan.md",
    "cover.png",
    "voice.mp3",
    "archive.zip",
    "deck",
    "",
  ] {
    assert_eq!(category::named_by(name), None, "{name} names a category it has no nature for");
  }

  // The extension is read in any case, and a language part before it stands aside.
  assert_eq!(category::named_by("Deck.PPTX"), Some("presentation"));
  assert_eq!(category::named_by("narration-ko.odp"), Some("presentation"));
}

#[tokio::test]
async fn a_kept_file_fills_a_blank_category_and_never_stands_over_one_the_filer_set() {
  let service = Service::new().await;

  // Each office nature fills the category of a document whose filer gave none.
  let deck = filed(&service, "Deck", json!({})).await;
  attach(&service, deck, "deck.pptx").await;
  assert_eq!(category_of(&service, deck).await, json!("presentation"));

  let sheet = filed(&service, "Sheet", json!({})).await;
  attach(&service, sheet, "sheet.xlsx").await;
  assert_eq!(category_of(&service, sheet).await, json!("spreadsheet"));

  let memo = filed(&service, "Memo", json!({})).await;
  attach(&service, memo, "memo.docx").await;
  assert_eq!(category_of(&service, memo).await, json!("document"));

  // A word the filer gave stands, and a blank one is none, filled as any blank.
  let marked = filed(&service, "Marked", json!({ "category": "investigation" })).await;
  attach(&service, marked, "deck.pptx").await;
  assert_eq!(category_of(&service, marked).await, json!("investigation"));

  let blank = filed(&service, "Blank", json!({ "category": "  " })).await;
  attach(&service, blank, "memo.docx").await;
  assert_eq!(category_of(&service, blank).await, json!("document"));

  // A file of no nature fills nothing; the first file that names one fills, and a second never stands over it.
  let mixed = filed(&service, "Mixed", json!({})).await;
  attach(&service, mixed, "cover.png").await;
  attach(&service, mixed, "report.pdf").await;
  assert_eq!(
    category_of(&service, mixed).await,
    json!(null),
    "a picture and a report name no category"
  );
  attach(&service, mixed, "slides.odp").await;
  assert_eq!(category_of(&service, mixed).await, json!("presentation"));
  attach(&service, mixed, "books.xls").await;
  assert_eq!(
    category_of(&service, mixed).await,
    json!("presentation"),
    "a category once filled is never stood over"
  );
}

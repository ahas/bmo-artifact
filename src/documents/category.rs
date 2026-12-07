//! The category a document's files name (`docs/artifact.md`, "A document's category"): the word a
//! kept file's nature fills where its filer left the category blank, and the fill itself. A report is
//! what a filer marks, and no file's nature names it.

use sea_orm::ConnectionTrait;
use std::path::Path;

use crate::Refusal;
use crate::store::documents;

/// The category word a kept file's nature names, by its extension in lower case: the presentation's,
/// the spreadsheet's and the word processor's office forms in their Office Open XML, OpenDocument and
/// older binary forms. None for any other file, and none for a report, which a filer marks.
pub fn named_by(file_name: &str) -> Option<&'static str> {
  let extension = Path::new(file_name).extension()?.to_string_lossy().to_lowercase();

  match extension.as_str() {
    "odp" | "otp" | "pot" | "potx" | "pps" | "ppsx" | "ppt" | "pptm" | "pptx" => Some("presentation"),
    "ods" | "ots" | "xls" | "xlsm" | "xlsx" | "xlt" | "xltx" => Some("spreadsheet"),
    "doc" | "docm" | "docx" | "dot" | "dotx" | "odt" | "ott" | "rtf" => Some("document"),
    _ => None,
  }
}

/// The category filled from a kept file where the document carries none or a blank one: the file's
/// nature names it, and a word the filer gave, once given, is never stood over. A file of no nature
/// fills nothing.
pub async fn fill_from_kept_file<C: ConnectionTrait>(
  db: &C,
  document_id: i64,
  file_name: &str,
) -> Result<(), Refusal> {
  let Some(category) = named_by(file_name) else {
    return Ok(());
  };

  documents::fill_category(db, document_id, category).await
}

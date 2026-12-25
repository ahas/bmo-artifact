//! The statements the carried code runs: refused in the carried code's own terms, and run on the database
//! the settings name (`docs/layout.md`, "Storage" and "Plumbing").

use crate::support;

use std::collections::HashMap;
use std::path::Path;

use axum::http::StatusCode;
use bmo_artifact::plumbing::http::Refused;
use bmo_artifact::plumbing::verb::{Shell, VerbError, finished};
use bmo_artifact::pool::Fault;
use bmo_artifact::settings::Settings;
use bmo_artifact::{Refusal, one, run};
use sea_orm::DbErr;
use support::ROOT;
use support::scratch::Scratch;

#[tokio::test]
async fn a_database_failure_is_refused_with_500_and_its_sentence() {
  let scratch = Scratch::new().await;
  let refusal = run(scratch.db(), "SELECT * FROM no_such_table", vec![]).await.expect_err("refused");

  assert_eq!(refusal.status, StatusCode::INTERNAL_SERVER_ERROR);
  assert!(refusal.detail.starts_with("the archive's database: "), "{}", refusal.detail);

  let refused = Refused::from(refusal);

  assert_eq!(refused.status, StatusCode::INTERNAL_SERVER_ERROR);
  assert_eq!(refused.code, "failed");
}

#[test]
fn a_refusal_carries_its_status_to_a_route_and_a_database_fault_its_cause_to_a_verb() {
  assert_eq!(
    Refused::from(Refusal::absent("no such document")),
    Refused::new(StatusCode::NOT_FOUND, "not-found", "no such document")
  );
  assert_eq!(Refused::from(Refusal::bad("no title")).code, "bad-request");
  assert_eq!(Refused::from(Refusal::conflict("a page")).code, "conflict");
  assert_eq!(Refused::from(Refusal::too_large("too big")).code, "too-large");

  let ended = finished(Err(VerbError::from(DbErr::Custom("gone".into()))));

  assert_eq!(ended.err.as_deref(), Some("the archive's database: Custom Error: gone"));
  assert_eq!(Fault::from(Refusal::bad("no title")), Fault::new("no title"));
}

#[tokio::test]
async fn a_shell_opens_the_database_its_settings_name() {
  let scratch = Scratch::new().await;
  let environment = HashMap::from([("BMO_ARTIFACT_DATABASE__URL".to_owned(), scratch.address())]);
  let settings = Settings::read(Path::new(ROOT), Some(environment)).expect("the settings read");
  let shell = Shell::new(settings).expect("the shell stands");

  assert_eq!(shell.archive.place(), scratch.address());

  let row = one(shell.archive.db().expect("the pool opens"), "SELECT count(*) FROM searches", vec![])
    .await
    .expect("read")
    .expect("a row");

  assert_eq!(row.try_get_by_index::<i64>(0).expect("a count"), 0);
}

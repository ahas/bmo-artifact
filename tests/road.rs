//! The road a call to the document service takes: its socket where one answers beside its port on
//! this machine, its address everywhere else (`docs/api.md`, 「Health」).

use axum::Json;
use axum::Router;
use axum::routing::get;
use bmo_app_testing::{call_takes_the_address, call_takes_the_socket};
use bmo_artifact::client::ArtifactClient;
use bmo_artifact::wire::Health;

/// A stand-in service answering the health route on one road and naming that road by.
fn road(said: &'static str) -> Router {
  Router::new().route(
    "/health",
    get(move || async move {
      Json(Health {
        ready: true,
        reason: None,
        version: said.to_owned(),
      })
    }),
  )
}

// The health route asked plainly and through the published client, each naming the road that answered.
async fn answered_by(base: String) -> Vec<String> {
  let plain = bmo_app_transport::client(&base).expect("a client for the address");
  let answered: Health = plain
    .get(format!("{base}/health"))
    .send()
    .await
    .expect("the service answered")
    .json()
    .await
    .expect("the answer reads");
  let published = ArtifactClient::new(&base, "a-token").health().await.expect("the service answered");

  vec![answered.version, published.version]
}

#[tokio::test]
async fn a_call_to_a_unit_with_a_socket_beside_its_port_is_answered_on_that_socket() {
  call_takes_the_socket(road, answered_by).await;
}

#[tokio::test]
async fn a_call_to_a_unit_with_no_socket_beside_its_port_is_answered_on_its_address() {
  call_takes_the_address(road, answered_by).await;
}

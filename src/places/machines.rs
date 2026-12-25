//! The routes of `agency/machines` the synced place calls (bmo-app-sdk's `docs/slots.md`): a node's target, a run,
//! and a file's upload and download.

use axum::body::Bytes;
use futures_util::{Stream, StreamExt as _};
use reqwest::{RequestBuilder, Response, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The language a node's host takes a command in.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shell {
  Powershell,
  Linux,
}

/// What a node's target says of its host; a host that says nothing takes a POSIX command.
#[derive(Deserialize)]
struct Target {
  #[serde(default)]
  shell: Option<String>,
}

/// One command to run on a node, for the person whose account is named.
#[derive(Serialize)]
pub struct RunAsk {
  pub account: String,
  pub command: String,
  pub shell: Shell,
}

/// A command that ran to its end.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
  #[serde(default)]
  pub exit_code: Option<i64>,
  #[serde(default)]
  pub stdout: String,
  #[serde(default)]
  pub stderr: String,
}

/// Why a call did not come back with its route's answer.
pub enum Missed {
  /// What the call names does not stand.
  Absent,
  Failed(String),
}

impl std::fmt::Display for Missed {
  fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Absent => out.write_str("not found"),
      Self::Failed(why) => out.write_str(why),
    }
  }
}

fn failed(why: impl std::fmt::Display) -> Missed {
  Missed::Failed(why.to_string())
}

// The answer where it succeeded, else what it refused with.
async fn answered(request: RequestBuilder) -> Result<Response, Missed> {
  let answer = request.send().await.map_err(failed)?;
  let status = answer.status();

  if status.is_success() {
    return Ok(answer);
  }

  let said: Value = answer.json().await.unwrap_or_default();

  if status == StatusCode::NOT_FOUND && said["code"] == "not-found" {
    return Err(Missed::Absent);
  }

  Err(Missed::Failed(format!("{status}: {}", said["error"].as_str().unwrap_or_default())))
}

/// The filler at one address, called under one key.
pub struct Machines {
  base: Url,
  key: String,
  http: reqwest::Client,
}

impl Machines {
  pub fn new(address: &str, key: &str) -> Result<Self, String> {
    let base = Url::parse(address)
      .ok()
      .filter(|base| !base.cannot_be_a_base())
      .ok_or_else(|| format!("{address} is no address"))?;
    let http = bmo_app_transport::client(address).map_err(|why| why.to_string())?;

    Ok(Self {
      base,
      key: key.to_owned(),
      http,
    })
  }

  fn url(&self, node: &str, last: &str) -> Url {
    let mut url = self.base.clone();

    if let Ok(mut path) = url.path_segments_mut() {
      path.pop_if_empty().extend(["nodes", node, last]);
    }

    url
  }

  pub async fn shell(&self, node: &str) -> Result<Shell, Missed> {
    let request = self.http.get(self.url(node, "target")).bearer_auth(&self.key);
    let target: Target = answered(request).await?.json().await.map_err(failed)?;

    Ok(match target.shell.as_deref() {
      Some("powershell") => Shell::Powershell,
      _ => Shell::Linux,
    })
  }

  pub async fn run(&self, node: &str, asked: &RunAsk) -> Result<Run, Missed> {
    let request = self.http.post(self.url(node, "runs")).bearer_auth(&self.key).json(asked);

    answered(request).await?.json().await.map_err(failed)
  }

  /// `bytes` written on the node as the whole file at `path`, whose count and digest go with it.
  pub async fn upload(
    &self,
    node: &str,
    account: &str,
    path: &str,
    checksum: &str,
    bytes: Vec<u8>,
  ) -> Result<(), Missed> {
    let total = bytes.len().to_string();
    let query = [("account", account), ("path", path), ("total", &total), ("checksum", checksum)];
    let request = self
      .http
      .post(self.url(node, "file"))
      .bearer_auth(&self.key)
      .query(&query)
      .body(Bytes::from(bytes));

    answered(request).await.map(drop)
  }

  /// The file's bytes as they come; a transfer broken off ends in an error.
  pub async fn download(
    &self,
    node: &str,
    account: &str,
    path: &str,
  ) -> Result<impl Stream<Item = reqwest::Result<Bytes>> + use<>, Missed> {
    let query = [("account", account), ("path", path)];
    let request = self.http.get(self.url(node, "file")).bearer_auth(&self.key).query(&query);

    Ok(answered(request).await?.bytes_stream().boxed())
  }
}

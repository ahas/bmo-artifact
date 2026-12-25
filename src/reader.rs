//! The page reader this service reads the web through (`docs/api.md`, "What this service calls"): a page's
//! markup, a picture and a link's preview, each a call the tool host makes of whatever fills its slot. The routes
//! hold it as `PageReader`, so a test hands them a reader of its own and reaches no network.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::{Duration, Instant};

use axum::http::{Method, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bmo_pocket_client::Pocket;
use serde_json::{Value, json};
use tokio::sync::Mutex;

/// The slots read through, in the order a record names them.
const PAGE: &str = "common/page";
const PICTURE: &str = "web/raster";
const PREVIEW: &str = "web/link-preview";

/// The name the record is held under and the reads are paced under.
const HOLDER: &str = "bmo-artifact";

/// How long a record stands, and how long one is used before another is issued: the difference outlasts a read.
const STANDS: Duration = Duration::from_secs(20 * 60);
const USED: Duration = Duration::from_secs(10 * 60);

/// What a read fails with where nothing fills its slot, which nothing keeps as the page's own failure.
pub const ABSENT: &str = "nothing here reads web pages";

/// What a read comes to: its answer, or the sentence why it failed.
pub type Reading<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;

/// A page's markup as it was served.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageMarkup {
  /// The address the read ended at, after every redirect.
  pub url: String,
  pub html: String,
}

/// A picture's bytes and its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
  pub bytes: Vec<u8>,
  pub media_type: String,
}

/// What a page's head declares for a preview.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Preview {
  pub title: Option<String>,
  pub description: Option<String>,
  /// The preview picture's absolute address.
  pub image: Option<String>,
}

/// Where the web is read.
pub trait PageReader: Send + Sync {
  /// A page's markup.
  fn page<'a>(&'a self, url: &'a str) -> Reading<'a, PageMarkup>;
  /// The picture at an address.
  fn picture<'a>(&'a self, url: &'a str) -> Reading<'a, Picture>;
  /// What a page declares for its preview.
  fn preview<'a>(&'a self, url: &'a str) -> Reading<'a, Preview>;
}

/// The reader over the tool host's control socket, asked under this service's own key.
pub struct ToolReader {
  /// The host's socket, or why none is named.
  socket: Result<PathBuf, String>,
  key: Option<String>,
  /// The record's token and the moment it was issued.
  record: Mutex<Option<(Instant, String)>>,
}

impl ToolReader {
  /// The host at `socket`, its default where none is named.
  pub fn new(socket: &str, key: Option<&str>) -> Self {
    let socket = match socket.trim() {
      "" => bmo_pocket_client::default_socket(),
      named => Ok(PathBuf::from(named)),
    };

    Self {
      socket,
      key: key.map(str::to_owned),
      record: Mutex::default(),
    }
  }

  // One request of the host's under `token`: the status and the body.
  async fn ask(&self, token: &str, path: &str, sent: Value) -> Result<(StatusCode, Value), String> {
    let socket = self.socket.as_ref().map_err(Clone::clone)?;
    let reply = Pocket::at(socket, token)
      .ask(Method::POST, path, Some(&sent))
      .await
      .map_err(|why| format!("the tool host was not reached: {why}"))?;

    Ok((reply.status, serde_json::from_slice(&reply.body).unwrap_or(Value::Null)))
  }

  // The token of a record naming the slots, issued anew once the kept one is old.
  async fn token(&self) -> Result<String, String> {
    let key = self.key.as_deref().ok_or(ABSENT)?;
    let mut record = self.record.lock().await;

    if let Some((issued, token)) = record.as_ref()
      && issued.elapsed() < USED
    {
      return Ok(token.clone());
    }

    let asked = json!({
      "holderName": HOLDER,
      "slots": [PAGE, PICTURE, PREVIEW],
      "ttlMs": STANDS.as_millis() as u64,
    });
    let (status, answer) = self.ask(key, "/tool-sessions", asked).await?;
    let token = answer["token"]
      .as_str()
      .ok_or_else(|| format!("the tool host issued no record: {status} {}", said(&answer)))?
      .to_owned();

    *record = Some((Instant::now(), token.clone()));

    Ok(token)
  }

  // A call of what fills `slot` for an address: the tool's result.
  async fn call(&self, slot: &str, url: &str) -> Result<Value, String> {
    let asked = json!({ "slot": slot, "input": { "address": url, "pacing": HOLDER } });
    let mut answered = self.ask(&self.token().await?, "/tool-calls", asked.clone()).await?;

    // A record the host no longer holds, as after its restart, is issued anew once.
    if answered.0 == StatusCode::UNAUTHORIZED {
      self.record.lock().await.take();
      answered = self.ask(&self.token().await?, "/tool-calls", asked).await?;
    }

    let (status, mut answer) = answered;

    if answer["code"] == "unfilled" {
      return Err(ABSENT.to_owned());
    }

    if !status.is_success() {
      return Err(format!("the tool host answered {status}: {}", said(&answer)));
    }

    let result = answer["result"].take();

    if result["isError"] == true {
      let why = result["content"][0]["text"].as_str().unwrap_or("the page was not read");

      return Err(why.strip_prefix("ERROR: ").unwrap_or(why).to_owned());
    }

    Ok(result)
  }
}

fn said(answer: &Value) -> &str {
  answer["error"].as_str().unwrap_or_default()
}

impl PageReader for ToolReader {
  fn page<'a>(&'a self, url: &'a str) -> Reading<'a, PageMarkup> {
    Box::pin(async move {
      let result = self.call(PAGE, url).await?;
      let read = &result["structuredContent"];
      let at = read["url"].as_str().ok_or_else(|| format!("the read of {url} answered no page"))?;
      let html = read["html"].as_str().ok_or_else(|| {
        let served = read["type"].as_str().filter(|kind| !kind.is_empty()).unwrap_or("no content type");

        format!("{at} answered {served}, not markup.")
      })?;

      Ok(PageMarkup {
        url: at.to_owned(),
        html: html.to_owned(),
      })
    })
  }

  fn picture<'a>(&'a self, url: &'a str) -> Reading<'a, Picture> {
    Box::pin(async move {
      let result = self.call(PICTURE, url).await?;
      let block = &result["content"][0];
      let (Some(data), Some(media_type)) = (block["data"].as_str(), block["mimeType"].as_str()) else {
        return Err(format!("the read of {url} answered no picture"));
      };
      let bytes = STANDARD
        .decode(data)
        .map_err(|why| format!("the picture at {url} does not read: {why}"))?;

      Ok(Picture {
        bytes,
        media_type: media_type.to_owned(),
      })
    })
  }

  fn preview<'a>(&'a self, url: &'a str) -> Reading<'a, Preview> {
    Box::pin(async move {
      let mut result = self.call(PREVIEW, url).await?;

      serde_json::from_value(result["structuredContent"].take())
        .map_err(|why| format!("the preview of {url} does not read: {why}"))
    })
  }
}

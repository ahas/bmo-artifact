//! Office files (`docs/artifact.md`, "Office files"): a kept word-processor, spreadsheet or presentation file shown
//! and changed in place in the office engine, a Collabora Online server this service starts beside itself. The
//! engine reads and writes the file over WOPI through this service's own routes, under a token that opens that one
//! file, and a browser reaches the engine's pages through this service, under the path the settings' office address
//! names.

pub mod access;
pub mod discovery;
pub mod editor;
pub mod engine;

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use url::Url;

use crate::settings::Settings;
use access::AccessKey;
use discovery::Discovery;

/// How long the engine's discovery is kept before it is asked again.
const DISCOVERY_KEPT: Duration = Duration::from_secs(10 * 60);
/// How long a discovery the engine did not answer is kept as empty before it is asked again.
const DISCOVERY_MISSED: Duration = Duration::from_secs(30);

/// The office engine as the service reaches it.
pub struct Office {
  /// The engine's own address, with no closing slash; empty where the settings name none.
  engine: String,
  /// The path the engine's pages stand under, both at the engine and at the public address, with no closing slash.
  root: String,
  /// The public address's origin, which the engine is framed by and talks to.
  origin: String,
  /// The address the engine reaches this service at, with no closing slash.
  callback: String,
  /// The key the engine's tokens are signed with.
  pub key: AccessKey,
  client: reqwest::Client,
  discovery: Mutex<Option<(Instant, Arc<Discovery>)>>,
}

impl std::fmt::Debug for Office {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("Office")
      .field("engine", &self.engine)
      .field("root", &self.root)
      .finish_non_exhaustive()
  }
}

/// Where a public office address puts the engine's pages: its origin and its path, with no closing slash; none
/// where it does not read as an address.
pub fn public_parts(address: &str) -> Option<(String, String)> {
  let address = Url::parse(address.trim()).ok()?;
  let origin = address.origin();

  origin
    .is_tuple()
    .then(|| (origin.ascii_serialization(), address.path().trim_end_matches('/').to_owned()))
}

impl Office {
  /// The engine the settings name.
  pub fn new(settings: &Settings) -> Self {
    let office = &settings.office;
    let (origin, root) = public_parts(&office.address).unwrap_or_default();
    let engine = if origin.is_empty() { "" } else { office.engine.trim().trim_end_matches('/') };

    Self {
      engine: engine.to_owned(),
      root,
      origin,
      callback: callback(settings),
      key: AccessKey::of(&settings.server.token),
      // The engine's answers are handed on as they come, so none is asked for encoded: its encoded files do not
      // decode whole, and the console's relay asks for none either.
      client: reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
        .build()
        .unwrap_or_default(),
      discovery: Mutex::new(None),
    }
  }

  /// Whether an engine stands: the settings name its address and the public address its pages stand under.
  pub fn stands(&self) -> bool {
    !self.engine.is_empty()
  }

  /// The public origin the engine's pages are framed by.
  pub fn origin(&self) -> &str {
    &self.origin
  }

  /// The engine's address of a path under its pages' root, with its query.
  pub fn engine_address(&self, rest: &str) -> String {
    format!("{}{}/{}", self.engine, self.root, rest.trim_start_matches('/'))
  }

  /// The WOPI address the engine reads one kept file at.
  pub fn source(&self, document: i64, attachment: i64) -> String {
    format!("{}{}", self.callback, wopi_path(document, attachment))
  }

  /// Whether a WOPI address the engine names is one of this service's.
  pub fn owns_source(&self, source: &str) -> bool {
    source
      .strip_prefix(&self.callback)
      .is_some_and(|rest| rest.starts_with("/wopi/documents/"))
  }

  /// The client the engine is asked with.
  pub fn client(&self) -> &reqwest::Client {
    &self.client
  }

  /// What the engine offers, asked again once the kept answer is old; an engine that does not answer offers
  /// nothing for a while.
  pub async fn discovery(&self) -> Arc<Discovery> {
    if !self.stands() {
      return Arc::default();
    }

    let mut kept = self.discovery.lock().await;

    if let Some((until, discovery)) = kept.as_ref()
      && Instant::now() < *until
    {
      return Arc::clone(discovery);
    }

    let (read, lasts) = match self.ask_discovery().await {
      Ok(discovery) => (discovery, DISCOVERY_KEPT),
      Err(why) => {
        eprintln!("bmo-artifact: the office engine's discovery: {why}");
        (Discovery::default(), DISCOVERY_MISSED)
      }
    };
    let read = Arc::new(read);

    *kept = Some((Instant::now() + lasts, Arc::clone(&read)));

    read
  }

  async fn ask_discovery(&self) -> Result<Discovery, String> {
    let answer = self
      .client
      .get(self.engine_address("hosting/discovery"))
      .timeout(Duration::from_secs(10))
      .send()
      .await
      .and_then(reqwest::Response::error_for_status)
      .map_err(|why| why.to_string())?;
    let text = answer.text().await.map_err(|why| why.to_string())?;

    Discovery::read(&text)
  }
}

/// The path of one kept file's WOPI route.
pub fn wopi_path(document: i64, attachment: i64) -> String {
  format!("/wopi/documents/{document}/attachments/{attachment}")
}

/// The address the engine reaches the service at: the settings' callback, else the server's own listen address,
/// an unspecified one read as the loopback one.
pub fn callback(settings: &Settings) -> String {
  let named = settings.office.callback.trim().trim_end_matches('/');

  if !named.is_empty() {
    return named.to_owned();
  }

  format!("http://{}", crate::console::loopback(settings.server.listen))
}

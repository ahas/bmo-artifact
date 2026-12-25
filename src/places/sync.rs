//! The synced place (`docs/artifact.md`, "The synced place"): a document's files in a folder on a person's
//! node which their own sync client carries to a library. A file's bytes go and come on the file transfer of
//! whatever fills `agency/machines`, under the same judgement as a run; the folders along a path, the
//! stat of a file and a removal are each one command on the same road. A location is the whole path of the
//! file on the node.

use std::sync::Arc;

use axum::body::Bytes;
use futures_util::StreamExt as _;
use serde_json::{Map, Value};
use sha2::{Digest as _, Sha256};

use super::machines::{Machines, Missed, Run, RunAsk, Shell};
use super::{Grounds, Kept, Pending, Place, PlaceKind, Reading, field, range_of, text, unknown_field};
use crate::Refusal;
use crate::accounts::Accounts;
use crate::filled::{Filled, MACHINES};
use crate::helpers::encoding::hex;
use crate::wire::{StorageField, StorageFieldShape};

/// The synced place's name, which its paths begin with.
pub const NAME: &str = "sync";

/// The mark a folder pattern names the owner's login by.
pub const LOGIN: &str = "{login}";
/// The mark a folder pattern names the document's number by, which it must name.
pub const DOCUMENT: &str = "{document}";

/// The kind of the synced place.
pub struct Sync;

// The node path judged: one whole path from a drive or the root, its parts named, none climbing out,
// holding no character a command would have to quote around. A path is written with `/` whatever the
// node's host, and a relative one would stand in one place to the node's commands and another to its
// transfers.
fn node_path(said: &str) -> Result<String, String> {
  if said.contains('\\') {
    return Err("a node path is written with / alone".to_owned());
  }

  if said.contains('\'') {
    return Err("a node path holds no apostrophe".to_owned());
  }

  let head = said.as_bytes();
  let drive = (head.len() >= 3 && head[0].is_ascii_alphabetic() && head[1] == b':' && head[2] == b'/')
    .then(|| head[0] as char);
  let (prefix, body) = match (drive, said.strip_prefix('/')) {
    (Some(letter), _) => (format!("{letter}:/"), &said[3..]),
    (None, Some(body)) => ("/".to_owned(), body),
    (None, None) => return Err("a node path is whole, from a drive or the root".to_owned()),
  };

  let parts: Vec<&str> = body.trim_matches('/').split('/').map(str::trim).collect();

  if parts.iter().any(|part| part.is_empty() || *part == "." || *part == "..") {
    return Err("a node path names each of its parts".to_owned());
  }

  Ok(format!("{prefix}{}", parts.join("/")))
}

impl PlaceKind for Sync {
  fn name(&self) -> &'static str {
    NAME
  }

  fn description(&self) -> &'static str {
    "The files are kept in a folder on a person's node which their own sync client carries to the library."
  }

  fn fields(&self) -> Vec<StorageField> {
    vec![
      field("node", StorageFieldShape::Text, true),
      field("folder", StorageFieldShape::Text, true),
    ]
  }

  fn slot(&self) -> Option<&'static str> {
    Some(MACHINES)
  }

  fn judge(&self, settings: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    unknown_field(settings, &self.fields())?;

    let node = text(settings, "node")?.ok_or("a synced place names its node")?;

    if node.contains('/') || node.contains('\\') {
      return Err("node is the node's name, holding no path".to_owned());
    }

    let pattern = text(settings, "folder")?.ok_or("a synced place names its folder")?;
    let laid = node_path(&pattern)?;

    if !laid.contains(DOCUMENT) {
      return Err(format!("folder names the document's number as {DOCUMENT}"));
    }

    let mut judged = Map::new();

    judged.insert("node".to_owned(), Value::from(node));
    judged.insert("folder".to_owned(), Value::from(laid));

    Ok(judged)
  }

  fn open(
    &self,
    settings: &Map<String, Value>,
    grounds: &Grounds,
    owner: Option<&str>,
  ) -> Result<Arc<dyn Place>, Refusal> {
    let judged = self.judge(settings).map_err(Refusal::failed)?;
    let said = |key: &str| judged.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();

    Ok(Arc::new(Synced {
      node: said("node"),
      folder: said("folder"),
      owner: owner.map(str::to_owned),
      accounts: grounds.accounts.clone(),
      filled: grounds.filled.clone(),
    }))
  }
}

/// The node's folder of one document's owner, opened to write and read as them.
pub struct Synced {
  node: String,
  folder: String,
  /// The account the commands and transfers are made for; the node must be their own.
  owner: Option<String>,
  accounts: Accounts,
  filled: Filled,
}

impl Synced {
  /// The service filling the machines' slot, under this service's key.
  async fn machines(&self) -> Result<Machines, Refusal> {
    let empty = || Refusal::upstream("nothing here reaches a machine, so a synced place cannot be used");
    let address = self.filled.first(MACHINES).await.map_err(Refusal::upstream)?.ok_or_else(empty)?;
    let key = self.filled.key().ok_or_else(empty)?;

    Machines::new(&address, key).map_err(Refusal::upstream)
  }

  fn person(&self) -> Result<&str, Refusal> {
    self
      .owner
      .as_deref()
      .ok_or_else(|| Refusal::conflict("a document with no owner has no person whose node it is"))
  }

  /// The language the node's host takes a command in.
  async fn host(&self, machines: &Machines) -> Result<Shell, Refusal> {
    machines.shell(&self.node).await.map_err(unreached)
  }

  /// One command on the node, as its person.
  async fn command(&self, machines: &Machines, shell: Shell, text: String) -> Result<Run, Refusal> {
    let asked = RunAsk {
      account: self.person()?.to_owned(),
      command: text,
      shell,
    };

    machines.run(&self.node, &asked).await.map_err(unreached)
  }

  // The command that lays a folder, and every folder above it, open on the node.
  fn making(shell: Shell, folder: &str) -> String {
    match shell {
      Shell::Powershell => {
        format!("New-Item -ItemType Directory -Force -Path '{folder}' | Out-Null")
      }
      Shell::Linux => format!("mkdir -p -- '{folder}'"),
    }
  }

  // The command that says a file's size and the moment it was written, ending otherwise.
  fn stating(shell: Shell, path: &str) -> String {
    match shell {
      Shell::Powershell => format!(
        "if (Test-Path -LiteralPath '{path}' -PathType Leaf) {{ $i = Get-Item -LiteralPath '{path}'; \
         '{{0}} {{1}}' -f $i.Length, $i.LastWriteTimeUtc.Ticks }} else {{ exit 1 }}",
      ),
      Shell::Linux => format!("stat -c '%s %Y.%9N' -- '{path}'"),
    }
  }

  // The command that lets a folder go with everything under it, whether it stood or not.
  fn removing(shell: Shell, path: &str) -> String {
    match shell {
      Shell::Powershell => {
        format!("Remove-Item -LiteralPath '{path}' -Recurse -Force -ErrorAction SilentlyContinue")
      }
      Shell::Linux => format!("rm -rf -- '{path}'"),
    }
  }
}

// The hex of the file's digest, as the hub's transfer checks it.
fn digest(bytes: &[u8]) -> String {
  hex(&Sha256::digest(bytes))
}

fn unreached(why: Missed) -> Refusal {
  Refusal::upstream(format!("the node was not reached: {why}"))
}

fn missed(why: Missed) -> Refusal {
  match why {
    Missed::Absent => Refusal::absent("the file is not in its folder"),
    why => unreached(why),
  }
}

impl Place for Synced {
  fn kind(&self) -> &'static str {
    NAME
  }

  fn folder<'a>(&'a self, document: i64, owner: Option<&'a str>) -> Pending<'a, String> {
    Box::pin(async move {
      let mut laid = self.folder.replace(DOCUMENT, &document.to_string());

      if laid.contains(LOGIN) {
        let owner = owner
          .ok_or_else(|| Refusal::conflict("a document with no owner has no login to lay its folder by"))?;
        let login = self
          .accounts
          .login_of(owner)
          .await?
          .ok_or_else(|| Refusal::upstream(format!("the account service knows no account {owner}")))?;

        laid = laid.replace(LOGIN, &login.replace('/', "_"));
      }

      Ok(laid)
    })
  }

  fn write<'a>(&'a self, at: &'a str, bytes: Vec<u8>) -> Pending<'a, ()> {
    Box::pin(async move {
      self.person()?;
      let machines = self.machines().await?;
      let shell = self.host(&machines).await?;

      if let Some((parent, _)) = at.rsplit_once('/') {
        let made = self.command(&machines, shell, Self::making(shell, parent)).await?;

        if made.exit_code != Some(0) {
          return Err(Refusal::upstream(format!(
            "the node could not open the folder: {}",
            made.stderr.trim()
          )));
        }
      }

      let checksum = digest(&bytes);

      machines
        .upload(&self.node, self.person()?, at, &checksum, bytes)
        .await
        .map_err(|why| Refusal::upstream(format!("the file was not written on the node: {why}")))
    })
  }

  fn read<'a>(&'a self, at: &'a str, range: Option<&'a str>) -> Pending<'a, Reading> {
    Box::pin(async move {
      let machines = self.machines().await?;
      let mut body = machines.download(&self.node, self.person()?, at).await.map_err(missed)?;
      let mut bytes = Vec::new();

      while let Some(part) = body.next().await {
        let part = part.map_err(|why| Refusal::upstream(format!("the file was not read: {why}")))?;

        bytes.extend_from_slice(&part);
      }

      let total = bytes.len() as u64;
      let span = range_of(range, total);
      let (from, to) = span.unwrap_or((0, total.saturating_sub(1)));
      let cut = if total == 0 { Vec::new() } else { bytes[from as usize..=to as usize].to_vec() };
      let body = futures_util::stream::once(async { Ok(Bytes::from(cut)) }).boxed();

      Ok(Reading { total, span, body })
    })
  }

  fn exists<'a>(&'a self, at: &'a str) -> Pending<'a, Option<Kept>> {
    Box::pin(async move {
      self.person()?;
      let machines = self.machines().await?;
      let shell = self.host(&machines).await?;
      let said = self.command(&machines, shell, Self::stating(shell, at)).await?;

      if said.exit_code != Some(0) {
        return Ok(None);
      }

      let fields: Vec<&str> = said.stdout.split_whitespace().collect();

      match fields.as_slice() {
        [size, moment] => Ok(Some(Kept {
          bytes: size.parse().map_err(|_| {
            Refusal::upstream(format!("the node said a file's size as {:?}", said.stdout.trim()))
          })?,
          version: (*moment).to_owned(),
        })),
        _ => Err(Refusal::upstream(format!(
          "the node did not say the file's size and moment: {:?}",
          said.stdout.trim()
        ))),
      }
    })
  }

  fn delete<'a>(&'a self, at: &'a str) -> Pending<'a, ()> {
    Box::pin(async move {
      self.person()?;
      let machines = self.machines().await?;
      let shell = self.host(&machines).await?;

      self.command(&machines, shell, Self::removing(shell, at)).await.map(|_| ())
    })
  }
}

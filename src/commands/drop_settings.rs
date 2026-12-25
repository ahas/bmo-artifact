//! `drop-settings`: tables and keys a release no longer reads, taken out of a settings file before the release
//! reads it (`docs/layout.md`, "The deploy declaration").

use std::fs;
use std::path::PathBuf;

use clap::Args;
use toml_edit::{DocumentMut, TableLike};

use crate::plumbing::verb::{Answer, Shell, Verb, VerbError};

/// What `drop-settings` is given.
#[derive(Args)]
pub struct DropSettingsArgs {
  /// The settings file.
  #[arg(long, default_value = "settings.local.toml")]
  pub file: PathBuf,
  /// The keys to take out, each a table's name or a `table.key`.
  #[arg(required = true)]
  pub keys: Vec<String>,
}

// Whether the key stood under the table and was taken out.
fn taken(table: &mut dyn TableLike, key: &str) -> bool {
  match key.split_once('.') {
    Some((head, rest)) => table
      .get_mut(head)
      .and_then(|item| item.as_table_like_mut())
      .is_some_and(|inner| taken(inner, rest)),
    None => table.remove(key).is_some(),
  }
}

/// `drop-settings`.
pub struct DropSettings;

impl Verb for DropSettings {
  const NAME: &'static str = "drop-settings";
  const ABOUT: &'static str = "Takes keys a release no longer reads out of a settings file.";

  type Args = DropSettingsArgs;

  async fn run(&self, args: DropSettingsArgs, _: &Shell) -> Result<Answer, VerbError> {
    let failed = |why: String| VerbError::Refused(format!("{}: {why}", args.file.display()));

    if !args.file.exists() {
      return Ok(Vec::new().into());
    }

    // The file a link names is the one written, so the link stands.
    let target = args.file.canonicalize().map_err(|why| failed(why.to_string()))?;
    let text = fs::read_to_string(&target).map_err(|why| failed(why.to_string()))?;
    let mut held: DocumentMut =
      text.parse().map_err(|why: toml_edit::TomlError| failed(why.to_string()))?;
    let dropped: Vec<&str> = args
      .keys
      .iter()
      .map(String::as_str)
      .filter(|key| taken(held.as_table_mut(), key))
      .collect();

    if dropped.is_empty() {
      return Ok(Vec::new().into());
    }

    // Each copy first, so both files keep the mode the settings stood in: one for the release before this one.
    let kept = target.with_extension("toml.before-drop");
    let writing = target.with_extension("writing");

    fs::copy(&target, &kept).map_err(|why| failed(why.to_string()))?;
    fs::copy(&target, &writing).map_err(|why| failed(why.to_string()))?;
    fs::write(&writing, held.to_string()).map_err(|why| failed(why.to_string()))?;
    fs::rename(&writing, &target).map_err(|why| failed(why.to_string()))?;

    Ok(vec![format!("dropped {} from {}", dropped.join(", "), args.file.display())].into())
  }
}

crate::verb!(DropSettings);

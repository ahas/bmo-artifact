//! `office-engine`: the office engine the settings name, run in its container until it is stopped
//! (`docs/artifact.md`, "Office files").

use std::time::Duration;

use clap::Args;
use tokio::process::Command;

use crate::designed;
use crate::filled::{Filled, OFFICE_FILES};
use crate::office::engine::{CONTAINER, arguments};
use crate::plumbing::verb::{Answer, Shell, Verb, VerbError};

/// How often the hosts whose files the engine opens are read again.
const WATCH: Duration = Duration::from_secs(60);

/// What `office-engine` is given.
#[derive(Args)]
pub struct OfficeEngineArgs {
  /// Prints the docker command that would run, running nothing.
  #[arg(long)]
  pub dry_run: bool,
}

/// `office-engine`.
pub struct OfficeEngine;

impl Verb for OfficeEngine {
  const NAME: &'static str = "office-engine";
  const ABOUT: &'static str =
    "Runs the office engine the settings name in its container until it is stopped.";

  type Args = OfficeEngineArgs;

  async fn run(&self, args: OfficeEngineArgs, shell: &Shell) -> Result<Answer, VerbError> {
    let office = &shell.settings.office;

    // Settings naming no engine at all run none, and end as a stop does, so the unit waits for them unstarted.
    if office.engine.trim().is_empty() && office.address.trim().is_empty() {
      return Ok(
        vec!["no office engine is set up: office.engine and office.address name none".to_owned()].into(),
      );
    }

    let key = designed::key()
      .inspect_err(|why| eprintln!("no host's files are asked for: {why}"))
      .ok();
    let filled = Filled::new(&shell.settings.accounts, key.as_deref());
    let mut hosts = filled.all(OFFICE_FILES).await.unwrap_or_else(|why| {
      eprintln!("{why}");
      Vec::new()
    });

    if args.dry_run {
      let arguments = arguments(&shell.settings, &hosts).map_err(VerbError::Refused)?;

      return Ok(vec![format!("docker {}", arguments.join(" "))].into());
    }

    let not_run = |why: std::io::Error| VerbError::Refused(format!("docker could not be run: {why}"));

    // The engine reads its hosts as it starts alone, so it is stopped, which saves what stands open, and started
    // again once they change.
    loop {
      let arguments = arguments(&shell.settings, &hosts).map_err(VerbError::Refused)?;
      let mut engine = Command::new("docker").args(&arguments).spawn().map_err(not_run)?;
      let changed = loop {
        tokio::select! {
          ended = engine.wait() => {
            let ended = ended.map_err(not_run)?;

            return match ended.success() {
              true => Ok(Vec::new().into()),
              false => Err(VerbError::Refused(format!("the office engine ended: {ended}"))),
            };
          }
          () = tokio::time::sleep(WATCH) => {
            // A list that could not be read leaves the engine as it stands.
            if let Ok(read) = filled.all(OFFICE_FILES).await
              && read != hosts
            {
              break read;
            }
          }
        }
      };

      Command::new("docker").args(["stop", CONTAINER]).status().await.map_err(not_run)?;
      engine.wait().await.map_err(not_run)?;
      hosts = changed;
    }
  }
}

crate::verb!(OfficeEngine);

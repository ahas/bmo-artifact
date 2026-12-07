//! `office-engine`: the office engine the settings name, run in its container until it is stopped
//! (`docs/artifact.md`, "Office files").

use std::os::unix::process::CommandExt;
use std::process::Command;

use clap::Args;

use crate::office::engine::arguments;
use crate::plumbing::verb::{Answer, Shell, Verb, VerbError};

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
  const ABOUT: &'static str = "Runs the office engine the settings name in its container, in place of this process, until it is stopped.";

  type Args = OfficeEngineArgs;

  async fn run(&self, args: OfficeEngineArgs, shell: &Shell) -> Result<Answer, VerbError> {
    let office = &shell.settings.office;

    // Settings naming no engine at all run none, and end as a stop does, so the unit waits for them unstarted.
    if office.engine.trim().is_empty() && office.address.trim().is_empty() {
      return Ok(
        vec!["no office engine is set up: office.engine and office.address name none".to_owned()].into(),
      );
    }

    let arguments = arguments(&shell.settings).map_err(VerbError::Refused)?;

    if args.dry_run {
      return Ok(vec![format!("docker {}", arguments.join(" "))].into());
    }

    let why = Command::new("docker").args(&arguments).exec();

    Err(VerbError::Refused(format!("docker could not be run: {why}")))
  }
}

crate::verb!(OfficeEngine);

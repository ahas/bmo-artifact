//! The changes asked of an open office file, made one by one on the service's own socket as a person's hands would
//! make them, each followed by the pace the settings give, so a window open on the file watches them land. What a
//! change does differs by the kind of file the engine says it loaded, each kind saying its own.

use std::time::Duration;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::{Value, json};

use super::live::LiveFile;
use crate::plumbing::http::Refused;
use crate::wire::{OfficeStep, OfficeStepDone};

/// The most changes one call makes.
pub const MOST_STEPS: usize = 200;
/// The most cells one call fills.
pub const MOST_CELLS: usize = 10_000;
/// The most occurrences one replacement types over.
pub const MOST_REPLACED: u32 = 500;
/// The longest name shown beside the cursor.
pub const LONGEST_NAME: usize = 100;

// The engine's key codes for the keys typed beside text.
const ENTER: (u32, u32) = (13, 1280);
const BACKSPACE: (u32, u32) = (8, 1283);
const DELETE: (u32, u32) = (46, 1286);

/// A kind of file the engine works, and how it takes each change.
pub trait Kind: Send + Sync {
  /// What it is called in a refusal.
  fn noun(&self) -> &'static str;

  /// Whether its parts are sheets of cells.
  fn holds_cells(&self) -> bool {
    false
  }

  /// Whether it has parts a cursor moves between: sheets or slides.
  fn has_parts(&self) -> bool {
    true
  }

  /// The line that puts the cursor at the file's start, where a search starts.
  fn start(&self) -> String;

  /// Whether its search replaces what it finds itself; else the replacement is typed over the found text.
  fn search_replaces(&self) -> bool {
    false
  }
}

struct Text;

impl Kind for Text {
  fn noun(&self) -> &'static str {
    "text document"
  }

  fn has_parts(&self) -> bool {
    false
  }

  fn start(&self) -> String {
    "uno .uno:GoToStartOfDoc".to_owned()
  }
}

struct Spreadsheet;

impl Kind for Spreadsheet {
  fn noun(&self) -> &'static str {
    "spreadsheet"
  }

  fn holds_cells(&self) -> bool {
    true
  }

  fn start(&self) -> String {
    go_to_cell("A1")
  }

  fn search_replaces(&self) -> bool {
    true
  }
}

struct Presentation;

impl Kind for Presentation {
  fn noun(&self) -> &'static str {
    "presentation"
  }

  fn start(&self) -> String {
    "setclientpart part=0".to_owned()
  }
}

/// The kind of file the engine's status says it loaded; none for one it names otherwise.
pub fn kind_of(status: &Value) -> Option<Box<dyn Kind>> {
  match status["type"].as_str()? {
    "text" => Some(Box::new(Text)),
    "spreadsheet" => Some(Box::new(Spreadsheet)),
    "presentation" | "drawing" => Some(Box::new(Presentation)),
    _ => None,
  }
}

/// A cell's place: its column from 1 and its row from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
  pub column: u32,
  pub row: u32,
}

impl Cell {
  /// The most columns and rows a sheet holds.
  const COLUMNS: u32 = 16_384;
  const ROWS: u32 = 1_048_576;

  /// A cell named as `B2`: one to three capital letters, then a row from 1; none for anything else.
  pub fn named(name: &str) -> Option<Self> {
    let digits = name.find(|letter: char| letter.is_ascii_digit())?;
    let (letters, row) = name.split_at(digits);

    if letters.is_empty()
      || letters.len() > 3
      || !letters.bytes().all(|letter| letter.is_ascii_uppercase())
      || !row.bytes().all(|digit| digit.is_ascii_digit())
      || row.starts_with('0')
    {
      return None;
    }

    let column = letters.bytes().fold(0, |column, letter| column * 26 + u32::from(letter - b'A') + 1);
    let row: u32 = row.parse().ok()?;

    (column <= Self::COLUMNS && row <= Self::ROWS).then_some(Self { column, row })
  }

  /// The cell `columns` to the right and `rows` down; none past the sheet's edge.
  pub fn moved(self, columns: usize, rows: usize) -> Option<Self> {
    let column = self.column.checked_add(u32::try_from(columns).ok()?)?;
    let row = self.row.checked_add(u32::try_from(rows).ok()?)?;

    (column <= Self::COLUMNS && row <= Self::ROWS).then_some(Self { column, row })
  }

  /// Its name, such as `B2`.
  pub fn name(self) -> String {
    let mut letters = Vec::new();
    let mut column = self.column;

    while column > 0 {
      let rest = (column - 1) % 26;

      letters.push(char::from(b'A' + u8::try_from(rest).unwrap_or_default()));
      column = (column - 1) / 26;
    }

    let mut name: String = letters.iter().rev().collect();

    name.push_str(&self.row.to_string());

    name
  }
}

fn bad(why: String) -> Refused {
  Refused::bad(why)
}

/// Refused where the changes asked cannot be made in any file: too many or none, a cell that is no cell, text to
/// find that is empty, a command that is not the engine's, or a name not fit to show.
pub fn checked(actor_name: &str, steps: &[OfficeStep]) -> Result<(), Refused> {
  let name = actor_name.trim();

  if name.is_empty() || name.chars().count() > LONGEST_NAME || name.chars().any(char::is_control) {
    return Err(bad(format!(
      "actorName is the name shown beside the cursor: one line of 1 to {LONGEST_NAME} letters"
    )));
  }

  if steps.is_empty() || steps.len() > MOST_STEPS {
    return Err(bad(format!("steps holds 1 to {MOST_STEPS} changes, not {}", steps.len())));
  }

  let mut cells = 0;

  for (index, step) in steps.iter().enumerate() {
    let number = index + 1;

    match step {
      OfficeStep::Cells { sheet, at, rows } => {
        let start = Cell::named(at)
          .ok_or_else(|| bad(format!("step {number}: {at:?} is no cell; name one as B2")))?;
        let longest = rows.iter().map(Vec::len).max().unwrap_or_default();

        if sheet.as_deref().is_some_and(|sheet| sheet.trim().is_empty()) {
          return Err(bad(format!(
            "step {number}: an empty sheet name; leave sheet out for the current one"
          )));
        }

        if longest == 0 {
          return Err(bad(format!("step {number}: rows holds no cell")));
        }

        if start.moved(longest - 1, rows.len() - 1).is_none() {
          return Err(bad(format!("step {number}: the cells run past the sheet's edge")));
        }

        cells += rows.iter().map(Vec::len).sum::<usize>();
      }
      OfficeStep::Replace { find, with, all } => {
        if find.is_empty() {
          return Err(bad(format!("step {number}: find is empty")));
        }

        if *all && with.contains(find.as_str()) {
          return Err(bad(format!(
            "step {number}: a replacement holding what it replaces is never done replacing all; replace one at \
             a time"
          )));
        }
      }
      OfficeStep::Part { number: part } => {
        if *part == 0 {
          return Err(bad(format!("step {number}: sheets and slides are numbered from 1")));
        }
      }
      OfficeStep::Uno { command, .. } => {
        let named = command.strip_prefix(".uno:").unwrap_or_default();

        if named.is_empty() || !named.bytes().all(|letter| letter.is_ascii_alphanumeric()) {
          return Err(bad(format!("step {number}: {command:?} is no engine command such as .uno:Bold")));
        }
      }
    }
  }

  if cells > MOST_CELLS {
    return Err(bad(format!("the steps fill {cells} cells; one call fills at most {MOST_CELLS}")));
  }

  Ok(())
}

/// The sheets or slides of the loaded file, by their names; a slide's may be empty.
fn parts(status: &Value) -> Vec<String> {
  status["parts"]
    .as_array()
    .map(|parts| parts.iter().map(|part| part["name"].as_str().unwrap_or_default().to_owned()).collect())
    .unwrap_or_default()
}

/// How many sheets or slides the loaded file has.
fn parts_count(status: &Value) -> usize {
  let named = &status["partscount"];

  named
    .as_u64()
    .or_else(|| named.as_str().and_then(|count| count.parse().ok()))
    .and_then(|count| usize::try_from(count).ok())
    .unwrap_or_else(|| parts(status).len())
}

/// Refused where a change does not fit the kind of file loaded: cells outside a spreadsheet, a part a text document
/// has none of, or a sheet or slide it does not have. Each change's sheet is answered by its number from 0.
pub fn fitted(
  kind: &dyn Kind,
  status: &Value,
  steps: &[OfficeStep],
) -> Result<Vec<Option<usize>>, Refused> {
  let names = parts(status);
  let count = parts_count(status);

  steps
    .iter()
    .enumerate()
    .map(|(index, step)| {
      let number = index + 1;

      match step {
        OfficeStep::Cells { .. } if !kind.holds_cells() => {
          Err(bad(format!("step {number}: a {} has no cells", kind.noun())))
        }
        OfficeStep::Cells {
          sheet: Some(sheet), ..
        } => names.iter().position(|name| name == sheet).map(Some).ok_or_else(|| {
          bad(format!("step {number}: the spreadsheet has no sheet {sheet:?}; it has {names:?}"))
        }),
        OfficeStep::Part { .. } if !kind.has_parts() => {
          Err(bad(format!("step {number}: a {} has no sheets or slides", kind.noun())))
        }
        OfficeStep::Part { number: part } => {
          let part = usize::try_from(*part).unwrap_or(usize::MAX);

          if part > count {
            Err(bad(format!("step {number}: the {} has {count} parts, not {part}", kind.noun())))
          } else {
            Ok(Some(part - 1))
          }
        }
        _ => Ok(None),
      }
    })
    .collect()
}

fn go_to_cell(name: &str) -> String {
  format!("uno .uno:GoToCell {}", json!({ "ToPoint": { "type": "string", "value": name } }))
}

fn search(find: &str, with: &str, command: i64) -> String {
  format!(
    "uno .uno:ExecuteSearch {}",
    json!({
      "SearchItem.SearchString": { "type": "string", "value": find },
      "SearchItem.ReplaceString": { "type": "string", "value": with },
      "SearchItem.Backward": { "type": "boolean", "value": false },
      "SearchItem.SearchStartPointX": { "type": "long", "value": 0 },
      "SearchItem.SearchStartPointY": { "type": "long", "value": 0 },
      "SearchItem.Command": { "type": "long", "value": command },
      // No transliteration: the search matches case.
      "SearchItem.TransliterateFlags": { "type": "long", "value": 0 },
    })
  )
}

/// What typing a text sends: a word at a time with the spaces after it, a line's end as the Enter key.
pub fn typed(text: &str) -> Vec<String> {
  let mut lines = Vec::new();
  let mut word = String::new();
  let flush = |word: &mut String, lines: &mut Vec<String>| {
    if !word.is_empty() {
      lines.push(format!("textinput id=0 text={}", utf8_percent_encode(word, NON_ALPHANUMERIC)));
      word.clear();
    }
  };

  for letter in text.chars() {
    match letter {
      '\r' => {}
      '\n' => {
        flush(&mut word, &mut lines);
        lines.extend(key(ENTER));
      }
      letter => {
        word.push(letter);

        if letter.is_whitespace() {
          flush(&mut word, &mut lines);
        }
      }
    }
  }

  flush(&mut word, &mut lines);

  lines
}

fn key((letter, code): (u32, u32)) -> [String; 2] {
  [
    format!("key type=input char={letter} key={code}"),
    format!("key type=up char=0 key={code}"),
  ]
}

/// The changes made one by one, each followed by the pace; a change that fails ends the run there with what it
/// has done so far.
pub struct Run<'a> {
  pub live: &'a mut LiveFile,
  pub kind: &'a dyn Kind,
  pub pace: Duration,
}

impl Run<'_> {
  async fn shown(&mut self, line: &str) -> Result<(), Refused> {
    self.live.send(line).await?;

    if !self.pace.is_zero() {
      tokio::time::sleep(self.pace).await;
    }

    Ok(())
  }

  /// Every change made in order, with how much each changed; on a failure, what was done before it and why.
  pub async fn steps(
    &mut self,
    steps: &[OfficeStep],
    sheets: &[Option<usize>],
  ) -> (Vec<OfficeStepDone>, Option<Refused>) {
    let mut done = Vec::new();

    for (step, sheet) in steps.iter().zip(sheets) {
      match self.step(step, *sheet).await {
        Ok(changed) => done.push(OfficeStepDone { changed }),
        Err(why) => return (done, Some(why)),
      }
    }

    (done, None)
  }

  async fn step(&mut self, step: &OfficeStep, part: Option<usize>) -> Result<u32, Refused> {
    match step {
      OfficeStep::Cells { at, rows, .. } => self.cells(part, at, rows).await,
      OfficeStep::Replace { find, with, all } => self.replace(find, with, *all).await,
      OfficeStep::Part { .. } => {
        self.shown(&format!("setclientpart part={}", part.unwrap_or_default())).await?;

        // Moving the cursor changes nothing in the file.
        Ok(0)
      }
      OfficeStep::Uno { command, args } => {
        let line = match args {
          Some(args) => format!("uno {command} {args}"),
          None => format!("uno {command}"),
        };

        self.shown(&line).await?;

        Ok(1)
      }
    }
  }

  async fn cells(
    &mut self,
    sheet: Option<usize>,
    at: &str,
    rows: &[Vec<Option<String>>],
  ) -> Result<u32, Refused> {
    let start = Cell::named(at).ok_or_else(|| bad(format!("{at:?} is no cell")))?;
    let mut changed = 0;

    if let Some(sheet) = sheet {
      self.shown(&format!("setclientpart part={sheet}")).await?;
    }

    for (down, row) in rows.iter().enumerate() {
      for (right, value) in row.iter().enumerate() {
        let Some(value) = value else { continue };
        let cell = start
          .moved(right, down)
          .ok_or_else(|| bad("the cells run past the sheet's edge".into()))?;

        self.live.send(&go_to_cell(&cell.name())).await?;

        if value.is_empty() {
          let [down, up] = key(DELETE);

          self.live.send(&down).await?;
          self.shown(&up).await?;
        } else {
          self
            .shown(&format!(
              "uno .uno:EnterString {}",
              json!({ "StringName": { "type": "string", "value": value } })
            ))
            .await?;
        }

        changed += 1;
      }
    }

    Ok(changed)
  }

  async fn replace(&mut self, find: &str, with: &str, all: bool) -> Result<u32, Refused> {
    let line = self.kind.start();
    let mut changed = 0;

    self.live.send(&line).await?;

    while changed < MOST_REPLACED {
      let line = if self.kind.search_replaces() { search(find, with, 2) } else { search(find, "", 0) };

      self.live.send(&line).await?;

      // Nothing is typed until the engine says it found the text, so a search that finds none types nowhere.
      let (said, _) = self.live.await_frame(&["searchresultselection:", "searchnotfound:"]).await?;

      if said == 1 {
        break;
      }

      if !self.kind.search_replaces() {
        let lines = if with.is_empty() { key(BACKSPACE).to_vec() } else { typed(with) };

        for line in lines {
          self.shown(&line).await?;
        }
      } else if !self.pace.is_zero() {
        tokio::time::sleep(self.pace).await;
      }

      changed += 1;

      if !all {
        break;
      }
    }

    Ok(changed)
  }
}

/// Whether a change done changed the file at all, so the engine is asked to save it.
pub fn changed_any(done: &[OfficeStepDone]) -> bool {
  done.iter().any(|step| step.changed > 0)
}

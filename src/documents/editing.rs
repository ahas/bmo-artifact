//! A document's words changed in place (`docs/artifact.md`, "Filing a document"): each change finds the words it
//! stands on exactly once, so a change made on words that have since moved or doubled is refused rather than
//! made in the wrong place.

use crate::Refusal;
use crate::wire::DocumentEdit;

// Where `words` stand in `text`: the one place they stand, refused where they are empty, nowhere or more than once.
fn once(text: &str, words: &str, named: &str) -> Result<usize, Refusal> {
  if words.is_empty() {
    return Err(Refusal::bad(format!("{named} is empty: give words that stand in the document")));
  }

  let mut places = text.match_indices(words).map(|(at, _)| at);

  match (places.next(), places.next()) {
    (Some(at), None) => Ok(at),
    (None, _) => Err(Refusal::conflict(format!(
      "{named} stands nowhere in the document: read it again and give words it holds now"
    ))),
    (Some(_), Some(_)) => Err(Refusal::conflict(format!(
      "{named} stands more than once in the document: give more of the words around it, so it stands once"
    ))),
  }
}

impl DocumentEdit {
  /// `text` with this change made in it.
  pub fn applied_to(&self, text: &str) -> Result<String, Refusal> {
    match self {
      Self::Replace { find, with } => {
        let at = once(text, find, "find")?;

        Ok(format!("{}{with}{}", &text[..at], &text[at + find.len()..]))
      }
      Self::InsertBefore { anchor, text: put } => {
        let at = once(text, anchor, "anchor")?;

        Ok(format!("{}{put}{}", &text[..at], &text[at..]))
      }
      Self::InsertAfter { anchor, text: put } => {
        let at = once(text, anchor, "anchor")? + anchor.len();

        Ok(format!("{}{put}{}", &text[..at], &text[at..]))
      }
      Self::Append { text: put } => Ok(format!("{text}{put}")),
    }
  }
}

/// `text` with every change made in it in order, each on what the one before left; the first refused change
/// refuses them all, named by its place in the list.
pub fn applied(text: &str, edits: &[DocumentEdit]) -> Result<String, Refusal> {
  if edits.is_empty() {
    return Err(Refusal::bad("edits is empty: give at least one change"));
  }

  edits.iter().enumerate().try_fold(text.to_owned(), |text, (index, edit)| {
    edit
      .applied_to(&text)
      .map_err(|refusal| Refusal::new(refusal.status, format!("edit {}: {}", index + 1, refusal.detail)))
  })
}

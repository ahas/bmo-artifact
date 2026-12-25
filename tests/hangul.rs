//! No Hangul in any text file of the repository: code, tests, settings and documents are English. The two
//! language packs, the folder the console bundle's build reads its words from and `lang/attached/`, whose
//! sentences the service states in its attachment, hold the words a person reads in each language; besides
//! them, only the root's READMEs hold another language: the translations, and the language line every README
//! opens with.

use crate::support;

use std::fs;
use std::path::Path;

use support::{ROOT, files_under, shown};

/// The folders of the words a person reads (`docs/layout.md`, "Root").
fn language_packs() -> [std::path::PathBuf; 2] {
  ["client/i18n", "lang/attached"].map(|pack| Path::new(ROOT).join(pack))
}

/// Whether a character is Hangul: a syllable, a jamo or a compatibility jamo.
fn is_hangul(c: char) -> bool {
  matches!(c, '\u{AC00}'..='\u{D7A3}' | '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{A960}'..='\u{A97F}' | '\u{D7B0}'..='\u{D7FF}')
}

/// Whether a file is one of the root's READMEs: `README.md` or a translation such as `README.ko.md`.
fn is_root_readme(path: &Path) -> bool {
  let at_root = path.parent() == Some(Path::new(ROOT));
  let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
  at_root && name.starts_with("README.") && name.ends_with(".md")
}

#[test]
fn no_text_file_holds_hangul() {
  let mut found = Vec::new();
  let packs = language_packs();

  for path in files_under(Path::new(ROOT))
    .into_iter()
    .filter(|path| !packs.iter().any(|pack| path.starts_with(pack)) && !is_root_readme(path))
  {
    // A file that is not UTF-8 is not text.
    let Ok(text) = fs::read_to_string(&path) else { continue };

    for (at, line) in text.lines().enumerate() {
      if line.chars().any(is_hangul) {
        found.push(format!("{} line {}", shown(&path), at + 1));
      }
    }
  }

  assert!(found.is_empty(), "these lines hold Hangul: {found:?}");
}

#[test]
fn hangul_is_told_from_other_scripts() {
  assert!(is_hangul('\u{D55C}'));
  assert!(is_hangul('\u{3131}'));
  assert!(!is_hangul('a'));
  assert!(!is_hangul('\u{65E5}'));
}

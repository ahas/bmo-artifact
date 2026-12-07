//! The engine's discovery: the actions it offers for each extension, read from the WOPI discovery XML it
//! answers, and the office files among them.

use std::collections::BTreeMap;

use crate::wire::OfficeFormats;

/// The extensions of the office files the service opens in the engine: the word processor's, the
/// spreadsheet's and the presentation's, in their Office Open XML, OpenDocument and older binary forms.
pub const OFFICE_EXTENSIONS: [&str; 24] = [
  "doc", "docm", "docx", "dot", "dotx", "odt", "ott", "rtf", "ods", "ots", "xls", "xlsm", "xlsx", "xlt",
  "xltx", "odp", "otp", "pot", "potx", "pps", "ppsx", "ppt", "pptm", "pptx",
];

/// The pages the engine offers for one extension: where it is changed, where it is shown alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Actions {
  pub edit: Option<String>,
  pub view: Option<String>,
}

impl Actions {
  /// The page a reader opens the file at: the editing one where it is offered, since the engine shows a file
  /// alone on it to a reader who may not change it, else the one showing it.
  pub fn page(&self) -> Option<&str> {
    self.edit.as_deref().or(self.view.as_deref())
  }
}

/// What the engine offers for the office files, by extension in lower case.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Discovery {
  by_extension: BTreeMap<String, Actions>,
}

impl Discovery {
  /// The discovery XML read; the actions for an extension that is no office file's are left out.
  pub fn read(xml: &str) -> Result<Self, String> {
    let document =
      roxmltree::Document::parse(xml).map_err(|why| format!("the discovery does not read: {why}"))?;
    let mut by_extension: BTreeMap<String, Actions> = BTreeMap::new();

    for action in document.descendants().filter(|node| node.has_tag_name("action")) {
      let (Some(name), Some(extension), Some(page)) =
        (action.attribute("name"), action.attribute("ext"), action.attribute("urlsrc"))
      else {
        continue;
      };
      let extension = extension.to_ascii_lowercase();

      if !OFFICE_EXTENSIONS.contains(&extension.as_str()) {
        continue;
      }

      let actions = by_extension.entry(extension).or_default();

      match name {
        "edit" => actions.edit = Some(page.to_owned()),
        "view" => actions.view = Some(page.to_owned()),
        _ => {}
      }
    }

    by_extension.retain(|_, actions| actions.page().is_some());

    Ok(Self { by_extension })
  }

  /// The pages offered for a file named `name`, by its extension.
  pub fn actions(&self, name: &str) -> Option<&Actions> {
    let (_, extension) = name.rsplit_once('.')?;

    self.by_extension.get(&extension.to_ascii_lowercase())
  }

  /// The extensions offered, as the screens are told them.
  pub fn formats(&self) -> OfficeFormats {
    let mut formats = OfficeFormats::default();

    for (extension, actions) in &self.by_extension {
      if actions.edit.is_some() {
        formats.edit.push(extension.clone());
      } else {
        formats.view.push(extension.clone());
      }
    }

    formats
  }
}

//! A kept file worked in the office engine as one more window on it: a socket of the service's own joins the file
//! the way a browser's does, so whoever has it open sees each change land, with the cursor it is made at named for
//! whoever makes it, and the engine saves the file back through the WOPI routes as it does a person's.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message;

use super::editor::EngineSocket;
use super::{NextSave, Office};
use crate::Refusal;
use crate::plumbing::http::Refused;

/// How long the engine is waited on for the answer to one thing asked of it.
const ANSWER_WAIT: Duration = Duration::from_secs(30);

/// One file open in the engine on the service's own socket.
pub struct LiveFile {
  socket: EngineSocket,
  /// The engine's account of the file as it loaded it: its kind and its parts.
  pub status: Value,
}

fn failed(why: impl std::fmt::Display) -> Refused {
  Refusal::upstream(format!("the office engine: {why}")).into()
}

/// What a frame of the engine's says, where it starts with one of `prefixes`: which one, and the frame's text.
fn said(frame: &Message, prefixes: &[&str]) -> Option<(usize, String)> {
  let bytes: &[u8] = match frame {
    Message::Text(text) => text.as_bytes(),
    Message::Binary(bytes) => bytes,
    _ => return None,
  };
  let index = prefixes.iter().position(|prefix| bytes.starts_with(prefix.as_bytes()))?;

  Some((index, String::from_utf8_lossy(bytes).into_owned()))
}

/// The JSON value a frame carries past its prefix.
pub fn carried(frame: &str) -> Option<Value> {
  let (_, rest) = frame.split_once(':')?;

  serde_json::Deserializer::from_str(rest.trim_start()).into_iter::<Value>().next()?.ok()
}

impl LiveFile {
  /// The file the WOPI address `source` names opened in the engine under `token`, once the engine has loaded it.
  pub async fn open(office: &Office, source: &str, token: &str) -> Result<Self, Refused> {
    let with_token = format!("{source}?access_token={}", utf8_percent_encode(token, NON_ALPHANUMERIC));
    let with_token = utf8_percent_encode(&with_token, NON_ALPHANUMERIC).to_string();
    let address = office.socket_address(&format!(
      "cool/{with_token}/ws?WOPISrc={}",
      utf8_percent_encode(source, NON_ALPHANUMERIC)
    ));
    let (socket, _) = tokio_tungstenite::connect_async(address).await.map_err(failed)?;
    let mut live = Self {
      socket,
      status: Value::Null,
    };

    live.send("coolclient 0.1").await?;
    live.send(&format!("load url={with_token} lang=en-US")).await?;

    loop {
      let (said, frame) = live.await_frame(&["status:", "error:"]).await?;

      if said == 0 {
        live.status = carried(&frame).ok_or_else(|| failed("its status of the file does not read"))?;

        return Ok(live);
      }

      if frame.contains("cmd=load") || frame.contains("cmd=storage") {
        return Err(failed(format!("the file does not load: {}", frame.trim())));
      }
    }
  }

  /// One line sent to the engine.
  pub async fn send(&mut self, line: &str) -> Result<(), Refused> {
    self.socket.send(Message::text(line)).await.map_err(failed)
  }

  /// The next frame starting with one of `prefixes`, as which one and its text; every other frame is passed by.
  pub async fn await_frame(&mut self, prefixes: &[&str]) -> Result<(usize, String), Refused> {
    let waited = tokio::time::timeout(ANSWER_WAIT, async {
      while let Some(frame) = self.socket.next().await {
        let frame = frame.map_err(failed)?;

        if let Message::Close(_) = frame {
          break;
        }

        if let Some(said) = said(&frame, prefixes) {
          return Ok(said);
        }
      }

      Err(failed("it closed the file's socket"))
    })
    .await;

    waited.unwrap_or_else(|_| Err(failed(format!("it did not answer {} in time", prefixes.join(" or ")))))
  }

  /// The file saved back through its WOPI route, once the save `landing` watches for has been kept there: the engine
  /// says it saved before it hands the file back.
  pub async fn save(&mut self, landing: NextSave) -> Result<(), Refused> {
    self.send("save dontTerminateEdit=1 dontSaveIfUnmodified=1").await?;

    loop {
      let (said, frame) = self.await_frame(&["unocommandresult:", "error:"]).await?;

      if said == 1 {
        if frame.contains("cmd=storage") || frame.contains("cmd=save") {
          return Err(failed(format!("the file was not saved: {}", frame.trim())));
        }

        continue;
      }

      let Some(result) = carried(&frame) else { continue };

      if result["commandName"] != ".uno:Save" {
        continue;
      }

      if result["success"] != true {
        return Err(failed("the file was not saved"));
      }

      // A file the engine finds unchanged, saved by another window meanwhile, is handed back by none.
      if result["wasModified"] == false {
        return Ok(());
      }

      return match tokio::time::timeout(ANSWER_WAIT, landing.kept()).await {
        Ok(Some(true)) => Ok(()),
        Ok(Some(false)) => Err(failed("the file it saved was refused, as one written since it was read")),
        Ok(None) | Err(_) => Err(failed("it did not hand the saved file back in time")),
      };
    }
  }

  /// The socket closed, leaving the file to whoever else has it open.
  pub async fn close(mut self) {
    let _ = self.socket.close(None).await;
  }
}

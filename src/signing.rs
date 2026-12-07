//! A token the service hands out and reads back itself: what it opens, then a signature over it, written in
//! URL-safe base64. Nothing of a token is kept; the key is drawn from the service's token, so a token outlives a
//! restart, and each use draws its own key under its own purpose.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

// How many bytes of the signature a token carries.
const SIGNATURE_BYTES: usize = 16;

/// The key one kind of token is signed with.
#[derive(Clone)]
pub struct SigningKey([u8; 32]);

impl std::fmt::Debug for SigningKey {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str("SigningKey")
  }
}

impl SigningKey {
  /// The key for tokens of `purpose` on a service whose token is `token`: drawn from that token where the
  /// settings name one, else drawn as the process starts.
  pub fn of(token: &str, purpose: &[u8]) -> Self {
    if token.is_empty() {
      Self(rand::random())
    } else {
      Self(Sha256::new().chain_update(purpose).chain_update(token.as_bytes()).finalize().into())
    }
  }

  fn mac(&self) -> Hmac<Sha256> {
    Hmac::<Sha256>::new_from_slice(&self.0).expect("a key of any length")
  }

  /// The token carrying `opened`.
  pub fn seal(&self, opened: &[u8]) -> String {
    let mut mac = self.mac();

    mac.update(opened);

    let signature = mac.finalize().into_bytes();
    let mut token = opened.to_vec();

    token.extend_from_slice(&signature[..SIGNATURE_BYTES]);

    URL_SAFE_NO_PAD.encode(token)
  }

  /// What a token carries, none where it does not read or its signature does not hold.
  pub fn open(&self, token: &str) -> Option<Vec<u8>> {
    let mut bytes = URL_SAFE_NO_PAD.decode(token).ok()?;
    let split = bytes.len().checked_sub(SIGNATURE_BYTES)?;
    let signature = bytes.split_off(split);
    let mut mac = self.mac();

    mac.update(&bytes);
    mac.verify_truncated_left(&signature).ok()?;

    Some(bytes)
  }
}

//! The columns a record names a room in, as a number or as text.

use sea_orm::ConnectionTrait;

use crate::{Refusal, one};

const HOLDS: [(&str, &str); 4] = [
  ("searches", "chat_id"),
  ("searches", "scope"),
  ("imports", "scope"),
  ("events", "scope"),
];

/// How many rows name the room, each column counted on its own.
pub async fn held<C: ConnectionTrait>(db: &C, room: i64) -> Result<i64, Refusal> {
  let mut rows = 0;

  for (table, column) in HOLDS {
    let sql = format!(r#"SELECT COUNT(*) FROM "{table}" WHERE CAST("{column}" AS TEXT) = $1"#);
    let row = one(db, &sql, vec![room.to_string().into()]).await?;

    rows += row.map(|row| row.try_get_by_index::<i64>(0)).transpose()?.unwrap_or(0);
  }

  Ok(rows)
}

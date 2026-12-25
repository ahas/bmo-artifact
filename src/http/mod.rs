//! The routes this service serves, each registered beside its own answer and its own OpenAPI operation
//! (`docs/api.md`), and the way a kept file goes out on the wire.

pub mod attachments;
pub mod document_events;
pub mod document_kinds;
pub mod documents;
pub mod drawn_copies;
pub mod events;
pub mod files;
pub mod ground;
pub mod health;
pub mod hosted_page;
pub mod imports;
pub mod label_values;
pub mod members;
pub mod office;
pub mod publications;
pub mod readers;
pub mod readings;
pub mod reads;
pub mod references;
pub mod removal;
pub mod room_holdings;
pub mod scopes;
pub mod share_head;
pub mod share_reads;
pub mod shares;
pub mod source;
pub mod storage;
pub mod units;

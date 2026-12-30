//! The conversation loop.
//!
//! A [`Mind`] hears people and answers. It works out what a remark is about
//! and what it asks, lets the weights between words propose replies, reads
//! its own drafts, and says the one whose feeling best suits what was felt. Everything it hears or reads changes the weights of words
//! and is then gone; no sentence is kept.

mod audit;
mod disposition;
#[cfg(feature = "experimental-deliberation")]
pub mod experiences;
mod history;
pub use history::Backdrop;
mod inquiry;
pub use inquiry::Inquiry;
mod mind;
mod ratings;
mod reader;
mod saved;
pub mod training;
mod usage;
mod version;

pub use audit::{mask, ArchivePage, ArchiveRow, Audit, KEPT};
#[cfg(feature = "experimental-presence")]
pub use clanker_memory::DreamBank;
pub use clanker_memory::Marked;
pub use disposition::Disposition;
#[cfg(feature = "experimental-presence")]
pub use mind::{acts, Forecast, Presence};
pub use mind::{Composed, Lesson, Mind, Reply, Side};
pub use ratings::{Exchange, Rating, Ratings};
pub use reader::{read_all, EngineProcess, Reader};
pub use usage::{since_start, Meter, Tally, Usage};
pub use version::Version;

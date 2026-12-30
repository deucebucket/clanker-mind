//! Memory made of words.
//!
//! What is held is words, their weights, how they felt (VADUGWI), their
//! classes, and weighted ties between them. No sentence is ever kept: a
//! text changes the weights and is gone.
//!
//! Remembering is following ties. A word brings up the words it has kept
//! company with ("wood" brings up "shop" and "statue" if they were ever met
//! together), and which of them come first depends on how the listener
//! feels and what would move them toward their baseline. Speaking is
//! putting words in an order the mind has met before, favouring the words
//! that have tended to answer what was said.

mod boundary;
pub use boundary::{boundary, Boundary};
mod claims;
mod classes;
mod codec;
mod company;
mod deeds;
mod manner;
mod passages;
mod shape;
mod store;
mod tagger;
mod tone;
mod voice;
mod web;

pub use claims::{Ask, Owner};
pub use company::Subject;
pub use passages::passages;
pub use store::{
    Cue, Entry, Filled, IdleCycle, IdleOutput, Link, MemoryStore, OpenError, Origin, Recalled,
    Reflection, WebEdge, WebView,
};
pub use tagger::{tag, Kinds, Parsed, Part, Phrase, Tagged};
pub use voice::{Fluency, Marked};

#[cfg(feature = "experimental-deliberation")]
pub use passages::segments;
#[cfg(feature = "experimental-presence")]
pub use store::{
    AffectFrame, AttributeSchool, Attributes, Disagreement, DreamBank, Inquiry, Local, OwnershipGuard,
    PastForms, PredicateSchool, ReportGuard, RoleReceipt, StateReport, Suspension,
};

#[cfg(feature = "experimental-presence")]
pub use voice::SlotEvidence;

/// What the conversation has left undecided in the frozen question trial.
#[cfg(feature = "experimental-presence")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestionRole {
    /// The speaker has not said what this activity needs.
    Requirement,
    /// Missing or contradictory evidence about a supply.
    Inventory,
    /// A specific object was offered as part of a noun phrase.
    Container,
}

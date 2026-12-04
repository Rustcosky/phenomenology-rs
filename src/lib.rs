//! # *The Phenomenology of Spirit* in Rust
//!
//! A complete, type-checked, executable rewriting of G. W. F. Hegel's
//! *The Phenomenology of Spirit* (translated from the Peter Fuss & John Dobbins
//! 2019 edition, spanning all **1,296 paragraphs** and Meiner German pages
//! `[M3–M531]`).
//!
//! ## Architecture
//! - [`dialectic`]: Core Hegelian ontology (`AnSich`, `FuerSich`, `FuerAnderes`,
//!   `AnUndFuerSich`, `Moment`), dialectical traits (`ShapeOfConsciousness`,
//!   `Sublate`, `DeterminateNegation`, `SpeculativeProposition`, `Syllogism`),
//!   phenomenological observer trace (`PhenomenologicalTrace`), and typestate
//!   handoff tokens.
//! - [`preface`] through [`ch8_absolute_knowing`]: Ten dedicated chapter crates
//!   modeling every shape of consciousness, immanent contradiction, inversion,
//!   historical paradigm, and sublation across the entire book.
//! - [`journey`]: End-to-end typestate pipeline executing the unbroken progression
//!   from the Preface to Absolute Knowing and closing the circle back to Science.

pub mod journey;

pub use ch1_sense_certainty;
pub use ch2_perception;
pub use ch3_force_and_understanding;
pub use ch4_self_consciousness;
pub use ch5_reason;
pub use ch6_spirit;
pub use ch7_religion;
pub use ch8_absolute_knowing;
pub use dialectic;
pub use introduction;
pub use preface;

pub use journey::{
    BookAuditReport, PhenomenologyRun, all_manifests, audit_entire_book, execute_phenomenology,
};

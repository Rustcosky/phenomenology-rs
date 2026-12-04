//! Chapter V: Reason — Its Certainty and Its Truth (`V.1–331`, `[M158–M288]`).
//!
//! - [`observational`]: Chapter V Introduction & V.A Observational Reason (`V.1–185`)
//! - [`active`]: V.B The Self-Actualization of Rational Self-Consciousness (`V.186–258`)
//! - [`individuality`]: V.C Individuality Real in and for Itself (`V.259–331`)

pub mod active;
pub mod individuality;
pub mod observational;

use dialectic::{
    BookPart, ChapterManifest, EthicalSubstance, PhenomenologicalTrace, RationalCertainty,
};

/// Executes the complete dialectical movement of Chapter V: Reason,
/// transforming [`RationalCertainty`] into [`EthicalSubstance`].
pub fn run(input: RationalCertainty, trace: &mut PhenomenologicalTrace) -> EthicalSubstance {
    let obs = observational::run(input, trace);
    let act = active::run(obs, trace);
    individuality::run(act, trace)
}

/// Returns the complete paragraph-coverage manifest for Chapter V (`V.1–331`).
pub fn manifest() -> ChapterManifest {
    let mut sections = observational::sections();
    sections.extend(active::sections());
    sections.extend(individuality::sections());
    ChapterManifest {
        part: BookPart::Ch5Reason,
        crate_name: "ch5_reason",
        sections,
    }
}

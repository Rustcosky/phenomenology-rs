//! Chapter VI: Spirit (`VI.1–396`, `[M289–M443]`).
//!
//! - [`ethical`]: Chapter VI Introduction & VI.A Pristine Spirit: The Ethical Way of Life (`VI.1–77`)
//! - [`culture`]: VI.B Self-Estranged Spirit: Culture, Enlightenment, Total Freedom & Terror (`VI.78–269`)
//! - [`morality`]: VI.C Spirit Certain of Itself: Morality, Misrepresentation, Conscience & Forgiveness (`VI.270–396`)

pub mod culture;
pub mod ethical;
pub mod morality;

use dialectic::{
    BookPart, ChapterManifest, EthicalSubstance, PhenomenologicalTrace, ReconciledSpirit,
};

/// Executes the complete dialectical movement of Chapter VI: Spirit,
/// transforming [`EthicalSubstance`] into [`ReconciledSpirit`].
pub fn run(input: EthicalSubstance, trace: &mut PhenomenologicalTrace) -> ReconciledSpirit {
    let legal = ethical::run(input, trace);
    let freedom = culture::run(legal, trace);
    morality::run(freedom, trace)
}

/// Returns the complete paragraph-coverage manifest for Chapter VI (`VI.1–396`).
pub fn manifest() -> ChapterManifest {
    let mut sections = ethical::sections();
    sections.extend(culture::sections());
    sections.extend(morality::sections());
    ChapterManifest {
        part: BookPart::Ch6Spirit,
        crate_name: "ch6_spirit",
        sections,
    }
}

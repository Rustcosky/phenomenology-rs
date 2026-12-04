//! Chapter VII: Religion (`VII.1–190`, `[M444–M516]`).
//!
//! - [`natural_and_art`]: Chapter VII Introduction, VII.A Natural Religion & VII.B Art-Religion (`VII.1–119`)
//! - [`mod@manifest`]: VII.C Manifest Religion (`VII.120–190`)

pub mod manifest;
pub mod natural_and_art;

use dialectic::{
    BookPart, ChapterManifest, ManifestSpiritInRepresentation, PhenomenologicalTrace,
    ReconciledSpirit,
};

/// Executes the complete dialectical movement of Chapter VII: Religion,
/// transforming [`ReconciledSpirit`] into [`ManifestSpiritInRepresentation`].
pub fn run(
    input: ReconciledSpirit,
    trace: &mut PhenomenologicalTrace,
) -> ManifestSpiritInRepresentation {
    let art = natural_and_art::run(input, trace);
    manifest::run(art, trace)
}

/// Returns the complete paragraph-coverage manifest for Chapter VII (`VII.1–190`).
pub fn manifest() -> ChapterManifest {
    let mut sections = natural_and_art::sections();
    sections.extend(manifest::sections());
    ChapterManifest {
        part: BookPart::Ch7Religion,
        crate_name: "ch7_religion",
        sections,
    }
}

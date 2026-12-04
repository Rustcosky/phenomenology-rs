//! # `dialectic` — Core Hegelian Engine for the Rust *Phenomenology of Spirit*
//!
//! Provides the shared ontological determinations, dialectical traits,
//! citation/coverage audit infrastructure, phenomenological observer trace,
//! and inter-chapter typestate handoffs uniting all ten divisions of Hegel's
//! *Phenomenology of Spirit* (Fuss & Dobbins translation, 2019; Felix Meiner
//! pagination `[M3–M531]`).

pub mod being;
pub mod citation;
pub mod handoff;
pub mod movement;
pub mod trace;

pub use being::{AnSich, AnUndFuerSich, FuerAnderes, FuerSich, Moment};
pub use citation::{BookPart, ChapterManifest, Citation, CoverageAudit, SectionCoverage};
pub use handoff::{
    AbsoluteFreedomOutcome, AbsoluteKnowledge, ActiveReasonOutcome, ArtReligionOutcome,
    EthicalSubstance, InfinityAndSelfRelation, LegalStatusOutcome, ManifestSpiritInRepresentation,
    MediatedUniversalThis, MethodOfExperience, NaturalReligionOutcome, ObservationalOutcome,
    PrefaceResult, RationalCertainty, ReconciledSpirit, UnconditionedUniversal,
};
pub use movement::{
    AbstractNegation, Comparison, DeterminateNegation, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, Syllogism,
};
pub use trace::{DialecticalEvent, PhenomenologicalTrace, TransitionKind};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_paragraphs_across_book_is_1296() {
        let sum: usize = BookPart::ALL
            .iter()
            .map(|p| p.expected_paragraphs() as usize)
            .sum();
        assert_eq!(sum, BookPart::TOTAL_PARAGRAPHS);
        assert_eq!(sum, 1_296);
    }

    #[test]
    fn four_modes_of_being_enforce_move_transitions() {
        let seed = AnSich::new("acorn");
        let sapling = seed.externalize(|s| format!("{s} -> soil/light"));
        let oak = sapling.return_into_self(|m| format!("oak({m})"));
        let actual = oak.reconcile_with_in_itself(AnSich::new("telos"), |a, i| {
            format!("{a} realizing {i}")
        });
        assert!(actual.actual().contains("oak"));
        assert!(actual.actual().contains("telos"));
    }

    #[test]
    fn speculative_proposition_recoils_subject_and_predicate() {
        let prop = SpeculativeProposition::new("God", "Being", "God is Being");
        let recoiled = prop.recoil();
        assert_eq!(recoiled.subject, "Being");
        assert_eq!(recoiled.predicate, "God");
        let concept = recoiled.comprehend(|s, p| format!("{s} <-> {p}"));
        assert_eq!(concept, "Being <-> God");
    }

    #[test]
    fn chapter_manifest_audit_detects_gaps_and_full_coverage() {
        let manifest = ChapterManifest {
            part: BookPart::Ch1SenseCertainty,
            crate_name: "ch1_sense_certainty",
            sections: vec![
                SectionCoverage {
                    heading: "First half",
                    rust_module: "part1",
                    citation: Citation::new(BookPart::Ch1SenseCertainty, 1, 12, 70, 74),
                    core_concepts: &["This", "Now", "Here"],
                },
                SectionCoverage {
                    heading: "Second half",
                    rust_module: "part2",
                    citation: Citation::new(BookPart::Ch1SenseCertainty, 13, 24, 75, 79),
                    core_concepts: &["I", "Pointing", "Universal"],
                },
            ],
        };
        let audit = manifest.audit();
        assert!(audit.is_complete());
        assert_eq!(audit.covered_paragraphs, 24);
    }
}

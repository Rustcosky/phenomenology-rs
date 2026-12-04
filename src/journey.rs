//! End-to-end typestate execution of Hegel's *Phenomenology of Spirit* and
//! whole-book paragraph-coverage auditing.
//!
//! Because every chapter's `run` function consumes the preceding chapter's
//! handoff token **by move**, Rust's borrow checker and type system statically
//! enforce the irreversible dialectical sequence from the Preface through
//! Absolute Knowing.

use dialectic::{
    AbsoluteKnowledge, BookPart, ChapterManifest, CoverageAudit, EthicalSubstance,
    InfinityAndSelfRelation, ManifestSpiritInRepresentation, MediatedUniversalThis,
    MethodOfExperience, PhenomenologicalTrace, PrefaceResult, RationalCertainty, ReconciledSpirit,
    UnconditionedUniversal,
};

/// Result of executing the entire *Phenomenology of Spirit* end-to-end.
#[derive(Debug, Clone)]
pub struct PhenomenologyRun {
    /// Final culmination of Chapter VIII: Absolute Knowing (`VIII.¶1–44`, `[M517–M531]`).
    pub absolute: AbsoluteKnowledge,
    /// Full chronological record of dialectical movements observed *für uns*.
    pub trace: PhenomenologicalTrace,
}

impl PhenomenologyRun {
    /// Closes the Hegelian circle (Preface `P.¶24–27`, Chapter VIII `VIII.¶40–44`),
    /// consuming [`AbsoluteKnowledge`] to vindicate the scientific standpoint
    /// anticipated at the outset of the Preface.
    pub fn close_the_circle(self) -> (PrefaceResult, PhenomenologicalTrace) {
        (self.absolute.close_the_circle(), self.trace)
    }
}

/// Executes the complete, unbroken typestate dialectic from the **Preface**
/// through **Chapter VIII: Absolute Knowing**.
pub fn execute_phenomenology() -> PhenomenologyRun {
    let mut trace = PhenomenologicalTrace::new();

    let preface_out: PrefaceResult = preface::run(&mut trace);
    let intro_out: MethodOfExperience = introduction::run(preface_out, &mut trace);
    let ch1_out: MediatedUniversalThis = ch1_sense_certainty::run(intro_out, &mut trace);
    let ch2_out: UnconditionedUniversal = ch2_perception::run(ch1_out, &mut trace);
    let ch3_out: InfinityAndSelfRelation = ch3_force_and_understanding::run(ch2_out, &mut trace);
    let ch4_out: RationalCertainty = ch4_self_consciousness::run(ch3_out, &mut trace);
    let ch5_out: EthicalSubstance = ch5_reason::run(ch4_out, &mut trace);
    let ch6_out: ReconciledSpirit = ch6_spirit::run(ch5_out, &mut trace);
    let ch7_out: ManifestSpiritInRepresentation = ch7_religion::run(ch6_out, &mut trace);
    let absolute: AbsoluteKnowledge = ch8_absolute_knowing::run(ch7_out, &mut trace);

    PhenomenologyRun { absolute, trace }
}

/// Returns the [`ChapterManifest`] of all ten divisions in canonical book order.
pub fn all_manifests() -> Vec<ChapterManifest> {
    vec![
        preface::manifest(),
        introduction::manifest(),
        ch1_sense_certainty::manifest(),
        ch2_perception::manifest(),
        ch3_force_and_understanding::manifest(),
        ch4_self_consciousness::manifest(),
        ch5_reason::manifest(),
        ch6_spirit::manifest(),
        ch7_religion::manifest(),
        ch8_absolute_knowing::manifest(),
    ]
}

/// Whole-book coverage audit report aggregating all ten [`ChapterManifest`]s.
#[derive(Debug, Clone)]
pub struct BookAuditReport {
    pub chapter_audits: Vec<(ChapterManifest, CoverageAudit)>,
    pub total_expected_paragraphs: usize,
    pub total_covered_paragraphs: usize,
    pub total_sections: usize,
}

impl BookAuditReport {
    /// Returns `true` iff every chapter covers 100% of its paragraphs with zero
    /// gaps and zero out-of-range claims, totaling all 1,296 Fuss & Dobbins paragraphs.
    pub fn is_complete(&self) -> bool {
        self.total_expected_paragraphs == BookPart::TOTAL_PARAGRAPHS
            && self.total_covered_paragraphs == BookPart::TOTAL_PARAGRAPHS
            && self.chapter_audits.len() == BookPart::ALL.len()
            && self.chapter_audits.iter().all(|(_, a)| a.is_complete())
    }
}

/// Audits all ten chapter manifests against the exact Fuss & Dobbins (2019)
/// paragraph inventory (`1,296` total paragraphs across `[M3–M531]`).
pub fn audit_entire_book() -> BookAuditReport {
    let manifests = all_manifests();
    let mut chapter_audits = Vec::with_capacity(manifests.len());
    let mut total_expected = 0usize;
    let mut total_covered = 0usize;
    let mut total_sections = 0usize;

    for manifest in manifests {
        let audit = manifest.audit();
        total_expected += audit.expected_paragraphs as usize;
        total_covered += audit.covered_paragraphs;
        total_sections += manifest.sections.len();
        chapter_audits.push((manifest, audit));
    }

    BookAuditReport {
        chapter_audits,
        total_expected_paragraphs: total_expected,
        total_covered_paragraphs: total_covered,
        total_sections,
    }
}

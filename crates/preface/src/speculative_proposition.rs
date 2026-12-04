//! # Ratiocinative vs. Conceptual Thinking and the Speculative Proposition (*Spekulativer Satz*)
//!
//! Covers **Preface ¶80–92 `[M43–M49]`**:
//! - The **strenuous work of conceptualization** (*Anstrengung des Begriffs*): attentiveness
//!   to pure self-moving concepts (`AnSich`, `FuerSich`, self-identity — higher even than
//!   "souls") and **restraint** (*Zurückhaltung*) from arbitrary interference (`P.80`, `[M43–M44]`).
//! - Two non-conceptual habits of thought (`P.80–82`):
//!   1. **Concrete / representational thinking** (*stoffartiges Denken*): submerged in
//!      contingent sensuous stuff.
//!   2. **Ratiocinative / argumentational thinking** (*räsonnierendes Denken*):
//!      - *Negative aspect* (`P.81`): sheer negative dismissal (`AbstractNegation`) reflecting
//!        into the empty **vanity of the `I`** without generating content.
//!      - *Positive aspect* (`P.82–85`): treating the subject as an inert motionless basis
//!        supporting external accidental predicates manipulated by the knowing `I`.
//! - **Conceptual thinking** (*begreifendes Denken*, `P.83–85`): the inert subject founders
//!   and passes over into its differentiations; the content is no longer an accidental
//!   predicate, but the very **substance and essence**.
//! - The **Speculative Proposition** (*spekulativer Satz*, `P.84–92`, `[M45–M49]`):
//!   - **Counterblow / recoil** (*Gegenstoß*): subject dissolves into predicate, halting
//!     ordinary reasoning and throwing thought back upon the subject *inside* the predicate.
//!   - **Rhythm of meter and accent** (`P.86`): harmonic fluctuation between propositional
//!     form (distinction) and conceptual unity (identity).
//!   - Canonical examples (`P.87`): **`"God is being"`** and **`"The real is the universal"`**.
//!   - Why philosophical works **must be read more than once** (`P.88`), **plasticity**
//!     (`P.89`), **dialectical self-movement superseding formal proofs** (`P.90–91`), and
//!     why pure concepts (`being`, `unity`, `subject`) are preferable to bare names like
//!     `'God'` (`P.92`).

use std::fmt;

use dialectic::{
    AbstractNegation, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, SpeculativeProposition, Sublate, TransitionKind,
};

use crate::cognition_and_method::BeingAsThinking;

// ---------------------------------------------------------------------------
// P.80–85 [M43–M46]: Representational & Ratiocinative vs. Conceptual Thinking
// ---------------------------------------------------------------------------

/// Habits of thought that resent interruption by the strenuous work of the Concept (`P.80`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonConceptualHabit {
    /// Material / concrete representational thinking: contingency-bound mentality wholly
    /// submerged in sensuous stuff, disinclined to rise clear of it.
    RepresentationalSubmergedInStuff,
    /// Arrogant argumentational reasoning (*räsonnierendes Denken*): feels at liberty to
    /// manipulate any content arbitrarily from outside.
    ArrogantArgumentationalReasoning,
}

/// The two fatal deficiencies of **ratiocinative (*räsonnierendes*) thinking** (`P.81–85`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RatiocinativeContradiction {
    /// Negative aspect (`P.81`): sheer abstract negation ("it just isn't so") collapses into
    /// empty void (`()`) reflecting into the vanity of the `I`, forcing it to fetch new content
    /// from elsewhere instead of generating determinate positive content from within.
    NegativeVanityOfEmptyI { dismissed_content: &'static str },
    /// Positive aspect (`P.82–85`): treats the subject as a fixed motionless point supporting
    /// accidental predicates while the knowing `I` plays active arbiter — until the subject
    /// passes over into the predicate and **founders**, delivering a **counterblow** (*Gegenstoß*).
    FixedSubjectFoundersUnderCounterblow {
        inert_subject: &'static str,
        substantive_predicate: &'static str,
    },
}

impl fmt::Display for RatiocinativeContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RatiocinativeContradiction::NegativeVanityOfEmptyI { dismissed_content } => write!(
                f,
                "Sheer abstract negation of '{}' yields only empty void and the vanity of the I, \
                 failing to secure its own negativity as determinate positive content",
                dismissed_content
            ),
            RatiocinativeContradiction::FixedSubjectFoundersUnderCounterblow {
                inert_subject,
                substantive_predicate,
            } => write!(
                f,
                "Inert subject '{}' founders as it passes over into substantive predicate '{}', \
                 dealing a counterblow (Gegenstoß) that halts arbitrary ratiocination",
                inert_subject, substantive_predicate
            ),
        }
    }
}

/// **Ratiocinative / Argumentational Thinking** (*räsonnierendes Denken*, `P.80–85`, `[M43–M46]`):
/// fluctuates between empty negative vanity (`P.81`) and attaching accidental predicates to a
/// static underlying subject (`P.82–85`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatiocinativeThinking {
    pub being_as_thinking: Moment<BeingAsThinking>,
    pub habit: NonConceptualHabit,
    pub subject: &'static str,
    pub predicate: &'static str,
    /// When `true`, engages in sheer abstract negation (`P.81`); when `false`, performs
    /// positive predicative reasoning over an inert subject (`P.82`).
    pub negative_vanity_mode: bool,
    /// Requires *restraint* (*Zurückhaltung*, `P.80`): abstaining from arbitrary interference
    /// so the content moves by its own immanent nature.
    pub exercises_restraint: bool,
}

impl RatiocinativeThinking {
    /// Constructs ratiocinative thinking in its positive fixed-subject predicative mode (`P.82–85`).
    pub fn positive_predication(
        being_as_thinking: Moment<BeingAsThinking>,
        subject: &'static str,
        predicate: &'static str,
    ) -> Self {
        Self {
            being_as_thinking,
            habit: NonConceptualHabit::ArrogantArgumentationalReasoning,
            subject,
            predicate,
            negative_vanity_mode: false,
            exercises_restraint: false,
        }
    }

    /// Constructs ratiocinative thinking in its purely negative, vainly dismissive mode (`P.81`).
    pub fn negative_vanity(
        being_as_thinking: Moment<BeingAsThinking>,
        dismissed_subject: &'static str,
    ) -> Self {
        Self {
            being_as_thinking,
            habit: NonConceptualHabit::ArrogantArgumentationalReasoning,
            subject: dismissed_subject,
            predicate: "is not so",
            negative_vanity_mode: true,
            exercises_restraint: false,
        }
    }

    /// Demonstrates `P.81`: ratiocination's purely negative dismissal invokes [`AbstractNegation`],
    /// annihilating content into `()` and leaving the `I` in sterile vanity.
    pub fn perform_abstract_dismissal(content: &'static str) {
        AbstractNegation::annihilate(content);
    }
}

impl ShapeOfConsciousness for RatiocinativeThinking {
    const NAME: &'static str = "Ratiocinative Thinking (Räsonnierendes Denken)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 80, 85, 43, 46);

    type Certainty = &'static str;
    type Truth = SpeculativePropositionAnalysis;
    type Contradiction = RatiocinativeContradiction;
    type Next = SpeculativePropositionAnalysis;

    fn certainty(&self) -> &Self::Certainty {
        &self.subject
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.exercises_restraint {
            Comparison::Corresponds
        } else if self.negative_vanity_mode {
            Comparison::Contradiction(RatiocinativeContradiction::NegativeVanityOfEmptyI {
                dismissed_content: self.subject,
            })
        } else {
            Comparison::Contradiction(
                RatiocinativeContradiction::FixedSubjectFoundersUnderCounterblow {
                    inert_subject: self.subject,
                    substantive_predicate: self.predicate,
                },
            )
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Restraint achieved; immersed in content's own self-movement".to_string(),
        };
        if self.negative_vanity_mode {
            Self::perform_abstract_dismissal(self.subject);
        }
        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            format!(
                "Treating '{}' as inert subject with external predicate '{}' (or dismissing it in empty vanity)",
                self.subject, self.predicate
            ),
            contradiction,
            "Subject founders and passes over into its predicate as substance; the knowing I suffers a counterblow (Gegenstoß) and enters the Speculative Proposition (P.83–86)",
        );

        SpeculativePropositionAnalysis::execute_canonical_examples(self.being_as_thinking)
    }
}

// ---------------------------------------------------------------------------
// P.86–92 [M46–M49]: The Speculative Proposition (Spekulativer Satz)
// ---------------------------------------------------------------------------

/// The rhythm of **meter and accent** as Hegel's exact analogy for the speculative proposition
/// (`P.86`, `[M46]`):
/// - **Meter** = propositional form expressing the distinction of subject and predicate.
/// - **Accent** = conceptual unity / proposition of identity undermining that static distinction.
/// - **Rhythm** = the resulting harmonic fluctuation (*schwebende Mitte* / confluence of both),
///   not the bare obliteration of distinction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeterAccentRhythm {
    /// Propositional form highlighting distinction of subject and predicate.
    pub meter_form_distinction: &'static str,
    /// Conceptual unity expressing their speculative identity.
    pub accent_conceptual_unity: &'static str,
    /// Harmonic unity formed without obliterating distinction.
    pub resulting_harmony: String,
}

impl MeterAccentRhythm {
    /// Computes the rhythmic confluence of propositional form and conceptual unity (`P.86`).
    pub fn harmonize(sentence: &'static str) -> Self {
        Self {
            meter_form_distinction: "Propositional form distinguishing Subject and Predicate",
            accent_conceptual_unity: "Speculative identity in which Predicate expresses Subject's Substance",
            resulting_harmony: format!(
                "Rhythmic harmony of '{sentence}': distinction accentuated by form yet constantly reintegrated into conceptual unity"
            ),
        }
    }
}

/// Complete trace of one **Speculative Proposition** undergoing the counterblow / recoil
/// (*Gegenstoß*) via [`dialectic::SpeculativeProposition`] (`P.84–88`, `[M45–M47]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutedSpeculativeExample {
    /// Original proposition before recoil (e.g., `"God is being"`).
    pub original_sentence: &'static str,
    /// Initial grammatical subject taken as fixed foundation.
    pub initial_subject: &'static str,
    /// Initial grammatical predicate that turns out to be the substantive essence.
    pub substantive_predicate: &'static str,
    /// After [`SpeculativeProposition::recoil`]: predicate becomes the new subject, throwing
    /// thought back upon the lost subject *inside* the predicate!
    pub recoiled_subject: &'static str,
    pub recoiled_predicate: &'static str,
    /// Sublated conceptual comprehension unifying subject and predicate.
    pub comprehended_concept: AnUndFuerSich<String>,
    /// Rhythmic harmony between propositional form and speculative identity (`P.86`).
    pub rhythm: MeterAccentRhythm,
    /// Why the proposition must be read more than once (`P.88`).
    pub requires_rereading: bool,
}

impl ExecutedSpeculativeExample {
    /// Runs `SpeculativeProposition::new` -> `.recoil()` -> `.comprehend(...)` (`P.84–88`).
    pub fn enact(
        subject: &'static str,
        predicate: &'static str,
        sentence: &'static str,
    ) -> Self {
        let prop = SpeculativeProposition::new(subject, predicate, sentence);
        let recoiled = prop.recoil();
        let recoiled_subject = recoiled.subject;
        let recoiled_predicate = recoiled.predicate;
        let comprehended = recoiled.comprehend(|pred_as_substance, lost_subj| {
            AnUndFuerSich::new(format!(
                "'{sentence}': '{lost_subj}' dissolves into substance '{pred_as_substance}', \
                 hurling thought back into the content's own self-movement"
            ))
        });
        Self {
            original_sentence: sentence,
            initial_subject: subject,
            substantive_predicate: predicate,
            recoiled_subject,
            recoiled_predicate,
            comprehended_concept: comprehended,
            rhythm: MeterAccentRhythm::harmonize(sentence),
            requires_rereading: true,
        }
    }
}

/// Exposition plasticity (`P.89`, `[M47]`): mixing speculative conceptual relations with
/// conventional accidental predication causes mutual interference; only rigorous exclusion
/// of ordinary predicative routine achieves philosophical **plasticity**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlasticExposition {
    pub mixes_speculative_and_conventional: bool,
}

impl PlasticExposition {
    /// Returns `true` only when conventional accidental predication is rigorously excluded (`P.89`).
    pub const fn achieves_plasticity(&self) -> bool {
        !self.mixes_speculative_and_conventional
    }
}

/// Contrast between a **bare name** (blankly formal repository) and a **pure concept**
/// (`P.92`, `[M48–M49]`):
/// - `'God'` taken alone is a blank name inviting lapse into mere edification.
/// - `'being'`, `'unitary entity'`, `'unity'`, `'subject'` directly signify self-moving concepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinguisticDesignation {
    /// Bare name (e.g., `'God'`): inert fixed repository inviting edification (`P.92`).
    BareName(&'static str),
    /// Direct conceptual designation (`'being'`, `'unitary entity'`, `'unity'`, `'subject'`, `P.92`).
    PureConcept(&'static str),
}

impl LinguisticDesignation {
    /// Returns `true` when the designation directly suggests a self-moving concept rather than
    /// a fixed underlying repository (`P.92`).
    pub const fn is_directly_conceptual(self) -> bool {
        matches!(self, LinguisticDesignation::PureConcept(_))
    }
}

/// Why **dialectical movement** supersedes formal external proofs (`P.90–91`, `[M47–M48]`):
/// - In a bare proposition, the speculative stays "inwardly bottled up" (leading others to punt
///   to "inner intuitions").
/// - Formal proof suffers an infinite regress of reasons ("reasons needing reasons ad infinitum").
/// - Genuine speculative presentation explicitly unfolds the **dialectical movement of the
///   proposition itself** — self-generative, self-developing, and self-reintegrative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormalProofRegress {
    pub unexpressed_speculative_content: &'static str,
    pub appeals_to_inner_intuition: bool,
}

/// The explicit dialectical self-movement replacing external philosophical proof (`P.90–92`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplicitDialecticalMovement {
    pub superseded_formal_proof: Moment<FormalProofRegress>,
    pub self_reintegrating_exposition: AnUndFuerSich<&'static str>,
    pub preferred_pure_concepts: [LinguisticDesignation; 4],
}

impl DeterminateNegation for FormalProofRegress {
    type Negated = ExplicitDialecticalMovement;

    fn determinate_negate(self) -> Self::Negated {
        ExplicitDialecticalMovement {
            superseded_formal_proof: Moment::preserve("SupersededFormalProof", self),
            self_reintegrating_exposition: AnUndFuerSich::new(
                "Dialectical movement of the proposition itself: self-generative, self-developing, self-reintegrative",
            ),
            preferred_pure_concepts: [
                LinguisticDesignation::PureConcept("being"),
                LinguisticDesignation::PureConcept("unitary entity"),
                LinguisticDesignation::PureConcept("unity"),
                LinguisticDesignation::PureConcept("subject"),
            ],
        }
    }
}

/// Complete analysis of the **Speculative Proposition** (*spekulativer Satz*, `P.84–92`, `[M45–M49]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeculativePropositionAnalysis {
    pub being_as_thinking: Moment<BeingAsThinking>,
    /// Canonical example 1 (`P.87`): `"God is being"`.
    pub god_is_being: ExecutedSpeculativeExample,
    /// Canonical example 2 (`P.87`): `"The real is the universal"`.
    pub real_is_universal: ExecutedSpeculativeExample,
    /// Why philosophy must be read more than once: prejudice is disrupted and corrected (`P.88`).
    pub rereading_explanation: &'static str,
    /// Plasticity achieved by excluding ordinary subject-predicate routine (`P.89`).
    pub plasticity: PlasticExposition,
    /// Explicit dialectical self-movement replacing external formal proofs (`P.90–92`).
    pub dialectical_movement: ExplicitDialecticalMovement,
}

impl SpeculativePropositionAnalysis {
    /// Executes Hegel's two canonical speculative propositions (`P.87`) and unfolds the
    /// dialectical exposition superseding formal proof (`P.88–92`).
    pub fn execute_canonical_examples(being_as_thinking: Moment<BeingAsThinking>) -> Self {
        let god_is_being = ExecutedSpeculativeExample::enact("God", "being", "God is being");
        let real_is_universal = ExecutedSpeculativeExample::enact(
            "The real",
            "the universal",
            "The real is the universal",
        );

        let proof_regress = FormalProofRegress {
            unexpressed_speculative_content: "Speculative identity bottled up inside a bare proposition",
            appeals_to_inner_intuition: false,
        };

        Self {
            being_as_thinking,
            god_is_being,
            real_is_universal,
            rereading_explanation: "Conventional subject-predicate prejudice is undermined by speculative content, compelling the reader to go back and apprehend the proposition anew (P.88)",
            plasticity: PlasticExposition {
                mixes_speculative_and_conventional: false,
            },
            dialectical_movement: proof_regress.determinate_negate(),
        }
    }
}

/// Completed conceptual readiness emerging at the end of `P.92` `[M49]`, ready to confront
/// "natural philosophizing", common sense, and genius in `P.93–100`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeculativeMethodEstablished {
    pub speculative_proposition: Moment<SpeculativePropositionAnalysis>,
    pub dialectical_form_retained: bool,
}

impl Sublate<SpeculativeMethodEstablished> for SpeculativePropositionAnalysis {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SpeculativeMethodEstablished {
        trace.record(
            Citation::new(BookPart::Preface, 86, 92, 46, 49),
            TransitionKind::Sublation,
            "The Speculative Proposition (Gegenstoß, Meter/Accent, Dialectical Self-Movement)",
            format!(
                "Canonical speculative propositions '{}' and '{}' disrupt fixed predication via counterblow (Gegenstoß)",
                self.god_is_being.original_sentence, self.real_is_universal.original_sentence
            ),
            "Leaving the speculative bottled up inside a bare proposition or relying on external formal proofs regresses infinitely and risks edification (e.g., bare name 'God')",
            "Philosophical presentation retains pure dialectical form, admitting nothing except insofar as it is comprehended and conceptual (P.90–92)",
        );

        SpeculativeMethodEstablished {
            speculative_proposition: Moment::preserve("SpeculativePropositionAnalysis", self),
            dialectical_form_retained: true,
        }
    }
}

/// Executes the complete fifth movement of the Preface (`P.80–92`, `[M43–M49]`).
pub fn execute(
    being_as_thinking: BeingAsThinking,
    trace: &mut PhenomenologicalTrace,
) -> SpeculativeMethodEstablished {
    let ratiocinative = RatiocinativeThinking::positive_predication(
        Moment::preserve("BeingAsThinking", being_as_thinking),
        "God",
        "being",
    );
    let analysis = ratiocinative.experience(trace);
    analysis.sublate(trace)
}

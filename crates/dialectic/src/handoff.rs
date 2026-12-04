//! Strongly-typed inter-chapter and intra-chapter handoff tokens consumed by
//! move across the typestate pipeline of the *Phenomenology of Spirit*.
//!
//! Each handoff carries the concrete preserved [`Moment`]s produced by the
//! preceding stage's *Aufhebung*, ensuring at compile time that no chapter can
//! be skipped, reordered, or duplicated.

use crate::being::{AnSich, AnUndFuerSich, FuerSich, Moment};

// ---------------------------------------------------------------------------
// Inter-Chapter Handoffs (Preface -> Intro -> Ch. I -> ... -> Ch. VIII -> Circle)
// ---------------------------------------------------------------------------

/// Result of the **Preface** (`P.1–100`, `[M3–M57]`):
/// establishes the scientific standpoint — Truth is the whole, Substance is
/// equally Subject, and philosophical comprehension proceeds through the labor
/// of the negative rather than edifying intuition or formalist schemas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefaceResult {
    pub substance_is_subject: bool,
    pub speculative_method_ready: bool,
    pub preserved_insights: Vec<Moment<String>>,
}

/// Result of the **Introduction** (`In.1–28`, `[M58–M69]`):
/// dissolves the fear-of-error skepticism of cognition-as-instrument/medium and
/// yields the immanent method of phenomenological experience: testing certainty
/// against consciousness's own internal criterion via determinate negation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodOfExperience {
    pub preface: Moment<PrefaceResult>,
    pub immanent_criterion_established: bool,
    pub determinate_negation_active: bool,
    pub path_of_despair_commenced: bool,
}

/// Result of **Chapter I: Sense-Certainty** (`I.1–24`, `[M70–M79]`):
/// immediate `This` (`Now`, `Here`, `I`, and ostensive `Pointing`) collapses
/// through its own dialectic into a **mediated sensuous universal** (*ein
/// Allgemeines*), handing consciousness directly to Perception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediatedUniversalThis {
    pub method: Moment<MethodOfExperience>,
    pub universal_now: String,
    pub universal_here: String,
    pub universal_i: String,
    pub negated_immediacy: AnSich<String>,
}

/// Result of **Chapter II: Perception** (`II.1–28`, `[M80–M93]`):
/// the perceptual Thing oscillating between indifferent medium (`Also`) and
/// exclusive unity (`One`), and between `in-itself` and `for-another`, sublates
/// into **unconditioned universality**, handing consciousness to Understanding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnconditionedUniversal {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub unified_properties: Vec<String>,
    pub being_for_self_and_other_united: AnUndFuerSich<String>,
}

/// Result of **Chapter III: Force and Understanding** (`III.1–60`, `[M94–M120]`):
/// the play of forces, calm realm of laws, tautological explanation, and the
/// **Inverted World** (*verkehrte Welt*) collapse into **Infinity** — internal
/// self-repelling difference — drawing back the curtain of appearance to reveal
/// consciousness gazing at *itself*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfinityAndSelfRelation {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub law_of_inversion_grasped: bool,
    pub curtain_drawn_back: bool,
    pub infinite_self_distinction: FuerSich<String>,
}

/// Result of **Chapter IV: Self-Certainty's Truth** (`IV.1–95`, `[M121–M157]`):
/// traversing Life & Desire, Mastery & Servitude (formative labor), Stoicism,
/// Skepticism, and the Unhappy Consciousness's surrender of singular will via
/// the Mediator, self-consciousness attains **Rational Certainty** — the
/// certainty that in its singularity it is *all reality*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RationalCertainty {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub labor_formed_selfhood: bool,
    pub singular_will_surrendered: bool,
    pub category_certainty_of_all_reality: FuerSich<String>,
}

/// Result of **Chapter V: Reason** (`V.1–331`, `[M158–M288]`):
/// traversing Observational Reason ("the being of Spirit is a bone"), Active
/// Reason (Pleasure/Necessity, Law of the Heart, Virtue/Way of the World), and
/// Individuality (Intelligent Animals / *die Sache selbst*, Lawgiver,
/// Law-Tester), reason discovers that laws are not tested from outside by an
/// arbitrary ego — they **are** the immediately actual **Ethical Substance** of
/// Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalSubstance {
    pub rational_certainty: Moment<RationalCertainty>,
    pub infinite_judgment_sublated: bool,
    pub formal_law_testing_overcome: bool,
    pub living_ethical_substance: AnUndFuerSich<String>,
}

/// Result of **Chapter VI: Spirit** (`VI.1–396`, `[M289–M443]`):
/// traversing Ethical Life (Antigone / Legal Status), Self-Estranged Culture
/// (Noble/Ignoble, Faith/Enlightenment, Total Freedom & Terror), and Morality
/// (Kant's Postulates, Dissemblance, Conscience, Beautiful Soul), Spirit
/// achieves **Reconciliation** — the mutual "Yes!" of Confession and
/// Forgiveness between Acting and Judging Consciousness ("the appearing God in
/// the midst of those who know themselves as pure knowing").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconciledSpirit {
    pub ethical_truth: Moment<EthicalSubstance>,
    pub confession_and_forgiveness_achieved: bool,
    pub reconciliatory_yes: AnUndFuerSich<String>,
}

/// Result of **Chapter VII: Religion** (`VII.1–190`, `[M444–M516]`):
/// traversing Natural Religion (Light, Plant/Animal, Artificer), Art-Religion
/// (Abstract, Living, Spiritual Artwork — Epic, Tragedy, Comedy), and Manifest
/// Religion (Incarnation, Trinity, Death of God, Spiritual Community /
/// *Gemeinde*), Absolute Spirit knows itself in content, yet still clad in the
/// pictorial form of **Representation** (*Vorstellung*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestSpiritInRepresentation {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub community_spirit_actualized: bool,
    pub representation_form_remaining: bool,
    pub absolute_content_in_vorstellung: AnSich<String>,
}

/// Culmination of **Chapter VIII: Absolute Knowing** (`VIII.1–44`, `[M517–M531]`):
/// sublates the last formal veil of representation (*Vorstellung*) into the
/// pure self-moving **Concept** (*Begriff*), cancels alien Time into inwardizing
/// recollection (*Er-Innerung*), releases itself freely into Nature (Space) and
/// History (the Calvary of Absolute Spirit), and closes the circle back to the
/// scientific standpoint of the Preface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteKnowledge {
    pub manifest_religion: Moment<ManifestSpiritInRepresentation>,
    pub representation_sublated_into_concept: bool,
    pub time_sublated_by_concept: bool,
    pub nature_and_history_released: bool,
    pub pure_concept: AnUndFuerSich<String>,
    pub schiller_chalice: &'static str,
}

impl AbsoluteKnowledge {
    /// Closes the Hegelian circle (Preface ¶24–27, Chapter VIII ¶40–44):
    /// Absolute Knowing justifies the scientific standpoint anticipated in the
    /// Preface and releases itself into the Science of Logic.
    pub fn close_the_circle(self) -> PrefaceResult {
        PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: self.representation_sublated_into_concept
                && self.time_sublated_by_concept,
            preserved_insights: vec![
                Moment::preserve(
                    "AbsoluteConcept",
                    self.pure_concept.into_inner(),
                ),
                Moment::preserve(
                    "CalvaryOfAbsoluteSpirit",
                    self.schiller_chalice.to_string(),
                ),
            ],
        }
    }
}

// ---------------------------------------------------------------------------
// Intra-Chapter Handoffs (for parallel submodules in Ch. V, VI, VII)
// ---------------------------------------------------------------------------

/// Intra-chapter handoff from V.A (Observational Reason, `V.1–185`) to V.B
/// (Self-Actualization of Rational Self-Consciousness, `V.186–254`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationalOutcome {
    pub rational_certainty: Moment<RationalCertainty>,
    pub infinite_judgment_spirit_is_bone: &'static str,
    pub observation_inverted_into_action: FuerSich<String>,
}

/// Intra-chapter handoff from V.B (Active Reason, `V.186–254`) to V.C
/// (Individuality Real in and for Itself, `V.255–331`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveReasonOutcome {
    pub observational: Moment<ObservationalOutcome>,
    pub way_of_the_world_vindicated: bool,
    pub individuality_real_for_itself: FuerSich<String>,
}

/// Intra-chapter handoff from VI.A (Ethical Way of Life & Legal Status, `VI.1–77`)
/// to VI.B (Self-Estranged Spirit: Culture, Enlightenment & Terror, `VI.78–269`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalStatusOutcome {
    pub ethical_substance: Moment<EthicalSubstance>,
    pub atomic_personhood_alienated: bool,
    pub lord_of_the_world_excess: String,
}

/// Intra-chapter handoff from VI.B (Culture, Enlightenment & Terror, `VI.78–269`)
/// to VI.C (Spirit Certain of Itself: Morality, `VI.270–396`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteFreedomOutcome {
    pub legal_status: Moment<LegalStatusOutcome>,
    pub terror_dissolved_fixed_masses: bool,
    pub moral_self_certain_will: FuerSich<String>,
}

/// Intra-chapter handoff from VII.A (Natural Religion, `VII.1–42`) to VII.B
/// (Art-Religion, `VII.43–119`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalReligionOutcome {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub artificer_instinctual_work: String,
    pub emergence_of_self_conscious_artist: FuerSich<String>,
}

/// Intra-chapter handoff from VII.B (Art-Religion, `VII.43–119`) to VII.C
/// (Manifest Religion, `VII.120–190`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtReligionOutcome {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub comic_mask_dropped: bool,
    pub proposition_self_is_absolute_essence: &'static str,
}

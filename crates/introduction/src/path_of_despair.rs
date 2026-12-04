//! # Path of Despair, Thoroughgoing Skepticism & Determinate Negation (`In.9–14`, `[M61–M64]`)
//!
//! Because natural consciousness is knowledge *only in concept* (*nur Begriff
//! des Wissens*) and not yet *in reality* (*reales Wissen*), yet immediately
//! takes itself to be real knowledge, the realization of its concept appears to
//! it as the **loss of itself** (*Verlust seiner selbst*, `In.9`, `[M61]`).
//!
//! Its road is therefore not ordinary, shallow doubt — a bit of jostling with
//! some supposed truth followed by comfortable return to it — but the **path
//! of doubt** (*Weg des Zweifels*) and more accurately the **passage to
//! despair** (*Weg der Verzweiflung*), a **thoroughgoing skepticism** (*sich
//! vollbringender Skeptizismus*) directed against the entire compass of
//! appearing consciousness (`In.9–11`, `[M61–M62]`).
//!
//! Hegel rigorously distinguishes this path from:
//! - the **facile resolve** to think for oneself and convert an authoritative
//!   opinion into personal conviction — which leaves the content unchanged and
//!   adds only **conceit** (*Eitelkeit*, `In.10–11`, `[M61–M62]`);
//! - **one-sided / abstract skepticism** (`AbstractNegation`), which throws
//!   everything into an empty abyss (`()`) and stalls waiting for another topic
//!   to stumble by (`In.12`, `[M62–M63]`).
//!
//! By contrast, **determinate negation** (*bestimmte Negation*, `In.12`) grasps
//! nullity as the *specific nothingness of that from which it results*, yielding
//! substantive content and immediately generating a new form of awareness so
//! that the exhaustive series (*Vollständigkeit*) unfolds by inner necessity.
//!
//! Finally, Hegel fixes the **ineluctable goal** (`In.13`, `[M63]`): where
//! **Concept corresponds with Object and Object with Concept**. Unlike natural
//! life — which cannot transcend its confines on its own and suffers **death**
//! when externally uprooted — consciousness is *integrally conceptual* and
//! therefore transcends its own limits through **self-inflicted violence**
//! (*Gewalt*), spoiling every limited satisfaction (`In.13–14`, `[M63–M64]`).
//! All three attempts to flee this unrest — **thoughtless indolence**,
//! **"good-in-its-own-way" sentimentality**, and **barren hyper-zealous vanity**
//! — collapse (`In.14`).

use std::fmt;

use dialectic::{
    AbstractNegation, AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerSich,
    Moment, PhenomenologicalTrace, PrefaceResult, ShapeOfConsciousness, TransitionKind,
};

use crate::epistemology_critique::EpistemologicalPresupposition;
use crate::immanent_criterion::CriterionPerplexity;

/// Citation for path of despair, thoroughgoing skepticism, and conceit of personal conviction (`In.9–11`, `[M61–M62]`).
pub const CITATION_PATH_OF_DESPAIR: Citation = Citation::new(BookPart::Introduction, 9, 11, 61, 62);

/// Citation for determinate negation, goal of knowledge, self-transcendence, and flights from truth (`In.12–14`, `[M62–M64]`).
pub const CITATION_DETERMINATE_NEGATION_AND_GOAL: Citation =
    Citation::new(BookPart::Introduction, 12, 14, 62, 64);

/// Ordinary, shallow doubt (`In.9`, `[M61]`): jostles briefly with a supposed
/// truth, dissipates, and returns to the very same supposed truth unchanged.
pub fn ordinary_doubt_cycle<T: Clone>(supposed_truth: T) -> T {
    let _brief_jostling = supposed_truth.clone();
    // Doubt dissipates; in the end the matter is viewed just as before.
    supposed_truth
}

/// Epistemic grounding claimed for an opinion (`In.10–11`, `[M61–M62]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EpistemicBasis {
    /// Accepted on the authority of others.
    AuthorityOfOthers,
    /// Adopted as one's own personal conviction.
    OwnConviction,
}

/// An unexamined natural opinion held either by authority or by personal
/// conviction (`In.11`, `[M62]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalOpinion {
    pub content: String,
    pub is_error: bool,
    pub basis: EpistemicBasis,
    pub conceit: bool,
}

impl NaturalOpinion {
    /// Creates an opinion received from external authority.
    pub fn from_authority(content: impl Into<String>, is_error: bool) -> Self {
        Self {
            content: content.into(),
            is_error,
            basis: EpistemicBasis::AuthorityOfOthers,
            conceit: false,
        }
    }

    /// Enacts the facile resolve of `In.10–11` (`[M61–M62]`): turning an
    /// opinion held by authority into an opinion held by one's own conviction.
    ///
    /// Notice Hegel's proof: `content` and `is_error` do **not** change at all;
    /// the sole alteration is adding **conceit** (*Eitelkeit*)!
    pub fn adopt_as_own_conviction(self) -> Self {
        Self {
            content: self.content,
            is_error: self.is_error,
            basis: EpistemicBasis::OwnConviction,
            conceit: true,
        }
    }
}

/// Modes of skepticism contrasted by Hegel in `In.9–12` (`[M61–M63]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkepticismKind {
    /// Shallow everyday doubt returning unchanged to its starting belief (`In.9`).
    OrdinaryDoubt,
    /// Facile resolve of independent conviction mistaking `Bildung` as done at once (`In.10–11`).
    FacileIndependentResolve,
    /// One-sided abstract skepticism collapsing everything into empty `()` (`In.12`).
    OneSidedAbstractSkepticism,
    /// Thoroughgoing skepticism (*sich vollbringender Skeptizismus*) operating
    /// via determinate negation across the entire compass of appearing consciousness (`In.10–12`).
    ThoroughgoingSkepticism,
}

/// An untrue, appearing form of consciousness (`In.9, 12`, `[M61–M63]`) whose
/// immediate claim to real knowledge is merely an unrealized concept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppearingForm {
    pub name: String,
    pub unrealized_concept: AnSich<String>,
    pub claimed_reality: FuerSich<String>,
    pub specific_untruth: String,
    pub preserved_truth_kernel: String,
}

impl AppearingForm {
    /// Constructs an appearing shape of natural consciousness.
    pub fn new(
        name: impl Into<String>,
        unrealized_concept: impl Into<String>,
        claimed_reality: impl Into<String>,
        specific_untruth: impl Into<String>,
        preserved_truth_kernel: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            unrealized_concept: AnSich::new(unrealized_concept.into()),
            claimed_reality: FuerSich::new(claimed_reality.into()),
            specific_untruth: specific_untruth.into(),
            preserved_truth_kernel: preserved_truth_kernel.into(),
        }
    }

    /// Applies one-sided abstract skepticism (`In.12`, `[M62–M63]`): throws the
    /// form into the vacuous abyss (`()`) via [`AbstractNegation::annihilate`],
    /// leaving skepticism stalled with nowhere to go.
    pub fn collapse_via_abstract_skepticism(self) {
        AbstractNegation::annihilate(self);
    }
}

/// The contentful result of **determinate negation** (*bestimmte Negation*,
/// `In.12`, `[M62–M63]`): not empty void, but the *specific nothingness of that
/// from which it results*, which immediately constitutes a **new form of
/// awareness** and drives the exhaustive progression forward by inner necessity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecificNullity {
    /// The superseded form preserved as a negated moment (*das Nichts dessen, woraus es resultiert*).
    pub negated_antecedent: Moment<String>,
    /// The specific contradiction that cancelled the prior form's immediacy.
    pub cancelled_untruth: String,
    /// The substantive positive content born directly from the negation.
    pub new_form_content: String,
}

impl DeterminateNegation for AppearingForm {
    type Negated = SpecificNullity;

    fn determinate_negate(self) -> Self::Negated {
        SpecificNullity {
            negated_antecedent: Moment::preserve("NegatedAppearingForm", self.name),
            cancelled_untruth: self.specific_untruth,
            new_form_content: self.preserved_truth_kernel,
        }
    }
}

/// The ineluctable **Goal** (*Ziel*) of knowledge (`In.13`, `[M63]`):
/// where knowledge no longer needs to go beyond itself, discovers its own
/// nature, and **Concept corresponds with Object and Object with Concept**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalOfKnowledge {
    pub concept_equals_object: bool,
    pub object_equals_concept: bool,
    pub no_further_beyond_needed: bool,
}

impl GoalOfKnowledge {
    /// Returns whether knowledge has reached genuine satisfaction (only true
    /// when Concept and Object mutually correspond).
    pub const fn is_satisfied(&self) -> bool {
        self.concept_equals_object && self.object_equals_concept && self.no_further_beyond_needed
    }
}

/// Natural life confined by nature to a given mode of existence (`In.13`, `[M63]`):
/// cannot transcend its immediate existence on its own; external uprooting is
/// tantamount to its [`Death`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalLife {
    pub confined_mode: String,
}

/// Death of a merely natural living being driven beyond its confined existence
/// by external forces (`In.13`, `[M63]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Death {
    pub uprooted_mode: String,
    pub external_force: String,
}

impl NaturalLife {
    /// Constructs a finite natural mode of living.
    pub fn new(confined_mode: impl Into<String>) -> Self {
        Self {
            confined_mode: confined_mode.into(),
        }
    }

    /// Driven beyond its fixed limit by an external force, natural life dies (`In.13`).
    pub fn uproot_externally(self, external_force: impl Into<String>) -> Death {
        Death {
            uprooted_mode: self.confined_mode,
            external_force: external_force.into(),
        }
    }
}

/// Consciousness as **integrally conceptual** (*für sich selbst sein Begriff*,
/// `In.13`, `[M63]`): positing any singular limit simultaneously posits a
/// **beyond** (*Jenseits*), so consciousness immediately transcends its own
/// confines without perishing — suffering violence *at its own hands* (`In.14`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptualConsciousness {
    pub delimited_singular: String,
    pub posited_beyond: String,
}

/// Result of consciousness transcending its own self-posited limit (`In.13–14`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfTranscendence {
    pub surpassed_limit: Moment<String>,
    pub new_horizon: String,
    pub self_inflicted_violence: bool,
}

impl ConceptualConsciousness {
    /// Establishing anything singular simultaneously establishes what lies
    /// beyond it (even in spatial intuition, what lies next to the delimited space).
    pub fn delimit(singular: impl Into<String>, beyond: impl Into<String>) -> Self {
        Self {
            delimited_singular: singular.into(),
            posited_beyond: beyond.into(),
        }
    }

    /// Consciousness transcends its own limit — and thereby transcends itself —
    /// spoiling every limited satisfaction short of the Goal (`In.13–14`).
    pub fn transcend_self(self) -> SelfTranscendence {
        SelfTranscendence {
            surpassed_limit: Moment::preserve("SurpassedFiniteLimit", self.delimited_singular),
            new_horizon: self.posited_beyond,
            self_inflicted_violence: true,
        }
    }
}

/// The three ways consciousness attempts to flee the self-inflicted violence
/// of truth in `In.14` (`[M63–M64]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlightFromTruth {
    /// **Thoughtless indolence** (*gedankenlose Trägheit*): trying to remain in inertia.
    ThoughtlessIndolence,
    /// **Sentimentality** (*Empfindsamkeit*): assuring itself that everything
    /// is *"good in its own way"* (*in seiner Art gut*).
    Sentimentality { assurance: &'static str },
    /// **Hyper-zealous Vanity** (*Eitelkeit*): hiding behind a façade of burning
    /// zeal for truth, eviscerating all ideas to leave only a *barren ego* (*leeres Ich*).
    HyperZealousVanity { clever_façade: &'static str },
}

/// What happens to each attempted [`FlightFromTruth`] (`In.14`, `[M63–M64]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlightOutcome {
    /// Thought intrudes upon thoughtlessness; consciousness's own unrest rouses it from inertia.
    RousedByOwnUnrest,
    /// Suffers violence at the hands of **Reason**, which finds anything *not*
    /// good precisely insofar as it is good merely "in its own way".
    RefutedByReason,
    /// Must be left to its own devices: it flees human community (*flieht das
    /// Allgemeine*) and prefers to abide all on its own in its barren ego.
    LeftToItsOwnDevices,
}

/// Evaluates the collapse of each of the three flights from truth (`In.14`, `[M63–M64]`).
pub const fn confront_flight(flight: &FlightFromTruth) -> FlightOutcome {
    match flight {
        FlightFromTruth::ThoughtlessIndolence => FlightOutcome::RousedByOwnUnrest,
        FlightFromTruth::Sentimentality { .. } => FlightOutcome::RefutedByReason,
        FlightFromTruth::HyperZealousVanity { .. } => FlightOutcome::LeftToItsOwnDevices,
    }
}

/// Certainty of natural consciousness entering its experiential odyssey (`In.9–14`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalConsciousnessCertainty {
    /// Natural consciousness immediately believes its unrealized concept is real knowledge (`In.9`).
    pub believes_itself_real_knowledge: bool,
    /// Views realization of its concept as a terrifying loss of itself (`In.9`).
    pub fears_loss_of_self: bool,
    /// Current skepticism posture before adopting determinate negation.
    pub initial_skepticism: SkepticismKind,
}

/// Immanent contradiction of natural consciousness along the Path of Despair (`In.9–14`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathOfDespairContradiction {
    /// Natural consciousness is knowledge only in concept (*nur Begriff*), not in
    /// reality (*reales Wissen*), and must undergo thoroughgoing skepticism and
    /// determinate negation (`In.9–12`).
    ConceptNotYetRealKnowledge,
}

impl fmt::Display for PathOfDespairContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConceptNotYetRealKnowledge => write!(
                f,
                "Natural consciousness is knowledge only in concept, not in reality; it must walk the path of despair via determinate negation until Concept equals Object (In.9-14 [M61-M64])"
            ),
        }
    }
}

/// Natural consciousness confronting the **Path of Doubt and Despair**
/// (*Weg des Zweifels / Weg der Verzweiflung*, `In.9–14`, `[M61–M64]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalConsciousnessOnPath {
    preface: Moment<PrefaceResult>,
    dissolved_barrier: Moment<EpistemologicalPresupposition>,
    soul_inherent_nature: AnSich<&'static str>,
    certainty: NaturalConsciousnessCertainty,
}

impl NaturalConsciousnessOnPath {
    /// Constructs natural consciousness at the opening of the path of despair.
    pub fn new(
        preface: Moment<PrefaceResult>,
        dissolved_barrier: Moment<EpistemologicalPresupposition>,
        soul_inherent_nature: AnSich<&'static str>,
    ) -> Self {
        Self {
            preface,
            dissolved_barrier,
            soul_inherent_nature,
            certainty: NaturalConsciousnessCertainty {
                believes_itself_real_knowledge: true,
                fears_loss_of_self: true,
                initial_skepticism: SkepticismKind::OrdinaryDoubt,
            },
        }
    }
}

impl ShapeOfConsciousness for NaturalConsciousnessOnPath {
    const NAME: &'static str = "Natural Consciousness on the Path of Despair";
    const CITATION: Citation = Citation::new(BookPart::Introduction, 9, 14, 61, 64);

    type Certainty = NaturalConsciousnessCertainty;
    type Truth = GoalOfKnowledge;
    type Contradiction = PathOfDespairContradiction;
    type Next = CriterionPerplexity;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.certainty.believes_itself_real_knowledge
            && self.certainty.initial_skepticism != SkepticismKind::ThoroughgoingSkepticism
        {
            Comparison::Contradiction(PathOfDespairContradiction::ConceptNotYetRealKnowledge)
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // Demonstrate ordinary doubt's sterility vs. conceit of conviction (In.9–11).
        let unshaken = ordinary_doubt_cycle("supposed natural truth");
        debug_assert_eq!(unshaken, "supposed natural truth");

        let opinion = NaturalOpinion::from_authority("unexamined prejudice", true);
        let personal = opinion.adopt_as_own_conviction();
        debug_assert!(personal.is_error && personal.conceit);

        trace.record(
            CITATION_PATH_OF_DESPAIR,
            TransitionKind::Critique,
            "Path of Doubt and Despair (Weg des Zweifels / Weg der Verzweiflung)",
            "Natural consciousness immediately takes itself for real knowledge, or imagines a facile resolve to follow personal conviction suffices for science",
            "Ordinary doubt returns unchanged to its starting belief, and converting an authoritative error into personal conviction alters no content — adding only conceit (Eitelkeit)",
            "Only thoroughgoing skepticism across the entire compass of appearing consciousness achieves the comprehensive education (Bildung) to science",
        );

        // Demonstrate Abstract Skepticism vs. Determinate Negation (In.12).
        let sample_for_abstract = AppearingForm::new(
            "Unreal Shape",
            "unrealized concept of knowing",
            "assumed immediate reality",
            "fails its own claim to real knowledge",
            "positive truth preserved through negation",
        );
        sample_for_abstract.collapse_via_abstract_skepticism();

        let sample_for_determinate = AppearingForm::new(
            "Immediate Natural Consciousness",
            "concept of knowledge (an sich)",
            "immediate claim to real knowledge (für sich)",
            "takes unrealized concept to be accomplished reality",
            "specific nullity generating the next necessary form in the exhaustive series",
        );
        let specific_nullity = sample_for_determinate.determinate_negate();

        // Demonstrate Natural Life vs. Conceptual Consciousness & the three flights (In.13–14).
        let natural_death = NaturalLife::new("finite organism").uproot_externally("external force");
        debug_assert_eq!(natural_death.uprooted_mode, "finite organism");

        let self_transcended = ConceptualConsciousness::delimit(
            "limited finite satisfaction",
            "beyond posited by conceptual consciousness itself",
        )
        .transcend_self();
        debug_assert!(self_transcended.self_inflicted_violence);

        let indolence = confront_flight(&FlightFromTruth::ThoughtlessIndolence);
        let sentimentality = confront_flight(&FlightFromTruth::Sentimentality {
            assurance: "everything is good in its own way",
        });
        let vanity = confront_flight(&FlightFromTruth::HyperZealousVanity {
            clever_façade: "burning zeal eviscerating every idea into a barren ego",
        });
        debug_assert_eq!(indolence, FlightOutcome::RousedByOwnUnrest);
        debug_assert_eq!(sentimentality, FlightOutcome::RefutedByReason);
        debug_assert_eq!(vanity, FlightOutcome::LeftToItsOwnDevices);

        trace.record(
            CITATION_DETERMINATE_NEGATION_AND_GOAL,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            "One-sided skepticism sees every refutation end in vacuous nothingness, while consciousness tries to flee unrest into indolence, sentimentality, or clever vanity",
            "Abstract negation stalls in the abyss; indolence is roused by thought, sentimentality is violated by Reason, and barren vanity flees human community",
            format!(
                "Determinate negation yields {} — driving self-transcending consciousness inexorably toward the Goal where Concept corresponds with Object",
                specific_nullity.new_form_content
            ),
        );

        CriterionPerplexity::new(
            self.preface,
            self.dissolved_barrier,
            self.soul_inherent_nature,
            Moment::preserve("DeterminateNegationMethod", specific_nullity),
        )
    }
}

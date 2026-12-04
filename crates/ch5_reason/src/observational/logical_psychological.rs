//! V.A.b **Observation of Self-Consciousness in Its Purity and in Its Relation
//! to External Reality: Logical and Psychological Laws** (`V.105–118`, `[M201–M206]`):
//!
//! 1. **Critique of Formal Laws of Thinking (*Denkgesetze*)** (`V.105–109`,
//!    `[M201–M202]`): turning from ahistorical nature to self-consciousness,
//!    observation isolates traditional logical laws (Identity,
//!    Non-Contradiction, Excluded Middle) as inert "found" facts (*laws of
//!    being*). Hegel executes a striking reversal (`V.108`): their untruth lies
//!    not in being "merely formal without content", but in the exact opposite —
//!    as fixed, separate contents deprived of **Form** (the fluid negative
//!    unity of thinking), where truthfully they are only *fleeting
//!    infinitesimal quanta* within speculative knowing.
//! 2. **Critique of Observational Psychology (*beobachtende Psychologie*)**
//!    (`V.110–118`, `[M202–M206]`): first enumerating faculties, inclinations,
//!    and passions as though *"stuffed into a sack"* (`V.112`), then attempting
//!    a deterministic law linking external circumstances (customs, mores,
//!    religion — a *"double gallery of images"*, `V.116`) to actual
//!    individuality. Yet because an individual freely conforms to, modifies,
//!    subverts, or ignores circumstances (`V.115–117`), *"psychological
//!    necessity"* collapses into an empty phrase, revealing that **individuality
//!    is what its world is as its own world** (`V.118`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerSich, Moment,
    PhenomenologicalTrace, RationalCertainty, SectionCoverage, ShapeOfConsciousness, Sublate,
    TransitionKind,
};

use super::idealism_and_category::{ForgottenPath, SimpleCategory};
use super::nature::{FormOfMateriality, ImmanentTeleology, SelfConsciousnessObservationReady};

// ===========================================================================
// Part 1: Formal Laws of Thinking (V.105–109, [M201–M202])
// ===========================================================================

/// Traditional formal laws of thought isolated by observational consciousness
/// as fixed "givens" (`V.106–108`, `[M201–M202]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormalLawOfThought {
    /// Law of Identity (`A = A`).
    Identity,
    /// Law of Non-Contradiction (`!(A && !A)`).
    NonContradiction,
    /// Law of Excluded Middle (`A || !A`).
    ExcludedMiddle,
}

impl FormalLawOfThought {
    /// How observational consciousness erroneously apprehends the law (`V.108`):
    /// as a fixed, enduring content ("law of being").
    pub const fn as_inert_law_of_being(self) -> &'static str {
        match self {
            FormalLawOfThought::Identity => "Fixed rule 'A = A' found as a given mental fact",
            FormalLawOfThought::NonContradiction => {
                "Fixed rule 'not (A and not-A)' isolated outside thought's movement"
            }
            FormalLawOfThought::ExcludedMiddle => {
                "Fixed rule 'either A or not-A' severed from negative unity"
            }
        }
    }

    /// Its genuine speculative status (`V.108–109`): not a static "law of
    /// knowing", but a fleeting infinitesimal moment (*verschwindendes Moment*)
    /// within the unified movement of thinking itself.
    pub const fn as_fluid_speculative_moment(self) -> &'static str {
        match self {
            FormalLawOfThought::Identity => "Ephemeral moment of self-sameness in thought's motion",
            FormalLawOfThought::NonContradiction => {
                "Ephemeral moment of determinate distinction within negative unity"
            }
            FormalLawOfThought::ExcludedMiddle => {
                "Ephemeral moment sublated within the entire thinking process"
            }
        }
    }
}

/// Hegel's counter-intuitive critique of formal logical laws (`V.106–109`, `[M201–M202]`):
/// - Superficial objection (`V.106`): "they are merely formal, devoid of content."
/// - Hegelian refutation (`V.107–108`): pure thought already encompasses being
///   and has exhaustive content; observational logic errs for the *opposite*
///   reason — by fixing separate laws as inert "givens", it strips them of
///   **Form** (the negative unity of self-consciousness), contorting knowing
///   into *laws of being*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicalLawsContradiction {
    pub lacks_content: bool,
    pub lacks_form_of_self_consciousness: bool,
    pub true_status: &'static str,
}

impl fmt::Display for LogicalLawsContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Formal laws of thought fail not because they lack content (lacks_content={}), \
             but because fixing them as separate 'givens' strips them of Form — the negative \
             unity of self-consciousness (lacks_form={}); truthfully they are {}",
            self.lacks_content, self.lacks_form_of_self_consciousness, self.true_status
        )
    }
}

/// **Observation of Pure Self-Consciousness: Laws of Thinking** (`V.105–109`, `[M201–M202]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawsOfThoughtObservation {
    pub certainty_claim: &'static str,
    pub isolated_laws: [FormalLawOfThought; 3],
    pub treated_as_found_givens: bool,
    ready: SelfConsciousnessObservationReady,
}

impl LawsOfThoughtObservation {
    /// Begins V.A.b by focusing observation on pure thought (`V.105–106`).
    pub fn begin(ready: SelfConsciousnessObservationReady) -> Self {
        Self {
            certainty_claim: "Thinking obeys an aggregate of fixed, separate logical laws \
                              found directly as givens in pure consciousness",
            isolated_laws: [
                FormalLawOfThought::Identity,
                FormalLawOfThought::NonContradiction,
                FormalLawOfThought::ExcludedMiddle,
            ],
            treated_as_found_givens: true,
            ready,
        }
    }

    /// Dissolves fixed "laws of knowing" into fluid speculative moments of
    /// knowing (`V.108–109`).
    pub fn dissolve_into_fluid_moments(&self) -> Vec<Moment<&'static str>> {
        self.isolated_laws
            .iter()
            .map(|law| Moment::preserve("SpeculativeMomentOfThought", law.as_fluid_speculative_moment()))
            .collect()
    }
}

impl DeterminateNegation for LawsOfThoughtObservation {
    type Negated = ObservationalPsychology;

    fn determinate_negate(self) -> Self::Negated {
        let fluid_moments = self.dissolve_into_fluid_moments();
        ObservationalPsychology::new(self.ready, fluid_moments)
    }
}

impl ShapeOfConsciousness for LawsOfThoughtObservation {
    const NAME: &'static str = "V.A.b.1 Formal Laws of Thinking (Denkgesetze)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 105, 109, 201, 202);

    type Certainty = &'static str;
    type Truth = Vec<Moment<&'static str>>;
    type Contradiction = LogicalLawsContradiction;
    type Next = ObservationalPsychology;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.treated_as_found_givens {
            Comparison::Contradiction(LogicalLawsContradiction {
                lacks_content: false,
                lacks_form_of_self_consciousness: true,
                true_status: "fleeting infinitesimal quanta within the unified movement of knowing (V.108–109)",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim,
            contradiction,
            "Negative unity of thinking is existence-for-self (individuality in action); \
             observation turns to consciousness's practical reality in Observational Psychology (V.110–111)",
        );
        self.determinate_negate()
    }
}

// ===========================================================================
// Part 2: Observational Psychology (V.110–118, [M202–M206])
// ===========================================================================

/// Observational psychology's collection of faculties, inclinations, and
/// passions piled together *"as though stuffed into a sack"* (`V.112`, `[M204]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentalFacultySack {
    pub stuffed_faculties: Vec<&'static str>,
}

impl MentalFacultySack {
    /// Constructs the heterogeneous heap catalogued by empirical psychology (`V.112`).
    pub fn standard_inventory() -> Self {
        Self {
            stuffed_faculties: vec![
                "Memory",
                "Imagination",
                "Understanding",
                "Inclinations",
                "Passions",
                "Impulses",
            ],
        }
    }

    /// `V.112`: A sack of inert, casually coexisting things contradicts both
    /// the unity of self-consciousness and the fact that mental capacities are
    /// dynamic processes.
    pub const fn reconciles_with_unity_of_self_consciousness(&self) -> bool {
        false
    }
}

/// The "inorganic nature" of individuality (`V.114`, `[M204]`): preexistent
/// circumstances, customs, mores, and religion that observational psychology
/// hopes to turn into one correlate of a deterministic law.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreexistentWorld {
    pub customs_and_mores: &'static str,
    pub religion_and_laws: &'static str,
    pub historical_situation: &'static str,
}

/// How a free individual actually responds to the very same preexistent
/// [`PreexistentWorld`] (`V.111, V.115, V.117`, `[M203–M206]`):
/// because individuality decides *which* circumstances count as an influence
/// and *how*, no mechanical environmental law can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndividualResponseMode {
    /// Placidly flows along with prevailing customs and mores, adding only the
    /// form of conscious individuality (`V.111, V.115, V.117`).
    ConformToPreexistentWorld,
    /// Introduces an idiosyncratic modification compatible with the prevailing
    /// substance (`V.111`).
    IdiosyncraticModification,
    /// Turns against prevailing customs, disrupting the stream and substituting
    /// another world, custom, or law personally or universally (`V.111, V.115, V.117`).
    SubvertAndRedirectStream,
    /// Reacts with complete indifference, neither permitting influence nor
    /// making an active response (`V.115`).
    CompleteIndifference,
}

/// Result of testing whether a given [`PreexistentWorld`] mechanically
/// determines an individual (`V.115–117`, `[M204–M206]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentalDeterminismTest {
    pub response_mode: IndividualResponseMode,
    pub double_gallery_holds: bool,
    pub psychological_necessity_holds: bool,
    pub actual_meaning_of_world: &'static str,
}

impl PreexistentWorld {
    /// Tests whether this preexistent world mechanically determines an
    /// individual who adopts `response_mode` (`V.115–117`).
    ///
    /// In every case, *"psychological necessity"* collapses into an empty
    /// phrase (`V.117`), because it is the individual himself who determines
    /// whether the stream flows into him, is ignored, or is redirected!
    pub fn test_psychological_law(
        &self,
        response_mode: IndividualResponseMode,
    ) -> EnvironmentalDeterminismTest {
        let actual_meaning_of_world = match response_mode {
            IndividualResponseMode::ConformToPreexistentWorld => {
                "He permits the stream of objective actuality to flow in upon him — \
                 showing only that he was so predisposed, not mechanical necessity (V.115, V.117)"
            }
            IndividualResponseMode::IdiosyncraticModification => {
                "He selectively appropriates and bends circumstances to his own inclination (V.111)"
            }
            IndividualResponseMode::SubvertAndRedirectStream => {
                "He disrupts the stream and redirects its course, inverting the alleged 'influence' \
                 into its exact opposite (V.117)"
            }
            IndividualResponseMode::CompleteIndifference => {
                "He reacts with total indifference: what allegedly had 'influence' had none at all (V.115, V.117)"
            }
        };
        EnvironmentalDeterminismTest {
            response_mode,
            double_gallery_holds: false,
            psychological_necessity_holds: false,
            actual_meaning_of_world,
        }
    }
}

/// Critique of the **"Double Gallery of Images"** (`V.116–118`, `[M205–M206]`):
/// psychology imagines external circumstances as the globe's outer surface
/// mirrored one-to-one in an inner center point; yet the ambiguity of *"his
/// world"* collapses the separation of world and individual altogether.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PsychologicalLawContradiction {
    pub faculty_sack_fails: bool,
    pub less_interesting_than_insects_and_mosses: bool,
    pub determinism_tests: Vec<EnvironmentalDeterminismTest>,
    pub dialectical_truth: &'static str,
}

impl fmt::Display for PsychologicalLawContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Observational psychology collapses: faculties cannot be stuffed in a sack, \
             cataloguing quirks is duller than insects and mosses, and 'psychological necessity' \
             is an empty phrase because {}",
            self.dialectical_truth
        )
    }
}

/// **Observational Psychology** (`V.110–118`, `[M202–M206]`):
/// attempts to observe practical consciousness via a sack of faculties and
/// laws of environmental influence, only to discover that individuality and
/// its world form an indivisible unity of action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationalPsychology {
    pub certainty_claim: &'static str,
    pub faculty_sack: MentalFacultySack,
    pub preexistent_world: PreexistentWorld,
    pub logical_moments: Vec<Moment<&'static str>>,
    ready: SelfConsciousnessObservationReady,
}

/// Handoff token produced at the collapse of **V.A.b Observational Psychology**
/// (`V.118`) into **V.A.c Physiognomy and Phrenology** (`V.119`):
/// failing to find a law relating self-consciousness to the external world at
/// large, observation falls back upon the individual's own immediate corporeal
/// reality (the body).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbodiedIndividualityReady {
    pub rational_certainty: Moment<RationalCertainty>,
    pub simple_category: Moment<SimpleCategory>,
    pub forgotten_path: Moment<ForgottenPath>,
    pub purified_materialities: Moment<Vec<FormOfMateriality>>,
    pub immanent_teleology: Moment<ImmanentTeleology>,
    pub dissolved_logical_laws: Vec<Moment<&'static str>>,
    pub individuality_is_its_own_world: FuerSich<&'static str>,
    pub innate_corporeal_immediacy: AnSich<&'static str>,
}

impl ObservationalPsychology {
    fn new(
        ready: SelfConsciousnessObservationReady,
        logical_moments: Vec<Moment<&'static str>>,
    ) -> Self {
        Self {
            certainty_claim: "Individuality is a collection of mental faculties deterministically \
                              shaped by prevailing customs, circumstances, and environment \
                              ('double gallery of images')",
            faculty_sack: MentalFacultySack::standard_inventory(),
            preexistent_world: PreexistentWorld {
                customs_and_mores: "Prevailing customs, manners, and conventional ways of thinking",
                religion_and_laws: "Established religion and body of right",
                historical_situation: "Given overall state of the world",
            },
            logical_moments,
            ready,
        }
    }

    /// Evaluates all four modes of individual freedom against the exact same
    /// [`PreexistentWorld`] (`V.111, V.115–117`).
    pub fn evaluate_environmental_determinism(&self) -> Vec<EnvironmentalDeterminismTest> {
        [
            IndividualResponseMode::ConformToPreexistentWorld,
            IndividualResponseMode::IdiosyncraticModification,
            IndividualResponseMode::SubvertAndRedirectStream,
            IndividualResponseMode::CompleteIndifference,
        ]
        .into_iter()
        .map(|mode| self.preexistent_world.test_psychological_law(mode))
        .collect()
    }
}

impl Sublate<EmbodiedIndividualityReady> for ObservationalPsychology {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> EmbodiedIndividualityReady {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for ObservationalPsychology {
    const NAME: &'static str = "V.A.b.2 Observational Psychology (Faculties & Environmental Laws)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 110, 118, 202, 206);

    type Certainty = &'static str;
    type Truth = &'static str;
    type Contradiction = PsychologicalLawContradiction;
    type Next = EmbodiedIndividualityReady;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(PsychologicalLawContradiction {
            faculty_sack_fails: !self
                .faculty_sack
                .reconciles_with_unity_of_self_consciousness(),
            less_interesting_than_insects_and_mosses: true,
            determinism_tests: self.evaluate_environmental_determinism(),
            dialectical_truth: "Individuality is what its world is as its own world — the compass \
                                of its action uniting what is already there with what it brings into being (V.118)",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim,
            contradiction,
            "No law relates mind to external reality at large; observation falls back upon \
             the individual's own immediate corporeal being — Physiognomy and Phrenology (V.118–120)",
        );
        EmbodiedIndividualityReady {
            rational_certainty: self.ready.rational_certainty,
            simple_category: self.ready.simple_category,
            forgotten_path: self.ready.forgotten_path,
            purified_materialities: self.ready.purified_materialities,
            immanent_teleology: self.ready.immanent_teleology,
            dissolved_logical_laws: self.logical_moments,
            individuality_is_its_own_world: FuerSich::new(
                "Individuality is what its world is as its own world (V.118)",
            ),
            innate_corporeal_immediacy: AnSich::new(
                "The individual's own body: innate determinate being vs. self-expressive formation (V.120–122)",
            ),
        }
    }
}

/// Runs **V.A.b Logical and Psychological Laws** (`V.105–118`, `[M201–M206]`).
pub fn run(
    input: SelfConsciousnessObservationReady,
    trace: &mut PhenomenologicalTrace,
) -> EmbodiedIndividualityReady {
    let logic_obs = LawsOfThoughtObservation::begin(input);
    let psych_obs = logic_obs.experience(trace);
    psych_obs.sublate(trace)
}

/// Paragraph coverage for **V.A.b Logical and Psychological Laws** (`V.105–118`, `[M201–M206]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.A.b Observation of Self-Consciousness: Critique of Formal Laws of Thinking",
            rust_module: "observational::logical_psychological",
            citation: Citation::new(BookPart::Ch5Reason, 105, 109, 201, 202),
            core_concepts: &[
                "Transition from Organic Nature to Self-Consciousness",
                "Formal Laws of Thinking (Denkgesetze)",
                "Content Deprived of Form",
                "Fleeting Infinitesimal Quanta in Speculative Knowing",
            ],
        },
        SectionCoverage {
            heading: "V.A.b Observation of Self-Consciousness: Observational Psychology and Collapse of Environmental Determinism",
            rust_module: "observational::logical_psychological",
            citation: Citation::new(BookPart::Ch5Reason, 110, 118, 202, 206),
            core_concepts: &[
                "Faculties Stuffed into a Sack",
                "Less Interesting than Insects and Mosses",
                "Double Gallery of Images",
                "Ambiguity of 'His World' & Collapse of Psychological Necessity",
                "Individuality Is What Its World Is as Its Own World",
            ],
        },
    ]
}

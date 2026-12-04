//! V.A.a **Observation of Nature** (`V.22–104`, `[M166–M201]`):
//!
//! 1. **Description, Distinguishing Marks, and Classification** (`V.22–29`, `[M166–M170]`):
//!    rejecting bare singular perceptions (*"This penknife is lying next to a
//!    tobacco pouch"*), seeking essential marks (animals' claws and teeth,
//!    plants' sexual threshold), and collapsing into taxonomic chaos because
//!    specificity is inherently transitional.
//! 2. **Empirical Laws, Analogy, and Experiment** (`V.30–36`, `[M170–M173]`):
//!    refuting mere analogical probability for falling stones, refining
//!    resin/glass electricity and acid/base reactions through experiment into
//!    pure concepts and objective universals (**forms of materiality** / *Materien*).
//! 3. **Organic Nature, Teleology (*Zweckmäßigkeit*), and Inner vs. Outer**
//!    (`V.37–53`, `[M173–M180]`): refuting climate/elemental pseudo-laws
//!    (*"major influence"*), grasping the organism as self-preserving real
//!    purpose (isomorphic to self-consciousness), and watching observation
//!    lapse into the static law *"The outer is a manifestation of the inner."*
//! 4. **Sensibility, Irritability, Reproduction & Critique of Quantitative
//!    Pseudo-Laws** (`V.54–79`, `[M180–M190]`): refuting Kielmeyer/Schelling
//!    inverse-proportion pseudo-laws (the hole-and-filling tautology, magnet
//!    polarity parity, intension/extension vacuity), showing anatomy dissects
//!    dead cadavers rather than living processes, and exposing *"bad Latin"*
//!    substitutions for sensuous strength and weakness.
//! 5. **Number, Specific Gravity & Cohesion, Genus vs. Universal Individual
//!    (Earth), and Ahistorical Nature** (`V.80–104`, `[M190–M201]`): showing
//!    why dead number extinguishes life, why parallel inorganic series fail,
//!    constructing the syllogism `Genus — Species/Singular — Earth`, and
//!    proving why **organic nature has no history**, compelling observation to
//!    turn inward to Self-Consciousness.

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerSich, Moment, PhenomenologicalTrace,
    RationalCertainty, SectionCoverage, ShapeOfConsciousness, Sublate, Syllogism, TransitionKind,
};

use super::idealism_and_category::{ForgottenPath, ObservingNatureReady, SimpleCategory};

// ===========================================================================
// Part 1: Description, Distinguishing Marks & Taxonomy (V.22–29, [M166–M170])
// ===========================================================================

/// A candidate datum presented to observational reason (`V.22`, `[M166]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservationCandidate {
    /// Bare sensuous coincidence (e.g., *"This penknife is lying next to a
    /// tobacco pouch"*), rejected by observation as mere perception rather than
    /// a universal observation.
    BareSingularPerception(&'static str),
    /// A datum elevated at least into the form of universality.
    UniversalObservation {
        domain: NaturalKingdom,
        distinguishing_mark: &'static str,
    },
}

/// The three realms of natural classification differentiated by how firmly
/// each sustains self-relatedness (`V.27`, `[M168–M169]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NaturalKingdom {
    /// Animals distinguish *themselves* from the general continuum through
    /// claws and teeth (*existence-for-self*).
    Animal { self_differentiating_weapons: &'static str },
    /// Plants do not attain full existence-for-self, bordering on individuality
    /// at the threshold of sexual division.
    Plant { sexual_division_threshold: bool },
    /// Lower / chemical-mineral bodies: *inert being* and *being-in-relation*
    /// conflict, changing into something else in chemical combination.
    ChemicalInorganic,
}

impl NaturalKingdom {
    /// Whether the entity itself sustains self-relatedness in relation to
    /// otherness (`V.27`, `[M168–M169]`).
    pub const fn sustains_self_in_relation(self) -> bool {
        matches!(self, NaturalKingdom::Animal { .. })
    }
}

/// Contradiction of static descriptive taxonomy (`V.25–29`, `[M167–M170]`):
/// fixed classifications inevitably dissolve into crossovers, exceptions, and
/// chaos because specificity exists truthfully only in *transition* into its
/// counterpart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxonomicChaosContradiction {
    pub rejected_singular_example: &'static str,
    pub breakdown_reason: &'static str,
}

impl fmt::Display for TaxonomicChaosContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Static taxonomy collapses into chaos: {} (having already rejected bare singulars like '{}')",
            self.breakdown_reason, self.rejected_singular_example
        )
    }
}

/// **Descriptive & Taxonomic Observation** (`V.22–29`, `[M166–M170]`):
/// describes things, retains them in memory, and classifies them by essential
/// distinguishing marks (*Merkmale*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescriptiveTaxonomy {
    pub certainty_claim: &'static str,
    pub kingdoms_catalogued: Vec<NaturalKingdom>,
    pub rejected_example: ObservationCandidate,
    ready: ObservingNatureReady,
}

impl DescriptiveTaxonomy {
    /// Begins observation of nature with description and classification (`V.22–27`).
    pub fn begin(ready: ObservingNatureReady) -> Self {
        Self {
            certainty_claim: "Nature can be grasped by describing things and sorting them into \
                              permanent classifications via essential distinguishing marks",
            kingdoms_catalogued: vec![
                NaturalKingdom::Animal {
                    self_differentiating_weapons: "claws and teeth",
                },
                NaturalKingdom::Plant {
                    sexual_division_threshold: true,
                },
                NaturalKingdom::ChemicalInorganic,
            ],
            rejected_example: ObservationCandidate::BareSingularPerception(
                "This penknife is lying next to a tobacco pouch",
            ),
            ready,
        }
    }

    /// Evaluates whether a candidate qualifies as an observation (`V.22`).
    pub fn accepts_as_observation(candidate: &ObservationCandidate) -> bool {
        matches!(candidate, ObservationCandidate::UniversalObservation { .. })
    }
}

impl ShapeOfConsciousness for DescriptiveTaxonomy {
    const NAME: &'static str = "V.A.a.1 Descriptive Taxonomy & Distinguishing Marks";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 22, 29, 166, 170);

    type Certainty = &'static str;
    type Truth = &'static str;
    type Contradiction = TaxonomicChaosContradiction;
    type Next = EmpiricalLawObservation;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let example = match self.rejected_example {
            ObservationCandidate::BareSingularPerception(s) => s,
            ObservationCandidate::UniversalObservation { distinguishing_mark, .. } => {
                distinguishing_mark
            }
        };
        Comparison::Contradiction(TaxonomicChaosContradiction {
            rejected_singular_example: example,
            breakdown_reason: "distinguishing marks are a unity of contraries (specific vs. \
                               universal); classifications overlap, produce crossovers, and lose \
                               specificity into chaotic particularization unless grasped in transition",
        })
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
            "Observational instinct leaves static marks behind and searches for the Law and \
             Concept of transitions (V.29–30)",
        );
        EmpiricalLawObservation::new(self.ready)
    }
}

// ===========================================================================
// Part 2: Empirical Laws, Analogy & Experiment (V.30–36, [M170–M173])
// ===========================================================================

/// Critique of analogical probability in empirical laws (`V.31–32`, `[M170–M171]`):
/// dropping many stones yields at best "maximal probability", which is *nothing*
/// against truth; what actually makes the law true is the conceptual relation
/// of weight/gravity to the Earth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallingStonesAnalogy {
    pub stones_dropped: usize,
    pub inductive_claim: &'static str,
    pub conceptual_ground: &'static str,
}

impl FallingStonesAnalogy {
    /// Returns `false`: probability, however high, never equals truth (`V.32`).
    pub const fn analogy_yields_truth(&self) -> bool {
        false
    }

    /// The genuine dual condition for a law (`V.32`): both evident in phenomena
    /// AND inherently conceptual (weight = essential relation of stone to earth).
    pub const fn true_conceptual_law(&self) -> &'static str {
        self.conceptual_ground
    }
}

/// Experimental purification of electricity (`V.34`, `[M172]`):
/// initially bound to specific bodies (*resin-electricity*, *glass-electricity*),
/// experiment strips away body-attachment to yield pure `Positive` and `Negative`
/// electricity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElectricityDetermination {
    /// Initial sensuous attachment to particular bodies (`V.34`).
    ResinAndGlassAttached,
    /// Experimentally purified conceptual polarity independent of body type (`V.34`).
    PurePositiveAndNegative,
}

/// Experimental purification of acid and base (`V.34`, `[M172–M173]`):
/// unlike a tooth or claw, acid and base cannot subsist in isolation; their
/// nature is relational transition into a neutral product, and even "decided"
/// acids/bases reverse polarity in *synsomates* (mineral amalgamations).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcidBaseStatus {
    /// Naïve isolated-thing view (false: instantly reacts upon contact).
    IsolatedBodyProperty,
    /// Purified universal relationality, relative in synsomates.
    SublativeUniversalPolarity { neutralizes_into_salt: bool },
}

/// A **Form of Materiality** (*Materie*, `V.35–36`, `[M172–M173]`):
/// neither a sensuous body nor a body's property, but a freed predicate —
/// "nonsensuously sensuous", a bodiless yet objectively existent universal
/// (e.g., oxygen, positive/negative electricity, heat).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormOfMateriality {
    pub name: &'static str,
    pub freed_from_particular_body: bool,
    pub ontological_status: &'static str,
}

/// Contradiction of experimental law-observation (`V.33–36`, `[M171–M173]`):
/// while intending to immerse the law deeper in sensuous conditions, experiment
/// actually annuls sensuous thinghood and turns predicates into pure concepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentalSublationContradiction {
    pub intended_empiricism: &'static str,
    pub actual_purification: &'static str,
}

impl fmt::Display for ExperimentalSublationContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Experiment intends '{}' yet actually '{}' — transforming sensuous things \
             into nonsensuously sensuous universals (forms of materiality)",
            self.intended_empiricism, self.actual_purification
        )
    }
}

/// **Observation of Empirical Laws & Experiment** (`V.30–36`, `[M170–M173]`):
/// rejects unobservable "oughts" (`V.30`), moves beyond analogical probability
/// (`V.31–32`), and refines laws via experiment into pure concepts (`V.33–36`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmpiricalLawObservation {
    pub certainty_claim: &'static str,
    pub rejects_unobservable_ought: bool,
    pub falling_stones: FallingStonesAnalogy,
    pub electricity: ElectricityDetermination,
    pub acid_base: AcidBaseStatus,
    pub purified_materialities: Vec<FormOfMateriality>,
    ready: ObservingNatureReady,
}

impl EmpiricalLawObservation {
    fn new(ready: ObservingNatureReady) -> Self {
        Self {
            certainty_claim: "A law's truth consists in sensuous empirical experience confirmed by \
                              experiment and analogical induction",
            rejects_unobservable_ought: true,
            falling_stones: FallingStonesAnalogy {
                stones_dropped: 1_000,
                inductive_claim: "Maximal probability by analogy that stones fall",
                conceptual_ground: "A stone has weight: in gravity it bears an essential \
                                    conceptual relation to the Earth (V.32)",
            },
            electricity: ElectricityDetermination::ResinAndGlassAttached,
            acid_base: AcidBaseStatus::IsolatedBodyProperty,
            purified_materialities: Vec::new(),
            ready,
        }
    }

    /// Runs the experiments of `V.33–36`: strips resin/glass from electricity
    /// and isolated thinghood from acid/base, yielding pure **Forms of
    /// Materiality** (*Materien*).
    pub fn refine_by_experiment(&mut self) {
        self.electricity = ElectricityDetermination::PurePositiveAndNegative;
        self.acid_base = AcidBaseStatus::SublativeUniversalPolarity {
            neutralizes_into_salt: true,
        };
        self.purified_materialities = vec![
            FormOfMateriality {
                name: "Positive and Negative Electricity",
                freed_from_particular_body: true,
                ontological_status: "Nonsensuously sensuous universal (neither resin nor glass)",
            },
            FormOfMateriality {
                name: "Acidity and Alkalinity",
                freed_from_particular_body: true,
                ontological_status: "Sublative relational universal (reversing in synsomates)",
            },
            FormOfMateriality {
                name: "Oxygen and Heat",
                freed_from_particular_body: true,
                ontological_status: "Bodiless yet objectively existent form of materiality",
            },
        ];
    }

    /// Verifies `V.30` (`[M170]`): what "ought" to exist without appearing in
    /// actuality has no rational truth.
    pub const fn validates_unobservable_ought(&self) -> bool {
        !self.rejects_unobservable_ought
    }
}

impl ShapeOfConsciousness for EmpiricalLawObservation {
    const NAME: &'static str = "V.A.a.2 Empirical Laws & Experimental Refinement";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 30, 36, 170, 173);

    type Certainty = &'static str;
    type Truth = Vec<FormOfMateriality>;
    type Contradiction = ExperimentalSublationContradiction;
    type Next = OrganicTeleologyObservation;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(ExperimentalSublationContradiction {
            intended_empiricism: "confirming laws as properties of sensuous bodies by analogy",
            actual_purification: "deleting sensuous thinghood to isolate pure conceptual moments \
                                  and bodiless forms of materiality",
        })
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.refine_by_experiment();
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
            "Pure law freed from sensuousness appears as a new special object: the Organic \
             entity, internally processive and self-sustaining (V.37–38)",
        );
        OrganicTeleologyObservation::new(
            self.ready,
            Moment::preserve("PurifiedMaterialities", self.purified_materialities),
        )
    }
}

// ===========================================================================
// Part 3: Organic Nature, Elemental Pseudo-Laws & Teleology (V.37–53, [M173–M180])
// ===========================================================================

/// External inorganic elemental factors compared against organic forms (`V.39–41`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementalFactor {
    Air,
    Water,
    NorthernLatitude,
    Soil,
}

/// Organic morphological structures naïvely paired with elements (`V.40–41`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganicStructure {
    AvianStructure,
    PiscineStructure,
    ThickHairyPelt,
}

/// Evaluates whether an attempted law carries genuine conceptual necessity (`V.41`, `[M175]`):
/// - `Acid` conceptually entails `Base`; `Positive` entails `Negative`.
/// - `North` does NOT conceptually contain `ThickHairyPelt`, nor `Sea` -> `PiscineStructure`,
///   nor `Air` -> `AvianStructure` (hence land animals with avian or piscine traits!).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElementalLawVerdict {
    /// Mere superficial correlation reduced to the clueless phrase `"major influence"`
    /// (*großer Einfluß*, `V.40`) and hovering external teleology (`V.42`).
    SuperficialMajorInfluence {
        element: ElementalFactor,
        structure: OrganicStructure,
        counterexample_possible: bool,
        reason: &'static str,
    },
}

/// Tests an organic-elemental correlation against Hegel's conceptual-containment
/// criterion (`V.40–41`, `[M174–M175]`).
pub fn test_elemental_organic_law(
    element: ElementalFactor,
    structure: OrganicStructure,
) -> ElementalLawVerdict {
    let reason = match (element, structure) {
        (ElementalFactor::NorthernLatitude, OrganicStructure::ThickHairyPelt) => {
            "The concept 'thick, hairy pelt' is not contained in the concept 'north'"
        }
        (ElementalFactor::Water, OrganicStructure::PiscineStructure) => {
            "The concept 'piscine structure' is not contained in the concept 'sea'"
        }
        (ElementalFactor::Air, OrganicStructure::AvianStructure) => {
            "The concept 'avian structure' is not contained in the concept 'air'"
        }
        _ => "Element and organic structure remain mutually independent and indifferent",
    };
    ElementalLawVerdict::SuperficialMajorInfluence {
        element,
        structure,
        counterexample_possible: true,
        reason,
    }
}

/// **Immanent Teleology** (*Zweckmäßigkeit* / real purpose itself, `V.43–50`, `[M175–M179]`):
/// unlike inorganic acid/base (which vanishes in interaction), the organism
/// sustains itself in relation to otherness: cause and effect coalesce, its
/// end is already its beginning, and in acting it returns solely into itself —
/// structurally identical to Self-Consciousness (`V.46`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmanentTeleology {
    pub initiating_moment: &'static str,
    pub resulting_moment: &'static str,
    pub isomorphic_to_self_consciousness: bool,
}

impl ImmanentTeleology {
    /// Constructs the self-reintegrative teleological circle of the organism (`V.43–46`).
    pub const fn self_preserving_organism() -> Self {
        Self {
            initiating_moment: "Self-preserving living organism (end in itself)",
            resulting_moment: "Self-preserving living organism (end in itself)",
            isomorphic_to_self_consciousness: true,
        }
    }

    /// Verifies that the end produced is identical to what initiated the action (`V.43, V.45`).
    pub fn end_equals_beginning(&self) -> bool {
        self.initiating_moment == self.resulting_moment
    }
}

/// Contradiction of observational teleology (`V.46–53`, `[M176–M180]`):
/// observational reason actually *finds itself* (real purpose) in the living
/// organism, yet makes a *distinction without a difference*, projecting purpose
/// outside the organism into `"some other form of intelligence"` and lapsing
/// from Concept into the representational dualism of **Inner and Outer**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeleologyObservationContradiction {
    pub elemental_laws_failed: bool,
    pub projects_purpose_into_alien_mind: bool,
    pub resulting_representational_law: &'static str,
}

impl fmt::Display for TeleologyObservationContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Observational instinct finds its own self-reintegrative purpose in the organism \
             yet makes a distinction without a difference, projecting purpose into 'some other \
             form of intelligence' and lapsing into '{}'",
            self.resulting_representational_law
        )
    }
}

/// **Organic Nature & Teleology Observation** (`V.37–53`, `[M173–M180]`):
/// moves from failed climate-element correlations to real immanent purpose,
/// then lapses into the representational law `"The outer is a manifestation of
/// the inner"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganicTeleologyObservation {
    pub certainty_claim: &'static str,
    pub climate_tests: Vec<ElementalLawVerdict>,
    pub teleology: ImmanentTeleology,
    ready: ObservingNatureReady,
    materialities: Moment<Vec<FormOfMateriality>>,
}

impl OrganicTeleologyObservation {
    fn new(
        ready: ObservingNatureReady,
        materialities: Moment<Vec<FormOfMateriality>>,
    ) -> Self {
        Self {
            certainty_claim: "Organic nature obeys laws relating organism to inorganic elements \
                              or expressing an external teleology",
            climate_tests: vec![
                test_elemental_organic_law(
                    ElementalFactor::Air,
                    OrganicStructure::AvianStructure,
                ),
                test_elemental_organic_law(
                    ElementalFactor::Water,
                    OrganicStructure::PiscineStructure,
                ),
                test_elemental_organic_law(
                    ElementalFactor::NorthernLatitude,
                    OrganicStructure::ThickHairyPelt,
                ),
            ],
            teleology: ImmanentTeleology::self_preserving_organism(),
            ready,
            materialities,
        }
    }
}

impl ShapeOfConsciousness for OrganicTeleologyObservation {
    const NAME: &'static str = "V.A.a.3 Organic Teleology (Zweckmäßigkeit) & Inner/Outer";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 37, 53, 173, 180);

    type Certainty = &'static str;
    type Truth = ImmanentTeleology;
    type Contradiction = TeleologyObservationContradiction;
    type Next = OrganicInnerOuterLaws;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(TeleologyObservationContradiction {
            elemental_laws_failed: !self.climate_tests.is_empty(),
            projects_purpose_into_alien_mind: true,
            resulting_representational_law: "The outer is a manifestation of the inner",
        })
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
            "Observation recasts immanent organic unity into the law 'The outer is a manifestation \
             of the inner' (Sensibility, Irritability, Reproduction vs. anatomical systems) (V.52–58)",
        );
        OrganicInnerOuterLaws::new(
            self.ready,
            self.materialities,
            Moment::preserve("ImmanentTeleology", self.teleology),
        )
    }
}

// ===========================================================================
// Part 4: Sensibility, Irritability, Reproduction & Quantitative Critique
// (V.54–79, [M180–M190])
// ===========================================================================

/// The three simplex fluid "properties" of the organic inner (`V.56–57`, `[M180–M181]`):
/// derived directly from self-purpose, fully developed in animals (whereas
/// plants remain at the simplex concept without developing sensibility/irritability).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganicProperty {
    /// Simplex conceptual internal reflexivity, all-pervasive fluidity (`V.57`).
    Sensibility,
    /// Organic elasticity: capacity to react while reflecting into self, turning
    /// abstract self-relatedness into being-for-other (`V.57`).
    Irritability,
    /// Real organic concept: action of the whole turning back into itself,
    /// generating its own parts or reproducing another whole individual/species (`V.57`).
    Reproduction,
}

/// The three anatomical systems purported to embody the three inner properties
/// (`V.58`, `[M181]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnatomicalSystem {
    NervousSystem,
    MuscularSystem,
    VisceralSystem,
}

impl OrganicProperty {
    /// Returns the purported anatomical correlate from `V.58`, while noting
    /// that `V.70–71` refutes reducing living fluid processes to dead anatomy.
    pub const fn purported_anatomical_correlate(self) -> AnatomicalSystem {
        match self {
            OrganicProperty::Sensibility => AnatomicalSystem::NervousSystem,
            OrganicProperty::Irritability => AnatomicalSystem::MuscularSystem,
            OrganicProperty::Reproduction => AnatomicalSystem::VisceralSystem,
        }
    }
}

/// A Kielmeyer/Schelling-style quantitative pseudo-law attempting to correlate
/// organic inner moments numerically (`V.62–67`, `[M182–M185]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuantitativePseudoLaw {
    /// `"Quantitatively, sensibility and irritability are inversely related"` (`V.64`).
    InverseProportionSensibilityIrritability {
        sensibility_level: u32,
        irritability_level: u32,
    },
    /// `"As extension decreases, intension increases (and vice versa)"` (`V.65–66`).
    IntensionExtensionSwap,
    /// Attempting to oppose `Reproduction` quantitatively to `Sensibility` or
    /// `Irritability` (`V.67`).
    ReproductionContrast(OrganicProperty),
}

/// Exact Hegelian refutation of a [`QuantitativePseudoLaw`] (`V.62–67`, `[M182–M185]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuantitativeLawRefutation {
    /// `V.64–65`: collapses into the **Hole-and-Filling Tautology** (*"The size
    /// of a hole increases as we take away what it's filled with"* = *"As
    /// magnitude increases, it increases"*); like number `n`, north/south magnet
    /// poles, or `+`/`-` charge, both organic factors belong to one content and
    /// increase or diminish *together*!
    HoleAndFillingTautologyAndPolarityParity {
        tautology: &'static str,
        polarity_parity: &'static str,
        unified_magnitude: u32,
    },
    /// `V.65–66`: conceptually vacuous formal game — real intension is exactly
    /// as great as extension, losing all specific organic content.
    VacuousFormalGame(&'static str),
    /// `V.67`: reproduction does not stand in polar opposition to sensibility
    /// or irritability, so even the semblance of a law cannot arise.
    NoPolarOppositionPossible(&'static str),
}

impl QuantitativePseudoLaw {
    /// Exposes the logical bankruptcy of attempting quantitative organic laws
    /// (`V.62–67`, `[M182–M185]`).
    pub fn refute(&self) -> QuantitativeLawRefutation {
        match *self {
            QuantitativePseudoLaw::InverseProportionSensibilityIrritability {
                sensibility_level,
                irritability_level,
            } => {
                // V.62, V.64-65: the real content and quantity of both organic moments
                // are indivisible; increasing the organism's magnitude increases BOTH
                // factors together (just like a magnet's north and south poles).
                let unified_magnitude = sensibility_level.max(irritability_level);
                QuantitativeLawRefutation::HoleAndFillingTautologyAndPolarityParity {
                    tautology: "The size of a hole increases as we take away what it's filled with \
                                (or in direct proportion to filling removed) = 'As magnitude increases, \
                                it increases'",
                    polarity_parity: "As a magnet's north and south poles or +/- electric charge \
                                      are equal in magnitude, sensibility and irritability are \
                                      indivisible conceptual factors that rise and fall together",
                    unified_magnitude,
                }
            }
            QuantitativePseudoLaw::IntensionExtensionSwap => {
                QuantitativeLawRefutation::VacuousFormalGame(
                    "Real intension is exactly as great as extension; this trivial formal game \
                     loses all specific organic content and can be played with anything (V.65–66)",
                )
            }
            QuantitativePseudoLaw::ReproductionContrast(_) => {
                QuantitativeLawRefutation::NoPolarOppositionPossible(
                    "Reproduction is the unity of reflexivity and reaction rather than a polar \
                     opposite of sensibility or irritability; even the semblance of a law is precluded (V.67)",
                )
            }
        }
    }
}

/// Critique of translating sensuous observations into pseudo-conceptual jargon
/// (`V.78–79`, `[M189–M190]`): replacing `"strong muscles"` with `"high muscular
/// irritability"` or `"extreme weakness"` with `"exponentially increased
/// sensitivity"` translates the sensuous not into the Concept, but into
/// *"Latin (and bad Latin at that)"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadLatinCritique {
    pub sensuous_description: &'static str,
    pub bad_latin_disguise: &'static str,
    pub conceptual_advance: bool,
}

impl BadLatinCritique {
    /// Constructs the two examples explicitly satirized by Hegel in `V.78`.
    pub fn hegelian_examples() -> [Self; 2] {
        [
            Self {
                sensuous_description: "strong muscles (great muscular strength)",
                bad_latin_disguise: "high muscular irritability",
                conceptual_advance: false,
            },
            Self {
                sensuous_description: "extreme weakness (slightness of strength)",
                bad_latin_disguise: "high sensitivity / exponentially increased reactivity",
                conceptual_advance: false,
            },
        ]
    }
}

/// Critique of anatomical localization (`V.70–72`, `[M186–M187]`):
/// fixed anatomical systems belong to *cadavers*, not to living organisms;
/// anatomy presents far more than three systems, and living organic moments
/// are pervasive fluid processes rather than isolated physical boxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnatomyCadaverCritique {
    pub anatomical_systems_exceed_three: bool,
    pub cadaver_not_living_process: &'static str,
}

/// Contradiction destroying inner-outer organic laws (`V.60–79`, `[M182–M190]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganicLawCollapse {
    pub quantitative_refutation: QuantitativeLawRefutation,
    pub anatomy_critique: AnatomyCadaverCritique,
    pub bad_latin_examples: [BadLatinCritique; 2],
}

impl fmt::Display for OrganicLawCollapse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Organic inner/outer laws collapse: quantitative inverse proportions reduce to \
             hole-and-filling tautology, anatomy dissects lifeless cadavers ({}), and \
             'high irritability/sensitivity' is merely bad Latin for strong/weak",
            self.anatomy_critique.cadaver_not_living_process
        )
    }
}

/// **Inner-Outer Organic Laws** (`V.54–79`, `[M180–M190]`):
/// attempts to formulate laws correlating `Sensibility`, `Irritability`, and
/// `Reproduction` either quantitatively with one another or structurally with
/// anatomical systems (`Nervous`, `Muscular`, `Visceral`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganicInnerOuterLaws {
    pub certainty_claim: &'static str,
    pub properties: [OrganicProperty; 3],
    pub quantitative_test: QuantitativePseudoLaw,
    pub reproduction_test: QuantitativePseudoLaw,
    ready: ObservingNatureReady,
    materialities: Moment<Vec<FormOfMateriality>>,
    teleology: Moment<ImmanentTeleology>,
}

impl OrganicInnerOuterLaws {
    fn new(
        ready: ObservingNatureReady,
        materialities: Moment<Vec<FormOfMateriality>>,
        teleology: Moment<ImmanentTeleology>,
    ) -> Self {
        Self {
            certainty_claim: "The outer is a manifestation of the inner: Sensibility, Irritability, \
                              and Reproduction obey quantitative laws and map onto Nervous, Muscular, \
                              and Visceral anatomical systems",
            properties: [
                OrganicProperty::Sensibility,
                OrganicProperty::Irritability,
                OrganicProperty::Reproduction,
            ],
            quantitative_test: QuantitativePseudoLaw::InverseProportionSensibilityIrritability {
                sensibility_level: 8,
                irritability_level: 2,
            },
            reproduction_test: QuantitativePseudoLaw::ReproductionContrast(
                OrganicProperty::Sensibility,
            ),
            ready,
            materialities,
            teleology,
        }
    }
}

impl ShapeOfConsciousness for OrganicInnerOuterLaws {
    const NAME: &'static str = "V.A.a.4 Organic Inner/Outer Laws (Sensibility, Irritability, Reproduction)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 54, 79, 180, 190);

    type Certainty = &'static str;
    type Truth = &'static str;
    type Contradiction = OrganicLawCollapse;
    type Next = EarthAndGenusObservation;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(OrganicLawCollapse {
            quantitative_refutation: self.quantitative_test.refute(),
            anatomy_critique: AnatomyCadaverCritique {
                anatomical_systems_exceed_three: true,
                cadaver_not_living_process: "anatomical systems fixate lifeless cadaver parts, \
                                             whereas organic moments exist only as all-pervasive \
                                             flowing processes (V.70–72)",
            },
            bad_latin_examples: BadLatinCritique::hegelian_examples(),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            self.certainty_claim,
            contradiction,
            "Organic law-framing collapses; observation examines the outer by itself via Number, \
             inorganic Specific Gravity & Cohesion, and the Genus–Earth syllogism (V.80–104)",
        );
        EarthAndGenusObservation::new(self.ready, self.materialities, self.teleology)
    }
}

// ===========================================================================
// Part 5: Outer by Itself, Number, Specific Gravity/Cohesion, Genus vs. Earth
// (V.80–104, [M190–M201])
// ===========================================================================

/// Contrast between the inner of the inner (restless Concept) and the inner of
/// the outer (lifeless **Number**, `V.84–85`, `[M192–M193]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberVsLife {
    pub life_stream_motto: &'static str,
    pub inner_of_inner: &'static str,
    pub inner_of_outer: &'static str,
    pub bridges_chasm_to_living_forms: bool,
}

/// Inorganic test of correlating **Specific Gravity** with **Cohesion** and
/// scattered sense-properties (`V.86–93`, `[M192–M196]`):
/// - Dynamically (`V.89–90`): higher specific gravity does NOT resist process;
///   intensivity without extension is a vacuous abstraction.
/// - Statically (`V.91–93`): parallel numerical series fail because a bare heap
///   of properties (shape, color, hardness, toughness) gives no conceptual sign
///   of which are positive/negative or how they compose an equation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecificGravityCohesionCritique {
    pub specific_gravity_inner: AnSich<&'static str>,
    pub cohesion_and_bundle: &'static str,
    pub dynamic_resistance_holds: bool,
    pub parallel_numerical_series_holds: bool,
}

impl SpecificGravityCohesionCritique {
    /// Evaluates the attempted inorganic inner/outer correlation (`V.87–93`).
    pub const fn evaluate() -> Self {
        Self {
            specific_gravity_inner: AnSich::new("Specific gravity (inert numerical self-relatedness)"),
            cohesion_and_bundle: "Cohesion, shape, color, hardness, toughness (scattered heap)",
            dynamic_resistance_holds: false,
            parallel_numerical_series_holds: false,
        }
    }
}

/// The syllogism of organic embodiment (`V.94–101`, `[M196–M199]`):
/// - Extreme 1: **Organic Genus** (*Gattung*, universal life dividing via lifeless number)
/// - Mean: **Species & Singular Individual**
/// - Extreme 2: **Universal Individual — Earth** (*die Erde*, planetary elemental
///   negativity exercising violence over the genus's orderly divisions, rendering
///   them sporadic and abortive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarthGenusSyllogism {
    pub syllogism: Syllogism<&'static str, &'static str, &'static str>,
    pub earth_disrupts_genus_order: bool,
    pub organic_nature_has_history: bool,
}

impl EarthGenusSyllogism {
    /// Constructs the syllogism of `V.100–102` (`[M198–M200]`).
    pub const fn construct() -> Self {
        Self {
            syllogism: Syllogism::new(
                "Organic Genus (universal life, bereft of intelligence, splitting via number)",
                "Species & Singular Living Individual (unmediated plunge into individuality)",
                "Universal Individual: Earth (elemental planetary negativity disrupting genus order)",
            ),
            earth_disrupts_genus_order: true,
            organic_nature_has_history: false,
        }
    }
}

/// Final breakdown of Observation of Nature (`V.101–104`, `[M198–M201]`):
/// unlike Spirit (which possesses a self-systematizing mean in World History),
/// **organic nature has no history**; observation degenerates into `"major
/// influence"`, clever remarks, `"interesting connections"`, and childish good
/// intentions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AhistoricalNatureContradiction {
    pub number_extinguishes_life: bool,
    pub specific_gravity_series_failed: bool,
    pub nature_lacks_history: &'static str,
    pub reduced_to_clever_remarks: &'static str,
}

impl fmt::Display for AhistoricalNatureContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Observation of Nature exhausts itself: {}; observation can get no further than {}",
            self.nature_lacks_history, self.reduced_to_clever_remarks
        )
    }
}

/// **Observation of Outer Embodiment, Inorganic Series, Genus & Earth**
/// (`V.80–104`, `[M190–M201]`): the culmination and collapse of V.A.a.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarthAndGenusObservation {
    pub certainty_claim: &'static str,
    pub number_vs_life: NumberVsLife,
    pub specific_gravity_critique: SpecificGravityCohesionCritique,
    pub earth_genus_syllogism: EarthGenusSyllogism,
    ready: ObservingNatureReady,
    materialities: Moment<Vec<FormOfMateriality>>,
    teleology: Moment<ImmanentTeleology>,
}

/// Handoff token produced at the end of **V.A.a Observation of Nature** (`V.104`)
/// entering **V.A.b Logical and Psychological Laws** (`V.105`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfConsciousnessObservationReady {
    pub rational_certainty: Moment<RationalCertainty>,
    pub simple_category: Moment<SimpleCategory>,
    pub forgotten_path: Moment<ForgottenPath>,
    pub purified_materialities: Moment<Vec<FormOfMateriality>>,
    pub immanent_teleology: Moment<ImmanentTeleology>,
    pub nature_lacked_self_divergent_genus: bool,
    pub inward_turn_to_self_consciousness: FuerSich<&'static str>,
}

impl EarthAndGenusObservation {
    fn new(
        ready: ObservingNatureReady,
        materialities: Moment<Vec<FormOfMateriality>>,
        teleology: Moment<ImmanentTeleology>,
    ) -> Self {
        Self {
            certainty_claim: "Nature's outer physical embodiment exhibits rational numerical laws \
                              in specific gravity/cohesion and an internally grounded system of \
                              organic genera",
            number_vs_life: NumberVsLife {
                life_stream_motto: "It makes no difference to the stream of life what manner of mills it drives (V.83)",
                inner_of_inner: "Restlessly abstractive Concept",
                inner_of_outer: "Serenely universal, inert Number (extinguishing all process)",
                bridges_chasm_to_living_forms: false,
            },
            specific_gravity_critique: SpecificGravityCohesionCritique::evaluate(),
            earth_genus_syllogism: EarthGenusSyllogism::construct(),
            ready,
            materialities,
            teleology,
        }
    }
}

impl ShapeOfConsciousness for EarthAndGenusObservation {
    const NAME: &'static str = "V.A.a.5 Number, Specific Gravity, Genus & Universal Individual (Earth)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 80, 104, 190, 201);

    type Certainty = &'static str;
    type Truth = EarthGenusSyllogism;
    type Contradiction = AhistoricalNatureContradiction;
    type Next = SelfConsciousnessObservationReady;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(AhistoricalNatureContradiction {
            number_extinguishes_life: !self.number_vs_life.bridges_chasm_to_living_forms,
            specific_gravity_series_failed: !self
                .specific_gravity_critique
                .parallel_numerical_series_holds,
            nature_lacks_history: "Organic nature has no history: it plunges directly from universal \
                                   life into random singularization under the elemental violence of Earth (V.101–102)",
            reduced_to_clever_remarks: "'major influence', clever remarks, 'interesting connections', \
                                        and childish good intentions (V.104)",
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
            "Freely functioning conceptual being with fully developed individuality exists only \
             in Self-Consciousness; observation turns inward to Logical and Psychological Laws (V.104–105)",
        );
        SelfConsciousnessObservationReady {
            rational_certainty: self.ready.rational_certainty,
            simple_category: self.ready.simple_category,
            forgotten_path: self.ready.forgotten_path,
            purified_materialities: self.materialities,
            immanent_teleology: self.teleology,
            nature_lacked_self_divergent_genus: true,
            inward_turn_to_self_consciousness: FuerSich::new(
                "Observe freely functioning Concept as it exists in Self-Consciousness itself",
            ),
        }
    }
}

impl Sublate<SelfConsciousnessObservationReady> for EarthAndGenusObservation {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SelfConsciousnessObservationReady {
        self.experience(trace)
    }
}

/// Executes the complete dialectical movement of **V.A.a Observation of Nature**
/// (`V.22–104`, `[M166–M201]`).
pub fn run(
    input: ObservingNatureReady,
    trace: &mut PhenomenologicalTrace,
) -> SelfConsciousnessObservationReady {
    let taxonomy = DescriptiveTaxonomy::begin(input);
    let empirical = taxonomy.experience(trace);
    let teleology = empirical.experience(trace);
    let inner_outer = teleology.experience(trace);
    let earth_genus = inner_outer.experience(trace);
    earth_genus.sublate(trace)
}

/// Paragraph coverage for **V.A.a Observation of Nature** (`V.22–104`, `[M166–M201]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.A.a Observation of Nature: Description, Distinguishing Marks, and Taxonomy",
            rust_module: "observational::nature",
            citation: Citation::new(BookPart::Ch5Reason, 22, 29, 166, 170),
            core_concepts: &[
                "Description vs. Bare Singular Perception",
                "Distinguishing Marks (Claws and Teeth)",
                "Animals, Plants, and Chemical Bodies",
                "Collapse of Static Taxonomy into Transition",
            ],
        },
        SectionCoverage {
            heading: "V.A.a Observation of Nature: Empirical Laws, Analogy, and Experimental Refinement into Pure Concepts",
            rust_module: "observational::nature",
            citation: Citation::new(BookPart::Ch5Reason, 30, 36, 170, 173),
            core_concepts: &[
                "Rejection of Unobservable Ought",
                "Critique of Analogical Probability (Falling Stones)",
                "Experiment Refining Resin/Glass Electricity & Acid/Base",
                "Forms of Materiality (Materien)",
            ],
        },
        SectionCoverage {
            heading: "V.A.a Observation of Nature: Organic Nature, Elemental Pseudo-Laws, Immanent Teleology, and Inner vs. Outer",
            rust_module: "observational::nature",
            citation: Citation::new(BookPart::Ch5Reason, 37, 53, 173, 180),
            core_concepts: &[
                "Organic Self-Preservation",
                "Critique of Climate/Element Pseudo-Laws ('Major Influence')",
                "Immanent Teleology (Zweckmäßigkeit)",
                "Isomorphism with Self-Consciousness",
                "Law: The Outer Is a Manifestation of the Inner",
            ],
        },
        SectionCoverage {
            heading: "V.A.a Observation of Nature: Sensibility, Irritability, Reproduction, Anatomical Systems, and Critique of Quantitative Pseudo-Laws",
            rust_module: "observational::nature",
            citation: Citation::new(BookPart::Ch5Reason, 54, 79, 180, 190),
            core_concepts: &[
                "Sensibility, Irritability, Reproduction",
                "Nervous, Muscular, Visceral Systems",
                "Hole-and-Filling Tautology & Magnet Polarity Parity",
                "Anatomy of Cadavers vs. Living Processes",
                "Bad Latin Substitution Critique",
            ],
        },
        SectionCoverage {
            heading: "V.A.a Observation of Nature: Number, Specific Gravity and Cohesion, Genus vs. Universal Individual (Earth), and Ahistorical Nature",
            rust_module: "observational::nature",
            citation: Citation::new(BookPart::Ch5Reason, 80, 104, 190, 201),
            core_concepts: &[
                "Stream of Life vs. Dead Number",
                "Specific Gravity and Cohesion Critique",
                "Genus — Species/Singular — Universal Individual (Earth)",
                "Organic Nature Has No History",
            ],
        },
    ]
}

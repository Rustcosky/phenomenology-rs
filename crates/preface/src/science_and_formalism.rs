//! # Critique of Prefatory Summaries, Edifying Intuitionism, and Monochromatic Formalism
//!
//! Covers **Preface ¶1–19 `[M3–M13]`**:
//! - Why prefatory statements of purpose, motives, bare results, and rivalry with other
//!   systems are incongruous with philosophical truth (`P.1–5`, `[M3–M5]`).
//! - The **bud / blossom / fruit** organic unity of philosophical systems (`P.3`, `[M4]`)
//!   and philosophy's transition from "love of knowledge" to **actual knowing** (`P.6–7`, `[M5–M6]`).
//! - Immanent critique of **edifying intuitionism** (*Erbauung*), prophetic murk, contempt for
//!   definiteness (*horos*), vacant depth, and wisdom given in sleep (`P.8–12`, `[M6–M9]`).
//! - The **birth-time of a new era** (qualitative leap of a child's first breath, flash of dawn),
//!   **acorn vs. mighty oak**, and the legitimate demand for **exoteric, intelligible science**
//!   accessible to the Understanding (`P.13–16`, `[M9–M12]`).
//! - Immanent critique of **monochromatic formalism** (*A = A*, "the night in which all cows
//!   are black") and transition to the speculative standpoint (`P.17–19`, `[M12–M13]`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind,
};

// ---------------------------------------------------------------------------
// P.1–5 [M3–M5]: Prefatory Standpoint & Bud / Blossom / Fruit Organic Unity
// ---------------------------------------------------------------------------

/// What a conventional preface offers in place of actual philosophical execution
/// (`P.1–4`, `[M3–M5]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefatorySummary {
    /// Stated aim (*Zweck*), which by itself is a "lifeless generality" (`P.4`).
    pub bare_purpose: String,
    /// Directional bent (*Tendenz*), an "as yet unrealized impetus" (`P.4`).
    pub unrealized_impetus: String,
    /// Detached conclusion (*Resultat*), the "corpse that purpose and impetus left behind" (`P.4`).
    pub bare_result: String,
    /// Variance from rival systems, which only delimits where a work *leaves off* (`P.3–4`).
    pub rival_variance: String,
    /// Whether the preface confuses this overview with actual scientific knowing (`P.2, P.4`).
    pub mistaken_for_actual_knowing: bool,
}

/// The three levels of intellectual engagement ranked by Hegel (`P.5`, `[M5]`):
/// passing judgment is easiest, comprehension harder, explication hardest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EngagementDifficulty {
    /// Passing external judgment on something of substance (easiest — strays beyond the matter).
    PassingJudgment = 1,
    /// Comprehending the matter itself (harder — abides in the matter).
    Comprehending = 2,
    /// Combining judgment with comprehension to effectively explicate it (hardest).
    Explication = 3,
}

/// The immanent deficiency exposed in the [`PrefatoryStandpoint`] (`P.1–5`, `[M3–M5]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefatoryContradiction {
    /// Philosophy abides in universality encompassing the particular, yet a preface treats
    /// it nonconceptually like an anatomical aggregate of inanimate nerves and muscles (`P.2`).
    LifelessGeneralityAndCorpse {
        purpose: String,
        result: String,
        variance_delimits_only_outside: String,
    },
}

impl fmt::Display for PrefatoryContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrefatoryContradiction::LifelessGeneralityAndCorpse {
                purpose,
                result,
                variance_delimits_only_outside,
            } => write!(
                f,
                "Bare purpose '{}' is a lifeless generality, bare result '{}' is a corpse \
                 detached from its becoming, and variance '{}' marks only where the work leaves off",
                purpose, result, variance_delimits_only_outside
            ),
        }
    }
}

/// The standpoint that seeks philosophical truth in prefatory summaries, bare results,
/// and external refutations of rival systems (`P.1–5`, `[M3–M5]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefatoryStandpoint {
    summary: PrefatorySummary,
}

impl PrefatoryStandpoint {
    /// Constructs a conventional prefatory standpoint claiming its summary suffices.
    pub fn new(summary: PrefatorySummary) -> Self {
        Self { summary }
    }

    /// Evaluates the relative difficulty of judgment, comprehension, and explication (`P.5`).
    pub const fn rank_activity(activity: EngagementDifficulty) -> &'static str {
        match activity {
            EngagementDifficulty::PassingJudgment => {
                "easiest: strays beyond the matter and remains wrapped up in itself"
            }
            EngagementDifficulty::Comprehending => {
                "harder: dwells with and becomes absorbed in the matter itself"
            }
            EngagementDifficulty::Explication => {
                "hardest: combines judgment with comprehension in scientific exposition"
            }
        }
    }
}

impl ShapeOfConsciousness for PrefatoryStandpoint {
    const NAME: &'static str = "Prefatory Standpoint (Purpose, Bare Result, External Variance)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 1, 5, 3, 5);

    type Certainty = PrefatorySummary;
    type Truth = OrganicUnfolding;
    type Contradiction = PrefatoryContradiction;
    type Next = OrganicUnfolding;

    fn certainty(&self) -> &Self::Certainty {
        &self.summary
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.summary.mistaken_for_actual_knowing {
            Comparison::Contradiction(PrefatoryContradiction::LifelessGeneralityAndCorpse {
                purpose: self.summary.bare_purpose.clone(),
                result: self.summary.bare_result.clone(),
                variance_delimits_only_outside: self.summary.rival_variance.clone(),
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => {
                "Recognized as merely the bare beginning of cultivation (P.6)".to_string()
            }
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            format!(
                "Purpose '{}', result '{}', variance '{}'",
                self.summary.bare_purpose, self.summary.bare_result, self.summary.rival_variance
            ),
            contradiction,
            "Truth is the result together with its becoming; diverse systems are fluid moments of one organic whole",
        );

        OrganicUnfolding::from_bud(Moment::preserve(
            "IntroductoryCultivation",
            self.summary.bare_purpose,
        ))
    }
}

/// The **bud** (*Knospe*) — initial phase of the plant's life (`P.3`, `[M4]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bud {
    pub latent_vitality: &'static str,
}

/// The **blossom** (*Blüte*) — bursts forth as the bud vanishes; conventional opinion
/// calls this a "refutation" of the bud (`P.3`, `[M4]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blossom {
    pub superseded_bud: Moment<Bud>,
    pub unfolding_form: &'static str,
}

/// The **fruit** (*Frucht*) — appears as the blossom fades; conventional opinion calls the
/// blossom a "false" presence supplanted by the fruit (`P.3`, `[M4]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fruit {
    pub superseded_bud: Moment<Bud>,
    pub superseded_blossom: Moment<&'static str>,
    pub mature_truth: &'static str,
}

impl DeterminateNegation for Bud {
    type Negated = Blossom;

    fn determinate_negate(self) -> Self::Negated {
        Blossom {
            superseded_bud: Moment::preserve("Bud", self),
            unfolding_form: "blossom bursting forth through the vanishing of the bud",
        }
    }
}

impl DeterminateNegation for Blossom {
    type Negated = Fruit;

    fn determinate_negate(self) -> Self::Negated {
        Fruit {
            superseded_bud: self.superseded_bud,
            superseded_blossom: Moment::preserve("Blossom", self.unfolding_form),
            mature_truth: "fruit realizing the organic unity of bud and blossom",
        }
    }
}

/// The organic unity of philosophical systems and philosophy's elevation from
/// "love of knowledge" (*Philosophie*) to **actual knowing** (*wirkliches Wissen*)
/// (`P.3, P.6–7`, `[M4–M6]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganicUnfolding {
    /// Legitimate introductory role of general principles at the beginning of cultivation (`P.6`).
    pub introductory_cultivation: Moment<String>,
    /// The completed organic plant cycle proving mutual necessity of mutually displacing phases (`P.3`).
    pub fruit: Fruit,
    /// Whether inner conceptual necessity coincides with outer historical necessity (`P.7`).
    pub inner_equals_outer_necessity: bool,
}

impl OrganicUnfolding {
    /// Enacts `Bud -> Blossom -> Fruit` by determinate negation (`P.3`, `[M4]`) and affirms
    /// the scientific aim of transforming love of wisdom into actual knowing (`P.7`, `[M6]`).
    pub fn from_bud(introductory_cultivation: Moment<String>) -> Self {
        let bud = Bud {
            latent_vitality: "initial systemic principle",
        };
        let blossom = bud.determinate_negate();
        let fruit = blossom.determinate_negate();
        Self {
            introductory_cultivation,
            fruit,
            inner_equals_outer_necessity: true,
        }
    }

    /// Returns all three equally necessary moments whose fluidity constitutes the life of the whole.
    pub fn equally_necessary_moments(&self) -> [&'static str; 3] {
        [
            self.fruit.superseded_bud.get().latent_vitality,
            self.fruit.superseded_blossom.get(),
            self.fruit.mature_truth,
        ]
    }
}

impl Sublate<EdifyingIntuitionism> for OrganicUnfolding {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> EdifyingIntuitionism {
        trace.record(
            Citation::new(BookPart::Preface, 6, 7, 5, 6),
            TransitionKind::Sublation,
            "Philosophy Advancing to Actual Knowing",
            "Truth exists in its true embodiment solely in a scientific system (element of conceptualization)",
            "Confronts a prevalent contemporary demand for immediate intuition, feeling, and edification",
            "Encounters Edifying Intuitionism to vindicate conceptual Science against prophetic murk",
        );

        EdifyingIntuitionism::new(
            Moment::preserve("ScientificSystemGoal", self),
            HistoricalGazeShift::DestituteDesertWanderer,
            false,
        )
    }
}

// ---------------------------------------------------------------------------
// P.8–12 [M6–M9]: Edifying Intuitionism vs. Conceptual Science
// ---------------------------------------------------------------------------

/// The historical oscillation of Spirit's gaze between heaven and earth (`P.10`, `[M8]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoricalGazeShift {
    /// Earlier age: heaven richly provisioned with imagery; everything hung by a luminous thread to the Beyond.
    HeavenlyThreadOfLight,
    /// Rise of modern "experience": Spirit's eye forcibly turned and held to the mundane here-and-now.
    ForciblyHeldToMundaneExperience,
    /// Present age: sensibility so mired in the mundane that Spirit, like a wanderer in the desert
    /// thirsting for a simple drink of water, longs for the barest feeling of the divine.
    DestituteDesertWanderer,
}

/// Evaluates whether a claimed "depth" is genuine conceptual disclosure or vacant intensity
/// (`P.12`, `[M9]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepthMeasurement {
    /// Whether definiteness (*horos*) and measure are respected.
    pub respects_horos: bool,
    /// Extent to which Spirit dares to extend and expend itself in disclosure (*Auslegung*).
    pub disclosure_scope: usize,
}

impl DepthMeasurement {
    /// "The power of spirit is only as great as its expression, its depth only as deep as it
    /// dares to extend and expend itself in disclosing what it is" (`P.12`).
    pub const fn is_vacant_depth(&self) -> bool {
        !self.respects_horos || self.disclosure_scope == 0
    }
}

/// Immanent breakdown of edifying intuitionism (`P.8–12`, `[M6–M9]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdificationContradiction {
    /// Seeking edification instead of insight scorns measure (*horos*), reduces depth to
    /// contentless intensity (superficiality), ascribes arbitrary personal caprice to God,
    /// and brings forth mere **dreams** in sleep (`P.11–12`).
    VacantDepthAndDreams {
        bait_words: &'static [&'static str],
        gaze_condition: HistoricalGazeShift,
    },
}

impl fmt::Display for EdificationContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EdificationContradiction::VacantDepthAndDreams {
                bait_words,
                gaze_condition,
            } => write!(
                f,
                "Philosophy must beware of wishing to edify (bait: {:?}; spiritual state: {:?}): \
                 scorning horos yields vacant depth (sheer superficiality), mistakes personal caprice \
                 for God, and gives birth in sleep only to dreams",
                bait_words, gaze_condition
            ),
        }
    }
}

/// Romantic/intuitionistic demand that the Absolute be *felt and intuited* rather than
/// comprehended — offering yeasty enthusiasm and prophetic murk instead of Science
/// (`P.8–12`, `[M6–M9]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdifyingIntuitionism {
    pub prior_scientific_goal: Moment<OrganicUnfolding>,
    pub gaze_condition: HistoricalGazeShift,
    pub depth: DepthMeasurement,
    pub bait_words: &'static [&'static str],
}

impl EdifyingIntuitionism {
    /// Constructs the standpoint of edifying intuitionism (`P.8–12`).
    pub fn new(
        prior_scientific_goal: Moment<OrganicUnfolding>,
        gaze_condition: HistoricalGazeShift,
        respects_horos: bool,
    ) -> Self {
        Self {
            prior_scientific_goal,
            gaze_condition,
            depth: DepthMeasurement {
                respects_horos,
                disclosure_scope: usize::from(respects_horos),
            },
            bait_words: &["the beautiful", "the holy", "the eternal", "religion", "love"],
        }
    }
}

impl ShapeOfConsciousness for EdifyingIntuitionism {
    const NAME: &'static str = "Edifying Intuitionism (Feeling, Ecstasy, Prophetic Murk)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 8, 12, 6, 9);

    type Certainty = DepthMeasurement;
    type Truth = EpochalBirthTransition;
    type Contradiction = EdificationContradiction;
    type Next = EpochalBirthTransition;

    fn certainty(&self) -> &Self::Certainty {
        &self.depth
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.depth.is_vacant_depth() {
            Comparison::Contradiction(EdificationContradiction::VacantDepthAndDreams {
                bait_words: self.bait_words,
                gaze_condition: self.gaze_condition,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Respects horos and conceptual disclosure".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            "The Absolute is to be felt and intuited in yeasty enthusiasm rather than comprehended",
            contradiction,
            "Philosophy refuses mere edification; Spirit's depth is measured solely by its explicit disclosure (horos)",
        );

        EpochalBirthTransition::new(
            self.prior_scientific_goal,
            Moment::preserve(
                "RejectionOfEdification",
                "Philosophy must beware of wishing to edify; depth requires horos and disclosure",
            ),
        )
    }
}

// ---------------------------------------------------------------------------
// P.13–16 [M9–M12]: Birth-Time of a New Era, Acorn vs. Oak, Exoteric Science
// ---------------------------------------------------------------------------

/// An **acorn** (*Eichel*) — the bare simplex concept / foundation of a new era (`P.14`, `[M10]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acorn {
    pub emergent_principle: &'static str,
}

/// A **mighty oak** (*Eiche*) — massive trunk, full spread of branches and foliage:
/// the fully articulated actuality of the new scientific world (`P.14`, `[M10–M11]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MightyOak {
    pub trunk_and_foliage: String,
    pub exoteric_intelligibility: bool,
}

/// The silent symptoms preceding a qualitative historical leap (`P.13`, `[M10]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpochalSymptoms {
    pub frivolousness: bool,
    pub boredom: bool,
    pub vague_foreboding: bool,
}

/// The stalemate between the two camps in the contemporary scientific community (`P.16`, `[M11–M12]`):
/// rich material accessible to Understanding vs. instant unelaborated rationality/divinity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScientificCampTension {
    /// Boasts of abundance of material and accessibility to the Understanding; silenced half by
    /// truth/bluster and half by tedium at unfulfilled promises.
    MaterialAbundanceWithoutPrinciple,
    /// Trumpets instant rationality and divinity while scorning accessibility to the Understanding.
    InstantDivinityWithoutElaboration,
    /// Reconciled demand: fully specified exoteric Science accessible via the pure I (Understanding).
    ExotericElaboratedScience,
}

/// Spirit's birth-time and transition to a new era (`P.13–16`, `[M9–M12]`):
/// the qualitative leap of the child's first breath / flash of dawn, followed by the
/// long development from bare acorn (`AnSich`) to exoteric mighty oak (`AnUndFuerSich`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpochalBirthTransition {
    pub organic_unity: Moment<OrganicUnfolding>,
    pub anti_edification: Moment<&'static str>,
    pub symptoms: EpochalSymptoms,
    pub incipient_acorn: AnSich<Acorn>,
    pub camp_tension: ScientificCampTension,
}

impl EpochalBirthTransition {
    /// Initializes the birth-time transition at the moment of the qualitative leap (`P.13–14`).
    pub fn new(
        organic_unity: Moment<OrganicUnfolding>,
        anti_edification: Moment<&'static str>,
    ) -> Self {
        Self {
            organic_unity,
            anti_edification,
            symptoms: EpochalSymptoms {
                frivolousness: true,
                boredom: true,
                vague_foreboding: true,
            },
            incipient_acorn: AnSich::new(Acorn {
                emergent_principle: "simplex conceptual being of the new totality",
            }),
            camp_tension: ScientificCampTension::InstantDivinityWithoutElaboration,
        }
    }

    /// Shows why showing an acorn fails to satisfy one who expects a mighty oak (`P.14`),
    /// and executes the conceptual unfolding from `AnSich<Acorn>` to `AnUndFuerSich<MightyOak>`
    /// through exoteric elaboration accessible to the Understanding (`P.15`).
    pub fn elaborate_acorn_into_oak(
        self,
        trace: &mut PhenomenologicalTrace,
    ) -> (AnUndFuerSich<MightyOak>, MonochromaticFormalism) {
        let mediated = self.incipient_acorn.externalize(|acorn| {
            format!(
                "{} elaborated through manifold distinctions and accessible to the pure I (Understanding)",
                acorn.emergent_principle
            )
        });
        let oak = mediated.sublate_into_actuality(|articulated| MightyOak {
            trunk_and_foliage: format!("Mighty oak with massive trunk and foliage: {articulated}"),
            exoteric_intelligibility: true,
        });

        trace.record(
            Citation::new(BookPart::Preface, 13, 16, 9, 12),
            TransitionKind::Sublation,
            "Birth-Time of a New Era (Qualitative Leap & Acorn to Oak)",
            "The new world first appears only as a newborn child or bare acorn — an esoteric possession of a few",
            "Without elaboration of form and detail, Science lacks exoteric intelligibility and leaves the Understanding's legitimate demand unmet",
            "Only what is fully specified is exoteric, comprehensible, and learnable by all — yet pseudo-elaboration now threatens in Monochromatic Formalism",
        );

        let formalism = MonochromaticFormalism::new(
            Moment::preserve("ExotericScienceDemand", oak.actual().trunk_and_foliage.clone()),
            "A = A",
            vec![
                "borrowed familiar nature-material",
                "peculiar and exotic curiosities",
                "unordered empirical multiplicity",
            ],
        );
        (oak, formalism)
    }
}

// ---------------------------------------------------------------------------
// P.17–19 [M12–M13]: Monochromatic Formalism ("Night in Which All Cows Are Black")
// ---------------------------------------------------------------------------

/// The immanent collapse of monochromatic formalism (`P.17–18`, `[M12–M13]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormalismContradiction {
    /// Repeating a single inert formula (`A = A`) externally over borrowed material and tossing
    /// all definite distinctions into an undifferentiated abyss produces "the night in which all
    /// cows are black" — utterly empty-headed intellectual naïveté (`P.18`).
    NightInWhichAllCowsAreBlack {
        repeated_formula: &'static str,
        coated_materials: usize,
    },
}

impl fmt::Display for FormalismContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormalismContradiction::NightInWhichAllCowsAreBlack {
                repeated_formula,
                coated_materials,
            } => write!(
                f,
                "Coating {} borrowed materials externally with the static formula '{}' dissolves all \
                 distinctions into the abyss of the Absolute — the night in which all cows are black",
                coated_materials, repeated_formula
            ),
        }
    }
}

/// Monochromatic formalism (Schellingian epigones) that paints varied, already-familiar
/// content with one inert formula and proclaims `A = A` as speculative wisdom (`P.17–18`, `[M12–M13]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonochromaticFormalism {
    pub exoteric_demand: Moment<String>,
    pub static_formula: &'static str,
    pub borrowed_materials: Vec<&'static str>,
    pub differentiates_immanently: bool,
}

impl MonochromaticFormalism {
    /// Creates a monochromatic formalist standpoint repeating `static_formula` externally.
    pub fn new(
        exoteric_demand: Moment<String>,
        static_formula: &'static str,
        borrowed_materials: Vec<&'static str>,
    ) -> Self {
        Self {
            exoteric_demand,
            static_formula,
            borrowed_materials,
            differentiates_immanently: false,
        }
    }

    /// Demonstrates the "monotonous semblance of variety": applying the same static formula
    /// externally to every item never develops the idea itself (`P.17`).
    pub fn coat_externally(&self) -> Vec<String> {
        self.borrowed_materials
            .iter()
            .map(|item| format!("{} [coated with {}]", item, self.static_formula))
            .collect()
    }
}

/// Threshold achieved at the close of the first movement (`P.19`, `[M13]`):
/// formalism cannot vanish until apprehension of what is unqualifiedly real becomes fully
/// clear about its own nature — preparing the central thesis that **Substance is Subject**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScienceStandpointThreshold {
    pub preserved_demand_for_immanent_form: Moment<String>,
    pub night_of_black_cows_overcome: bool,
}

impl ShapeOfConsciousness for MonochromaticFormalism {
    const NAME: &'static str = "Monochromatic Formalism (A = A, Night of Black Cows)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 17, 19, 12, 13);

    type Certainty = &'static str;
    type Truth = ScienceStandpointThreshold;
    type Contradiction = FormalismContradiction;
    type Next = ScienceStandpointThreshold;

    fn certainty(&self) -> &Self::Certainty {
        &self.static_formula
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.differentiates_immanently {
            Comparison::Contradiction(FormalismContradiction::NightInWhichAllCowsAreBlack {
                repeated_formula: self.static_formula,
                coated_materials: self.borrowed_materials.len(),
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Immanently self-differentiating".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            format!(
                "In the Absolute ({}), all is one; coating borrowed content achieves exhaustive science",
                self.static_formula
            ),
            contradiction,
            "Formalism vanishes only when cognition grasps what is unqualifiedly real as self-differentiating Subject (P.18–19)",
        );

        ScienceStandpointThreshold {
            preserved_demand_for_immanent_form: Moment::preserve(
                "SelfOriginativeArticulation",
                format!(
                    "Surmounted '{}' formalism while preserving {}",
                    self.static_formula,
                    self.exoteric_demand.get()
                ),
            ),
            night_of_black_cows_overcome: true,
        }
    }
}

/// Executes the complete first movement of the Preface (`P.1–19`, `[M3–M13]`).
pub fn execute(trace: &mut PhenomenologicalTrace) -> ScienceStandpointThreshold {
    let prefatory = PrefatoryStandpoint::new(PrefatorySummary {
        bare_purpose: "Outline the system in advance".to_string(),
        unrealized_impetus: "Set forth philosophical bent and motives".to_string(),
        bare_result: "Assert conclusions without their becoming".to_string(),
        rival_variance: "Contrast with earlier and contemporary systems".to_string(),
        mistaken_for_actual_knowing: true,
    });
    let organic = prefatory.experience(trace);
    let intuitionism = organic.sublate(trace);
    let birth_era = intuitionism.experience(trace);
    let (_oak, formalism) = birth_era.elaborate_acorn_into_oak(trace);
    formalism.experience(trace)
}

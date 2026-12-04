//! # Cultivation (*Bildung*), the Familiar vs. Known, Power of the Negative, and Experience
//!
//! Covers **Preface ¶31–48 `[M19–M29]`**:
//! - The **aether of Science** (pure self-comprehension in absolute otherness) and the
//!   individual's justified demand for a **ladder** (*Leiter*) grounded in his own direct
//!   self-certainty — why Science without mediation feels to natural consciousness like
//!   **walking on its head** (`P.31–33`, `[M19–M21]`).
//! - The *Phenomenology of Spirit* as the long, arduous journey from sense-consciousness,
//!   rejecting absolute knowledge **"shot out of a pistol"** (`P.34`, `[M21–M22]`).
//! - **World-Spirit and individual cultivation (*Bildung*)**: retracing earlier cultural stages
//!   now traced in silhouette (reduced to exercises and child's games) by assimilating one's
//!   **inorganic nature** (*unorganische Natur*), with patience for every concrete embodiment
//!   (`P.35–38`, `[M22–M24]`).
//! - **"The familiar, precisely because it is familiar, is ill understood"** (*Das Bekannte
//!   überhaupt ist darum, weil es bekannt ist, nicht erkannt*, `P.39–40`, `[M24–M25]`).
//! - Analysis and the **awesome power of the negative / Understanding** (*Verstand*, pure `I`):
//!   enduring **death** and virtual dismemberment (*Zerrissenheit*), **abiding/tarrying with
//!   the negative** as the **magical power** (*Zauberkraft*) that turns negation into being,
//!   contrasted with effete beauty (Novalis) (`P.41–42`, `[M25–M26]`).
//! - Ancient vs. modern study and the harder modern task of **liquefying fixed thoughts**
//!   (*flüssig machen*) into fluid, self-moving **Concepts** (*Begriffe*) (`P.43–44`, `[M26–M27]`).
//! - **Consciousness**, **Experience (*Erfahrung*)**, **disparity (*Ungleichheit*) as mover**
//!   (Democritus's void grasped now as *self*), and the transition from Phenomenology to
//!   **Logic / Speculative Philosophy** (`P.45–48`, `[M27–M29]`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind,
};

use crate::substance_as_subject::SelfKnowingSpirit;

// ---------------------------------------------------------------------------
// P.31–34 [M19–M22]: The Aether of Science, the Ladder, and "Shot Out of a Pistol"
// ---------------------------------------------------------------------------

/// The mutual appearance of perversion between Science's aether and natural consciousness's
/// direct self-certainty (`P.31–33`, `[M19–M21]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AetherLadderContradiction {
    /// Without providing a ladder rooted in self-certainty, demanding immediate ascent into
    /// Science feels to natural consciousness like being compelled to **walk on its head**,
    /// while Science itself remains unreal so long as self-certainty abides outside her (`P.33`).
    WalkingOnOnesHead {
        unmediated_demand: &'static str,
        individual_right: &'static str,
    },
    /// Starting straight off with "absolute knowledge" as though **shot out of a pistol**
    /// simply ignores other standpoints instead of mediating them (`P.34`).
    ShotOutOfAPistol,
}

impl fmt::Display for AetherLadderContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AetherLadderContradiction::WalkingOnOnesHead {
                unmediated_demand,
                individual_right,
            } => write!(
                f,
                "Demanding '{}' without honoring '{}' feels to natural consciousness like walking \
                 on its head, leaving Science herself merely in-itself and unreal",
                unmediated_demand, individual_right
            ),
            AetherLadderContradiction::ShotOutOfAPistol => write!(
                f,
                "Starting straight off with 'absolute knowledge' as though shot out of a pistol \
                 merely declares it takes no notice of other points of view"
            ),
        }
    }
}

/// Natural consciousness confronting the **aether of Science** (`P.31–34`, `[M19–M22]`):
/// holds direct self-certainty (unconditioned autonomy) and legitimately demands that
/// Science supply the **ladder** (*Leiter*) showing that the scientific standpoint already
/// lies within it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalConsciousnessAtAether {
    pub self_knowing_spirit: Moment<SelfKnowingSpirit>,
    pub direct_self_certainty: &'static str,
    pub ladder_provided: bool,
    pub shot_out_of_pistol: bool,
}

impl NaturalConsciousnessAtAether {
    /// Constructs natural consciousness prior to receiving the phenomenological ladder (`P.32–33`).
    pub fn without_ladder(self_knowing_spirit: Moment<SelfKnowingSpirit>) -> Self {
        Self {
            self_knowing_spirit,
            direct_self_certainty: "unconditioned direct self-certainty of the individual",
            ladder_provided: false,
            shot_out_of_pistol: false,
        }
    }

    /// Constructs the pseudo-scientific "inspiration" that starts straight off with absolute
    /// knowledge as though shot out of a pistol (`P.34`).
    pub fn shot_out_of_a_pistol(self_knowing_spirit: Moment<SelfKnowingSpirit>) -> Self {
        Self {
            self_knowing_spirit,
            direct_self_certainty: "unmediated inspiration ignoring all other standpoints",
            ladder_provided: false,
            shot_out_of_pistol: true,
        }
    }
}

impl ShapeOfConsciousness for NaturalConsciousnessAtAether {
    const NAME: &'static str = "Natural Consciousness Confronting the Aether of Science";
    const CITATION: Citation = Citation::new(BookPart::Preface, 31, 34, 19, 22);

    type Certainty = &'static str;
    type Truth = IndividualCultivation;
    type Contradiction = AetherLadderContradiction;
    type Next = IndividualCultivation;

    fn certainty(&self) -> &Self::Certainty {
        &self.direct_self_certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.shot_out_of_pistol {
            Comparison::Contradiction(AetherLadderContradiction::ShotOutOfAPistol)
        } else if !self.ladder_provided {
            Comparison::Contradiction(AetherLadderContradiction::WalkingOnOnesHead {
                unmediated_demand: "immediate ascent into pure self-comprehension in absolute otherness (Aether)",
                individual_right: self.direct_self_certainty,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Ladder provided through phenomenological development".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.direct_self_certainty,
            contradiction,
            "Science provides the ladder — this Phenomenology of Spirit, starting from sense-consciousness and uniting self-certainty with World-Spirit's cultivation (P.33–35)",
        );

        IndividualCultivation::begin_retracing(self.self_knowing_spirit)
    }
}

// ---------------------------------------------------------------------------
// P.35–38 [M22–M24]: World-Spirit's Cultivation (Bildung) & Inorganic Nature
// ---------------------------------------------------------------------------

/// A bygone stage of the **World-Spirit** (*Weltgeist*) that once absorbed the energies of
/// intellectually mature ages, now reduced to a silhouette, preparatory exercise, or child's
/// game (`P.35–36`, `[M22–M23]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldSpiritStage {
    pub historical_epoch: &'static str,
    pub former_mature_labor: &'static str,
    pub reduced_to_pedagogical_moment: &'static str,
}

/// Formative education (**cultivation** / *Bildung*, `P.35–38`, `[M22–M24]`):
/// - From the individual's side: assimilating bygone stages as his own **inorganic nature**
///   (*unorganische Natur*) and taking possession of them.
/// - From World-Spirit's side: giving itself self-consciousness through this very assimilation.
/// - Demands patience against "impatient souls" who want the end without the means (`P.37`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndividualCultivation {
    pub science_horizon: Moment<SelfKnowingSpirit>,
    /// Historical stages already trodden smooth by World-Spirit's titanic labor (`P.36, P.38`).
    pub inorganic_nature: AnSich<Vec<WorldSpiritStage>>,
    /// Impatient souls demand the end without enduring each concrete moment (`P.37`).
    pub endures_full_length_of_journey: bool,
}

impl IndividualCultivation {
    /// Initializes individual cultivation retracing the path already trodden smooth by World-Spirit.
    pub fn begin_retracing(science_horizon: Moment<SelfKnowingSpirit>) -> Self {
        Self {
            science_horizon,
            inorganic_nature: AnSich::new(vec![
                WorldSpiritStage {
                    historical_epoch: "Sense-Consciousness & Immediate Substance",
                    former_mature_labor: "Early consciousness wrestling with immediate being",
                    reduced_to_pedagogical_moment: "traced in silhouette as preparatory stage",
                },
                WorldSpiritStage {
                    historical_epoch: "Ancient Metaphysics & Natural Philosophy",
                    former_mature_labor: "Mature intellects forging universal determinations",
                    reduced_to_pedagogical_moment: "exercises and foundational school knowledge",
                },
                WorldSpiritStage {
                    historical_epoch: "Modern Enlightenment & Reflective Culture",
                    former_mature_labor: "Titanic labor of world history converting existence into thought",
                    reduced_to_pedagogical_moment: "familiar thought-property awaiting comprehension",
                },
            ]),
            endures_full_length_of_journey: true,
        }
    }

    /// Assimilates the individual's inorganic nature (`AnSich`), transposing bygone existence
    /// into the self's element — which first yields **familiar representations** (`P.36, P.38–39`).
    pub fn assimilate_inorganic_nature(
        self,
        trace: &mut PhenomenologicalTrace,
    ) -> FamiliarRepresentation {
        let stages = self.inorganic_nature.into_inner();
        let stage_count = stages.len();
        let assimilated_terms = vec![
            "Subject",
            "Object",
            "God",
            "Nature",
            "Understanding",
            "Sensibility",
        ];

        trace.record(
            Citation::new(BookPart::Preface, 35, 38, 22, 24),
            TransitionKind::Recollection,
            "Cultivation (Bildung) of Individual and World-Spirit",
            format!(
                "Individual assimilates {} bygone World-Spirit stages as his inorganic nature",
                stage_count
            ),
            "Titanic labor of world history converted raw existence into AnSich thought-property, yet this first negation remains uncomprehended representation",
            "Content is now familiar (bekannt), but must be converted from AnSich into FuerSich comprehension (P.38–39)",
        );

        FamiliarRepresentation::new(
            self.science_horizon,
            Moment::preserve("AssimilatedWorldHistory", stages),
            assimilated_terms,
        )
    }
}

// ---------------------------------------------------------------------------
// P.39–40 [M24–M25]: The Familiar (Bekannt) Is Ill Understood (Nicht Erkannt)
// ---------------------------------------------------------------------------

/// Contradiction of taking familiar representations for genuine comprehension (`P.39–40`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamiliarityDeception {
    pub unexamined_fixed_points: Vec<&'static str>,
}

impl fmt::Display for FamiliarityDeception {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "The familiar, precisely because it is familiar, is ill understood (bekannt != erkannt): \
             taking {:?} for granted as fixed points merely skims over their surface",
            self.unexamined_fixed_points
        )
    }
}

/// Standpoint of uncomprehended familiarity (*Vorstellung* / *Bekanntheit*, `P.39–40`, `[M24–M25]`):
/// presupposes `Subject`, `Object`, `God`, `Nature`, `Understanding`, `Sensibility` as fixed
/// points of departure and return, flitting back and forth across their surface while checking
/// only whether everyone's impressions coincide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamiliarRepresentation {
    pub science_horizon: Moment<SelfKnowingSpirit>,
    pub assimilated_history: Moment<Vec<WorldSpiritStage>>,
    pub fixed_points: Vec<&'static str>,
    pub analyzed_into_moments: bool,
}

impl FamiliarRepresentation {
    /// Constructs unanalyzed familiar representations (`P.39–40`).
    pub fn new(
        science_horizon: Moment<SelfKnowingSpirit>,
        assimilated_history: Moment<Vec<WorldSpiritStage>>,
        fixed_points: Vec<&'static str>,
    ) -> Self {
        Self {
            science_horizon,
            assimilated_history,
            fixed_points,
            analyzed_into_moments: false,
        }
    }
}

impl ShapeOfConsciousness for FamiliarRepresentation {
    const NAME: &'static str = "Familiar Representation (Das Bekannte ist nicht erkannt)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 39, 40, 24, 25);

    type Certainty = Vec<&'static str>;
    type Truth = AnalyticUnderstanding;
    type Contradiction = FamiliarityDeception;
    type Next = AnalyticUnderstanding;

    fn certainty(&self) -> &Self::Certainty {
        &self.fixed_points
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.analyzed_into_moments {
            Comparison::Contradiction(FamiliarityDeception {
                unexamined_fixed_points: self.fixed_points.clone(),
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Sublated into analyzed moments".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            format!("Presupposing {:?} as familiarly known fixed points", self.fixed_points),
            contradiction,
            "Knowing sublates familiarity via analysis — the awesome power of the Understanding (P.41)",
        );

        AnalyticUnderstanding::decompose(self.science_horizon, self.fixed_points)
    }
}

// ---------------------------------------------------------------------------
// P.41–42 [M25–M26]: Awesome Power of the Negative / Understanding & Death
// ---------------------------------------------------------------------------

/// Attitude toward death (*der Tod* — the derealization effected by analysis, `P.42`, `[M26]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttitudeTowardDeath {
    /// Effete beauty (Novalis): hates the Understanding for asking of it what it simply cannot do.
    EffeteBeautyShrinking,
    /// Superficial positivity: turns a blind eye to the negative, calling it "nothing" or "false"
    /// and moving quickly on to something else.
    BlindEyeToNegative,
    /// Genuine life of Spirit: endures death, finds itself in virtual dismemberment (*Zerrissenheit*),
    /// looks right into the face of the negative, and **abides with it** — the **magical power**
    /// (*Zauberkraft*) that converts the negative into being.
    TarryingWithTheNegative,
}

/// The **Understanding** (*Verstand*) — "a power most wondrous and mighty, or rather one that
/// is absolute" (`P.41–42`, `[M25–M26]`): breaks representations down so that an accidental
/// moment attains freedom and existence of its own — the active energy of thinking, the pure `I`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyticUnderstanding {
    pub science_horizon: Moment<SelfKnowingSpirit>,
    /// Fixed thought-determinations extracted as direct property of the pure `I` (`P.41`).
    pub detached_thought_determinations: Vec<String>,
    /// Attitude toward death / derealization (`P.42`).
    pub attitude_toward_death: AttitudeTowardDeath,
}

impl AnalyticUnderstanding {
    /// Sublates familiar representations into detached thought-determinations belonging to the `I` (`P.41`).
    pub fn decompose(
        science_horizon: Moment<SelfKnowingSpirit>,
        representations: Vec<&'static str>,
    ) -> Self {
        let detached = representations
            .into_iter()
            .map(|r| format!("fixed thought-determination<{r}>"))
            .collect();
        Self {
            science_horizon,
            detached_thought_determinations: detached,
            attitude_toward_death: AttitudeTowardDeath::TarryingWithTheNegative,
        }
    }

    /// Tests whether this attitude exercises the "magical power" (*Zauberkraft*) that converts
    /// negation into genuine mediated being (`P.42`).
    pub const fn wields_magical_power_of_negative(&self) -> bool {
        matches!(
            self.attitude_toward_death,
            AttitudeTowardDeath::TarryingWithTheNegative
        )
    }

    /// Evaluates why effete beauty (Novalis) fails before the Understanding (`P.42`).
    pub const fn critique_attitude(attitude: AttitudeTowardDeath) -> &'static str {
        match attitude {
            AttitudeTowardDeath::EffeteBeautyShrinking => {
                "Effete beauty hates the Understanding for demanding endurance of derealization"
            }
            AttitudeTowardDeath::BlindEyeToNegative => {
                "Dismissing the negative as 'nothing' or 'false' forfeits the power of Spirit"
            }
            AttitudeTowardDeath::TarryingWithTheNegative => {
                "Looking into the face of the negative and abiding with it is the magical power converting negation into being"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// P.43–44 [M26–M27]: Ancient vs. Modern Study & Liquefying Fixed Thoughts
// ---------------------------------------------------------------------------

/// Contrast between ancient and modern philosophical study (`P.43–44`, `[M26–M27]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoricalStudyMode {
    /// Ancient times: thoroughly cultivated natural sensuous consciousness by philosophizing
    /// about everything encountered, forging active all-inclusiveness from sense-immediacy.
    AncientPurifyingSense,
    /// Modern times: finds abstract form ready-made; the far harder task is **liquefying
    /// fixed thoughts** (*flüssig machen*) because they have the powerful pure `I` as substance.
    ModernLiquefyingFixedThoughts,
}

/// Fixed thought-determinations ready to be liquefied into fluid, self-moving **Concepts**
/// (`P.43–44`, `[M26–M27]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedThoughtDeterminations {
    pub science_horizon: Moment<SelfKnowingSpirit>,
    pub study_mode: HistoricalStudyMode,
    pub rigid_thoughts: Vec<String>,
    pub i_clings_to_rigidity: bool,
}

/// Pure **fluid Concepts** (*Begriffe* — "self-moving cyclical dynamisms, entities consisting of
/// spirit", `P.44`, `[M27]`): emerged when pure thinking recognizes itself to be a moment and
/// abandons the rigidity of its own self-affirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidConcepts {
    pub science_horizon: Moment<SelfKnowingSpirit>,
    pub liquefied_concepts: Vec<AnUndFuerSich<String>>,
    pub self_moving_spiritual_entities: bool,
}

impl Sublate<FixedThoughtDeterminations> for AnalyticUnderstanding {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> FixedThoughtDeterminations {
        trace.record(
            Citation::new(BookPart::Preface, 41, 42, 25, 26),
            TransitionKind::Sublation,
            "Awesome Power of the Negative / Understanding & Enduring Death",
            "Analysis detaches accidental moments from substance; Spirit endures death and dismemberment",
            "By abiding with the negative (Zauberkraft), abstract immediacy is sublated into fixed thoughts owned by the pure I — yet these fixed thoughts now risk petrifying",
            "Modern cultivation faces the harder task of liquefying fixed thoughts into living Concepts (P.43–44)",
        );

        FixedThoughtDeterminations {
            science_horizon: self.science_horizon,
            study_mode: HistoricalStudyMode::ModernLiquefyingFixedThoughts,
            rigid_thoughts: self.detached_thought_determinations,
            i_clings_to_rigidity: true,
        }
    }
}

impl DeterminateNegation for FixedThoughtDeterminations {
    type Negated = FluidConcepts;

    /// Liquefies fixed thoughts by letting go of the rigid self-affirmation of the `I`
    /// pitted against differentiated content (`P.44`, `[M27]`).
    fn determinate_negate(self) -> Self::Negated {
        let liquefied = self
            .rigid_thoughts
            .into_iter()
            .map(|t| {
                AnSich::new(t)
                    .externalize(|fixed| format!("surrendering rigidity of ({fixed})"))
                    .sublate_into_actuality(|fluid| {
                        format!("self-moving cyclical Concept<{fluid}>")
                    })
            })
            .collect();

        FluidConcepts {
            science_horizon: self.science_horizon,
            liquefied_concepts: liquefied,
            self_moving_spiritual_entities: true,
        }
    }
}

// ---------------------------------------------------------------------------
// P.45–48 [M27–M29]: Consciousness, Experience (Erfahrung), Disparity, Logic
// ---------------------------------------------------------------------------

/// The dual structure of **Consciousness** (*Bewußtsein*, `P.47`, `[M28]`):
/// knowing (`FuerSich`) and objectivity negative of knowing (`FuerAnderes`), whose disparity
/// (*Ungleichheit*) is the very soul and mover of Spirit's experience (`P.48`, `[M28–M29]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsciousnessDisparity {
    pub knowing_moment: FuerSich<&'static str>,
    pub negative_objectivity: FuerAnderes<&'static str>,
    /// Ancient parallel: Democritus grasped the **void** (*das Leere*) as mover/negative,
    /// though without yet grasping the negative as *self* (`P.48`).
    pub democritus_void_surpassed_as_self: bool,
}

/// The complete movement of **Experience (*Erfahrung*)** (`P.47`, `[M28]`):
/// an unmediated abstraction becomes alien (`FuerAnderes`), then returns from alienation to
/// itself, becoming manifest in its actual reality and truth as a possession of consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperienceMovement {
    pub unmediated_abstraction: Moment<&'static str>,
    pub alienation_stage: Moment<String>,
    pub returned_actuality: AnUndFuerSich<String>,
}

impl ExperienceMovement {
    /// Executes the phenomenological movement of *Erfahrung* (`P.47`, `[M28]`).
    pub fn undergo(abstraction: &'static str) -> Self {
        let alienated =
            AnSich::new(abstraction).externalize(|a| format!("'{a}' becoming alien to itself"));
        let alienation_record = alienated.mediated().clone();
        let returned = alienated
            .return_into_self(|al| format!("returned from ({al}) as possession of consciousness"))
            .reconcile_with_in_itself(AnSich::new(abstraction), |ret, orig| {
                format!("Experienced truth of '{orig}': {ret}")
            });
        Self {
            unmediated_abstraction: Moment::preserve("UnmediatedAbstraction", abstraction),
            alienation_stage: Moment::preserve("Alienation", alienation_record),
            returned_actuality: returned,
        }
    }
}

/// Conclusion of the Phenomenology and threshold of **Logic / Speculative Philosophy**
/// (`P.45–48`, `[M27–M29]`):
/// substance's disparity with itself resolves when existence becomes congruent with essence,
/// surmounting the opposition of knowing and truth into the simplex element of pure Logic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhenomenologyToLogicBridge {
    pub fluid_concepts: Moment<FluidConcepts>,
    pub disparity_as_mover: ConsciousnessDisparity,
    pub experience_cycle: ExperienceMovement,
    /// Moments no longer dissociate into being vs. knowing, but abide in the simplexity of knowing (`P.48`).
    pub logic_element_prepared: AnUndFuerSich<&'static str>,
}

impl Sublate<PhenomenologyToLogicBridge> for FixedThoughtDeterminations {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PhenomenologyToLogicBridge {
        let fluid = self.determinate_negate();
        let count = fluid.liquefied_concepts.len();

        trace.record(
            Citation::new(BookPart::Preface, 43, 44, 26, 27),
            TransitionKind::Sublation,
            "Liquefying Fixed Thoughts into Fluid Concepts",
            format!("{} fixed thoughts held rigid by the pure I", count),
            "Far harder than dissolving sense-immediacy because fixed thoughts have the negative power of the I as their substance",
            "Pure thinking abandons its own rigidity, turning fixed thoughts into self-moving cyclical Concepts (spiritual entities)",
        );

        let disparity = ConsciousnessDisparity {
            knowing_moment: FuerSich::new("knowing moment of consciousness"),
            negative_objectivity: FuerAnderes::new("objectivity negative of knowing"),
            democritus_void_surpassed_as_self: true,
        };
        let experience_cycle = ExperienceMovement::undergo("immediate sense-or-thought abstraction");

        trace.record(
            Citation::new(BookPart::Preface, 45, 48, 27, 29),
            TransitionKind::Reversal,
            "Consciousness, Experience (Erfahrung), and Disparity as Mover",
            "Disparity between the I and its object-substance seems a mere deficiency external to substance",
            "Disparity is equally substance's own disparity with itself — the mover (surpassing Democritus's void by grasping negativity as self)",
            "When substance fully proves itself subject, Phenomenology concludes and prepares the simplex element of Logic (speculative philosophy)",
        );

        PhenomenologyToLogicBridge {
            fluid_concepts: Moment::preserve("FluidConcepts", fluid),
            disparity_as_mover: disparity,
            experience_cycle,
            logic_element_prepared: AnUndFuerSich::new(
                "Simplex element of knowing: truth in the form of truth (Logic / Speculative Philosophy)",
            ),
        }
    }
}

/// Executes the complete third movement of the Preface (`P.31–48`, `[M19–M29]`).
pub fn execute(
    spirit_as_science: SelfKnowingSpirit,
    trace: &mut PhenomenologicalTrace,
) -> PhenomenologyToLogicBridge {
    let at_aether = NaturalConsciousnessAtAether::without_ladder(Moment::preserve(
        "SelfKnowingSpirit",
        spirit_as_science,
    ));
    let cultivation = at_aether.experience(trace);
    let familiar = cultivation.assimilate_inorganic_nature(trace);
    let understanding = familiar.experience(trace);
    let fixed_thoughts = understanding.sublate(trace);
    fixed_thoughts.sublate(trace)
}

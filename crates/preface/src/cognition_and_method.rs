//! # True vs. False, Mathematical vs. Philosophical Cognition, Bacchanalian Revel, and Speculative Rhythm
//!
//! Covers **Preface ¶49–79 `[M29–M43]`**:
//! - Dissolving the rigid opposition of **True and False**: truth is not **minted coin**
//!   (Lessing's *Nathan the Wise*), nor are true and false mixed externally like **oil and water**
//!   or separated like dross from pure metal (`P.49–51`, `[M29–M30]`).
//! - **Historical truth** ("When was Caesar born?", "How many yards in a furlong?") vs.
//!   **Mathematical cognition** (`P.52–61`, `[M30–M34]`):
//!   - Critique of the **Pythagorean theorem proof** (dismantling the triangle, external
//!     construction, blind obedience to auxiliary lines).
//!   - Single external becoming in mathematics vs. **dual processive becoming** in philosophy
//!     (`P.55`, `[M31–M32]`).
//!   - Poverty of mathematical aim (**Quantity** / rut of equations / **incommensurability**
//!     of circle diameter and circumference) and material (**dead space** and **paralyzed time =
//!     the numerical unit**), plus applied math pseudo-proofs (lever equilibrium, gravitational fall).
//! - **Philosophical Actuality and the Bacchanalian Revel** (*bacchantischer Taumel*,
//!   `P.62–63`, `[M34–M35]`): every member drunk, any isolated member dissolving immediately,
//!   while the whole remains placid, pellucid repose preserving shapes in recollection.
//! - Scientific method as the structure of the whole (= Logic), dismissing mathematical pomp,
//!   casual preface-conversation, and the nonmethod of "hunch and hurrah" (`P.64–66`, `[M35–M37]`).
//! - Immanent critique of **formalistic schematism** (`P.67–73`, `[M37–M40]`): Kantian
//!   triplicity degraded to a phantom table, quarter-hour medical theory (*asthenic/sthenic*),
//!   red-and-green palette, Fichte's *Sun-Clear Report*, anatomist's skeleton & grocer's tins,
//!   and tabular understanding vs. **self-specifying conception**.
//! - **Being as Thinking**, **Quality** as simplex specificity, Anaxagoras's ***Nous*** and
//!   ***eidos* / *idéa* = species**, the **cunning of noetic activity**, and **speculative
//!   rhythm** (`P.74–79`, `[M40–M43]`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, Moment, PhenomenologicalTrace,
    ShapeOfConsciousness, Sublate, Syllogism, TransitionKind,
};

use crate::bildung_and_negativity::PhenomenologyToLogicBridge;

// ---------------------------------------------------------------------------
// P.49–51 [M29–M30]: Dissolving Rigid True vs. False ("Minted Coin", Oil & Water)
// ---------------------------------------------------------------------------

/// Popular misconceptions that treat True and False as mutually isolated, static essences
/// (`P.50–51`, `[M29–M30]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrueFalseMisconception {
    /// Truth imagined like **minted coin** (*ausgeprägte Münze*, Lessing's *Nathan the Wise*),
    /// ready-made for pocketing without the negative movement.
    MintedCoin,
    /// Disparity treated as **dross separated from pure metal** or an instrument left separate
    /// from its finished product.
    DrossFromPureMetal,
    /// The saying "In everything false there is something true", combining true and false
    /// externally like **oil and water**.
    OilAndWaterMixture,
    /// Hypostatizing falsity and evil as self-subsistent generalities (stopping short only of
    /// casting them as the devil).
    HypostatizedFalsityAndEvil,
}

/// Contradiction exposed in rigid True/False dualism (`P.49–51`, `[M29–M30]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RigidDualismContradiction {
    pub misconception: TrueFalseMisconception,
    pub diagnosis: &'static str,
}

impl fmt::Display for RigidDualismContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.misconception, self.diagnosis)
    }
}

/// Conventional dogmatism insisting that the negative be dismissed outright as "false" so we
/// can jump straight to ready-made truth (`P.49–51`, `[M29–M30]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RigidTrueFalseDualism {
    pub logic_bridge: Moment<PhenomenologyToLogicBridge>,
    pub misconception: TrueFalseMisconception,
    pub treats_terms_as_sublated: bool,
}

impl RigidTrueFalseDualism {
    /// Constructs rigid True/False dualism committed to `misconception` (`P.49–51`).
    pub fn new(
        logic_bridge: Moment<PhenomenologyToLogicBridge>,
        misconception: TrueFalseMisconception,
    ) -> Self {
        Self {
            logic_bridge,
            misconception,
            treats_terms_as_sublated: false,
        }
    }

    /// Diagnoses why each rigid metaphor fails (`P.50–51`).
    pub const fn diagnose(m: TrueFalseMisconception) -> &'static str {
        match m {
            TrueFalseMisconception::MintedCoin => {
                "Truth is not minted coin ready-made for pocketing; substance itself is inherently negative"
            }
            TrueFalseMisconception::DrossFromPureMetal => {
                "Disparity is not discarded like dross from metal or an instrument from its product; it remains present as self in truth"
            }
            TrueFalseMisconception::OilAndWaterMixture => {
                "'In everything false there is something true' mixes them externally like oil and water; once sublated, false as false is no longer a moment of truth"
            }
            TrueFalseMisconception::HypostatizedFalsityAndEvil => {
                "There is no isolated subsistent falsity or evil; disparity is the indispensable differentiating moment of knowing"
            }
        }
    }
}

impl ShapeOfConsciousness for RigidTrueFalseDualism {
    const NAME: &'static str = "Rigid True-vs-False Dualism (Minted Coin & Oil-and-Water)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 49, 51, 29, 30);

    type Certainty = TrueFalseMisconception;
    type Truth = MathematicalProofCritique;
    type Contradiction = RigidDualismContradiction;
    type Next = MathematicalProofCritique;

    fn certainty(&self) -> &Self::Certainty {
        &self.misconception
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.treats_terms_as_sublated {
            Comparison::Contradiction(RigidDualismContradiction {
                misconception: self.misconception,
                diagnosis: Self::diagnose(self.misconception),
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = Self::diagnose(self.misconception);
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            format!("Truth and falsity are fixed isolated essences ({:?})", self.misconception),
            diag,
            "Negative disparity is integral to truth's adequation, yet false-as-false vanishes once sublated; turns now to dogmatic Historical & Mathematical truths (P.52–54)",
        );

        MathematicalProofCritique::pythagorean_example(
            self.logic_bridge,
            HistoricalTruth::canonical_examples(),
        )
    }
}

// ---------------------------------------------------------------------------
// P.52–61 [M30–M34]: Historical Truth & Critique of Mathematical Cognition
// ---------------------------------------------------------------------------

/// Dogmatic **historical truths** (`P.52–53`, `[M30–M31]`):
/// contingent, particular matters of fact — yet even these require self-conscious collating
/// of records, scrutiny, and supporting reasons rather than bare unexamined answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalTruth {
    pub question: &'static str,
    pub contingent_answer: &'static str,
    pub requires_self_conscious_verification: bool,
}

impl HistoricalTruth {
    /// Hegel's two canonical examples (`P.52`, `[M30–M31]`): Caesar's birth and yards in a furlong.
    pub fn canonical_examples() -> Vec<Self> {
        vec![
            Self {
                question: "When was Caesar born?",
                contingent_answer: "100 BCE (contingent matter of fact)",
                requires_self_conscious_verification: true,
            },
            Self {
                question: "How many yards in a furlong?",
                contingent_answer: "220 yards (arbitrary conventional unit)",
                requires_self_conscious_verification: true,
            },
        ]
    }
}

/// The two distinct modes of becoming contrasted in `P.55` `[M31–M32]`:
/// mathematics shows only the external becoming of cognition (`ExistentPresenceInKnowing`),
/// whereas philosophical discernment integrates BOTH essence externalizing into existence
/// AND existence withdrawing into essence!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualProcessiveBecoming {
    /// Movement 1: substance emerging from within into existent presence (`AnSich` -> `FuerAnderes`).
    pub essence_into_existence: Moment<String>,
    /// Movement 2: existent presence withdrawing back into essence (`FuerAnderes` -> `AnUndFuerSich`).
    pub existence_into_essence: Moment<String>,
    /// Joint integral whole produced as each dissolves into a moment of the other.
    pub integrated_whole: AnUndFuerSich<String>,
}

impl DualProcessiveBecoming {
    /// Demonstrates Hegel's dual processive dynamic of philosophical cognition (`P.55`).
    pub fn unify(essence: &str) -> Self {
        let m1 = AnSich::new(essence)
            .externalize(|e| format!("essence '{e}' crossing over into existent presence (FuerAnderes)"));
        let m1_text = m1.mediated().clone();
        let m2 = m1.return_into_self(|ex| {
            format!("existent presence ({ex}) withdrawing back into its essence")
        });
        let m2_text = m2.explicit().clone();
        let whole = m2.reconcile_with_in_itself(AnSich::new(essence), |rev, ess| {
            format!("Dually processive philosophical whole of '{ess}': {rev}")
        });
        Self {
            essence_into_existence: Moment::preserve("EssenceIntoExistence", m1_text),
            existence_into_essence: Moment::preserve("ExistenceIntoEssence", m2_text),
            integrated_whole: whole,
        }
    }
}

/// Analysis of Euclid's proof of the **Pythagorean theorem** (`P.52, P.54–57`, `[M31–M33]`):
/// exposes why mathematical proof is external to the triangle's own nature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythagoreanProofAnalysis {
    pub theorem: &'static str,
    /// Rote knowledge or empirical measurement is insufficient (`P.54`).
    pub rote_or_empirical_suffices: bool,
    /// Proof dismantles the triangle and reassigns fragments to auxiliary figures (`P.56`).
    pub dismantles_subject_matter: bool,
    /// Auxiliary lines must be drawn in **blind obedience**; relevance appears only in retrospect (`P.57`).
    pub blind_obedience_to_construction: bool,
    /// Proof drops away once the theorem is reached rather than remaining a moment of the result (`P.54`).
    pub proof_external_to_result: bool,
}

/// The poverty of mathematical aim and material (`P.58–61`, `[M33–M34]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathematicalMaterialCritique {
    /// Aim: **Quantity** (*Größe*), unessential nonconceptual difference -> rut of equations (`P.58–59`).
    pub aim_is_nonconceptual_quantity: bool,
    /// Material 1: **Dead Space** — inert empty element of static, disconnected propositions (`P.58`).
    pub dead_space_element: &'static str,
    /// Material 2: **Paralyzed Time = the Numerical Unit (*das Eins*)** (`P.61`).
    pub paralyzed_time_unit: &'static str,
    /// Example where mathematics hits a qualitative conceptual limit: **incommensurability**
    /// of a circle's diameter and circumference (`P.59`).
    pub incommensurability_limit: &'static str,
    /// Applied math pseudo-proofs borrowing synthetic relations from experience (`P.60`).
    pub applied_pseudo_proofs: [&'static str; 2],
}

/// Contradiction exposing why mathematics cannot serve as the ideal for philosophy (`P.54–61`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathematicalDeficiency {
    pub external_construction: &'static str,
    pub dead_material: &'static str,
    pub conceptual_limit: &'static str,
}

impl fmt::Display for MathematicalDeficiency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Mathematical cognition fails as philosophical ideal: {} | {} | conceptual limit: {}",
            self.external_construction, self.dead_material, self.conceptual_limit
        )
    }
}

/// Critique of **Mathematical Cognition** (`P.52–61`, `[M30–M34]`):
/// esteemed by the unphilosophical mind as the ideal for philosophy, yet resting solely on
/// external construction, blind obedience, unessential Quantity, dead space, and paralyzed time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathematicalProofCritique {
    pub logic_bridge: Moment<PhenomenologyToLogicBridge>,
    pub historical_truths: Vec<HistoricalTruth>,
    pub pythagorean: PythagoreanProofAnalysis,
    pub material: MathematicalMaterialCritique,
    pub self_moving_conceptual_necessity: bool,
}

impl MathematicalProofCritique {
    /// Builds Hegel's canonical Pythagorean-theorem and Space/Time mathematical critique (`P.52–61`).
    pub fn pythagorean_example(
        logic_bridge: Moment<PhenomenologyToLogicBridge>,
        historical_truths: Vec<HistoricalTruth>,
    ) -> Self {
        Self {
            logic_bridge,
            historical_truths,
            pythagorean: PythagoreanProofAnalysis {
                theorem: "In a right triangle, the square of the hypotenuse equals the sum of the squares of the other two sides",
                rote_or_empirical_suffices: false,
                dismantles_subject_matter: true,
                blind_obedience_to_construction: true,
                proof_external_to_result: true,
            },
            material: MathematicalMaterialCritique {
                aim_is_nonconceptual_quantity: true,
                dead_space_element: "Dead space: empty inert element of static, isolated propositions",
                paralyzed_time_unit: "Paralyzed time reduced to the lifeless numerical unit (das Eins)",
                incommensurability_limit: "Incommensurability of a circle's diameter and circumference (pi) — an infinite conceptual relation eluding quantity",
                applied_pseudo_proofs: [
                    "Equilibrium of the lever (synthetic law borrowed from experience)",
                    "Relation of space and time in gravitational fall (assumed empirically, then dressed in formulae)",
                ],
            },
            self_moving_conceptual_necessity: false,
        }
    }
}

impl ShapeOfConsciousness for MathematicalProofCritique {
    const NAME: &'static str = "Mathematical Cognition (Pythagorean Proof, Quantity, Dead Space & Unit)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 52, 61, 30, 34);

    type Certainty = PythagoreanProofAnalysis;
    type Truth = BacchanalianRevel;
    type Contradiction = MathematicalDeficiency;
    type Next = BacchanalianRevel;

    fn certainty(&self) -> &Self::Certainty {
        &self.pythagorean
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.self_moving_conceptual_necessity
            && self.pythagorean.dismantles_subject_matter
            && self.pythagorean.blind_obedience_to_construction
        {
            Comparison::Contradiction(MathematicalDeficiency {
                external_construction: "Dismantles the right triangle via auxiliary lines obeyed blindly; external purpose governs throughout",
                dead_material: "Operates on unessential Quantity in dead space and paralyzed time (numerical unit)",
                conceptual_limit: self.material.incommensurability_limit,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Immanent conceptual necessity achieved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            format!(
                "Mathematical self-evidentness (e.g., '{}') is the ideal of scientific proof",
                self.pythagorean.theorem
            ),
            contradiction,
            "Philosophy spurns external mathematical proof in favor of living actuality — Truth as the Bacchanalian Revel (P.62–63)",
        );

        let dual_becoming = DualProcessiveBecoming::unify("Living Conceptual Actuality");
        BacchanalianRevel::commence(self.logic_bridge, dual_becoming)
    }
}

// ---------------------------------------------------------------------------
// P.62–66 [M34–M37]: Philosophical Actuality, Bacchanalian Revel, & Method
// ---------------------------------------------------------------------------

/// One individual participant / shape inside the **Bacchanalian revel** (`P.62–63`, `[M34–M35]`):
/// every member is intoxicated; whenever any attempts to set itself apart in isolation, it
/// dissolves straightaway (*unmittelbar auflöst*), yet is preserved in recollection (*Erinnerung*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevelParticipant {
    pub shape_name: &'static str,
    pub intoxicated_in_dynamic: bool,
    pub attempts_isolation: bool,
}

impl RevelParticipant {
    /// Evaluates the fate of a participant inside the Bacchanalian revel (`P.62`).
    pub const fn fate(&self) -> &'static str {
        if self.attempts_isolation {
            "dissolves straightaway upon setting itself apart"
        } else {
            "moves drunkenly within the process while preserved in the placid whole"
        }
    }
}

/// **Truth as a Bacchanalian Revel** (*bacchantischer Taumel*, `P.62–63`, `[M34–M35]`):
/// "a coming into being and passing away that doesn't itself come to be and pass away...
/// a bacchanalian revel in which there's nary a single participant who isn't drunk, since
/// whenever any sets himself apart he dissolves straightaway, while the revel itself just
/// goes on as placid and pellucid as you please."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BacchanalianRevel {
    pub logic_bridge: Moment<PhenomenologyToLogicBridge>,
    pub dual_becoming: DualProcessiveBecoming,
    pub participants: Vec<RevelParticipant>,
    /// Viewed as a totality at rest, the revel is placid, pellucid repose preserving every shape (`P.62–63`).
    pub placid_pellucid_repose: bool,
}

impl BacchanalianRevel {
    /// Instantiates the Bacchanalian revel of living philosophical truth (`P.62–63`).
    pub fn commence(
        logic_bridge: Moment<PhenomenologyToLogicBridge>,
        dual_becoming: DualProcessiveBecoming,
    ) -> Self {
        Self {
            logic_bridge,
            dual_becoming,
            participants: vec![
                RevelParticipant {
                    shape_name: "Sense-Certainty",
                    intoxicated_in_dynamic: true,
                    attempts_isolation: true,
                },
                RevelParticipant {
                    shape_name: "Perception",
                    intoxicated_in_dynamic: true,
                    attempts_isolation: true,
                },
                RevelParticipant {
                    shape_name: "Understanding",
                    intoxicated_in_dynamic: true,
                    attempts_isolation: false,
                },
                RevelParticipant {
                    shape_name: "Self-Consciousness & Reason",
                    intoxicated_in_dynamic: true,
                    attempts_isolation: false,
                },
            ],
            placid_pellucid_repose: true,
        }
    }

    /// Confirms that **nary a single participant isn't drunk** (`P.62`).
    pub fn all_participants_intoxicated(&self) -> bool {
        !self.participants.is_empty() && self.participants.iter().all(|p| p.intoxicated_in_dynamic)
    }

    /// Any isolated shape dissolves straightaway, yet every distinguishable shape is preserved
    /// in recollection (*Erinnerung*) as a way of life consisting in self-knowledge (`P.62–63`).
    pub fn recollected_shapes(&self) -> Vec<Moment<&'static str>> {
        self.participants
            .iter()
            .map(|p| Moment::preserve(p.shape_name, p.fate()))
            .collect()
    }
}

/// Three non-scientific pseudo-methods rejected in `P.64–66` `[M35–M37]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectedMethodCaricature {
    /// Outdated mathematical scientificality: axioms, divisions, theorems, proofs, deductions (`P.64–65`).
    AntiquatedMathematicalPomp,
    /// Workaday casual conversation / historical curiosity — "just about what a preface does" (`P.65`).
    CasualWorkadayConversation,
    /// The nonmethod of "hunch and hurrah" (*Ahnung und Begeisterung*) and prophetic arbitrariness (`P.66`).
    HunchAndHurrahProphecy,
}

impl Sublate<FormalisticSchematism> for BacchanalianRevel {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> FormalisticSchematism {
        trace.record(
            Citation::new(BookPart::Preface, 62, 66, 34, 37),
            TransitionKind::Sublation,
            "Philosophical Actuality: The Bacchanalian Revel & Method as Logic",
            "Truth is the Bacchanalian revel in which every member is drunk yet the whole abides in placid, pellucid repose",
            "Method is the structure of the whole (= Logic), rejecting mathematical pomp, workaday chat, and prophetic 'hunch and hurrah'",
            "Confronts the final counterfeit of scientific method: Formalistic Schematism (P.67–73)",
        );

        FormalisticSchematism::canonical_caricature(Moment::preserve("BacchanalianRevel", self))
    }
}

// ---------------------------------------------------------------------------
// P.67–73 [M37–M40]: Formalistic Schematism vs. Self-Specifying Conception
// ---------------------------------------------------------------------------

/// The vivid caricatures through which Hegel satirizes **formalistic schematism** (`P.67–72`, `[M37–M40]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchematismExhibits {
    /// Kantian triplicity (*Triplizität*) — instinctually rediscovered by Kant, then degraded
    /// to a lifeless phantom table of terms (`P.67`).
    pub degraded_kantian_triplicity: &'static str,
    /// Reciprocal tagging circle: East/West, contraction/expansion, subjectivity/objectivity (`P.67`).
    pub reciprocal_predicate_pairs: [(&'static str, &'static str); 3],
    /// Medical theory learned in a quarter of an hour: *asthenic, sthenic, indirectly asthenic* (`P.68`).
    pub quarter_hour_medical_theory: [&'static str; 3],
    /// Nature-philosophy analogies: intellect = electricity, animals = nitrogen / South / North (`P.68`).
    pub nature_philosophy_analogies: [&'static str; 2],
    /// Painter's palette with only two colors: red (historical scenes) and green (landscapes) (`P.69`).
    pub two_color_palette: (&'static str, &'static str),
    /// Swipe at Fichte's *Sun-Clear Report*: anatomist's tagged skeleton and grocer's sealed tins,
    /// plunging into sheer amorphous whiteness (`P.69`).
    pub sun_clear_cosmic_chart: &'static str,
    /// Tabular understanding reducing even concrete **magnetism** to a dead external predicate (`P.72`).
    pub tabular_reduction_of_magnetism: &'static str,
}

/// Immanent breakdown of formalistic schematism (`P.67–72`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchematismContradiction {
    pub symptom: &'static str,
    pub tabular_verdict: &'static str,
}

impl fmt::Display for SchematismContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Formalistic schematism ({}) yields only a lifeless table of contents ({})",
            self.symptom, self.tabular_verdict
        )
    }
}

/// **Formalistic Schematism** (`P.67–72`, `[M37–M40]`):
/// paints everything in heaven, on earth, and down below with a two-color palette and arrays
/// the universe like an anatomist's tagged skeleton or sealed tins in a grocer's shop —
/// forever standing aloof and overlooking the concrete matter altogether.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormalisticSchematism {
    pub revel_truth: Moment<BacchanalianRevel>,
    pub exhibits: SchematismExhibits,
    pub specifies_from_within: bool,
}

impl FormalisticSchematism {
    /// Constructs Hegel's full gallery of formalistic caricatures (`P.67–72`).
    pub fn canonical_caricature(revel_truth: Moment<BacchanalianRevel>) -> Self {
        Self {
            revel_truth,
            exhibits: SchematismExhibits {
                degraded_kantian_triplicity: "Kantian triplicity reduced to a lifeless phantom table of terms",
                reciprocal_predicate_pairs: [
                    ("subjectivity", "objectivity"),
                    ("contraction", "expansion"),
                    ("East", "West"),
                ],
                quarter_hour_medical_theory: ["asthenic", "sthenic", "indirectly asthenic"],
                nature_philosophy_analogies: [
                    "intellect consists of electricity",
                    "animals consist of nitrogen or are 'like' South or North",
                ],
                two_color_palette: ("red (for historical scenes)", "green (for landscapes)"),
                sun_clear_cosmic_chart: "Sun-clear cosmic chart: anatomist's tagged skeleton & grocer's labeled tins drowning in sheer amorphous whiteness",
                tabular_reduction_of_magnetism: "Concrete magnetism reduced to an inert predicate instead of its own self-generating vibrancy",
            },
            specifies_from_within: false,
        }
    }

    /// Satirically paints any domain with the two-color formalist palette (`P.69`).
    pub fn paint_with_two_colors(&self, is_historical: bool, subject: &str) -> String {
        let color = if is_historical {
            self.exhibits.two_color_palette.0
        } else {
            self.exhibits.two_color_palette.1
        };
        format!("{subject} [externally coated with {color}]")
    }
}

/// **Self-Specifying Conception** (`P.71, P.73`, `[M39–M40]`):
/// specification is not pinned onto content from a table, but is the self-moving soul of
/// substantive content itself — externalizing into otherness and reintegrating into specific
/// simplicity, assigning itself its own place in the whole while scientific comprehension
/// immerses itself respectfully in the object's life.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfSpecifyingConcept {
    pub prior_revel: Moment<BacchanalianRevel>,
    /// Even devitalized formalism testifies obliquely to the power of developed form (`P.70`).
    pub fate_of_excellence: Moment<&'static str>,
    /// Syllogistic self-specification: Universal -> Particularization -> Reintegrated Simplicity (`P.71`).
    pub organic_specification: Syllogism<&'static str, String, AnUndFuerSich<String>>,
    /// Comprehension forgets aloof overview until the content reintegrates transparently (`P.73`).
    pub immersed_in_objects_inner_necessity: bool,
}

impl ShapeOfConsciousness for FormalisticSchematism {
    const NAME: &'static str = "Formalistic Schematism (Two-Color Palette, Skeleton & Grocer's Tins)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 67, 73, 37, 40);

    type Certainty = SchematismExhibits;
    type Truth = SelfSpecifyingConcept;
    type Contradiction = SchematismContradiction;
    type Next = SelfSpecifyingConcept;

    fn certainty(&self) -> &Self::Certainty {
        &self.exhibits
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.specifies_from_within {
            Comparison::Contradiction(SchematismContradiction {
                symptom: self.exhibits.sun_clear_cosmic_chart,
                tabular_verdict: self.exhibits.tabular_reduction_of_magnetism,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Self-specifying immanent life achieved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.exhibits.degraded_kantian_triplicity,
            contradiction,
            "Content specifies itself from within, ranking itself as a moment of the whole; scientific comprehension immerses itself in the object's inner necessity (P.71, P.73)",
        );

        let syllogism = Syllogism::new(
            "Substantive Content (Universal)",
            "Immanent negativity diversifying into matter-of-fact otherness".to_string(),
            AnUndFuerSich::new(
                "Self-reintegrated specific simplicity assigning itself its place in the whole"
                    .to_string(),
            ),
        );

        SelfSpecifyingConcept {
            prior_revel: self.revel_truth,
            fate_of_excellence: Moment::preserve(
                "ComprehensibilityOfForm",
                "Even superficial misuse of excellence testifies to the power of perfected form (P.70)",
            ),
            organic_specification: syllogism,
            immersed_in_objects_inner_necessity: true,
        }
    }
}

// ---------------------------------------------------------------------------
// P.74–79 [M40–M43]: Being as Thinking, Nous / Eidos = Species, Cunning, Rhythm
// ---------------------------------------------------------------------------

/// **Being Grasped Conceptually as Thinking** (`P.74–79`, `[M40–M43]`):
/// - What sustains any existent presence is **self-identity** = pure abstraction = **thinking** (`P.74`).
/// - **Quality** = simplex specificity = specific thought = the Understanding of what is there:
///   - Recognized by **Anaxagoras** as ***Nous*** (`P.76`).
///   - Conceived by successors as ***eidos* / *idéa*** = specific universality = **species** (*Art*) (`P.76`).
/// - **Cunning of noetic activity** (`P.75`): knowing abjures arbitrary active interference,
///   seeming simply to look on while the object's own specificity resolves itself into a moment.
/// - **Speculative rhythm** (`P.78–79`): logical necessity is the indigenous formation-rhythm of
///   the concrete content itself, neither a dogmatism of assertion nor of self-assurance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeingAsThinking {
    pub self_specifying_concept: Moment<SelfSpecifyingConcept>,
    /// Quality = simplex specificity = self-identity = pure abstraction = thinking (`P.74, P.77`).
    pub quality_as_nous: AnUndFuerSich<&'static str>,
    /// Exact identity of Platonic *eidos* / *idéa* with plain **species** (*Art*) (`P.76`).
    pub eidos_equals_species: bool,
    /// Knowing cunningly looks on as the object's separate interest turns into a moment of the whole (`P.75`).
    pub cunning_of_noetic_activity: bool,
    /// Logical necessity as the indigenous speculative rhythm of the content (`P.78`).
    pub speculative_rhythm: &'static str,
    /// Conventional wisdom reacts either defensively (fearing shame of learning) or with unspeculative applause (`P.79`).
    pub anticipatory_assurance_note: &'static str,
}

impl BeingAsThinking {
    /// Closes the syllogism of `SelfSpecifyingConcept` into `BeingAsThinking` (`P.74–79`).
    pub fn from_self_specifying(concept: SelfSpecifyingConcept) -> Self {
        let _closed_summary = concept
            .organic_specification
            .clone()
            .mediate(|u, p, s| format!("{u} -> {p} -> {}", s.actual()));

        Self {
            self_specifying_concept: Moment::preserve("SelfSpecifyingConcept", concept),
            quality_as_nous: AnUndFuerSich::new(
                "Quality = simplex specificity = Anaxagorean Nous = self-moving, self-differentiating thought",
            ),
            eidos_equals_species: true,
            cunning_of_noetic_activity: true,
            speculative_rhythm: "Logical necessity: the indigenous rhythm of organic integrity where concrete existence attains logical form from within",
            anticipatory_assurance_note: "Prefatory narration remains anticipatory assurance; truth is proved only in speculative exposition itself (P.79)",
        }
    }
}

impl Sublate<BeingAsThinking> for SelfSpecifyingConcept {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> BeingAsThinking {
        let result = BeingAsThinking::from_self_specifying(self);
        trace.record(
            Citation::new(BookPart::Preface, 74, 79, 40, 43),
            TransitionKind::Sublation,
            "Being as Thinking (Nous, Eidos/Species, Cunning of Reason, Speculative Rhythm)",
            "What sustains existent presence is self-identity = pure abstraction = thinking (Anaxagoras's Nous; eidos = species)",
            "Because self-identity is negativity, stable existence dissolves of itself while knowing cunningly looks on without external manipulation",
            "Concrete existence passes from within into logical form — the rhythm of the speculative, now demanding the strenuous work of conceptual thinking (P.78–80)",
        );
        result
    }
}

/// Executes the complete fourth movement of the Preface (`P.49–79`, `[M29–M43]`).
pub fn execute(
    logic_bridge: PhenomenologyToLogicBridge,
    trace: &mut PhenomenologicalTrace,
) -> BeingAsThinking {
    let dualism = RigidTrueFalseDualism::new(
        Moment::preserve("PhenomenologyToLogicBridge", logic_bridge),
        TrueFalseMisconception::MintedCoin,
    );
    let math_critique = dualism.experience(trace);
    let revel = math_critique.experience(trace);
    let schematism = revel.sublate(trace);
    let self_specifying = schematism.experience(trace);
    self_specifying.sublate(trace)
}

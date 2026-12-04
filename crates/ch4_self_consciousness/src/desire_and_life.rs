//! # Desire, Life, and the Concept of Spirit (`IV.¶1–22`, `[M121–M127]`)
//!
//! Having drawn back the curtain of appearance at the close of Chapter III
//! (*Force and Understanding*), consciousness enters the **homeland of truth**
//! (*einheimisches Reich der Wahrheit*, `IV.¶3 [M121]`): a form of certainty
//! that takes *itself* to be its object (`Concept == Object`,
//! `Being-in-itself == Being-for-other`, `IV.¶2 [M121]`).
//!
//! Yet in its initial immediacy self-consciousness faces a fatal dilemma:
//! - If it distinguishes only itself from itself, the difference vanishes at
//!   once into the static tautology **`"I am I"`** (*Ich bin Ich*, `IV.¶5 [M121]`).
//! - To be genuinely self-conscious, otherness must subsist as a form of being;
//!   the tension between this sensuous appearance and the I's oneness with
//!   itself makes self-consciousness the very epitome of **Desire** (*Begierde*,
//!   `IV.¶6–7 [M121–M122]`).
//!
//! Meanwhile, behind consciousness's back (*für uns*), the negative object has
//! reflected into itself as **Life** (*Leben*, `IV.¶8–15 [M122–M125]`): a fluid
//! universal medium that divides into independent living shapes, consumes its
//! inorganic nature in the process of life, undergoes a double reversal in which
//! consumption dissolves individuality while dissolution engenders new
//! individuals, and reflects into the **simplex genus** (*einfache Gattung*).
//!
//! Because Life regenerates itself as an independent genus, **Desire** fails to
//! win lasting self-certainty by annihilating mere living objects: each act of
//! consumption reproduces both the independent object and desire itself
//! (`IV.¶17–18 [M125–M126]`). Self-consciousness can attain satisfaction **only
//! in an object that brings about negation within itself** while remaining
//! independent — i.e., **another self-consciousness** (`IV.¶19–21 [M126–M127]`),
//! yielding the first **Concept of Spirit**: *"an I that is a we and a we that
//! is an I"* (*Ich, das Wir, und Wir, das Ich ist*, `IV.¶22 [M127]`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, FuerSich,
    InfinityAndSelfRelation, Moment, PhenomenologicalTrace, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, TransitionKind,
};

/// The dual object confronting immediate self-consciousness (`IV.¶6–7 [M121–M122]`):
/// the expanse of the sensuous/perceptual world stamped as non-self-conscious
/// appearance alongside the I's own oneness with itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualObject {
    /// First moment: the sensuous/perceptual expanse existing as mere appearance
    /// with the character of a negative complement (`non-I`).
    pub sensuous_appearance: FuerAnderes<String>,
    /// Second moment: self-consciousness's own oneness with itself, its true essence.
    pub self_equality: FuerSich<String>,
}

/// Preserved evanescent moments carried over from Chapters I–III (`IV.¶1, 4 [M121]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreservedConsciousnessMoments {
    /// Sense-certainty's `'matter-of-fact being'` (*Meinen*), now a null moment.
    pub sense_certainty_being: Moment<&'static str>,
    /// Perception's `'concrete thing'` (singularity vs. universality), now evanescent.
    pub perception_thing: Moment<&'static str>,
    /// Understanding's `'force'` and vacuous `'inner'`, now transparent to the I.
    pub understanding_force: Moment<&'static str>,
}

/// Immanent contradiction of immediate, motionless self-consciousness (`IV.¶5–7 [M121–M122]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImmediateSelfContradiction {
    /// Distinguishing only I from I yields the motionless tautology `"I am I"`,
    /// devoid of subsisting otherness and therefore not yet genuinely self-conscious.
    MotionlessTautology {
        tautology: &'static str,
        tension_with_appearance: &'static str,
    },
}

impl fmt::Display for ImmediateSelfContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImmediateSelfContradiction::MotionlessTautology {
                tautology,
                tension_with_appearance,
            } => write!(
                f,
                "Static tautology '{tautology}' lacks subsisting otherness; {tension_with_appearance}"
            ),
        }
    }
}

/// Self-consciousness in its initial entry into the **homeland of truth**
/// (`IV.¶1–7 [M121–M122]`), poised between static tautology (`"I am I"`) and
/// the dynamic tension of Desire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmediateSelfConsciousness {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub preserved_moments: PreservedConsciousnessMoments,
    pub dual_object: DualObject,
    pub in_itself_equals_for_other: bool,
}

impl ImmediateSelfConsciousness {
    /// Enters Chapter IV from Chapter III's [`InfinityAndSelfRelation`] (`IV.¶1–4 [M121]`).
    pub fn enter_homeland_of_truth(input: InfinityAndSelfRelation) -> Self {
        let infinite_distinction = input.infinite_self_distinction.explicit().clone();
        Self {
            understanding_truth: Moment::preserve("InfinityAndSelfRelation", input),
            preserved_moments: PreservedConsciousnessMoments {
                sense_certainty_being: Moment::preserve(
                    "SenseCertainty",
                    "matter-of-fact being reduced to an evanescent moment",
                ),
                perception_thing: Moment::preserve(
                    "Perception",
                    "concrete thing (singularity/universality) reduced to an abstraction",
                ),
                understanding_force: Moment::preserve(
                    "Understanding",
                    "force and vacuous inner transparent to self-consciousness",
                ),
            },
            dual_object: DualObject {
                sensuous_appearance: FuerAnderes::new(
                    "Expanse of the sensuous/perceptual world stamped as negative appearance"
                        .to_string(),
                ),
                self_equality: FuerSich::new(format!("I = I (from {infinite_distinction})")),
            },
            in_itself_equals_for_other: true,
        }
    }

    /// Exposes the motionless tautology `"I am I"` (*Ich bin Ich*, `IV.¶5 [M121]`):
    /// when the I distinguishes only itself from itself, otherness vanishes instantly.
    pub fn static_tautology(&self) -> SpeculativeProposition<&'static str, &'static str> {
        SpeculativeProposition::new("I", "I", "I am I (Ich bin Ich)")
    }

    /// Verifies that in self-consciousness, certainty matches its truth:
    /// `Concept == Object` and `Being-in-itself == Being-for-other` (`IV.¶2 [M121]`).
    pub const fn certainty_matches_truth_in_principle(&self) -> bool {
        self.in_itself_equals_for_other
    }
}

impl ShapeOfConsciousness for ImmediateSelfConsciousness {
    const NAME: &'static str = "Immediate Self-Consciousness (I = I)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 1, 7, 121, 122);

    type Certainty = DualObject;
    type Truth = &'static str;
    type Contradiction = ImmediateSelfContradiction;
    type Next = Desire;

    fn certainty(&self) -> &Self::Certainty {
        &self.dual_object
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(ImmediateSelfContradiction::MotionlessTautology {
            tautology: "I am I",
            tension_with_appearance: "to prove its oneness with itself against subsisting sensuous otherness, self-consciousness must become Desire (Begierde)",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            "I is both content and relating; certainty equals truth (I = I) against negative sensuous appearance",
            contradiction,
            "Self-consciousness moves out of static tautology into Desire (Begierde), confronting an implicitly living object",
        );

        let life = Life::new_fluid_medium();
        Desire {
            understanding_truth: self.understanding_truth,
            preserved_moments: self.preserved_moments,
            living_world: life,
            desire_cycles: 0,
            objects_consumed: Vec::new(),
            satisfaction_achieved: false,
        }
    }
}

impl Sublate<Desire> for ImmediateSelfConsciousness {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> Desire {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// Life (Leben) and the Simplex Genus (Gattung) — IV.¶8–15 [M122–M125]
// ---------------------------------------------------------------------------

/// An independent living organism (*Gestalt des Lebens*, `IV.¶10–12 [M123–M124]`):
/// subsists for itself inside the fluid universal medium by pitting itself
/// against substance at large and consuming inorganic nature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivingShape {
    pub name: String,
    pub asserts_independence_against_flux: bool,
    pub consumes_inorganic_nature: bool,
    pub dissolved_back_into_flux: bool,
}

impl LivingShape {
    /// Creates a living individual differentiated out of the universal fluid medium.
    pub fn emerge(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            asserts_independence_against_flux: true,
            consumes_inorganic_nature: true,
            dissolved_back_into_flux: false,
        }
    }
}

/// Record of one complete circulation of **Life** (`IV.¶9–14 [M122–M125]`):
/// differentiation into living shapes -> process of consumption -> double
/// reversal (consumption dissolves individuality; dissolution engenders new
/// individuals).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifeCirculationReport {
    pub formed_shapes: usize,
    pub consumed_by_process: usize,
    pub regenerated_individuals: usize,
    pub whole_sustains_itself: bool,
}

/// **Life** (*Leben*, `IV.¶8–15 [M122–M125]`): the negative object reflected
/// into itself — infinity as the sublated being of all variants, a pure axial
/// dynamism at rest amidst tumultuous boundlessness, the simplex nature of Time
/// having the enduring appearance of Space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Life {
    /// The simplex universal fluid medium (*allgemeines flüssiges Medium*, `IV.¶9`).
    pub fluid_medium: AnSich<&'static str>,
    /// Independent living shapes currently differentiated within the medium (`IV.¶10–11`).
    pub living_shapes: Vec<LivingShape>,
    /// Number of complete formative-and-dissolutive cycles traversed (`IV.¶12–14`).
    pub cycles_completed: usize,
    /// Counter used to name regenerated organisms across cycles.
    next_generation_id: usize,
}

impl Life {
    /// Initializes Life as the fluid universal medium dividing into initial
    /// independent life-forms (`IV.¶8–11 [M122–M123]`).
    pub fn new_fluid_medium() -> Self {
        Self {
            fluid_medium: AnSich::new(
                "Simplex universal fluid medium: Time with the enduring appearance of Space",
            ),
            living_shapes: vec![
                LivingShape::emerge("living-shape-1"),
                LivingShape::emerge("living-shape-2"),
            ],
            cycles_completed: 0,
            next_generation_id: 3,
        }
    }

    /// Executes one full dialectical circulation of Life (`IV.¶10–14 [M123–M125]`):
    ///
    /// 1. **Formation**: the nonfinite negative oneness divides into independent
    ///    `LivingShape`s (`IV.¶10–11`).
    /// 2. **Process of Life**: each living shape asserts itself by consuming
    ///    inorganic nature (`IV.¶12`).
    /// 3. **Double Reversal** (`IV.¶13`): consuming life's essence dissolves
    ///    individuality back into the universal flux, while dissolving individual
    ///    subsistence divides the undifferentiated flux and engenders fresh
    ///    individuals!
    pub fn circulate(&mut self) -> LifeCirculationReport {
        let formed = self.living_shapes.len();
        let mut consumed = 0usize;

        for shape in &mut self.living_shapes {
            if shape.consumes_inorganic_nature {
                // Reversal 1: maintaining itself at the expense of the universal
                // sublates its own contrariety and dissolves it back into the flux.
                shape.dissolved_back_into_flux = true;
                consumed += 1;
            }
        }

        // Reversal 2: the dissolution of individual subsistence is itself the
        // division of the simplex flux that engenders new living individuals.
        let mut next_gen = Vec::with_capacity(consumed.max(1));
        for _ in 0..consumed.max(1) {
            let id = self.next_generation_id;
            self.next_generation_id += 1;
            next_gen.push(LivingShape::emerge(format!("living-shape-{id}")));
        }

        let regenerated = next_gen.len();
        self.living_shapes = next_gen;
        self.cycles_completed += 1;

        LifeCirculationReport {
            formed_shapes: formed,
            consumed_by_process: consumed,
            regenerated_individuals: regenerated,
            whole_sustains_itself: !self.living_shapes.is_empty(),
        }
    }

    /// When Desire destroys one living shape, Life's self-sustaining circulation
    /// immediately regenerates another independent living shape (`IV.¶14, 18`).
    pub fn destroy_one_and_regenerate(&mut self, target_name: &str) -> String {
        if let Some(pos) = self.living_shapes.iter().position(|s| s.name == target_name) {
            self.living_shapes.remove(pos);
        } else if !self.living_shapes.is_empty() {
            self.living_shapes.remove(0);
        }

        let id = self.next_generation_id;
        self.next_generation_id += 1;
        let fresh = format!("living-shape-{id}");
        self.living_shapes.push(LivingShape::emerge(fresh.clone()));
        self.cycles_completed += 1;
        fresh
    }
}

/// The **simplex genus** (*einfache Gattung*, `IV.¶15 [M125]`): the reflected
/// oneness containing Life's formative and processual moments in sublated form.
/// Because it does not exist *for itself* as genus, it relegates life's presence
/// to an other: conscious / self-conscious being.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimplexGenus {
    pub reflected_unity: AnSich<&'static str>,
    pub cycles_traversed: usize,
    pub present_to_itself_as_genus: bool,
    pub relegated_to_consciousness: bool,
}

impl DeterminateNegation for Life {
    type Negated = SimplexGenus;

    fn determinate_negate(mut self) -> Self::Negated {
        if self.cycles_completed == 0 {
            self.circulate();
        }
        SimplexGenus {
            reflected_unity: AnSich::new(
                "Simplex genus (einfache Gattung): self-sustaining whole of unfolding and dissolving",
            ),
            cycles_traversed: self.cycles_completed,
            present_to_itself_as_genus: false,
            relegated_to_consciousness: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Desire (Begierde) and Its Endless Loop — IV.¶16–21 [M125–M127]
// ---------------------------------------------------------------------------

/// Result of attempting to satisfy **Desire** by annihilating a mere living
/// object (`IV.¶17–18 [M125–M126]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumptionOutcome {
    /// The living object destroyed by Desire.
    pub consumed_object: String,
    /// The new independent living object immediately regenerated by Life.
    pub regenerated_object: String,
    /// Desire is inevitably reproduced alongside the new object (`IV.¶18`).
    pub desire_reproduced: bool,
    /// Whether lasting, verified self-certainty was achieved (always `false` here).
    pub lasting_satisfaction: bool,
}

/// How an object undergoes negation vis-à-vis self-consciousness (`IV.¶19–20 [M126]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectNegationMode {
    /// External consumption of a mere thing or animate life-form: annihilates the
    /// object, making satisfaction contingent and reproducing desire (`IV.¶18`).
    ExternalConsumption,
    /// Absolute negation carried out by the object *within itself* while
    /// remaining independent: **another self-consciousness** (`IV.¶19–20`).
    SelfNegationInIndependence,
}

/// Immanent contradiction of immediate **Desire** (`IV.¶18–20 [M126]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesireContradiction {
    /// Destroying mere living objects cannot confer lasting self-certainty:
    /// satisfaction depends on the object's independent existence, so annulling
    /// it only regenerates both otherness and desire anew.
    EndlessReproductionOfOtherness { cycles_attempted: usize },
}

impl fmt::Display for DesireContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DesireContradiction::EndlessReproductionOfOtherness { cycles_attempted } => write!(
                f,
                "Desire fails after {cycles_attempted} consumption cycle(s): annulling a merely living object reproduces both independent otherness and desire; satisfaction requires an object that negates itself in itself — another self-consciousness"
            ),
        }
    }
}

/// Self-consciousness as **Desire** (*Begierde*, `IV.¶7, 16–21 [M122, M125–M127]`):
/// certain of the nullity of the independent living object, it attempts to
/// verify its self-certainty by consuming it, only to experience the object's
/// obstinate independence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desire {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub preserved_moments: PreservedConsciousnessMoments,
    pub living_world: Life,
    pub desire_cycles: usize,
    pub objects_consumed: Vec<String>,
    pub satisfaction_achieved: bool,
}

impl Desire {
    /// Attempts to attain objective self-certainty by negating and consuming a
    /// living object (`IV.¶17–18 [M125–M126]`).
    ///
    /// Executes Hegel's proof of Desire's endless loop: because satisfaction is
    /// contingent upon sublating an independent other, destroying the object
    /// simultaneously removes the condition of satisfaction and regenerates both
    /// independent otherness (via Life) and Desire anew.
    pub fn consume_living_object(&mut self, target_name: &str) -> ConsumptionOutcome {
        let regenerated = self.living_world.destroy_one_and_regenerate(target_name);
        self.desire_cycles += 1;
        self.objects_consumed.push(target_name.to_string());
        self.satisfaction_achieved = false;

        ConsumptionOutcome {
            consumed_object: target_name.to_string(),
            regenerated_object: regenerated,
            desire_reproduced: true,
            lasting_satisfaction: false,
        }
    }

    /// Evaluates whether a given [`ObjectNegationMode`] can genuinely satisfy
    /// self-consciousness (`IV.¶19–20 [M126]`):
    /// *"a self-conscious being attains its satisfaction only in another
    /// self-conscious being."*
    pub const fn can_attain_satisfaction_with(mode: ObjectNegationMode) -> bool {
        matches!(mode, ObjectNegationMode::SelfNegationInIndependence)
    }
}

impl ShapeOfConsciousness for Desire {
    const NAME: &'static str = "Desire (Begierde)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 16, 21, 125, 127);

    type Certainty = Vec<String>;
    type Truth = &'static str;
    type Contradiction = DesireContradiction;
    type Next = ConceptOfSpirit;

    fn certainty(&self) -> &Self::Certainty {
        &self.objects_consumed
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(DesireContradiction::EndlessReproductionOfOtherness {
            cycles_attempted: self.desire_cycles,
        })
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // Record Life's own internal circulation into the Simplex Genus (IV.¶8–15).
        let report = self.living_world.circulate();
        trace.record(
            Citation::new(BookPart::Ch4SelfConsciousness, 8, 15, 122, 125),
            TransitionKind::DeterminateNegation,
            "Life (Leben)",
            "Fluid universal medium dividing into independent living shapes",
            format!(
                "Double reversal: {} living shape(s) assert independence by consuming inorganic nature, dissolving back into flux while engendering {} new individual(s)",
                report.formed_shapes, report.regenerated_individuals
            ),
            "Reflected unity as Simplex Genus (einfache Gattung), which exists as genus only for another — conscious being",
        );

        // Execute Desire's experiential breakdown across at least two consumption cycles (IV.¶16–20).
        if self.desire_cycles == 0 {
            let first = self.consume_living_object("living-shape-1");
            let _second = self.consume_living_object(&first.regenerated_object);
        }

        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        let genus = self.living_world.determinate_negate();

        trace.record(
            Citation::new(BookPart::Ch4SelfConsciousness, 16, 22, 125, 127),
            TransitionKind::Sublation,
            Self::NAME,
            "Simple I certain of the nullity of the living other, verifying itself by annihilating it",
            contradiction,
            "Dualization of self-consciousness: satisfaction only in another self-consciousness — Concept of Spirit ('I that is We, and We that is I')",
        );

        ConceptOfSpirit {
            understanding_truth: self.understanding_truth,
            preserved_moments: self.preserved_moments,
            sublated_genus: Moment::preserve("SimplexGenus", genus),
            desire_cycles_sublated: Moment::preserve("DesireCycles", self.desire_cycles),
            dual_reflection: FuerSich::new(
                "Self-consciousness existing for a self-consciousness: as much I as Object"
                    .to_string(),
            ),
            daylight_of_spirit: AnSich::new(
                "Striding forth from the colorific shimmer of the sensuous here-and-now and the empty night of the supersensuous beyond into the daylight of spirit's presence",
            ),
        }
    }
}

impl Sublate<ConceptOfSpirit> for Desire {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ConceptOfSpirit {
        self.experience(trace)
    }
}

/// The first **Concept of Spirit** (*Begriff des Geistes*, `IV.¶21–22 [M126–M127]`):
/// *"an I that is a we and a we that is an I"* (*Ich, das Wir, und Wir, das Ich ist*).
///
/// Marks the decisive turning point of consciousness, stepping out of the
/// sensuous here-and-now and the empty supersensuous beyond into the
/// **daylight of spirit's presence** (*den geistigen Tag der Gegenwart*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptOfSpirit {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub preserved_moments: PreservedConsciousnessMoments,
    pub sublated_genus: Moment<SimplexGenus>,
    pub desire_cycles_sublated: Moment<usize>,
    pub dual_reflection: FuerSich<String>,
    pub daylight_of_spirit: AnSich<&'static str>,
}

impl ConceptOfSpirit {
    /// Returns Hegel's canonical speculative formula of Spirit (`IV.¶22 [M127]`):
    /// `"an I that is a we and a we that is an I"`.
    pub const fn spirit_proposition(&self) -> SpeculativeProposition<&'static str, &'static str> {
        SpeculativeProposition::new("I", "We", "an I that is a we and a we that is an I")
    }

    /// Confirms the three conceptual moments of self-consciousness (`IV.¶21 [M126–M127]`):
    /// (a) sheer undifferentiated I, (b) absolute mediation as desire, and
    /// (c) dual reflection / living self-conscious being as its own genus.
    pub const fn three_moments_realized(&self) -> bool {
        *self.desire_cycles_sublated.get() > 0 && self.sublated_genus.get().relegated_to_consciousness
    }
}

//! # Second Cycle: Splitting Unity (`One`) and Diversity (`Also`) Between Thing and Consciousness (`II.¶12–16`, `[M84–M87]`)
//!
//! Having discovered in the First Cycle that pure apprehension collapses into
//! self-reflection, consciousness traverses the cycle again — no longer naively,
//! but aware that **reflection into itself** (*Reflexion in sich*) interferes with
//! pure apprehension (`II.¶12`, `[M84–M85]`). Unlike Sense-Certainty (which took
//! its return into the `I` as truth accruing to `I`), perceiving consciousness
//! knows that what accrues to it is **untruth** (*Unwahrheit*), and sets out to
//! sublate this untruth by **separating apprehension from reflection** — taking
//! one contradictory moment *upon itself* (*auf sich nehmen*) so that the Thing
//! stays self-same:
//!
//! 1. **Strategy 1 ([`ThingAsOneConsciousnessAsAlso`], `II.¶13–14`, `[M85–M86]`)**:
//!    The Thing *in itself* is purely **`One`**; diversity is blamed on *our*
//!    disjoint sense organs (*white only to our eyes, tangy to our tongue, cubical
//!    to our touch* — consciousness casts itself as the universal medium `Also`).
//!    - *Refutation (`II.¶14`)*: Bare oneness makes a thing *like* all other things;
//!      only **specificity** (*Bestimmtheit*) integral to the Thing itself excludes
//!      others. Thus the plurality of properties truly belongs to the **Thing itself**!
//! 2. **Strategy 2 ([`ThingAsAlsoConsciousnessAsOne`], `II.¶15–16`, `[M86–M87]`)**:
//!    Reversing roles, the Thing becomes the **`Also`** — a mere **outer wrapping**
//!    (*umschließende Oberfläche*) of **"free materialities"** (*freie Materien*) —
//!    while consciousness assumes the **`One`** upon *itself* by invoking the
//!    famous **`"insofar as"` (*insofern*)**: *"insofar as it's white, it's not
//!    cubical, and insofar as it's cubical and also white, it isn't tangy."*
//!    - *Refutation (`II.¶16`)*: Comparing both strategies reveals that consciousness
//!      has alternately turned **both itself and the Thing** into a stark `One` and
//!      a diffused `Also`. Hence the dual movement belongs to **the Thing itself**:
//!      implicit in what is true there is a **contrary truth** (*entgegengesetzte
//!      Wahrheit*)!

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerSich, MediatedUniversalThis, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, TransitionKind,
};

use crate::first_cycle::DeceptionBlameLog;
use crate::thing::{ExclusiveOne, Property, SenseModality, Thing};
use crate::third_cycle::SplitAcrossDifferentThings;

/// Citation for consciousness recognizing its self-reflection in perceiving (`II.¶12`, `[M84–M85]`).
pub const SELF_REFLECTIVE_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 12, 12, 84, 85);

/// Citation for Strategy 1: Thing as `One`, Consciousness as `Also` via sense organs (`II.¶13–14`, `[M85–M86]`).
pub const THING_ONE_CONSCIOUSNESS_ALSO_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 13, 14, 85, 86);

/// Citation for Strategy 2: Thing as `Also` ("free materialities"), Consciousness as `One` via `"insofar as"` (`II.¶15–16`, `[M86–M87]`).
pub const THING_ALSO_CONSCIOUSNESS_ONE_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 15, 16, 86, 87);

/// Tracks which side (Thing vs Consciousness) is assigned `One` vs `Also` in a given strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoleAssignment {
    /// Strategy 1 (`II.¶13`): Thing = `One`, Consciousness = `Also` (sense-organ dispersion).
    ThingOneConsciousnessAlso,
    /// Strategy 2 (`II.¶15`): Thing = `Also` (free materialities), Consciousness = `One` (`insofar as`).
    ThingAlsoConsciousnessOne,
}

/// Organ-by-organ fragmentation of a Thing's properties inside perceiving
/// consciousness (`II.¶13`, `[M85]`):
///
/// > *"So actually a thing is white only to our eyes, and also tangy to our tongue,
/// > and also cubical to our touch, and so on... Thus we ourselves are the universal
/// > medium within which such moments fragment and exist by themselves."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenseOrganDispersion {
    /// Pairs of `(sense_modality, dispersed_property_name)`.
    pub organ_channels: Vec<(SenseModality, String)>,
}

impl SenseOrganDispersion {
    /// Disperses a Thing's properties across consciousness's disjoint sense organs.
    pub fn disperse_from(thing: &Thing) -> Self {
        let organ_channels = thing
            .properties
            .iter()
            .map(|p| (p.modality, p.name.clone()))
            .collect();
        Self { organ_channels }
    }

    /// Formats Hegel's sense-organ attribution ("white only to our eyes, tangy to our tongue...").
    pub fn describe_fragmentation(&self) -> String {
        self.organ_channels
            .iter()
            .map(|(organ, prop)| format!("{prop} only to our {organ}"))
            .collect::<Vec<_>>()
            .join(", and also ")
    }
}

/// The Thing downgraded in Strategy 2 (`II.¶15`, `[M86]`) to an assemblage of
/// **"free materialities"** (*freie Materien*) enclosed merely in a kind of
/// **outer wrapping** (*umschließende Oberfläche*) rather than a `One`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreeMaterialities {
    pub thing_name: String,
    pub outer_wrapping_here: String,
    pub material_modes: Vec<String>,
}

impl FreeMaterialities {
    /// Converts a Thing's properties into independent "free materialities" inside an outer wrapping.
    pub fn from_thing(thing: &Thing) -> Self {
        Self {
            thing_name: thing.name.clone(),
            outer_wrapping_here: thing.medium.simplex_here.clone(),
            material_modes: thing
                .properties
                .iter()
                .map(|p| format!("{}-matter", p.name))
                .collect(),
        }
    }
}

/// Consciousness's **`"insofar as"` (*insofern*)** guard (`II.¶15`, `[M86]`):
/// assumes responsibility for the exclusive `One` so that the Thing's properties
/// do not collapse into one inside the Thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsofarGuard {
    /// Explicit `"insofar as"` clauses separating properties (e.g., `"insofar as it is white, it is not cubical"`).
    pub clauses: Vec<String>,
}

impl InsofarGuard {
    /// Generates Hegel's exact `"insofar as"` (*insofern*) clauses across the Thing's properties.
    pub fn shield_properties(properties: &[Property]) -> Self {
        let mut clauses = Vec::new();
        for pair in properties.windows(2) {
            clauses.push(format!(
                "insofar as it is {}, it is not {}",
                pair[0].name, pair[1].name
            ));
        }
        if properties.len() >= 3 {
            clauses.push(format!(
                "insofar as it is {} and also {}, it is not {}",
                properties[2].name, properties[0].name, properties[1].name
            ));
        }
        Self { clauses }
    }
}

/// Contradictions emerging across the Second Cycle (`II.¶12–16`, `[M84–M87]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecondCycleContradiction {
    /// `II.¶12`: Pure apprehension is impossible because consciousness's own
    /// reflection into itself alters what it apprehends; it must actively separate
    /// apprehension from reflection.
    ReflectionInterferesWithPureApprehension { self_blame_count: usize },
    /// `II.¶14`: Bare `One` cannot differentiate one thing from another — being
    /// `One` makes every thing *like* all others! Only specific properties integral
    /// to the Thing itself exclude others, forcing the Thing to be the `Also`.
    MereOnenessCannotDifferentiateThings {
        thing_name: String,
        integral_properties: Vec<String>,
    },
    /// `II.¶16`: Reviewing Strategy 1 and Strategy 2 exposes that consciousness has
    /// alternately made *both* itself and the Thing into a stark `One` and a
    /// diffused `Also` — proving the dual contrary movement resides in the Thing itself.
    BothConsciousnessAndThingAlternateOneAndAlso {
        first_strategy: RoleAssignment,
        second_strategy: RoleAssignment,
    },
}

impl fmt::Display for SecondCycleContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecondCycleContradiction::ReflectionInterferesWithPureApprehension {
                self_blame_count,
            } => write!(
                f,
                "After {self_blame_count} self-blaming reversals, perception realizes its own reflection into itself interferes with pure apprehension."
            ),
            SecondCycleContradiction::MereOnenessCannotDifferentiateThings {
                thing_name,
                integral_properties,
            } => write!(
                f,
                "Being merely One makes '{thing_name}' identical to every other One; it excludes others only via its own integral properties [{}], making the Thing itself the Also.",
                integral_properties.join(", ")
            ),
            SecondCycleContradiction::BothConsciousnessAndThingAlternateOneAndAlso { .. } => {
                write!(
                    f,
                    "Consciousness has alternately made both itself and the Thing into a stark One and a diffused Also; thus the Thing itself contains a contrary truth."
                )
            }
        }
    }
}

/// **Second Cycle, Entry (`II.¶12`, `[M84–M85]`)**: Consciousness aware of its
/// own reflection into itself, intending to separate its distorting reflection
/// from pure apprehension by taking untruth *upon itself*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfReflectivePerception {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub first_cycle_blames: Moment<DeceptionBlameLog>,
    pub certainty_claim: &'static str,
}

impl SelfReflectivePerception {
    /// Constructs `SelfReflectivePerception` from the involution at the end of Cycle 1.
    pub fn from_first_cycle(
        sense_truth: Moment<MediatedUniversalThis>,
        thing: Thing,
        first_cycle_blames: Moment<DeceptionBlameLog>,
    ) -> Self {
        Self {
            sense_truth,
            thing,
            first_cycle_blames,
            certainty_claim: "By separating my own reflection into myself from pure apprehension and taking the untruth upon myself, I can preserve the Thing in its true self-sameness.",
        }
    }
}

impl ShapeOfConsciousness for SelfReflectivePerception {
    const NAME: &'static str = "Perception — Second Cycle (Entry): Self-Reflective Separation";
    const CITATION: Citation = SELF_REFLECTIVE_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = SecondCycleContradiction;
    type Next = ThingAsOneConsciousnessAsAlso;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let count = self.first_cycle_blames.get().len();
        if count > 0 {
            Comparison::Contradiction(
                SecondCycleContradiction::ReflectionInterferesWithPureApprehension {
                    self_blame_count: count,
                },
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                SecondCycleContradiction::ReflectionInterferesWithPureApprehension {
                    self_blame_count: 0,
                }
            }
        };

        let organ_dispersion = SenseOrganDispersion::disperse_from(&self.thing);
        let fragmentation_desc = organ_dispersion.describe_fragmentation();

        trace.record(
            SELF_REFLECTIVE_CITATION,
            TransitionKind::Recollection,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            format!(
                "Consciousness holds fast to the Thing as One (in-itself) while taking the universal medium (Also) upon itself as sense-organ fragmentation: {fragmentation_desc}."
            ),
        );

        let thing_one = self.thing.unity.clone();
        ThingAsOneConsciousnessAsAlso {
            sense_truth: self.sense_truth,
            thing: self.thing,
            thing_in_itself: AnSich::new(thing_one),
            consciousness_as_medium: FuerSich::new(organ_dispersion),
            strategy: RoleAssignment::ThingOneConsciousnessAlso,
            first_cycle_blames: self.first_cycle_blames,
            certainty_claim: "The Thing in itself is pure One; diversity belongs solely to us (white to our eyes, tangy to our tongue, cubical to our touch).",
        }
    }
}

/// **Second Cycle, Strategy 1 (`II.¶13–14`, `[M85–M86]`)**:
/// - **Thing (`AnSich`)**: pure exclusive **`One`**.
/// - **Consciousness (`FuerSich`)**: the universal medium (**`Also`**) dispersing
///   the Thing across eyes, tongue, and touch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThingAsOneConsciousnessAsAlso {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub thing_in_itself: AnSich<ExclusiveOne>,
    pub consciousness_as_medium: FuerSich<SenseOrganDispersion>,
    pub strategy: RoleAssignment,
    pub first_cycle_blames: Moment<DeceptionBlameLog>,
    pub certainty_claim: &'static str,
}

impl ThingAsOneConsciousnessAsAlso {
    /// Executes Hegel's three-step deduction (`II.¶14`, `[M85–M86]`):
    /// 1. The Thing exists *in itself* — whatever is in it belongs to its own essence.
    /// 2. Its specific properties distinguish it from other things *integrally*,
    ///    forming a plurality within it.
    /// 3. Abiding within the Thing, they exist indifferently alongside one another —
    ///    proving the Thing itself is the `Also`!
    pub fn bare_oneness_fails_to_exclude_other_thing(&self, other_one: &ExclusiveOne) -> bool {
        !self
            .thing_in_itself
            .implicit()
            .distinguishes_by_bare_oneness(other_one)
            && self.thing.verify_exclusive_specificity()
            && self.thing.verify_indifferent_interpenetration()
    }
}

impl ShapeOfConsciousness for ThingAsOneConsciousnessAsAlso {
    const NAME: &'static str =
        "Perception — Second Cycle (Strategy 1): Thing as One, Consciousness as Also";
    const CITATION: Citation = THING_ONE_CONSCIOUSNESS_ALSO_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = SecondCycleContradiction;
    type Next = ThingAsAlsoConsciousnessAsOne;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        // Test against another generic One: bare oneness makes things alike, not distinct (II.¶14).
        let other_generic_one = ExclusiveOne {
            singular_label: "another thing".to_string(),
            excluded_contraries: vec![],
        };

        if self.bare_oneness_fails_to_exclude_other_thing(&other_generic_one) {
            Comparison::Contradiction(
                SecondCycleContradiction::MereOnenessCannotDifferentiateThings {
                    thing_name: self.thing.name.clone(),
                    integral_properties: self.thing.property_names(),
                },
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                SecondCycleContradiction::MereOnenessCannotDifferentiateThings {
                    thing_name: self.thing.name.clone(),
                    integral_properties: self.thing.property_names(),
                }
            }
        };

        let free_materialities = FreeMaterialities::from_thing(&self.thing);
        let insofar_guard = InsofarGuard::shield_properties(&self.thing.properties);
        let sample_clause = insofar_guard
            .clauses
            .first()
            .cloned()
            .unwrap_or_else(|| "insofar as it is white, it is not cubical".to_string());

        trace.record(
            THING_ONE_CONSCIOUSNESS_ALSO_CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            format!(
                "Roles invert: the Thing itself becomes the Also ('free materialities' in an outer wrapping), while consciousness takes the One upon itself via 'insofar as' ({sample_clause})."
            ),
        );

        let preserved_first = Moment::preserve("Strategy1Assignment", self.strategy);

        ThingAsAlsoConsciousnessAsOne {
            sense_truth: self.sense_truth,
            thing: self.thing,
            thing_wrapping: AnSich::new(free_materialities),
            consciousness_unifying: FuerSich::new(insofar_guard),
            prior_strategy: preserved_first,
            current_strategy: RoleAssignment::ThingAlsoConsciousnessOne,
            first_cycle_blames: self.first_cycle_blames,
            certainty_claim: "The Thing itself is the Also (an outer wrapping of free materialities); consciousness alone supplies the One via 'insofar as' (insofern).",
        }
    }
}

/// **Second Cycle, Strategy 2 (`II.¶15–16`, `[M86–M87]`)**:
/// - **Thing (`AnSich`)**: the universal medium (**`Also`**) — an assemblage of
///   "free materialities" (*freie Materien*), a mere outer wrapping.
/// - **Consciousness (`FuerSich`)**: assumes the exclusive **`One`** via the
///   **`"insofar as"` (*insofern*)** hedge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThingAsAlsoConsciousnessAsOne {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub thing_wrapping: AnSich<FreeMaterialities>,
    pub consciousness_unifying: FuerSich<InsofarGuard>,
    pub prior_strategy: Moment<RoleAssignment>,
    pub current_strategy: RoleAssignment,
    pub first_cycle_blames: Moment<DeceptionBlameLog>,
    pub certainty_claim: &'static str,
}

impl ThingAsAlsoConsciousnessAsOne {
    /// Verifies Hegel's retrospective comparison (`II.¶16`, `[M86–M87]`):
    /// consciousness has alternately made BOTH itself AND the Thing into `One` and `Also`.
    pub fn roles_have_inverted(&self) -> bool {
        *self.prior_strategy.get() == RoleAssignment::ThingOneConsciousnessAlso
            && self.current_strategy == RoleAssignment::ThingAlsoConsciousnessOne
    }
}

impl ShapeOfConsciousness for ThingAsAlsoConsciousnessAsOne {
    const NAME: &'static str =
        "Perception — Second Cycle (Strategy 2): Thing as Also, Consciousness as One ('insofar as')";
    const CITATION: Citation = THING_ALSO_CONSCIOUSNESS_ONE_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = SecondCycleContradiction;
    type Next = SplitAcrossDifferentThings;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.roles_have_inverted() {
            Comparison::Contradiction(
                SecondCycleContradiction::BothConsciousnessAndThingAlternateOneAndAlso {
                    first_strategy: *self.prior_strategy.get(),
                    second_strategy: self.current_strategy,
                },
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                SecondCycleContradiction::BothConsciousnessAndThingAlternateOneAndAlso {
                    first_strategy: *self.prior_strategy.get(),
                    second_strategy: self.current_strategy,
                }
            }
        };

        trace.record(
            THING_ALSO_CONSCIOUSNESS_ONE_CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "Consciousness relinquishes splitting unity and diversity between itself and the object: the Thing itself embodies the entire dual dynamic (self-related and other-related), prompting consciousness to split the contradiction across different Things.",
        );

        SplitAcrossDifferentThings::from_second_cycle(
            self.sense_truth,
            self.thing,
            Moment::preserve("InvertedInsofarGuard", self.consciousness_unifying.into_inner()),
        )
    }
}

//! # Stage 3 — The Integral Whole & Ostensive Pointing (*Aufzeigen*) (`I.15–20`, `[M73–M76]`)
//!
//! Having discovered that immediacy holds neither in the `Object` alone (`I.6–11`)
//! nor in the `I` alone (`I.12–14`), sense-certainty retreats into its final
//! stronghold:
//!
//! - **The Integral Whole & Pure Intuition (`I.15–16`, `[M73–M75]`)**:
//!   Sense-certainty affirms the *entire relation* itself as a static, homogeneous
//!   pure intuition (*reines Anschauen*) that refuses to turn around, refuses to
//!   heed another `I`, refuses to compare times, and refuses to speak — holding
//!   fast to one single relation (`"Now is day"`, `"Here is a tree"`).
//! - **Stepping into the Point (`I.17`, `[M75]`)**: Because standing at any
//!   distance would sublate its immediacy, *we* must enter the very same point
//!   of time and space, letting certainty make us into this very `I` and
//!   **point out** (*aufzeigen*) its `Now` and `Here`.
//! - **Three-Step Movement of Pointing to `Now` (`I.18–19`, `[M75–M76]`)**:
//!   1. Point out `"Now!"` as what is -> even as pointed out, it **has already been**
//!      (*ist schon nicht mehr*), sublating the first truth.
//!   2. Assert as second truth that the `Now` **has been** -> yet what has been
//!      **is not**, and the point at issue is being (*Sein*).
//!   3. **Negate the negation** (sublate its having-been) -> return to *"Now is"*,
//!      now **reflected into itself** as a simplex plurality of many `Now`s:
//!      a **Day** containing **Hours**, containing **Minutes**.
//! - **Pointing to `Here` (`I.20`, `[M76]`)**: The meant `Here` would be a bare
//!   **point** (*Punkt*), which **has no existence**. Pointing traverses **before
//!   and behind**, **above and below**, **right and left** (where even the `above`
//!   splits into its own manifold), yielding a **negative `This`**: a simplex
//!   complex of many `Here`s.

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, DeterminateNegation, MethodOfExperience, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, Syllogism, TransitionKind,
};

use crate::critique_and_perception::SensuousHistoryAndCritique;
use crate::immediacy::SheerBeing;
use crate::meaning_in_i::UniversalI;
use crate::object_truth::{MediatedPureBeing, SpatialContent, TemporalContent, Universal};

/// Pure, frozen intuition (*reines Anschauen*, `I.15–16`, `[M73–M75]`):
/// a static, homogeneous relating impervious to difference, shutting out all
/// contrary evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureIntuition {
    /// Fixed temporal relation: `"Now is day"`.
    pub fixed_now: TemporalContent,
    /// Fixed spatial relation: `"Here is a tree"`.
    pub fixed_here: SpatialContent,
    /// Refuses to turn around so that Here might cease to be a tree (`I.16`).
    pub refuses_to_turn_around: bool,
    /// Pays no attention to any other `I` seeing something else (`I.16`).
    pub ignores_other_is: bool,
    /// Does not compare different times or spaces (`I.16`).
    pub refuses_comparison: bool,
    /// Refuses speech to avoid language's universalizing refutation (`I.16–17`).
    pub refuses_speech: bool,
}

impl PureIntuition {
    /// Constructs the completely sealed posture of pure intuition (`I.16`).
    pub const fn frozen_relation() -> Self {
        Self {
            fixed_now: TemporalContent::Day,
            fixed_here: SpatialContent::Tree,
            refuses_to_turn_around: true,
            ignores_other_is: true,
            refuses_comparison: true,
            refuses_speech: true,
        }
    }
}

/// Our entry into the exact point of time and space (`I.17`, `[M75]`):
/// we let sense-certainty make *us* into this very `I` and perform ostensive
/// pointing (*Aufzeigen*) without standing at any distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObserverEntry {
    pub entered_exact_point_of_time: bool,
    pub entered_exact_point_of_space: bool,
    pub became_this_knowing_i: bool,
}

impl ObserverEntry {
    /// Steps directly into the exact spatiotemporal point of pure intuition (`I.17`).
    pub const fn enter_same_point(_intuition: &PureIntuition) -> Self {
        Self {
            entered_exact_point_of_time: true,
            entered_exact_point_of_space: true,
            became_this_knowing_i: true,
        }
    }

    /// Initiates ostensive pointing to `"Now!"` (`I.18`).
    pub const fn let_it_point_now(&self) -> PointedNowStep1 {
        PointedNowStep1 {
            exclamation: "Now!",
            asserted_as_immediate_being: true,
        }
    }

    /// Initiates ostensive pointing to `"this Here"` as a purported spatial point (`I.20`).
    pub const fn let_it_point_here(&self) -> SpatialPoint {
        SpatialPoint {
            intended_here: "this Here (meant as a bare point)",
        }
    }
}

// ---------------------------------------------------------------------------
// Three-Step Dialectical Movement of Pointing to `Now` (I.18-19, [M75-M76])
// ---------------------------------------------------------------------------

/// **Step 1 of Ostensive Pointing to `Now`** (`I.18`, `I.19(1)`, `[M75]`):
///
/// I point out the `Now` (`"Now!"`), asserting it as what truly *is* — yet even
/// in the act of pointing it out, it has already ceased to be (*hat es schon
/// aufgehört zu sein*), showing it to have been (*ein Gewesenes*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointedNowStep1 {
    pub exclamation: &'static str,
    pub asserted_as_immediate_being: bool,
}

impl PointedNowStep1 {
    /// **Step 1 -> Step 2**: pointing out `"Now!"` shows it immediately to have
    /// already passed (`has been`), sublating the first truth (`I.18–19(1)`).
    pub const fn step1_point_out(self) -> PointedNowStep2 {
        PointedNowStep2 {
            first_truth_sublated: true,
            second_truth: "The pointed-out Now has been (ein Gewesenes) — it is superseded",
            what_has_been_has_being: false,
        }
    }

    /// Runs the full 3-step ostensive pointing dialectic (`Step 1 -> Step 2 -> Step 3`),
    /// returning a complete record of every moment plus the [`ReflectedNowPlurality`].
    pub fn execute_three_step_pointing(self) -> ThreeStepPointingRecord {
        let step1_claim = self.exclamation;
        let step2 = self.step1_point_out();
        let step2_assertion = step2.second_truth;
        let step3 = step2.step2_sublate_having_been();
        let step3_assertion = step3.negation_of_negation;
        let reflected = step3.step3_return_reflected();

        ThreeStepPointingRecord {
            step1_pointed_now: step1_claim,
            step2_has_been: step2_assertion,
            step3_negated_negation: step3_assertion,
            result: reflected,
        }
    }
}

impl DeterminateNegation for PointedNowStep1 {
    type Negated = PointedNowStep2;

    fn determinate_negate(self) -> Self::Negated {
        self.step1_point_out()
    }
}

/// **Step 2 of Ostensive Pointing to `Now`** (`I.18`, `I.19(2)`, `[M75]`):
///
/// Having sublated the first truth, I assert as a **second truth** that the
/// `Now` *has been* (*ist gewesen*), has been superseded. Yet **what has been
/// is not** (*ist in der Tat kein Wesen; es ist nicht*) — and the issue is being!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointedNowStep2 {
    pub first_truth_sublated: bool,
    pub second_truth: &'static str,
    /// What has been has no being (`false`).
    pub what_has_been_has_being: bool,
}

impl PointedNowStep2 {
    /// **Step 2 -> Step 3**: since what has been *is not*, I sublate the second
    /// truth (its having-been), thereby **negating the negation** of the `Now`
    /// and returning to the assertion that `Now` *is* (`I.19(3)`).
    pub const fn step2_sublate_having_been(self) -> PointedNowStep3 {
        PointedNowStep3 {
            second_truth_sublated: !self.what_has_been_has_being,
            negation_of_negation: "Sublating 'having been' negates the negation of the Now, returning to 'Now is' — not immediately, but reflected into itself",
            same_as_initial_immediate_now: false,
        }
    }
}

impl DeterminateNegation for PointedNowStep2 {
    type Negated = PointedNowStep3;

    fn determinate_negate(self) -> Self::Negated {
        self.step2_sublate_having_been()
    }
}

/// **Step 3 of Ostensive Pointing to `Now`** (`I.19(3)`, `[M75]`):
///
/// The negation of the negation returns to `"Now is"`, yet this returned `Now`
/// is **not** identical to the initial immediate `Now`: it is **reflected into
/// itself** (*in sich reflektiert*), remaining simple amidst its own otherness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointedNowStep3 {
    pub second_truth_sublated: bool,
    pub negation_of_negation: &'static str,
    /// Returning via negation of negation does NOT restore naive immediacy (`false`).
    pub same_as_initial_immediate_now: bool,
}

impl PointedNowStep3 {
    /// **Step 3 -> Result**: unfolds the reflected `Now` as a simplex plurality
    /// of many `Now`s — a **Day** containing **Hours**, containing **Minutes** (`I.19`).
    pub fn step3_return_reflected(self) -> ReflectedNowPlurality {
        ReflectedNowPlurality {
            reflected_into_self: self.second_truth_sublated && !self.same_as_initial_immediate_now,
            simplex_day: "Day (a simplex Now remaining itself amidst its own otherness)",
            contained_hours: "Hours (many nows contained within the Day)",
            contained_minutes: "Minutes (still further nows contained within each Hour)",
            temporal_syllogism: Syllogism::new("Day", "Hours", "Minutes"),
            universal: Universal::new("ReflectedNow", ["day", "hours", "minutes"]),
        }
    }
}

impl DeterminateNegation for PointedNowStep3 {
    type Negated = ReflectedNowPlurality;

    fn determinate_negate(self) -> Self::Negated {
        self.step3_return_reflected()
    }
}

/// The genuine, reflected `Now` disclosed by ostensive pointing (`I.19`, `[M75–M76]`):
///
/// Not an immediate point, but a resultant `Now` **reflected into itself** — a
/// simplex unity remaining itself amidst its own otherness, comprising a
/// multiplicity of `Now`s apprehended together (`Day -> Hours -> Minutes`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReflectedNowPlurality {
    pub reflected_into_self: bool,
    pub simplex_day: &'static str,
    pub contained_hours: &'static str,
    pub contained_minutes: &'static str,
    /// Triadic mediation of temporal universality (`Day` / `Hours` / `Minutes`).
    pub temporal_syllogism: Syllogism<&'static str, &'static str, &'static str>,
    pub universal: Universal,
}

impl ReflectedNowPlurality {
    /// Verifies that the pointed-out `Now` is a reflected universal plurality (`I.19`).
    pub fn is_reflected_universal(&self) -> bool {
        self.reflected_into_self && self.universal.is_mediated_simplicity()
    }
}

impl fmt::Display for ReflectedNowPlurality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Reflected Now: {} -> {} -> {} ({})",
            self.temporal_syllogism.universal,
            self.temporal_syllogism.particular,
            self.temporal_syllogism.singular,
            self.universal
        )
    }
}

/// Complete record of the 3-step movement of pointing out the `Now` (`I.18–19`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreeStepPointingRecord {
    pub step1_pointed_now: &'static str,
    pub step2_has_been: &'static str,
    pub step3_negated_negation: &'static str,
    pub result: ReflectedNowPlurality,
}

// ---------------------------------------------------------------------------
// Ostensive Pointing to `Here` (I.20, [M76])
// ---------------------------------------------------------------------------

/// The six relational spatial directions disclosed whenever `"this Here"` is
/// pointed out (`I.20`, `[M76]`): *before and behind, above and below, right
/// and left*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialDirection {
    Before,
    Behind,
    Above,
    Below,
    Right,
    Left,
}

impl SpatialDirection {
    /// All six relational orientations constituting any pointed-out `Here` (`I.20`).
    pub const ALL: [SpatialDirection; 6] = [
        SpatialDirection::Before,
        SpatialDirection::Behind,
        SpatialDirection::Above,
        SpatialDirection::Below,
        SpatialDirection::Right,
        SpatialDirection::Left,
    ];
}

impl fmt::Display for SpatialDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SpatialDirection::Before => "before",
            SpatialDirection::Behind => "behind",
            SpatialDirection::Above => "above",
            SpatialDirection::Below => "below",
            SpatialDirection::Right => "right",
            SpatialDirection::Left => "left",
        };
        f.write_str(s)
    }
}

/// The meant immediate `Here` (`I.20`, `[M76]`):
/// *"The here that was meant would be a point; but a point has no existence."*
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialPoint {
    pub intended_here: &'static str,
}

impl SpatialPoint {
    /// A bare, isolated mathematical point has no sensuous existence (`I.20`).
    pub const fn exists_as_isolated_point(&self) -> bool {
        false
    }

    /// Points out the purported spatial point (`I.20`, `[M76]`):
    /// brings no direct knowledge to light, but moves from the meant `Here`
    /// through `before/behind`, `above/below`, `right/left` (and the nested
    /// manifold of `aboves`/`belows`) into a [`ReflectedHereComplex`].
    pub fn point_out(self) -> ReflectedHereComplex {
        ReflectedHereComplex {
            point_has_no_existence: !self.exists_as_isolated_point(),
            directions: SpatialDirection::ALL,
            nested_above_manifold: vec![
                "above-of-above",
                "below-of-above",
                "right-of-above",
                "left-of-above",
            ],
            negative_this: "A negative This: a simple complex of many heres",
            spatial_syllogism: Syllogism::new(
                "Universal Here (simplex plurality of heres)",
                SpatialDirection::ALL.to_vec(),
                "Vanishing meant point",
            ),
            universal: Universal::new(
                "ReflectedHere",
                ["before", "behind", "above", "below", "right", "left"],
            ),
        }
    }
}

impl DeterminateNegation for SpatialPoint {
    type Negated = ReflectedHereComplex;

    fn determinate_negate(self) -> Self::Negated {
        self.point_out()
    }
}

/// The genuine, reflected `Here` disclosed by ostensive pointing (`I.20`, `[M76]`):
/// a **negative `This`**, a **simplex complex / plurality of many `Here`s**
/// spanning before/behind, above/below, right/left — paralleling the Day of many `Now`s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReflectedHereComplex {
    pub point_has_no_existence: bool,
    pub directions: [SpatialDirection; 6],
    /// Even the `above` itself is a heterogeneous manifold of `aboves`, `belows`, etc. (`I.20`).
    pub nested_above_manifold: Vec<&'static str>,
    pub negative_this: &'static str,
    pub spatial_syllogism: Syllogism<&'static str, Vec<SpatialDirection>, &'static str>,
    pub universal: Universal,
}

impl ReflectedHereComplex {
    /// Verifies that pointed-out `Here` is a universal complex of all six orientations (`I.20`).
    pub fn is_simplex_complex_of_many_heres(&self) -> bool {
        self.point_has_no_existence
            && self.directions.len() == 6
            && !self.nested_above_manifold.is_empty()
            && self.universal.is_mediated_simplicity()
    }
}

impl fmt::Display for ReflectedHereComplex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} — [before/behind, above/below, right/left] ({})",
            self.negative_this, self.universal
        )
    }
}

/// Both ostensive pointing outcomes gathered together (`I.18–20`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointedUniversalTruth {
    pub now_movement: ThreeStepPointingRecord,
    pub here_complex: ReflectedHereComplex,
}

/// Immanent contradiction of Stage 3 (`I.15–20`, `[M73–M76]`):
/// even when consciousness refuses speech and comparison and lets us step into
/// its exact point to point silently, pointing itself is a movement that
/// sublates immediate `Now` and `Here` into reflected pluralities (universals).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointingContradiction {
    pub observer_entry: ObserverEntry,
    pub now_movement: ThreeStepPointingRecord,
    pub here_complex: ReflectedHereComplex,
}

impl fmt::Display for PointingContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Entering the exact spatiotemporal point collapses silent intuition: (1) '{}' -> (2) {} -> (3) {} => {}; Here point has no existence => {}",
            self.now_movement.step1_pointed_now,
            self.now_movement.step2_has_been,
            self.now_movement.step3_negated_negation,
            self.now_movement.result,
            self.here_complex
        )
    }
}

/// Stage 3 Shape of Consciousness: **The Integral Whole of Sense-Certainty &
/// Ostensive Pointing (*Aufzeigen*)** (`I.15–20`, `[M73–M76]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WholeOfSenseCertainty {
    method: Moment<MethodOfExperience>,
    sheer_being: Moment<SheerBeing>,
    mediated_being: Moment<MediatedPureBeing>,
    universal_i: Moment<UniversalI>,
    pure_intuition: PureIntuition,
}

impl WholeOfSenseCertainty {
    /// Enters Stage 3 after both `Object` and `I` have proven to be universals (`I.15`).
    pub fn from_universal_i(
        method: Moment<MethodOfExperience>,
        sheer_being: Moment<SheerBeing>,
        mediated_being: Moment<MediatedPureBeing>,
        universal_i: Moment<UniversalI>,
    ) -> Self {
        Self {
            method,
            sheer_being,
            mediated_being,
            universal_i,
            pure_intuition: PureIntuition::frozen_relation(),
        }
    }

    /// Steps directly into pure intuition's point (`I.17`) and executes both
    /// ostensive pointing tests (`I.18–20`).
    pub fn enter_and_point(&self) -> (ObserverEntry, ThreeStepPointingRecord, ReflectedHereComplex) {
        let entry = ObserverEntry::enter_same_point(&self.pure_intuition);
        let now_record = entry.let_it_point_now().execute_three_step_pointing();
        let here_complex = entry.let_it_point_here().point_out();
        (entry, now_record, here_complex)
    }
}

impl ShapeOfConsciousness for WholeOfSenseCertainty {
    const NAME: &'static str =
        "Stage 3: Integral Whole of Sense-Certainty & Ostensive Pointing (Aufzeigen)";
    const CITATION: Citation = Citation::new(BookPart::Ch1SenseCertainty, 15, 20, 73, 76);

    type Certainty = PureIntuition;
    type Truth = PointedUniversalTruth;
    type Contradiction = PointingContradiction;
    type Next = SensuousHistoryAndCritique;

    fn certainty(&self) -> &Self::Certainty {
        &self.pure_intuition
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let (observer_entry, now_movement, here_complex) = self.enter_and_point();
        if now_movement.result.is_reflected_universal()
            && here_complex.is_simplex_complex_of_many_heres()
        {
            Comparison::Contradiction(PointingContradiction {
                observer_entry,
                now_movement,
                here_complex,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let (_entry, now_record, here_complex) = self.enter_and_point();

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 15, 17, 73, 75),
            TransitionKind::Reversal,
            "Stage 3a: Integral Whole & Pure Intuition (Reines Anschauen)",
            "Sense-certainty retreats into the whole relation: pure intuition refuses to turn around, speak, or heed another I.",
            "Standing at a distance would sublate its immediacy; we therefore enter the exact same point of time and space and let it point out (aufzeigen) its Now and Here.",
            "Immediate certainty is subjected to direct ostensive pointing from inside its own standpoint.",
        );

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 18, 19, 75, 76),
            TransitionKind::Sublation,
            "Stage 3b: Three-Step Ostensive Pointing to 'Now!' (Aufzeigen des Jetzt)",
            "Pointing silently to 'Now!' as immediate, simple being.",
            format!(
                "(1) '{}' is already gone (has been); (2) {}; (3) {}.",
                now_record.step1_pointed_now,
                now_record.step2_has_been,
                now_record.step3_negated_negation
            ),
            format!(
                "Pointing reveals a reflected universal Now: {} (Day containing Hours containing Minutes).",
                now_record.result
            ),
        );

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 20, 20, 76, 76),
            TransitionKind::Sublation,
            "Stage 3c: Ostensive Pointing to 'Here' (Aufzeigen des Hier)",
            "Pointing to 'this Here' as a bare, immediate spatial point.",
            "A bare point has no existence; pointing dissolves it into before/behind, above/below, right/left (with 'above' itself splitting into a manifold).",
            format!(
                "Pointing discloses a negative This — a simplex complex of many heres: {}.",
                here_complex
            ),
        );

        SensuousHistoryAndCritique::from_ostensive_pointing(
            self.method,
            self.sheer_being,
            self.mediated_being,
            self.universal_i,
            Moment::preserve("ReflectedNowPlurality", now_record.result),
            Moment::preserve("ReflectedHereComplex", here_complex),
        )
    }
}

impl Sublate<SensuousHistoryAndCritique> for WholeOfSenseCertainty {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SensuousHistoryAndCritique {
        self.experience(trace)
    }
}

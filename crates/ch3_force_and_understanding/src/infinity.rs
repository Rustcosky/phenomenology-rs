//! # Section 6: Infinity (*Unendlichkeit*) and Drawing Back the Curtain (`III.52–60`, `[M116–M120]`)
//!
//! Having sublated the naïve two-world doubling into pure **Internal Difference**,
//! Chapter III reaches **Simple Infinity** (*einfache Unendlichkeit*) — *"the
//! simplex essence of Life, the world's very soul, the universal life-blood"*
//! (*das einfache Wesen des Lebens, die Seele der Welt, das allgemeine Blut*,
//! `III.52 [M115–M116]`), quietly pulsing within, internally vibrant yet wholly
//! at rest.
//!
//! This culmination unfolds five closing movements:
//!
//! 1. **Self-Repelling Sameness & Self-Attracting Difference** (`III.52 [M115–M116]`):
//!    - Because its differences are tautological, simple Infinity relates solely
//!      to itself; and because it is itself the other to which it relates, self-relation
//!      IS self-diversification (*Entzweiung*).
//! 2. **Dissolving the Pseudo-Question of Deriving Difference from Unity** (`III.53–54 [M116–M117]`):
//!    - Asking *"How does heterogeneity derive from pure homogeneous unity?"* misses
//!      that diversification is *already a fait accompli*: abstract simplicity is
//!      merely one pole contrasted with diversity, hence already diversified!
//!    - Both `Diversification` (*Entzweiung*) and `BecomingSelfSame` (*Gleichwerden*)
//!      are reciprocally self-sublating movements (`III.54`).
//! 3. **Irony of Understanding's Explanatory Soliloquy** (`III.55–57 [M116–M118]`):
//!    - Infinity has been the hidden soul of Sense-Certainty, Perception, and Force
//!      all along (`III.55`).
//!    - Why does "explaining" afford so much satisfaction (`III.56`)? Because in
//!      explaining electricity, velocity, and gravity, consciousness is *"merely
//!      enjoying its own company by talking to itself"* (*im unmittelbaren
//!      Selbstgespräche mit sich*), while failing to realize its own movement IS
//!      its true object (`III.56–57`).
//! 4. **Distinguishing What Is Not Distinct: Self-Consciousness** (`III.58 [M117–M118]`):
//!    - Having Infinity as its object, consciousness distinguishes itself from
//!      itself and is directly aware that what is distinguished is *not distinct*:
//!      *"I repel myself from myself"* — **Self-Consciousness** (*Selbstbewußtsein*),
//!      the truth of all preceding shapes of consciousness!
//! 5. **Drawing Back the Curtain of Appearance** (*Vorhang*, `III.59–60 [M118–M120]`):
//!    - The two extremes of Section 3's syllogism (*pure inner* and *the inner
//!      beholding the pure inner*) coalesce, and the middle term (*Appearance*)
//!      vanishes as anything external (`III.59`).
//!    - **The Curtain Drawn Away** (`III.60`): *"Behind the so-called veil
//!      concealing the inner there's nothing to be seen unless we ourselves go
//!      behind it, as much so that we may thereby see as that behind it there may
//!      actually be something there to be seen."*
//!    - Yet stepping behind the veil is no trivial shortcut: it required the entire
//!      labor of Meaning, Perceiving, and Understanding, and knowing what
//!      consciousness knows when it knows *itself* opens **Chapter IV:
//!      Self-Certainty's Truth** via [`InfinityAndSelfRelation`].

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, FuerSich, InfinityAndSelfRelation, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind, UnconditionedUniversal,
};

use crate::inverted_world::{InfiniteLawNecessity, SelfInvertingUnity};

/// Exact citation for Section 6 (`III.52–60`, `[M116–M120]`).
pub const CITATION: Citation = Citation::new(BookPart::Ch3ForceAndUnderstanding, 52, 60, 116, 120);

/// **Simple Infinity as World-Soul / Universal Life-Blood** (`III.52 [M115–M116]`):
/// quietly pulsing within itself without external motion, internally vibrant
/// yet wholly at rest — uniting self-repulsion (*Entzweiung*) and self-attraction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldSoulPulse {
    pub essence_of_life: &'static str,
    pub self_repelled_poles: (String, String),
    pub differences_are_tautological: bool,
    pub vibrant_yet_at_rest: bool,
}

impl WorldSoulPulse {
    /// Generates one pulse of Simple Infinity (`III.52`):
    /// the self-identical essence relates solely to itself, making itself the
    /// other to which it relates (`SelfRepulsion`), while its poles are
    /// immanently each other's opposite (`SelfAttraction`).
    pub fn pulse(essence: &str) -> Self {
        Self {
            essence_of_life: "Simple essence of Life / World-Soul / Universal Life-Blood (allgemeines Blut)",
            self_repelled_poles: (
                format!("{essence} (self-repelled as I-subject)"),
                format!("{essence} (self-repelled as I-object)"),
            ),
            differences_are_tautological: true,
            vibrant_yet_at_rest: true,
        }
    }

    /// Verifies that self-repelling sameness and self-attracting difference
    /// form one uninterrupted unity (`III.52`).
    pub fn is_self_repelling_unity(&self) -> bool {
        self.differences_are_tautological
            && self.vibrant_yet_at_rest
            && self.self_repelled_poles.0 != self.self_repelled_poles.1
    }
}

/// The metaphysical pseudo-problem dissolved in `III.53–54 [M116–M117]`:
/// *"How is difference / heterogeneity to be derived from a pure homogeneous unity?"*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnityDerivationPseudoProblem {
    pub abstract_simplicity_label: String,
    pub assumed_prior_to_difference: bool,
}

/// Result of dissolving [`UnityDerivationPseudoProblem`] (`III.53–54`):
/// proves that diversification (*Entzweiung*) is *already a fait accompli* —
/// abstract simplicity is itself merely one pole opposite diversity, so both
/// `Diversification` and `BecomingSelfSame` self-sublate!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfSublatingMovement {
    pub diversification_already_fait_accompli: bool,
    pub abstract_simplicity_already_contrary: bool,
    pub diversification_sublates_diversity: bool,
    pub becoming_self_same_reintroduces_division: bool,
}

impl UnityDerivationPseudoProblem {
    /// Constructs the classic metaphysical worry ("How can difference arise from pure One?").
    pub fn new(abstract_simplicity_label: impl Into<String>) -> Self {
        Self {
            abstract_simplicity_label: abstract_simplicity_label.into(),
            assumed_prior_to_difference: true,
        }
    }

    /// Dissolves the pseudo-problem by move (`III.53–54 [M116–M117]`):
    /// 1. Abstract simplicity is only one side contrasted with diversity, hence
    ///    already has contrariety inherent within it.
    /// 2. Diversification (*Entzweiung*) of abstract simplicity sublates its
    ///    one-sided diversity.
    /// 3. Becoming self-same (*Gleichwerden*) contrasts itself against
    ///    diversification, thereby ending up dichotomized!
    pub fn dissolve(self) -> SelfSublatingMovement {
        let _consumed_abstraction = self.abstract_simplicity_label;
        SelfSublatingMovement {
            diversification_already_fait_accompli: true,
            abstract_simplicity_already_contrary: self.assumed_prior_to_difference,
            diversification_sublates_diversity: true,
            becoming_self_same_reintroduces_division: true,
        }
    }
}

/// Hegel's famous ironic diagnosis of why Understanding enjoys "explaining"
/// (`III.55–57 [M116–M118]`): consciousness is simply talking to itself
/// (*Selbstgespräch*), enjoying its own company while imagining it is plying
/// external things (electricity, distance, velocity, attraction).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplanationSelfDialogue {
    pub ostensible_objects: Vec<&'static str>,
    pub actually_talking_to_itself: bool,
    pub shrouded_in_veil_of_sense: bool,
}

impl Default for ExplanationSelfDialogue {
    fn default() -> Self {
        Self {
            ostensible_objects: vec![
                "positive and negative electricity",
                "distance",
                "velocity",
                "force of attraction",
            ],
            actually_talking_to_itself: true,
            shrouded_in_veil_of_sense: true,
        }
    }
}

/// **Self-Distinction of the "I"** (`III.58 [M118]`):
/// distinguishing something that is directly known NOT to be distinct —
/// *"I distinguish myself from myself, and so am directly aware that what's thus
/// being differentiated isn't distinct."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfDistinction {
    pub subject_i: String,
    pub distinguished_i: String,
    pub is_distinguished: bool,
    pub is_genuinely_different: bool,
}

impl SelfDistinction {
    /// Performs the foundational act of Self-Consciousness (`III.58`):
    /// `I` repels itself from itself while immediately knowing the repelled
    /// object is not distinct from itself.
    pub fn repel_self_from_self(self_label: impl Into<String>) -> Self {
        let label = self_label.into();
        Self {
            subject_i: label.clone(),
            distinguished_i: label,
            is_distinguished: true,
            is_genuinely_different: false,
        }
    }
}

/// What appears behind the **Curtain of Appearance** (*Vorhang*, `III.60 [M118–M119]`),
/// depending on whether consciousness merely peers from outside or *steps behind it*!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BehindTheCurtain {
    /// If consciousness stays outside peering at an alien "inner", there is
    /// literally nothing to be seen behind the curtain (`III.60`).
    NothingUnlessWeStepBehind,
    /// When *we ourselves* step behind the curtain — both so there is someone
    /// to see AND so there is something there to be seen — consciousness gazes
    /// into its own inner: **Self-Consciousness**!
    SelfConsciousGaze {
        self_distinction: SelfDistinction,
        preceding_labor_required: bool,
    },
}

/// **The Curtain / Veil of Appearance** (*der Vorhang*, `III.59–60 [M118–M120]`):
/// models the dramatic climax of Chapter III where the syllogism's two extremes
/// (`beholding_inner` and `beheld_inner`) coalesce and the curtain is drawn away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurtainOfAppearance {
    pub beholding_inner: String,
    pub beheld_inner: String,
    pub curtain_drawn_back: bool,
}

impl Default for CurtainOfAppearance {
    fn default() -> Self {
        Self {
            beholding_inner: "Understanding (the inner that beholds the pure inner)".to_string(),
            beheld_inner: "Pure Inner (the supersensuous world of appearance)".to_string(),
            curtain_drawn_back: false,
        }
    }
}

impl CurtainOfAppearance {
    /// Peering at the curtain from outside without stepping behind it (`III.60`):
    /// yields [`BehindTheCurtain::NothingUnlessWeStepBehind`].
    pub fn peek_without_stepping_behind(&self) -> BehindTheCurtain {
        BehindTheCurtain::NothingUnlessWeStepBehind
    }

    /// **Drawing back the curtain and stepping behind it** (`III.59–60 [M118–M120]`):
    /// consumes the curtain by move, collapsing both extremes (`beholding_inner`
    /// and `beheld_inner`) into **Self-Consciousness** gazing at itself!
    pub fn draw_back_and_step_behind(mut self) -> BehindTheCurtain {
        self.curtain_drawn_back = true;
        BehindTheCurtain::SelfConsciousGaze {
            self_distinction: SelfDistinction::repel_self_from_self("I = I (Self-Consciousness)"),
            preceding_labor_required: true,
        }
    }
}

/// Immanent contradiction of Understanding's final standpoint before Self-Consciousness
/// (`III.57–60`): Understanding still shrouds Infinity in a veil of sense and looks
/// behind the curtain for an alien object, yet nothing stands behind the curtain
/// except consciousness itself!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurtainOfAppearanceContradiction {
    pub empty_when_peered_from_outside: bool,
    pub self_consciousness_revealed_behind_curtain: bool,
    pub summary: String,
}

impl fmt::Display for CurtainOfAppearanceContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary)
    }
}

/// Understanding's lingering certainty before drawing back the curtain (`III.57`):
/// Infinity is still treated as an objective substrate behind a veil of sense.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfinityCertainty {
    pub claim: &'static str,
    pub shrouded_in_veil_of_sense: bool,
}

/// **Shape 6 (Culmination) of Chapter III**: Infinity (*Unendlichkeit*) and
/// Drawing Back the Curtain (`III.52–60`, `[M116–M120]`), handing consciousness
/// directly to Chapter IV via [`InfinityAndSelfRelation`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Infinity {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub self_inverting_unity: Moment<SelfInvertingUnity>,
    pub law_necessity: InfiniteLawNecessity,
    pub world_soul: WorldSoulPulse,
    pub pseudo_problem: UnityDerivationPseudoProblem,
    pub soliloquy: ExplanationSelfDialogue,
    pub curtain: CurtainOfAppearance,
    pub certainty_view: InfinityCertainty,
}

impl Infinity {
    /// Enters Infinity from Section 5's self-inverting world (`III.50–52`).
    pub fn from_inverted_world(
        perceptual_truth: Moment<UnconditionedUniversal>,
        self_inverting_unity: Moment<SelfInvertingUnity>,
        law_necessity: InfiniteLawNecessity,
    ) -> Self {
        Self {
            perceptual_truth,
            self_inverting_unity,
            law_necessity,
            world_soul: WorldSoulPulse::pulse("Infinity"),
            pseudo_problem: UnityDerivationPseudoProblem::new("Pure Homogeneous One"),
            soliloquy: ExplanationSelfDialogue::default(),
            curtain: CurtainOfAppearance::default(),
            certainty_view: InfinityCertainty {
                claim: "Infinity is an alien objective essence hidden behind the veil of appearance, with homogeneity and nonhomogeneity as external predicates",
                shrouded_in_veil_of_sense: true,
            },
        }
    }
}

impl ShapeOfConsciousness for Infinity {
    const NAME: &'static str = "Infinity (Unendlichkeit) and the Curtain of Appearance";
    const CITATION: Citation = CITATION;

    type Certainty = InfinityCertainty;
    type Truth = SelfDistinction;
    type Contradiction = CurtainOfAppearanceContradiction;
    type Next = InfinityAndSelfRelation;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let outside_view = self.curtain.peek_without_stepping_behind();
        let empty_outside = matches!(outside_view, BehindTheCurtain::NothingUnlessWeStepBehind);
        let pulsing = self.world_soul.is_self_repelling_unity();

        Comparison::Contradiction(CurtainOfAppearanceContradiction {
            empty_when_peered_from_outside: empty_outside,
            self_consciousness_revealed_behind_curtain: pulsing,
            summary: "Behind the curtain of appearance there is nothing to be seen unless we \
                      ourselves step behind it (III.60): Infinity's self-repelling sameness and \
                      self-attracting difference dissolve the external middle term, revealing \
                      consciousness distinguishing itself from itself as not distinct — Self-Consciousness (III.58–60)."
                .to_string(),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => unreachable!("Understanding's veil always collapses into Self-Consciousness"),
        };

        let dissolved = self.pseudo_problem.dissolve();
        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 52, 57, 116, 118),
            TransitionKind::Recollection,
            "Simple Infinity (World-Soul / Universal Life-Blood)",
            self.certainty_view.claim,
            format!(
                "Pseudo-problem dissolved (diversification already fait accompli={}, \
                 becoming-self-same reintroduces division={}); Understanding's explanation \
                 was an unwitting self-dialogue ({}) over {:?}",
                dissolved.diversification_already_fait_accompli,
                dissolved.becoming_self_same_reintroduces_division,
                self.soliloquy.actually_talking_to_itself,
                self.soliloquy.ostensible_objects
            ),
            format!(
                "{}: self-repelling sameness ({} vs {}) and self-attracting difference",
                self.world_soul.essence_of_life,
                self.world_soul.self_repelled_poles.0,
                self.world_soul.self_repelled_poles.1
            ),
        );

        let behind = self.curtain.draw_back_and_step_behind();
        let (curtain_drawn, self_distinction_desc) = match behind {
            BehindTheCurtain::SelfConsciousGaze {
                self_distinction,
                preceding_labor_required,
            } => (
                true,
                format!(
                    "{}: distinguishes '{}' from '{}' (distinguished={}, different={}, labor_required={})",
                    self_distinction.subject_i,
                    self_distinction.subject_i,
                    self_distinction.distinguished_i,
                    self_distinction.is_distinguished,
                    self_distinction.is_genuinely_different,
                    preceding_labor_required
                ),
            ),
            BehindTheCurtain::NothingUnlessWeStepBehind => {
                unreachable!("draw_back_and_step_behind always reveals SelfConsciousGaze")
            }
        };

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 58, 60, 118, 120),
            TransitionKind::Reversal,
            "Drawing Back the Curtain of Appearance -> Self-Consciousness",
            "An alien supersensuous inner hides behind the veil of appearance",
            diag.to_string(),
            format!(
                "Curtain drawn back: consciousness gazes into its own inner — {self_distinction_desc}"
            ),
        );

        let law_of_inversion_grasped = self.self_inverting_unity.get().overlaps_and_contains_first_world
            && self.law_necessity.clause_c_mutual_animation_in_unity;

        InfinityAndSelfRelation {
            perceptual_truth: self.perceptual_truth,
            law_of_inversion_grasped,
            curtain_drawn_back: curtain_drawn,
            infinite_self_distinction: FuerSich::new(self_distinction_desc),
        }
    }
}

impl Sublate<InfinityAndSelfRelation> for Infinity {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> InfinityAndSelfRelation {
        self.experience(trace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_soul_pulse_and_pseudo_problem_dissolution_prove_self_repelling_unity() {
        let pulse = WorldSoulPulse::pulse("Life");
        assert!(pulse.is_self_repelling_unity());

        let pseudo = UnityDerivationPseudoProblem::new("Abstract Pure Unity");
        let movement = pseudo.dissolve();
        assert!(movement.diversification_already_fait_accompli);
        assert!(movement.abstract_simplicity_already_contrary);
        assert!(movement.diversification_sublates_diversity);
        assert!(movement.becoming_self_same_reintroduces_division);
    }

    #[test]
    fn curtain_is_empty_from_outside_and_reveals_self_consciousness_when_stepped_behind() {
        let curtain = CurtainOfAppearance::default();
        assert_eq!(
            curtain.peek_without_stepping_behind(),
            BehindTheCurtain::NothingUnlessWeStepBehind
        );

        match curtain.draw_back_and_step_behind() {
            BehindTheCurtain::SelfConsciousGaze {
                self_distinction,
                preceding_labor_required,
            } => {
                assert!(self_distinction.is_distinguished);
                assert!(!self_distinction.is_genuinely_different);
                assert_eq!(self_distinction.subject_i, self_distinction.distinguished_i);
                assert!(preceding_labor_required);
            }
            BehindTheCurtain::NothingUnlessWeStepBehind => {
                panic!("Stepping behind the curtain must reveal Self-Consciousness")
            }
        }
    }
}

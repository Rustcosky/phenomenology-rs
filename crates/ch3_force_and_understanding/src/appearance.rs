//! # Section 3: Appearance and the Supersensuous World (`III.19–28`, `[M101–M105]`)
//!
//! Through the vanishing Play of Forces, Understanding no longer confronts things
//! directly; it peers *indirectly* through this middle term into the "true
//! behind-the-scenes realm of things" (*wahrer Hintergrund der Dinge*, `III.19`).
//!
//! This section unfolds four decisive dialectical steps:
//!
//! 1. **Appearance vs. Mere Seeming** (`III.19 [M101]`):
//!    - *Seeming* (*Schein*) is being in which nonbeing is directly immanent.
//!    - *Appearance* (*Erscheinung*) is not mere illusion, but the **whole and
//!      intact presence of what seems to be** (*ein Ganzes des Scheins*) — total
//!      negativity whose truth is positive: the universal Inner.
//! 2. **The Syllogism of Understanding** (`III.20–22 [M101–M102]`):
//!    - Extreme 1: [`UnderstandingExtreme`] (*Verstand*)
//!    - Middle Term (*Mitte*): [`AppearanceMean`] (*Erscheinung* — the play of forces)
//!    - Extreme 2: [`InnerWorld`] (*das Innere* — the supersensuous Beyond, *Jenseits*,
//!      first imperfect appearance of Reason)
//! 3. **Critique of the Empty Void Beyond** (`III.23–25 [M102–M104]`):
//!    - If the Inner is held strictly beyond all appearance, it is an **utter void**
//!      (*das Leere*). Nothing is known of it not because reason is too short-sighted,
//!      but because there is *nothing to know in a void* — like a blind man amidst
//!      riches, or a sighted person in pure darkness or pure light (`III.23`).
//!    - To avoid leaving this "holy of holies" (*Allerheiligstes*) empty, consciousness
//!      would have to stuff it with **daydreams** (*Träumereien*, `III.24`).
//!    - **Resolution (`III.25`)**: The supersensuous has *come into being* from
//!      appearance; appearance is its essence and **filling** (*Erfüllung*). Thus the
//!      speculative proposition: *"The supersensuous is appearance as appearance"*
//!      (*Das Übersinnliche ist die Erscheinung, als Erscheinung*) — not the immediate
//!      sensuous world, but the sensuous *as sublated*.
//! 4. **From Absolute Flux to the Law of Force** (`III.26–28 [M104–M105]`):
//!    - Because every formal and content determinacy in the Play of Forces switches
//!      immediately into its counterpart, all particularity dissolves into
//!      **Universal Difference / Variation** (*allgemeiner Unterschied*) — the
//!      simplicity integral to the play of forces: the **Law of Force** (*Gesetz der Kraft*).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerSich, Moment, PhenomenologicalTrace,
    ShapeOfConsciousness, SpeculativeProposition, Sublate, Syllogism, TransitionKind,
    UnconditionedUniversal,
};

use crate::laws_and_explanation::CalmRealmOfLaws;
use crate::play_of_forces::{PlayOfForcesTruth, SolicitationExchange};

/// Exact citation for Section 3 (`III.19–28`, `[M101–M105]`).
pub const CITATION: Citation = Citation::new(BookPart::Ch3ForceAndUnderstanding, 19, 28, 101, 105);

/// Hegel's crucial terminological distinction in `III.19 [M101]`:
/// **Appearance** (*Erscheinung*) is NOT mere **Seeming / Illusion** (*Schein*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeemingVsAppearance {
    /// *Schein* (Seeming / Illusion): isolated being in which nonbeing is directly immanent.
    Seeming { transient_detail: String },
    /// *Erscheinung* (Appearance): the whole and intact presence of seeming (*ein Ganzes des Scheins*),
    /// full-blown negativity whose truth is the positive universal Inner.
    Appearance {
        total_negativity_whole: String,
        sublates_immediate_sense: bool,
    },
}

impl SeemingVsAppearance {
    /// Returns `true` if this is genuine Appearance (*Erscheinung*) capable of
    /// filling the supersensuous world (`III.19, III.25`), rather than mere illusion (*Schein*).
    pub const fn is_filling_of_supersensuous(&self) -> bool {
        matches!(
            self,
            SeemingVsAppearance::Appearance {
                sublates_immediate_sense: true,
                ..
            }
        )
    }
}

/// First extreme of the Syllogism (`III.20–22`): **Understanding** (*Verstand*),
/// reflecting out of sensuous being into itself yet still treating the Inner
/// as an objective extreme opposite itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnderstandingExtreme {
    pub reflection_into_self: FuerSich<String>,
    pub distinguishes_inner_as_alien_object: bool,
}

/// Middle term (*Mitte*) of the Syllogism (`III.19, III.22`): **Appearance**
/// (*Erscheinung*), the fully developed yet vanishing Play of Forces through
/// which Understanding peers into the behind-the-scenes Inner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppearanceMean {
    pub mode: SeemingVsAppearance,
    pub play_of_forces: Moment<SolicitationExchange>,
}

/// Second extreme of the Syllogism (`III.21–24`): the **Inner World / Supersensuous
/// Beyond** (*das Innere / übersinnliche Welt*), an enduring Beyond (*bleibendes Jenseits*)
/// above the ephemeral Here-and-Now (*verschwindendes Diesseits*) — the first,
/// imperfect appearance of Reason (`III.21`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InnerWorld {
    pub beyond_description: AnSich<String>,
    /// Initially devoid of all appearance — an empty void (`III.23–24`) until
    /// filled by appearance *as appearance* (`III.25`).
    pub filled_by_appearance: bool,
    pub is_first_appearance_of_reason: bool,
}

/// Hegel's three famous epistemic analogies in `III.23 [M102]` refuting the
/// complaint that the "inner being of things" is unknowable due to reason's
/// alleged short-sightedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EpistemicBlindnessAnalogy {
    /// A blind person placed amidst the riches of the supersensuous world.
    BlindManAmidstRiches,
    /// A sighted person placed in pure darkness.
    SightedInPureDarkness,
    /// A sighted person placed in pure, undifferentiated light.
    SightedInPureLight,
}

/// Verdict when testing what can be seen in an empty supersensuous void (`III.23`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidKnowledgeVerdict {
    pub analogy: EpistemicBlindnessAnalogy,
    pub anything_discerned: bool,
    pub caused_by_cognitive_finitude: bool,
    pub caused_by_emptiness_of_void: bool,
}

/// The sterile dilemma facing consciousness if the Inner remains an empty
/// "holy of holies" (*Allerheiligstes*, `III.24 [M102–M103]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DilemmaOfTheVoid {
    /// Stop with appearances, taking as true what we already know is untrue.
    StopAtUntrueAppearance,
    /// Fill the utter void ("holy of holies") with fabricated daydreams (*Träumereien*),
    /// which are still preferable to sheer vacuousness.
    FillHolyOfHoliesWithDaydreams,
}

/// Complete critique of the empty supersensuous Beyond (`III.23–25 [M102–M104]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidBeyondCritique {
    pub analogies: [VoidKnowledgeVerdict; 3],
    pub dilemma_if_empty: [DilemmaOfTheVoid; 2],
    pub speculative_resolution: SpeculativeProposition<&'static str, &'static str>,
}

impl VoidBeyondCritique {
    /// Executes Hegel's immanent critique of the unknowable empty Beyond (`III.23–25`).
    pub fn evaluate() -> Self {
        let verdict = |analogy| VoidKnowledgeVerdict {
            analogy,
            anything_discerned: false,
            caused_by_cognitive_finitude: false,
            caused_by_emptiness_of_void: true,
        };
        Self {
            analogies: [
                verdict(EpistemicBlindnessAnalogy::BlindManAmidstRiches),
                verdict(EpistemicBlindnessAnalogy::SightedInPureDarkness),
                verdict(EpistemicBlindnessAnalogy::SightedInPureLight),
            ],
            dilemma_if_empty: [
                DilemmaOfTheVoid::StopAtUntrueAppearance,
                DilemmaOfTheVoid::FillHolyOfHoliesWithDaydreams,
            ],
            speculative_resolution: SpeculativeProposition::new(
                "The Supersensuous (das Übersinnliche)",
                "Appearance as Appearance (die Erscheinung, als Erscheinung)",
                "The supersensuous is appearance as appearance",
            ),
        }
    }

    /// Guards against the vulgar misunderstanding warned of in `III.25 [M103]`:
    /// saying "the supersensuous is appearance as appearance" does NOT collapse
    /// it back into immediate Sense-Certainty or Perception; appearance is the
    /// sensuous world *as sublated* (*als aufgehobene*).
    pub fn rejects_immediate_sensuous_conflation(&self, candidate: &SeemingVsAppearance) -> bool {
        !candidate.is_filling_of_supersensuous()
    }
}

/// **Universal Difference / Law of Force** (`III.28 [M105]`):
/// what remains when the total exchange of formal roles and content determinacies
/// in the Play of Forces dissolves all particular forces — pure universal
/// variation (*allgemeiner Unterschied*) as the simplicity of the Inner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawOfForce {
    pub universal_difference: String,
    pub particular_forces_dissolved: bool,
    pub filled_inner: InnerWorld,
}

/// Immanent contradiction of the empty Supersensuous Beyond (`III.23–28`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyBeyondContradiction {
    pub beyond_is_empty_void: bool,
    pub appearance_is_its_actual_filling: bool,
    pub summary: String,
}

impl fmt::Display for EmptyBeyondContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary)
    }
}

/// Understanding's certainty in Section 3 (`III.21–23`):
/// the true essence is a pure, simple supersensuous Beyond entirely emptied of
/// transient appearance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupersensuousCertainty {
    pub claim: &'static str,
    pub inner_treated_as_void: bool,
}

/// **Shape 3 of Chapter III**: Appearance and the Supersensuous World
/// (`III.19–28`, `[M101–M105]`), structured explicitly as Hegel's [`Syllogism`]
/// uniting `Understanding`, `Appearance`, and `InnerWorld` (`III.22`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupersensuousSyllogism {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub inner_truth: PlayOfForcesTruth,
    pub syllogism: Syllogism<UnderstandingExtreme, AppearanceMean, InnerWorld>,
    pub certainty_view: SupersensuousCertainty,
}

impl SupersensuousSyllogism {
    /// Constructs the Syllogism of Understanding (`III.19–22`) from the vanished
    /// Play of Forces.
    pub fn from_play_of_forces(
        perceptual_truth: Moment<UnconditionedUniversal>,
        play_of_forces: Moment<SolicitationExchange>,
        inner_truth: PlayOfForcesTruth,
    ) -> Self {
        let understanding = UnderstandingExtreme {
            reflection_into_self: FuerSich::new(
                "Understanding peering through appearance into the inner".to_string(),
            ),
            distinguishes_inner_as_alien_object: true,
        };
        let appearance = AppearanceMean {
            mode: SeemingVsAppearance::Appearance {
                total_negativity_whole:
                    "Integral whole of seeming (Play of Forces as vanishing middle term)"
                        .to_string(),
                sublates_immediate_sense: true,
            },
            play_of_forces,
        };
        let inner = InnerWorld {
            beyond_description: inner_truth.pure_concept_of_force.clone(),
            filled_by_appearance: false,
            is_first_appearance_of_reason: true,
        };

        Self {
            perceptual_truth,
            inner_truth,
            syllogism: Syllogism::new(understanding, appearance, inner),
            certainty_view: SupersensuousCertainty {
                claim: "The true supersensuous world is an enduring Beyond completely separate from and emptied of appearance",
                inner_treated_as_void: true,
            },
        }
    }
}

impl ShapeOfConsciousness for SupersensuousSyllogism {
    const NAME: &'static str = "Appearance and the Supersensuous World (Erscheinung & Jenseits)";
    const CITATION: Citation = CITATION;

    type Certainty = SupersensuousCertainty;
    type Truth = LawOfForce;
    type Contradiction = EmptyBeyondContradiction;
    type Next = CalmRealmOfLaws;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let critique = VoidBeyondCritique::evaluate();
        let all_blind_in_void = critique
            .analogies
            .iter()
            .all(|v| !v.anything_discerned && v.caused_by_emptiness_of_void);
        let appearance_fills = self.syllogism.particular.mode.is_filling_of_supersensuous();

        Comparison::Contradiction(EmptyBeyondContradiction {
            beyond_is_empty_void: all_blind_in_void && !self.syllogism.singular.filled_by_appearance,
            appearance_is_its_actual_filling: appearance_fills,
            summary: format!(
                "An empty supersensuous Beyond yields nothing to know (pure light = pure darkness \
                 = blindness, III.23) and invites arbitrary daydreams (III.24). Because the inner \
                 emerged from appearance, '{}' (III.25), distilling total flux into the Law of Force (III.28).",
                critique.speculative_resolution.sentence
            ),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => unreachable!("Empty supersensuous void always self-sublates"),
        };

        let critique = VoidBeyondCritique::evaluate();

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 19, 24, 101, 103),
            TransitionKind::Critique,
            Self::NAME,
            self.certainty_view.claim,
            diag.to_string(),
            "Void Beyond refuted: emptiness is structural (not cognitive finitude); appearance is whole of seeming, not mere illusion",
        );

        // Execute the speculative recoil (III.25) and close the syllogism (III.22, 26–28):
        // the total switch-around of formal and content determinacies yields Universal Difference.
        let recoiled = critique.speculative_resolution.recoil();
        let law_of_force: LawOfForce = self.syllogism.mediate(|_understanding, appearance, mut inner| {
            let swaps = appearance.play_of_forces.get().swaps_performed;
            inner.filled_by_appearance = appearance.mode.is_filling_of_supersensuous();
            let speculative_unity = recoiled.comprehend(|pred, subj| {
                format!("{subj} <=> {pred}")
            });
            LawOfForce {
                universal_difference: format!(
                    "Universal Difference (Law of Force) distilled from {swaps} complete role/content inversions via [{speculative_unity}]"
                ),
                particular_forces_dissolved: true,
                filled_inner: inner,
            }
        });

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 25, 28, 104, 105),
            TransitionKind::Sublation,
            "Speculative Filling of the Inner -> Law of Force",
            "Play of forces contains particular substantial forces in flux",
            "Every formal (inciting/incited) and content (medium/unity) distinction collapses into radical transmutation (III.26–27)",
            law_of_force.universal_difference.clone(),
        );

        CalmRealmOfLaws::from_law_of_force(self.perceptual_truth, law_of_force)
    }
}

impl Sublate<CalmRealmOfLaws> for SupersensuousSyllogism {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> CalmRealmOfLaws {
        self.experience(trace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::force::ForceConcept;

    #[test]
    fn void_beyond_critique_refutes_emptiness_and_immediate_sensuous_conflation() {
        let critique = VoidBeyondCritique::evaluate();
        assert_eq!(critique.analogies.len(), 3);
        for v in &critique.analogies {
            assert!(!v.anything_discerned);
            assert!(!v.caused_by_cognitive_finitude);
            assert!(v.caused_by_emptiness_of_void);
        }

        let mere_seeming = SeemingVsAppearance::Seeming {
            transient_detail: "unsublated sensory flash".to_string(),
        };
        let genuine_appearance = SeemingVsAppearance::Appearance {
            total_negativity_whole: "sublated whole".to_string(),
            sublates_immediate_sense: true,
        };
        assert!(critique.rejects_immediate_sensuous_conflation(&mere_seeming));
        assert!(!critique.rejects_immediate_sensuous_conflation(&genuine_appearance));
    }

    #[test]
    fn supersensuous_syllogism_fills_inner_and_transitions_to_calm_realm_of_laws() {
        let mut trace = PhenomenologicalTrace::new();
        let force = ForceConcept::from_unconditioned(crate::force::tests::sample_unconditioned());
        let play = force.experience(&mut trace);
        let syllogism = play.experience(&mut trace);
        assert!(!syllogism.syllogism.singular.filled_by_appearance);

        let realm = syllogism.experience(&mut trace);
        assert_eq!(trace.len(), 6);
        assert!(realm.law_of_force.get().filled_inner.filled_by_appearance);
        assert!(realm.law_of_force.get().particular_forces_dissolved);
    }
}

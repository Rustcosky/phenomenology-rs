//! # Section 2: The Play of Forces (*Spiel der Kräfte*, `III.11–18`, `[M97–M101]`)
//!
//! Once Force is posited as actual (`III.11`), its repressed oneness excludes the
//! unfolded material modes as something *other* than it. Because Force must
//! express itself, an external force appears to supervene and **solicit / incite**
//! (*sollizitieren*) it into expression. Conversely, once expressed as a generic
//! medium, its unitary oneness lies outside it as a second force inciting it to
//! withdraw back into itself.
//!
//! Force thus dualizes (*Verdopplung der Kräfte*, `III.12`) into two simultaneously
//! present forces:
//!
//! - [`SolicitingForce`] (*sollizitierende Kraft* — active inciter)
//! - [`SolicitedForce`] (*sollizitierte Kraft* — passive incited)
//!
//! Yet in their interplay (`III.13–15`), each force derives its character solely
//! from the other: the inciter incites *only because* the incited force incites it
//! to be an inciter! Both the **formal difference** (`Soliciting` vs `Solicited`)
//! and the **content difference** (`GenericMedium` vs `RepressedUnity`) undergo
//! immediate, total role reversal (`III.14–15`).
//!
//! The two forces therefore do not subsist as independent extremes touching externally;
//! they exist **solely in their middle term and in being contiguous** (`III.16`).
//! Neither has any substance of its own (`III.17`): the realization of Force is
//! simultaneously its **loss of sensuous reality**, leaving only the pure *thought*
//! or *concept* of Force — the **Inner of things** (*das Innere der Dinge*, `III.18`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind, UnconditionedUniversal,
};

use crate::appearance::SupersensuousSyllogism;
use crate::force::{ForceDrivenBackIntoItself, ForceExpressed};

/// Exact citation for Section 2 (`III.11–18`, `[M97–M101]`).
pub const CITATION: Citation = Citation::new(BookPart::Ch3ForceAndUnderstanding, 11, 18, 97, 101);

/// **Difference of Form** in the Play of Forces (`III.15 [M99]`):
/// active inciter (*Sollizitierendes*, self-related) vs. passive incited
/// (*Sollizitiertes*, other-related).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormalRole {
    /// Active inciter (*Sollizitierendes* / self-related agent).
    Soliciting,
    /// Passive incited (*Sollizitiertes* / other-related patient).
    Solicited,
}

impl FormalRole {
    /// Immediate inversion of formal role (`III.13–14`): inciter becomes incited
    /// and incited becomes inciter.
    pub const fn invert(self) -> Self {
        match self {
            FormalRole::Soliciting => FormalRole::Solicited,
            FormalRole::Solicited => FormalRole::Soliciting,
        }
    }
}

impl fmt::Display for FormalRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormalRole::Soliciting => f.write_str("Soliciting (Inciter / Active)"),
            FormalRole::Solicited => f.write_str("Solicited (Incited / Passive)"),
        }
    }
}

/// **Difference of Content** in the Play of Forces (`III.15 [M98–M99]`):
/// unfolded generic medium of material modes vs. internally reflected repressed unity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentDeterminacy {
    /// Unfolded generic medium of subsistent material modes (*allgemeines Medium*).
    GenericMedium,
    /// Force driven back into itself as negative unity (*in sich zurückgedrängte Kraft*).
    RepressedUnity,
}

impl ContentDeterminacy {
    /// Immediate inversion of content determinacy (`III.13–15`): the generic medium
    /// collapses into negative unity while repressed unity unfolds into a medium.
    pub const fn invert(self) -> Self {
        match self {
            ContentDeterminacy::GenericMedium => ContentDeterminacy::RepressedUnity,
            ContentDeterminacy::RepressedUnity => ContentDeterminacy::GenericMedium,
        }
    }
}

impl fmt::Display for ContentDeterminacy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContentDeterminacy::GenericMedium => f.write_str("Generic Medium (Unfolded Modes)"),
            ContentDeterminacy::RepressedUnity => f.write_str("Repressed Unity (Negative One)"),
        }
    }
}

/// The **Soliciting Force** (*sollizitierende Kraft*, `III.11–14 [M97–M98]`):
/// initially appears as the external inciter (`FormalRole::Soliciting`) with the
/// content of a `GenericMedium` (or negative unity when inciting withdrawal),
/// yet derives its inciting power *solely* from the [`SolicitedForce`] it confronts!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolicitingForce {
    pub name: String,
    pub content: ContentDeterminacy,
    /// Being purely relative to the other force (`III.16`): no substance of its own.
    pub mediated_being: FuerAnderes<String>,
}

impl SolicitingForce {
    /// Creates a soliciting force pole.
    pub fn new(name: impl Into<String>, content: ContentDeterminacy) -> Self {
        let name = name.into();
        Self {
            mediated_being: FuerAnderes::new(format!(
                "{name} incites solely through being incited to incite"
            )),
            name,
            content,
        }
    }

    /// Formal role of a `SolicitingForce` is always `FormalRole::Soliciting`.
    pub const fn role(&self) -> FormalRole {
        FormalRole::Soliciting
    }

    /// In `III.14`, the soliciting force loses its inciting character immediately
    /// to the other, turning into a [`SolicitedForce`] with inverted content.
    pub fn become_solicited(self) -> SolicitedForce {
        SolicitedForce::new(self.name, self.content.invert())
    }
}

/// The **Solicited Force** (*sollizitierte Kraft*, `III.11–14 [M97–M98]`):
/// initially appears as the passive, incited force (`FormalRole::Solicited`,
/// `ContentDeterminacy::RepressedUnity`). Yet because the soliciting force is a
/// generic medium *solely because* this force is repressed unity (`III.14`), it is
/// in truth *this* force that incites the other to be an inciter!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolicitedForce {
    pub name: String,
    pub content: ContentDeterminacy,
    /// Being purely relative to the other force (`III.16`): no substance of its own.
    pub mediated_being: FuerAnderes<String>,
}

impl SolicitedForce {
    /// Creates a solicited force pole.
    pub fn new(name: impl Into<String>, content: ContentDeterminacy) -> Self {
        let name = name.into();
        Self {
            mediated_being: FuerAnderes::new(format!(
                "{name} is incited only insofar as it makes the other incite it"
            )),
            name,
            content,
        }
    }

    /// Formal role of a `SolicitedForce` is always `FormalRole::Solicited`.
    pub const fn role(&self) -> FormalRole {
        FormalRole::Solicited
    }

    /// In `III.14`, the solicited force reveals itself as the true inciter,
    /// passing immediately into a [`SolicitingForce`] with inverted content.
    pub fn become_soliciting(self) -> SolicitingForce {
        SolicitingForce::new(self.name, self.content.invert())
    }
}

/// A live exchange between [`SolicitingForce`] and [`SolicitedForce`] (`III.13–16`).
///
/// Consuming `self` via [`SolicitationExchange::swap_roles`] executes Hegel's
/// reciprocal role-reversal:
/// - Former `SolicitingForce` (e.g., Force B as GenericMedium) becomes `SolicitedForce`
///   (Force B as RepressedUnity).
/// - Former `SolicitedForce` (e.g., Force A as RepressedUnity) becomes `SolicitingForce`
///   (Force A as GenericMedium).
///
/// Moreover, `III.15` shows that the formal opposition (`Active/Passive`) and the
/// content opposition (`RepressedUnity/GenericMedium`) collapse into one another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolicitationExchange {
    pub soliciting: SolicitingForce,
    pub solicited: SolicitedForce,
    pub swaps_performed: usize,
}

impl SolicitationExchange {
    /// Constructs an initial dualized exchange (`III.13 [M98]`):
    /// the second force appears as inciter (`GenericMedium`) confronting the first
    /// force as incited (`RepressedUnity`).
    pub fn new(soliciting: SolicitingForce, solicited: SolicitedForce) -> Self {
        Self {
            soliciting,
            solicited,
            swaps_performed: 0,
        }
    }

    /// Executes the immediate, reciprocal role reversal (`III.13–14 [M98]`):
    /// whoever was soliciting is now solicited with inverted content, and
    /// whoever was solicited is now soliciting with inverted content!
    pub fn swap_roles(self) -> Self {
        let next_solicited = self.soliciting.become_solicited();
        let next_soliciting = self.solicited.become_soliciting();
        Self {
            soliciting: next_soliciting,
            solicited: next_solicited,
            swaps_performed: self.swaps_performed + 1,
        }
    }

    /// Verifies `III.15`'s collapse of form and content:
    /// what in form claims to be active/self-related (`Soliciting`) aligns in
    /// essence with `RepressedUnity`, while what in form claims to be
    /// passive/other-related (`Solicited`) aligns in essence with `GenericMedium` —
    /// proving that form and content differences have vanished into each other.
    pub fn form_and_content_collapse(&self) -> bool {
        self.soliciting.content != self.solicited.content
            && self.soliciting.role() == self.solicited.role().invert()
    }
}

impl DeterminateNegation for SolicitationExchange {
    type Negated = Self;

    /// Each moment of the Play of Forces determinately negates itself into its
    /// swapped counterpart (`III.14–16`).
    fn determinate_negate(self) -> Self::Negated {
        self.swap_roles()
    }
}

/// Diagnosis of the collapse of substantial forces (`III.16–17 [M99–M100]`):
/// neither force holds fast unto itself; both exist strictly in their vanishing
/// contiguity (*Mitte*), so the realization of Force is its loss of sensuous reality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayOfForcesContradiction {
    pub initial_solicitor: String,
    pub swapped_solicitor: String,
    pub form_content_distinction_vanished: bool,
    pub realization_is_loss_of_reality: bool,
    pub summary: String,
}

impl fmt::Display for PlayOfForcesContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary)
    }
}

/// Understanding's certainty during the Play of Forces (`III.12–13`):
/// two independently subsisting forces, one actively soliciting and the other
/// passively solicited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayOfForcesCertainty {
    pub claim: &'static str,
    pub apparent_solicitor: String,
    pub apparent_solicited: String,
}

/// Truth of the Play of Forces (`III.17–18 [M100–M101]`):
/// the two substantial forces vanish into their contiguous middle term, leaving
/// only the pure universal **concept of force** — the **Inner of things**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayOfForcesTruth {
    pub pure_concept_of_force: AnSich<String>,
    pub independent_substances_remaining: bool,
}

/// **Shape 2 of Chapter III**: The Play of Forces (*Spiel der Kräfte*,
/// `III.11–18`, `[M97–M101]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayOfForces {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub repressed_origin: Moment<ForceDrivenBackIntoItself>,
    pub expressed_origin: Moment<ForceExpressed>,
    pub exchange: SolicitationExchange,
    pub certainty_view: PlayOfForcesCertainty,
}

impl PlayOfForces {
    /// Constructs the Play of Forces from the dualization of [`crate::force::ForceConcept`]
    /// (`III.11–13 [M97–M98]`).
    pub fn from_dualized_force(
        perceptual_truth: Moment<UnconditionedUniversal>,
        repressed: ForceDrivenBackIntoItself,
        expressed: ForceExpressed,
    ) -> Self {
        let force_a_name = format!("ForceA({})", repressed.unity.explicit());
        let force_b_name = format!("ForceB(Medium[{}])", expressed.material_modes().len());

        // III.13: Initially the second force appears as inciter (GenericMedium)
        // confronting the first force as incited (RepressedUnity).
        let soliciting = SolicitingForce::new(force_b_name.clone(), ContentDeterminacy::GenericMedium);
        let solicited = SolicitedForce::new(force_a_name.clone(), ContentDeterminacy::RepressedUnity);
        let exchange = SolicitationExchange::new(soliciting, solicited);

        let certainty_view = PlayOfForcesCertainty {
            claim: "Two independent forces subsist externally: the soliciting force actively incites the solicited force",
            apparent_solicitor: force_b_name,
            apparent_solicited: force_a_name,
        };

        Self {
            perceptual_truth,
            repressed_origin: Moment::preserve("RepressedForce", repressed),
            expressed_origin: Moment::preserve("ExpressedForce", expressed),
            exchange,
            certainty_view,
        }
    }
}

impl ShapeOfConsciousness for PlayOfForces {
    const NAME: &'static str = "The Play of Forces (Spiel der Kräfte)";
    const CITATION: Citation = CITATION;

    type Certainty = PlayOfForcesCertainty;
    type Truth = PlayOfForcesTruth;
    type Contradiction = PlayOfForcesContradiction;
    type Next = SupersensuousSyllogism;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let initial_solicitor = self.exchange.soliciting.name.clone();
        let after_one_swap = self.exchange.clone().swap_roles();
        let swapped_solicitor = after_one_swap.soliciting.name.clone();
        let collapsed = after_one_swap.form_and_content_collapse();

        Comparison::Contradiction(PlayOfForcesContradiction {
            initial_solicitor: initial_solicitor.clone(),
            swapped_solicitor: swapped_solicitor.clone(),
            form_content_distinction_vanished: collapsed,
            realization_is_loss_of_reality: initial_solicitor != swapped_solicitor,
            summary: format!(
                "Reciprocal role reversal (III.13–15): '{}' incites '{}' only because '{}' incites \
                 it to incite; roles and contents swap immediately, leaving neither force with \
                 independent substance — realization of force is loss of reality (III.17).",
                initial_solicitor, swapped_solicitor, swapped_solicitor
            ),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => unreachable!("PlayOfForces always self-sublates"),
        };

        // Perform the actual swap-and-counter-swap by move (III.13–16).
        let swapped_once = self.exchange.swap_roles();
        let swapped_twice = swapped_once.swap_roles();

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 11, 15, 97, 99),
            TransitionKind::Inversion,
            Self::NAME,
            self.certainty_view.claim,
            diag.to_string(),
            format!(
                "After {} instantaneous swaps, both formal (Soliciting/Solicited) and content \
                 (GenericMedium/RepressedUnity) differences vanish into pure reciprocal relativity",
                swapped_twice.swaps_performed
            ),
        );

        let truth = PlayOfForcesTruth {
            pure_concept_of_force: AnSich::new(
                "The Inner of Things: pure universal concept of force emerging from vanishing play"
                    .to_string(),
            ),
            independent_substances_remaining: false,
        };

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 16, 18, 99, 101),
            TransitionKind::DeterminateNegation,
            "Vanishing Contiguity of Forces -> The Inner of Things",
            "Actual force subsists as sensuous substantial entities",
            "Force exists only in expression, which is self-sublation; its realization is at once loss of reality (III.17)",
            truth.pure_concept_of_force.implicit().clone(),
        );

        SupersensuousSyllogism::from_play_of_forces(
            self.perceptual_truth,
            Moment::preserve("VanishingPlayOfForces", swapped_twice),
            truth,
        )
    }
}

impl Sublate<SupersensuousSyllogism> for PlayOfForces {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SupersensuousSyllogism {
        self.experience(trace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::force::ForceConcept;

    #[test]
    fn soliciting_and_solicited_forces_swap_roles_and_invert_content() {
        let f_b = SolicitingForce::new("ForceB", ContentDeterminacy::GenericMedium);
        let f_a = SolicitedForce::new("ForceA", ContentDeterminacy::RepressedUnity);
        let exchange = SolicitationExchange::new(f_b, f_a);

        assert_eq!(exchange.soliciting.name, "ForceB");
        assert_eq!(exchange.soliciting.role(), FormalRole::Soliciting);
        assert_eq!(exchange.soliciting.content, ContentDeterminacy::GenericMedium);
        assert_eq!(exchange.solicited.name, "ForceA");
        assert_eq!(exchange.solicited.role(), FormalRole::Solicited);
        assert_eq!(exchange.solicited.content, ContentDeterminacy::RepressedUnity);

        // First swap: ForceA becomes Soliciting (with GenericMedium), ForceB becomes Solicited (RepressedUnity).
        let swapped = exchange.swap_roles();
        assert_eq!(swapped.swaps_performed, 1);
        assert_eq!(swapped.soliciting.name, "ForceA");
        assert_eq!(swapped.soliciting.role(), FormalRole::Soliciting);
        assert_eq!(swapped.soliciting.content, ContentDeterminacy::GenericMedium);
        assert_eq!(swapped.solicited.name, "ForceB");
        assert_eq!(swapped.solicited.role(), FormalRole::Solicited);
        assert_eq!(swapped.solicited.content, ContentDeterminacy::RepressedUnity);
        assert!(swapped.form_and_content_collapse());

        // Second swap returns to the original arrangement, proving perpetual flux without fixed substrate.
        let swapped_back = swapped.determinate_negate();
        assert_eq!(swapped_back.swaps_performed, 2);
        assert_eq!(swapped_back.soliciting.name, "ForceB");
        assert_eq!(swapped_back.solicited.name, "ForceA");
    }

    #[test]
    fn play_of_forces_transitions_into_supersensuous_syllogism() {
        let mut trace = PhenomenologicalTrace::new();
        let force = ForceConcept::from_unconditioned(crate::force::tests::sample_unconditioned());
        let play = force.experience(&mut trace);
        let syllogism = play.experience(&mut trace);

        assert_eq!(trace.len(), 4);
        assert!(!syllogism.inner_truth.independent_substances_remaining);
    }
}

//! # Section 1: The Unconditioned Universal and the Concept of Force (`III.1–10`, `[M94–M97]`)
//!
//! Having witnessed the transience of Sense-Certainty (`I`) and the self-sublating
//! illusoriness of Perception (`II`), consciousness enters **Understanding**
//! (*Verstand*) with the **Unconditioned Universal** (*unbedingtes Allgemeines*)
//! as its object (`III.1–3`).
//!
//! Within this object, **self-related being** (*Fürsichsein*) and **being relative
//! to another** (*Sein-für-Anderes*) are directly united (`III.4`). Yet because
//! Understanding still confronts this universal *as an object* rather than as its
//! own conceptual activity (`III.2–3`), form and content split once again (`III.5`):
//!
//! 1. **Generic Medium of Subsistent Material Modes** (*allgemeines Medium vieler
//!    bestehender Materien*) — other-related, passive unfolding.
//! 2. **Reflected-into-Itself Oneness** (*in sich reflektiertes Eins*) — self-related
//!    unity extinguishing those modes' independence.
//!
//! Because both exist in the exact same locus without externally obstructing one
//! another, they are mutually **permeable** (*porös*) and reciprocally sublative
//! (`III.6`). Their ceaseless transition — from unfolded independent matters into
//! collapsed unity, and from collapsed unity back into unfolded expression — is
//! **Force** (*Kraft*, `III.7`):
//!
//! - [`ForceExpressed`] (*Äußerung der Kraft*): force as the unfolding of
//!   independent material modes.
//! - [`ForceDrivenBackIntoItself`] (*in sich zurückgedrängte Kraft* / "force proper",
//!   *eigentliche Kraft*): force collapsed into latent self-related unity.
//!
//! Keeping these moments merely distinct *in thought* belongs only to the *concept*
//! of force (`III.8`). For Force to exist in *reality*, each moment must be set free
//! as independently subsistent (`III.9–10`), driving Force to split into two
//! actual forces in the **Play of Forces** ([`crate::play_of_forces::PlayOfForces`]).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind,
    UnconditionedUniversal,
};

use crate::play_of_forces::PlayOfForces;

/// Exact citation for Section 1 (`III.1–10`, `[M94–M97]`).
pub const CITATION: Citation = Citation::new(BookPart::Ch3ForceAndUnderstanding, 1, 10, 94, 97);

/// Diagnosis of the relapse warned against in `III.1`: construing the
/// unconditioned universal as an inert simple essence (*ruhiges einfaches Wesen*)
/// turns it back into one side of a conditioned opposition with an unessential
/// other, trapping consciousness in Perception's illusoriness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InertEssenceRelapse {
    pub one_sided_self_relation: FuerSich<String>,
    pub contrasted_unessential: FuerAnderes<String>,
    pub relapses_into_perception: bool,
}

impl InertEssenceRelapse {
    /// Tests the naïve construal of the unconditioned universal as an inert
    /// simple essence (`III.1 [M94]`), demonstrating that opposing itself to an
    /// unessential other renders the essence itself conditioned and unessential.
    pub fn test_inert_construal(essence_name: impl Into<String>) -> Self {
        let name = essence_name.into();
        Self {
            one_sided_self_relation: FuerSich::new(format!("inert({name})")),
            contrasted_unessential: FuerAnderes::new(format!("unessential_other_of({name})")),
            relapses_into_perception: true,
        }
    }
}

/// The perspectival split at the opening of Understanding (`III.2–3 [M94]`):
/// while *for us* (*für uns*) the unconditioned universal arose through
/// consciousness's own conceptualizing activity (a single reflection on both
/// sides), *for consciousness* it still stands opposite as a merely objective
/// matter-of-fact entity (*Gegenstand*) that it passively observes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandpointSplit {
    /// For Understanding: objective entity without recognized self-relatedness.
    pub for_consciousness: AnSich<String>,
    /// For us (*für uns*): conceptual self-movement produced by consciousness itself.
    pub for_us: AnUndFuerSich<String>,
    /// Consciousness does not yet recognize itself in the self-reflected object.
    pub consciousness_recognizes_self: bool,
}

impl StandpointSplit {
    /// Captures the initial standpoint of Understanding from the perceptual handoff (`III.2–3`).
    pub fn from_unconditioned(universal: &UnconditionedUniversal) -> Self {
        let unified = universal.being_for_self_and_other_united.actual().clone();
        Self {
            for_consciousness: AnSich::new(format!(
                "Objective unconditioned universal: {unified}"
            )),
            for_us: AnUndFuerSich::new(format!(
                "Single conceptual reflection uniting subject and object: {unified}"
            )),
            consciousness_recognizes_self: false,
        }
    }
}

/// An independently subsistent "material mode" (*bestehende Materie*, `III.5–6 [M95]`)
/// populating the generic medium of Force — e.g., the perceptual properties
/// inherited from Chapter II now recast as mutually permeable universals.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MaterialMode {
    pub name: String,
    /// In `III.6`, each material mode exists right where the others do,
    /// interpenetrating without external obstruction: absolute permeability (*Porosität*).
    pub mutually_permeable: bool,
}

impl MaterialMode {
    /// Creates a permeable subsistent material mode.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            mutually_permeable: true,
        }
    }
}

/// **Force Expressed** (*Äußerung der Kraft*, `III.6–7 [M95]`):
/// Force as the unfolded display of independently subsistent material modes
/// in a generic medium (*allgemeines Medium vieler bestehender Materien*) —
/// being relative to another (`FuerAnderes`).
///
/// By `III.6–7`, no sooner is the independence of these material modes
/// established than their mutual permeability collapses them back into
/// [`ForceDrivenBackIntoItself`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceExpressed {
    pub medium: FuerAnderes<Vec<MaterialMode>>,
    pub latent_unity_name: String,
}

impl ForceExpressed {
    /// Constructs Force in its unfolded, expressed moment (*Äußerung*).
    pub fn new(latent_unity_name: impl Into<String>, modes: Vec<MaterialMode>) -> Self {
        Self {
            medium: FuerAnderes::new(modes),
            latent_unity_name: latent_unity_name.into(),
        }
    }

    /// Borrows the unfolded subsistent material modes.
    pub fn material_modes(&self) -> &[MaterialMode] {
        self.medium.mediated()
    }

    /// Because the material modes are mutually permeable (`III.6`), their
    /// independence immediately sublates into a reflected-into-itself unity:
    /// **Force Driven Back Into Itself** (`III.7`).
    pub fn repress_into_self(self) -> ForceDrivenBackIntoItself {
        let modes = self.medium.into_inner();
        let unity_label = self.latent_unity_name;
        ForceDrivenBackIntoItself {
            unity: FuerSich::new(unity_label),
            vanished_modes: Moment::preserve("SublatedMaterialModes", modes),
        }
    }
}

impl DeterminateNegation for ForceExpressed {
    type Negated = ForceDrivenBackIntoItself;

    /// Determinately negating Force's unfolded expression collapses the permeable
    /// material modes into Force's reflected-into-itself unity (`III.6–7`).
    fn determinate_negate(self) -> Self::Negated {
        self.repress_into_self()
    }
}

/// **Force Driven Back Into Itself** (*in sich zurückgedrängte Kraft* /
/// "force proper", *eigentliche Kraft*, `III.7–9 [M95–M96]`):
/// Force as an exclusive oneness reflected into itself (`FuerSich`) in which
/// the independence of the material modes is extinguished as a latent moment.
///
/// By `III.7`, repressed force *must* express itself — its sheer self-relatedness
/// is already in the process of unraveling back into [`ForceExpressed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceDrivenBackIntoItself {
    pub unity: FuerSich<String>,
    pub vanished_modes: Moment<Vec<MaterialMode>>,
}

impl ForceDrivenBackIntoItself {
    /// Constructs Force in its repressed, latent moment (*eigentliche Kraft*).
    pub fn new(unity_name: impl Into<String>, latent_modes: Vec<MaterialMode>) -> Self {
        Self {
            unity: FuerSich::new(unity_name.into()),
            vanished_modes: Moment::preserve("SublatedMaterialModes", latent_modes),
        }
    }

    /// Repressed force *must* express itself (`III.7`): the reflected oneness
    /// unravels into the generic medium of independently subsistent material modes.
    pub fn express(self) -> ForceExpressed {
        let unity_label = self.unity.into_inner();
        let modes = self.vanished_modes.into_inner();
        ForceExpressed {
            medium: FuerAnderes::new(modes),
            latent_unity_name: unity_label,
        }
    }
}

impl DeterminateNegation for ForceDrivenBackIntoItself {
    type Negated = ForceExpressed;

    /// Determinately negating repressed force unleashes its necessary expression (`III.7`).
    fn determinate_negate(self) -> Self::Negated {
        self.express()
    }
}

/// Record of one full oscillation (`Repressed -> Expressed -> Repressed`) proving
/// `III.6–7`'s thesis that Force exists solely in the ceaseless mutual transition
/// of its two moments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OscillationWitness {
    pub mode_count: usize,
    pub unity_label: String,
    pub returned_identical_in_concept: bool,
}

/// Immanent contradiction of the **Concept of Force** (`III.8–10 [M96–M97]`):
/// Understanding tries to sustain Force as a *single* substantial object whose
/// two moments (repressed unity vs. expressed medium) are distinct merely in
/// thought. Yet for Force to be *actual* rather than a bare thought, each moment
/// must subsist independently — contradicting Force's singleness and forcing
/// dualization into two forces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceContradiction {
    pub merely_thought_distinction_fails_actuality: bool,
    pub substantial_moments_shatter_singleness: bool,
    pub summary: String,
}

impl fmt::Display for ForceContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary)
    }
}

/// What Understanding takes Force to be *for itself* (`III.7–9`):
/// one integral objective substance comprising repressed unity and unfolded
/// expression as thought-distinguished moments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceCertainty {
    pub claim: &'static str,
    pub unity_label: String,
    pub unfolded_mode_count: usize,
}

/// What Force proves to be *in itself* (`III.9–10`):
/// an antithetic dynamic whose moments must be posited as two independently
/// subsisting forces that exist solely through disintegrating into one another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceTruth {
    pub requires_dualization: bool,
    pub description: &'static str,
}

/// **Shape 1 of Chapter III**: The Unconditioned Universal & Concept of Force
/// (*Kraft*, `III.1–10`, `[M94–M97]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceConcept {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub standpoint: StandpointSplit,
    pub certainty_view: ForceCertainty,
    pub repressed: ForceDrivenBackIntoItself,
}

impl ForceConcept {
    /// Enters Chapter III from Chapter II's [`UnconditionedUniversal`] handoff
    /// (`III.1–7 [M94–M95]`).
    pub fn from_unconditioned(universal: UnconditionedUniversal) -> Self {
        let standpoint = StandpointSplit::from_unconditioned(&universal);
        let modes: Vec<MaterialMode> = if universal.unified_properties.is_empty() {
            vec![
                MaterialMode::new("Self-Relatedness"),
                MaterialMode::new("Other-Relatedness"),
            ]
        } else {
            universal
                .unified_properties
                .iter()
                .cloned()
                .map(MaterialMode::new)
                .collect()
        };
        let unity_label = format!(
            "Force({})",
            universal.being_for_self_and_other_united.actual()
        );
        let certainty_view = ForceCertainty {
            claim: "Force is one objective substance containing repressed unity and unfolded expression as thought-distinguished moments",
            unity_label: unity_label.clone(),
            unfolded_mode_count: modes.len(),
        };
        let repressed = ForceDrivenBackIntoItself::new(unity_label, modes);

        Self {
            perceptual_truth: Moment::preserve("UnconditionedUniversal", universal),
            standpoint,
            certainty_view,
            repressed,
        }
    }

    /// Executes one full oscillation of Force (`Repressed -> Expressed -> Repressed`,
    /// `III.6–7 [M95]`) via move semantics on a clone of the current repressed force,
    /// verifying that repressed force *must* express itself and expressed force
    /// immediately collapses back into unity.
    pub fn witness_oscillation(&self) -> OscillationWitness {
        let initial_label = self.repressed.unity.explicit().clone();
        let expressed: ForceExpressed = self.repressed.clone().determinate_negate();
        let mode_count = expressed.material_modes().len();
        let repressed_again: ForceDrivenBackIntoItself = expressed.determinate_negate();
        OscillationWitness {
            mode_count,
            unity_label: repressed_again.unity.explicit().clone(),
            returned_identical_in_concept: repressed_again.unity.explicit() == &initial_label,
        }
    }
}

impl ShapeOfConsciousness for ForceConcept {
    const NAME: &'static str = "Force and the Unconditioned Universal (Kraft)";
    const CITATION: Citation = CITATION;

    type Certainty = ForceCertainty;
    type Truth = ForceTruth;
    type Contradiction = ForceContradiction;
    type Next = PlayOfForces;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let oscillation = self.witness_oscillation();
        // Force's concept holds its moments together only in thought (III.8);
        // its reality demands that both repressed unity and unfolded medium
        // subsist independently, shattering Force's alleged singleness (III.9-10).
        Comparison::Contradiction(ForceContradiction {
            merely_thought_distinction_fails_actuality: !self
                .standpoint
                .consciousness_recognizes_self,
            substantial_moments_shatter_singleness: oscillation.returned_identical_in_concept
                && oscillation.mode_count > 0,
            summary: format!(
                "Force '{}' cannot remain a single inert substance: its {} permeable material modes \
                 and its reflected unity endlessly pass into one another (III.6–7) and must each \
                 subsist independently to be actual (III.8–10), splitting Force into two forces.",
                oscillation.unity_label, oscillation.mode_count
            ),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => unreachable!("ForceConcept always contradicts its singleness"),
        };

        let relapse = InertEssenceRelapse::test_inert_construal(&self.certainty_view.unity_label);
        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 1, 4, 94, 95),
            TransitionKind::Sublation,
            "Unconditioned Universal (Understanding)",
            "The unconditioned universal is an inert simple essence standing objectively before consciousness",
            format!(
                "Construing it as inert essence ({} vs {}) relapses into Perception ({}); \
                 in truth self-relatedness and other-relatedness are directly united as form and content.",
                relapse.one_sided_self_relation.explicit(),
                relapse.contrasted_unessential.mediated(),
                relapse.relapses_into_perception
            ),
            "Positive unity of Fürsichsein and Sein-für-Anderes posited objectively as Force",
        );

        // Execute the genuine move transition: repressed force must express itself (III.7),
        // and the two moments step apart as two independently subsisting forces (III.9–11).
        let expressed = self.repressed.express();
        let modes = expressed.material_modes().to_vec();
        let unity_name = expressed.latent_unity_name.clone();
        let repressed_pole = expressed.repress_into_self();
        let expressed_pole = ForceExpressed::new(unity_name, modes);

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 5, 10, 95, 97),
            TransitionKind::Externalization,
            Self::NAME,
            self.certainty_view.claim,
            diag.to_string(),
            "Dualization of Force: repressed unity and unfolded generic medium confront each other as two forces in the Play of Forces",
        );

        PlayOfForces::from_dualized_force(self.perceptual_truth, repressed_pole, expressed_pole)
    }
}

impl Sublate<PlayOfForces> for ForceConcept {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PlayOfForces {
        self.experience(trace)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dialectic::{MediatedUniversalThis, MethodOfExperience, PrefaceResult};

    pub(crate) fn sample_unconditioned() -> UnconditionedUniversal {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve("TruthIsTheWhole", "whole".to_string())],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("Method", method),
            universal_now: "mediated Now".to_string(),
            universal_here: "mediated Here".to_string(),
            universal_i: "universal I".to_string(),
            negated_immediacy: AnSich::new("negated immediacy".to_string()),
        };
        UnconditionedUniversal {
            sense_truth: Moment::preserve("SenseCertainty", sense),
            unified_properties: vec![
                "white".to_string(),
                "tart".to_string(),
                "cubical".to_string(),
            ],
            being_for_self_and_other_united: AnUndFuerSich::new(
                "Self-relatedness united with other-relatedness".to_string(),
            ),
        }
    }

    #[test]
    fn force_oscillates_between_repressed_and_expressed_via_determinate_negation() {
        let repressed = ForceDrivenBackIntoItself::new(
            "SaltForce",
            vec![MaterialMode::new("white"), MaterialMode::new("tart")],
        );
        let expressed: ForceExpressed = repressed.determinate_negate();
        assert_eq!(expressed.material_modes().len(), 2);
        assert!(expressed.material_modes().iter().all(|m| m.mutually_permeable));

        let repressed_again: ForceDrivenBackIntoItself = expressed.determinate_negate();
        assert_eq!(repressed_again.unity.explicit(), "SaltForce");
        assert_eq!(repressed_again.vanished_modes.get().len(), 2);
    }

    #[test]
    fn force_concept_contradiction_drives_transition_to_play_of_forces() {
        let force = ForceConcept::from_unconditioned(sample_unconditioned());
        assert!(!force.standpoint.consciousness_recognizes_self);
        match force.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.merely_thought_distinction_fails_actuality);
                assert!(c.substantial_moments_shatter_singleness);
            }
            Comparison::Corresponds => panic!("ForceConcept must contradict singleness"),
        }

        let mut trace = PhenomenologicalTrace::new();
        let play = force.experience(&mut trace);
        assert_eq!(trace.len(), 2);
        assert_eq!(play.exchange.soliciting.role(), crate::play_of_forces::FormalRole::Soliciting);
    }
}

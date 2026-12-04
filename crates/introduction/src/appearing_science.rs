//! # Appearing Science & Exposition of Emerging Knowledge (`In.6–8`, `[M60–M61]`)
//!
//! Even after rejecting representational clichés, Science cannot simply declare
//! victory by decree (`In.6`, `[M60–M61]`). In its first emergence (*Auftreten*)
//! alongside other, untrue ways of knowing, Science itself is merely *something
//! in process of appearing* (*eine Erscheinung*), not yet articulated and
//! elaborated in full truth.
//!
//! Hegel demonstrates that two dogmatic shortcuts fail completely:
//!
//! 1. **Bare Assurance** (*trockenes Versichern*): Science dismissing untrue
//!    knowing as a vulgar view appeals merely to the sheer fact of its own
//!    existence (*Sein*) — to which untrue knowing can equally appeal. *"One
//!    bare assurance is worth as much as another."*
//! 2. **Appeal to Portents / "Better Aspects"** (*Ahnung*): Pointing to
//!    glimmerings of Science inside untrue knowing still appeals to sheer
//!    existence, and worse, appeals to Science in a *defective, merely
//!    appearing* form rather than as it is *in and present to itself*
//!    (*an und für sich*).
//!
//! Therefore Science must free itself from mere apparentness by confronting
//! appearing knowing head-on: undertaking an **exposition of knowledge in the
//! very process of its emergence** (*Darstellung des erscheinenden Wissens*,
//! `In.7`, `[M61]`). Viewed from this standpoint, the exposition appears both as
//! the **odyssey of natural consciousness** (*Weg des natürlichen Bewußtseins*)
//! pressing on toward true knowledge and as the **journey of the soul** (*Weg
//! der Seele*) wandering through preordained stations (*Gestaltungen*) to attain
//! clarity of Spirit by completely experiencing what it inherently is (*an sich*,
//! `In.8`, `[M61]`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerAnderes, Moment, PhenomenologicalTrace,
    PrefaceResult, ShapeOfConsciousness, Sublate, TransitionKind,
};

use crate::epistemology_critique::EpistemologicalPresupposition;
use crate::path_of_despair::NaturalConsciousnessOnPath;

/// Citation for appearing science and the impotence of bare assurance (`In.6`, `[M60–M61]`).
pub const CITATION_APPEARING_SCIENCE: Citation = Citation::new(BookPart::Introduction, 6, 6, 60, 61);

/// Citation for the exposition of emerging knowledge and journey of the soul (`In.7–8`, `[M61]`).
pub const CITATION_EXPOSITION_PROGRAM: Citation =
    Citation::new(BookPart::Introduction, 7, 8, 61, 61);

/// A dogmatic, unsupported **bare assurance** (*trockenes Versichern*) appealing
/// solely to sheer existence (*Sein*) (`In.6`, `[M60–M61]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BareAssurance {
    pub claimant: &'static str,
    pub appeals_to_sheer_existence: bool,
    pub dismisses_other_as_irrelevant: bool,
}

impl BareAssurance {
    /// Constructs a bare assurance grounded purely in sheer existence.
    pub const fn new(claimant: &'static str) -> Self {
        Self {
            claimant,
            appeals_to_sheer_existence: true,
            dismisses_other_as_irrelevant: true,
        }
    }
}

/// Result of weighing incipient science's bare assurance against untrue
/// knowing's counter-assurance (`In.6`, `[M60–M61]`):
/// *"one bare assurance is worth as much as another"* (*ein trockenes
/// Versichern gilt aber gerade soviel als ein anderes*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssuranceComparison {
    /// Neither bare assertion has authority over the other.
    EqualWorth,
}

/// Compares two bare assurances; proves their strict dialectical deadlock (`In.6`).
pub const fn weigh_assurances(
    _science_claim: &BareAssurance,
    _untrue_claim: &BareAssurance,
) -> AssuranceComparison {
    AssuranceComparison::EqualWorth
}

/// An untrue way of knowing standing alongside incipient science (`In.6`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UntrueKnowing {
    pub standpoint: &'static str,
    pub putative_better_aspects: &'static str,
}

/// Why Science cannot vindicate itself by pointing to "better aspects" or
/// portents (*Ahnung*) in an untrue way of thinking (`In.6`, `[M60–M61]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortentAppealFailure {
    /// Still falls back on appealing to sheer existence (*Sein*).
    pub still_appeals_to_sheer_existence: bool,
    /// Appeals to a defective, merely appearing version of Science rather than
    /// Science *in and present to itself* (*an und für sich*).
    pub appeals_to_defective_appearance: bool,
}

/// Evaluates an attempt by incipient science to borrow authority from portents
/// in untrue knowing (`In.6`, `[M60–M61]`).
pub const fn evaluate_portent_appeal(_untrue: &UntrueKnowing) -> PortentAppealFailure {
    PortentAppealFailure {
        still_appeals_to_sheer_existence: true,
        appeals_to_defective_appearance: true,
    }
}

/// Initial status of Science when it merely steps onto the scene alongside
/// untrue knowing (`In.6`, `[M60–M61]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScienceFirstEmergence {
    pub articulated_in_full: bool,
    pub science_assurance: BareAssurance,
    pub rival_knowing: UntrueKnowing,
}

/// Contradiction confronting Science at its first emergence (`In.6`, `[M60–M61]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncipientScienceContradiction {
    /// Merely asserting superiority or pointing to portents leaves Science
    /// trapped at the level of mere appearance (*Erscheinung*) on equal footing
    /// with untrue knowing.
    MereAppearanceCannotSimplyAssure,
}

impl fmt::Display for IncipientScienceContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MereAppearanceCannotSimplyAssure => write!(
                f,
                "Incipient science is itself still an appearance; one bare assurance is worth as much as another, and appealing to portents appeals to a defective form (In.6 [M60-M61])"
            ),
        }
    }
}

/// Science at its initial **emergence** (*Auftreten*) alongside untrue knowing,
/// not yet freed from mere apparentness (`In.6`, `[M60–M61]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncipientScience {
    preface: Moment<PrefaceResult>,
    dissolved_barrier: Moment<EpistemologicalPresupposition>,
    emergence: ScienceFirstEmergence,
}

impl IncipientScience {
    /// Constructs incipient science emerging after representational barriers
    /// have been dissolved.
    pub fn new(
        preface: Moment<PrefaceResult>,
        dissolved_barrier: Moment<EpistemologicalPresupposition>,
    ) -> Self {
        Self {
            preface,
            dissolved_barrier,
            emergence: ScienceFirstEmergence {
                articulated_in_full: false,
                science_assurance: BareAssurance::new("Incipient Science"),
                rival_knowing: UntrueKnowing {
                    standpoint: "Natural / untrue knowing",
                    putative_better_aspects: "dim portents (Ahnung) of scientific truth",
                },
            },
        }
    }

    /// Tests whether dogmatic assurance settles Science's claim (`In.6`).
    pub fn test_bare_assurance(&self) -> AssuranceComparison {
        let rival_assurance = BareAssurance::new(self.emergence.rival_knowing.standpoint);
        weigh_assurances(&self.emergence.science_assurance, &rival_assurance)
    }

    /// Tests whether pointing to "better aspects" in untrue knowing settles
    /// Science's claim (`In.6`).
    pub fn test_portent_appeal(&self) -> PortentAppealFailure {
        evaluate_portent_appeal(&self.emergence.rival_knowing)
    }
}

impl ShapeOfConsciousness for IncipientScience {
    const NAME: &'static str = "Incipient Science Alongside Untrue Knowing";
    const CITATION: Citation = CITATION_APPEARING_SCIENCE;

    type Certainty = ScienceFirstEmergence;
    type Truth = ExpositionOfAppearingKnowledge;
    type Contradiction = IncipientScienceContradiction;
    type Next = ExpositionOfAppearingKnowledge;

    fn certainty(&self) -> &Self::Certainty {
        &self.emergence
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.emergence.articulated_in_full {
            Comparison::Contradiction(
                IncipientScienceContradiction::MereAppearanceCannotSimplyAssure,
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let assurance_verdict = self.test_bare_assurance();
        let portent_verdict = self.test_portent_appeal();
        debug_assert_eq!(assurance_verdict, AssuranceComparison::EqualWorth);
        debug_assert!(portent_verdict.appeals_to_defective_appearance);

        trace.record(
            CITATION_APPEARING_SCIENCE,
            TransitionKind::Critique,
            Self::NAME,
            "Incipient science emerges alongside untrue knowing and would dismiss it by bare assurance or cite its 'better aspects' as portents",
            "One bare assurance is worth as much as another (both appeal only to sheer existence), and citing portents appeals to a defective, merely appearing version of science",
            "Science must free itself from mere apparentness by confronting appearing knowledge head-on",
        );

        ExpositionOfAppearingKnowledge {
            preface: self.preface,
            dissolved_barrier: self.dissolved_barrier,
            object: FuerAnderes::new("Knowledge in the very process of its emergence (erscheinendes Wissen)"),
            soul_inherent_nature: AnSich::new("Clarity of Spirit attained through complete self-experience"),
            perspectives: [
                ExpositionPerspective::OdysseyOfNaturalConsciousness,
                ExpositionPerspective::JourneyOfTheSoul,
            ],
        }
    }
}

/// The two complementary ways of viewing the exposition of appearing knowledge
/// (`In.8`, `[M61]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExpositionPerspective {
    /// The **odyssey of natural consciousness** (*Weg des natürlichen
    /// Bewußtseins*) pressing on toward true knowledge.
    OdysseyOfNaturalConsciousness,
    /// The **journey of the soul** (*Weg der Seele*) wandering through a series
    /// of preordained transformations (*Gestaltungen*) to purify itself to
    /// clarity of Spirit by knowing what it inherently is (*an sich*).
    JourneyOfTheSoul,
}

/// The programmatic task established in `In.7–8` (`[M61]`):
/// **Exposition of knowledge in the very process of its emergence**
/// (*Darstellung des erscheinenden Wissens*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpositionOfAppearingKnowledge {
    pub preface: Moment<PrefaceResult>,
    pub dissolved_barrier: Moment<EpistemologicalPresupposition>,
    pub object: FuerAnderes<&'static str>,
    pub soul_inherent_nature: AnSich<&'static str>,
    pub perspectives: [ExpositionPerspective; 2],
}

impl Sublate<NaturalConsciousnessOnPath> for ExpositionOfAppearingKnowledge {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> NaturalConsciousnessOnPath {
        trace.record(
            CITATION_EXPOSITION_PROGRAM,
            TransitionKind::Sublation,
            "Exposition of Appearing Knowledge (Darstellung des erscheinenden Wissens)",
            "Because its object is emerging knowledge, this exposition does not yet look like science freely unfolding in purely scientific form",
            "It must traverse the full odyssey of natural consciousness and journey of the soul through preordained stations (Gestaltungen)",
            "Natural consciousness enters its experiential path to discover what it inherently is (an sich)",
        );

        NaturalConsciousnessOnPath::new(
            self.preface,
            Moment::preserve("DissolvedEpistemologicalBarrier", self.dissolved_barrier.into_inner()),
            self.soul_inherent_nature,
        )
    }
}

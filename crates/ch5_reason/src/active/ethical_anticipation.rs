//! **V.B Introduction**: The Self-Actualization of Rational Self-Consciousness
//! and Anticipation of the Ethical Realm (`V.186–203`, `[M234–M240]`).
//!
//! Having discovered through the infinite judgment of phrenology that things
//! exist as self-consciousness does and self-consciousness exists as a thing
//! (`V.186`), immediate objectivity is reduced to a mere surface exterior whose
//! inner essence is self-consciousness itself. Reason's object is now another
//! independent self-conscious being (`V.187`), initiating a second cycle that
//! retraces Chapter IV's movement from independence into freedom (`V.188`).
//!
//! *For us* (*für uns*), the conceptual goal already visible here is the
//! **Ethical Realm** (*Sittlichkeit*, `V.189–193`): the life of a free people
//! bursting forth from autonomous citizens *"much as starlight explodes from
//! countless self-luminous points"* (`V.190`). Yet active rational
//! individuality stands *outside* this happy ethical state (`V.194–199`) —
//! either having outgrown/lost its immediate trust or not yet having attained
//! it — and therefore sets out upon the world in pursuit of individual
//! happiness (`V.197–203`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, FuerAnderes, FuerSich, Moment,
    ObservationalOutcome, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate,
    TransitionKind,
};

use super::pleasure_and_necessity::PleasureSeeker;

/// Structural parallel between Chapter V's observational and active phases (`V.188`, `[M234]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralParallel {
    /// Observational reason repeated Consciousness (`I` Sense-Certainty, `II` Perception,
    /// `III` Understanding) within the element of the Category.
    pub observational_repeats: &'static str,
    /// Active reason retraces Chapter IV's twofold progression of Self-Consciousness
    /// from independence into freedom.
    pub active_retraces: &'static str,
    /// Terminal unity: a simplex noetic entity that is the real substance into which
    /// all preceding shapes return as moments.
    pub terminal_substance: &'static str,
}

impl StructuralParallel {
    /// Constructs the canonical Hegelian parallel announced at `V.188` `[M234]`.
    pub const fn canonical() -> Self {
        Self {
            observational_repeats: "Consciousness (Sense-Certainty, Perception, Understanding) in the element of the Category",
            active_retraces: "Twofold progression of Self-Consciousness from independence into freedom",
            terminal_substance: "Real spiritual substance unifying all self-consciousness into which earlier shapes return as moments",
        }
    }
}

/// Reciprocal labor and recognition within an ethical people (`V.191–192`, `[M235–M236]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReciprocalLabor {
    pub citizen: &'static str,
    pub natural_need: &'static str,
    /// Solitary labor for personal need unwittingly performs a societal task (`V.191`).
    pub satisfies_others_needs: bool,
    /// Personal need is satisfied only via the labors of all others (`V.191`).
    pub mediated_by_others_labor: bool,
    /// Conscious self-externalization (`FuerAnderes`) returns as positive `FuerSich` (`V.192`).
    pub self_externalization_returns_as_selfhood: AnUndFuerSich<String>,
}

/// An autonomous citizen participating in the fluid ethical substance of a free
/// people (`V.190–192`, `[M235–M236]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitizenInEthos {
    pub name: &'static str,
    pub autonomous_for_self: FuerSich<&'static str>,
}

impl CitizenInEthos {
    /// Creates an autonomous "self-luminous point" within the people's substance.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            autonomous_for_self: FuerSich::new(name),
        }
    }

    /// Performs labor for a natural need inside the universal sustaining medium
    /// (*die allgemeine Macht des ganzen Volks*, `V.191–192`).
    ///
    /// Demonstrates complete reciprocity: making a thing of oneself
    /// (*Sein-für-Anderes*) simultaneously secures positive *Fürsichsein*,
    /// realizing *"I see them as me, myself as them"* (`V.192`).
    pub fn perform_labor(&self, natural_need: &'static str) -> ReciprocalLabor {
        let externalized = FuerAnderes::new(format!(
            "{} labors for '{}' within the universal sustaining medium of the people",
            self.name, natural_need
        ));
        let reconciled = externalized.sublate_into_actuality(|med| {
            format!(
                "{med} -> sacrifices self for the whole and receives self back ('I see them as me, myself as them')"
            )
        });
        ReciprocalLabor {
            citizen: self.name,
            natural_need,
            satisfies_others_needs: true,
            mediated_by_others_labor: true,
            self_externalization_returns_as_selfhood: reconciled,
        }
    }
}

/// *Für uns* anticipation of **Ethical Substance** (*Sittlichkeit*, `V.189–193`, `[M234–M236]`):
/// the life of a free people (*Leben eines Volks*) as a fluid universal substance
/// bursting forth like starlight from countless autonomous individuals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalRealmAnticipation {
    /// Abstractly viewed, ethical substance is theoretical law; concretely, an ethos (*Sitte*, `V.189`).
    pub abstract_form: &'static str,
    pub concrete_form: &'static str,
    /// Hegel's starlight simile (`V.190` `[M235]`): fluid substance exploding into
    /// countless autonomous self-luminous points.
    pub starlight_simile: &'static str,
    /// Autonomous citizens constituting the fluid substance.
    pub self_luminous_citizens: Vec<CitizenInEthos>,
    /// Reciprocal recognition formula (`V.192` `[M236]`).
    pub mutual_recognition_formula: &'static str,
    /// Saying of the wisest men of antiquity (`V.193` `[M236]`).
    pub ancient_wisdom: &'static str,
    /// Why immediate ethical life is still constrained (`V.195` `[M236–M237]`):
    /// existing only *an sich* (matter-of-factly), it is singular and stifling for Spirit.
    pub immediate_limitation: AnSich<&'static str>,
}

impl EthicalRealmAnticipation {
    /// Constructs the anticipatory concept of the ethical realm (`V.189–195`).
    pub fn free_people() -> Self {
        Self {
            abstract_form: "Theoretical law (general essence)",
            concrete_form: "Actual ethos (Sitte) directly present as self-conscious life",
            starlight_simile: "Bursting forth from autonomous beings much as starlight explodes from countless self-luminous points",
            self_luminous_citizens: vec![
                CitizenInEthos::new("Citizen-Artisan"),
                CitizenInEthos::new("Citizen-Magistrate"),
                CitizenInEthos::new("Citizen-Philosopher"),
            ],
            mutual_recognition_formula: "I see them as me, myself as them",
            ancient_wisdom: "Wisdom and virtue consist in living in accordance with the customs and mores of one's people",
            immediate_limitation: AnSich::new(
                "Immediate ethical substance is still a single matter-of-fact entity (an sich); \
                 for Spirit to remain in sheer immediacy is utterly stifling until raised into self-conscious cognizance",
            ),
        }
    }

    /// Verifies that immediate ethical life has not yet attained its ultimate truth
    /// without self-conscious cognizance (`V.195`, `[M237]`).
    pub const fn requires_transcendence_into_cognizance(&self) -> bool {
        true
    }
}

/// The twofold standpoint from which active rational self-consciousness stands
/// *outside* immediate ethical substance (`V.194–199`, `[M236–M239]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StandpointRelativeToEthos {
    /// **Lost Ethical Vitality** (`V.195–196`, `V.198–199`): consciousness has outgrown
    /// immediate trust (*Vertrauen*), broken away into solitary reflection, and deems
    /// customs abstract while declaring "this I is the living truth."
    /// Presses toward conscious awareness of ethical substance (first emergence of morality).
    LostEthicalVitality {
        immediate_trust_lost: bool,
        customs_seen_as_unrealistic: bool,
        goal: &'static str,
    },
    /// **Not Yet Attained Ethical Substance** (`V.197–199`): emerging directly from
    /// observational reason, spirit exists first only as an inner abstraction and
    /// practical-minded individual stepping out in pursuit of **happiness** (*Glück*).
    /// Presses via natural impulses (*Triebe*) toward immediate ethical substance.
    NotYetAttainedEthos {
        emerging_from_observation: bool,
        pursuing_happiness: bool,
        goal: &'static str,
    },
}

/// Comparison of the two historical/structural perspectives (`V.198–199`, `[M238–M239]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwofoldPerspectiveComparison {
    pub before_ethos: StandpointRelativeToEthos,
    pub after_lost_ethos: StandpointRelativeToEthos,
    /// Modern era approximates the second perspective (having lost ethical vitality
    /// and revisiting these shapes in search of it, `V.199` `[M239]`).
    pub modern_era_portrayal: &'static str,
    /// Both together form only ONE aspect of morality's genesis (self-orientedness),
    /// not the aspect issuing from within ethical substance itself (`V.199`).
    pub only_self_oriented_side_of_morality: bool,
}

impl TwofoldPerspectiveComparison {
    /// Constructs Hegel's comparison of the pre-ethical and post-ethical perspectives (`V.194–199`).
    pub fn evaluate() -> Self {
        Self {
            before_ethos: StandpointRelativeToEthos::NotYetAttainedEthos {
                emerging_from_observation: true,
                pursuing_happiness: true,
                goal: "Immediate ethical substance (crudity of natural impulses refined into substance)",
            },
            after_lost_ethos: StandpointRelativeToEthos::LostEthicalVitality {
                immediate_trust_lost: true,
                customs_seen_as_unrealistic: true,
                goal: "Self-conscious awareness of ethical substance as one's own essence (first emergence of morality)",
            },
            modern_era_portrayal: "Portrayed along the lines of a consciousness that has lost ethical vitality and seeks it anew",
            only_self_oriented_side_of_morality: true,
        }
    }
}

/// The teleological arc of V.B announced at `V.200–203` `[M239–M240]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveReasonStation {
    /// V.B.a: Direct abstract existence-for-self in another consciousness (Pleasure & Necessity).
    PleasureAndNecessity,
    /// V.B.b: Universal purpose and law embodied directly within one's own heart.
    LawOfTheHeart,
    /// V.B.c: Sacrifice of singular individuality for the good (Virtue vs. Way of the World).
    VirtueAndWayOfTheWorld,
    /// V.C Horizon: Thinghood as spirit's presence-to-self; immediate self-expressive individuality.
    SelfExpressiveIndividuality,
}

/// Certainty claim of active rational individuality at the threshold of V.B (`V.200–201`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndividualSelfActualizationCertainty {
    pub thesis: &'static str,
    pub pursuit_of_happiness: &'static str,
    pub roadmap: [ActiveReasonStation; 4],
}

/// Immanent contradiction dividing active consciousness at the opening of V.B (`V.201`, `[M239]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClovenPurposeVsFoundReality {
    pub found_reality: &'static str,
    pub singular_purpose: &'static str,
    pub why_unstable: &'static str,
}

impl fmt::Display for ClovenPurposeVsFoundReality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Active consciousness is cloven between an already-found reality ({}) and a singular \
             purpose ({}): {}",
            self.found_reality, self.singular_purpose, self.why_unstable
        )
    }
}

/// Opening standpoint of **V.B: The Self-Actualization of Rational Self-Consciousness**
/// (`V.186–203`, `[M234–M240]`).
///
/// Consumes [`ObservationalOutcome`] by move, preserves it as a [`Moment`],
/// projects *für uns* the ethical substance of a free people, and launches
/// rational individuality into the world to actualize itself in another
/// self-consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfActualizationGround {
    pub observational: Moment<ObservationalOutcome>,
    pub sublated_immediacy: FuerSich<String>,
    pub parallel: StructuralParallel,
    pub ethical_anticipation: EthicalRealmAnticipation,
    pub perspective_comparison: TwofoldPerspectiveComparison,
    certainty: IndividualSelfActualizationCertainty,
}

impl SelfActualizationGround {
    /// Enters V.B directly from V.A's inversion of phrenological observation (`V.186–187`).
    pub fn from_observation(input: ObservationalOutcome) -> Self {
        let sublated_immediacy = FuerSich::new(format!(
            "Immediate objectivity reduced to mere surface exterior whose inner essence is \
             self-consciousness (sublating '{}')",
            input.infinite_judgment_spirit_is_bone
        ));
        Self {
            observational: Moment::preserve("ObservationalOutcome", input),
            sublated_immediacy,
            parallel: StructuralParallel::canonical(),
            ethical_anticipation: EthicalRealmAnticipation::free_people(),
            perspective_comparison: TwofoldPerspectiveComparison::evaluate(),
            certainty: IndividualSelfActualizationCertainty {
                thesis: "Individual spirit is what is essential and must actualize and enjoy itself as this individual in another self-consciousness",
                pursuit_of_happiness: "Unity with thinghood is already at hand, as much found as created (Glück)",
                roadmap: [
                    ActiveReasonStation::PleasureAndNecessity,
                    ActiveReasonStation::LawOfTheHeart,
                    ActiveReasonStation::VirtueAndWayOfTheWorld,
                    ActiveReasonStation::SelfExpressiveIndividuality,
                ],
            },
        }
    }
}

impl ShapeOfConsciousness for SelfActualizationGround {
    const NAME: &'static str = "V.B Intro: Self-Actualization of Rational Self-Consciousness";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 186, 203, 234, 240);

    type Certainty = IndividualSelfActualizationCertainty;
    type Truth = EthicalRealmAnticipation;
    type Contradiction = ClovenPurposeVsFoundReality;
    type Next = PleasureSeeker;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(ClovenPurposeVsFoundReality {
            found_reality: "An externally encountered world that 'exists' without yet having independent truth relative to this individual",
            singular_purpose: "Duplicating oneself as this singular individual by sublating found reality and seeing oneself in another self-consciousness",
            why_unstable: "Ethical substance (truth) is not yet actual for consciousness; pursuing direct singular existence-for-self plunges it into Pleasure and Necessity",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        trace.record(
            Citation::new(BookPart::Ch5Reason, 186, 193, 234, 236),
            TransitionKind::Recollection,
            "V.B Intro (1): Anticipation of the Ethical Realm (Sittlichkeit)",
            "Self-consciousness knows thinghood as its own surface and seeks recognition in another free self-consciousness",
            "Ethical substance as the free people (starlight of autonomous citizens) is present only in principle (an sich / für uns), not yet consciously realized by the individual",
            "Conceptual horizon of Sittlichkeit established: reciprocal labor and customs where 'I see them as me, myself as them'",
        );

        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Citation::new(BookPart::Ch5Reason, 194, 203, 236, 240),
            TransitionKind::Externalization,
            "V.B Intro (2): Pursuit of Happiness & Launch into Active Individuality",
            self.certainty.thesis,
            contradiction,
            "Standing outside immediate ethos (either not yet attained or having lost ethical trust), individual spirit launches into life to seize Pleasure (V.B.a)",
        );

        PleasureSeeker::enter_from_ground(self)
    }
}

impl Sublate<PleasureSeeker> for SelfActualizationGround {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PleasureSeeker {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.B Introduction (`V.186–203`, `[M234–M240]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.B Intro (1): Self-Actualization & Anticipation of the Ethical Realm (Free People as Starlight)",
            rust_module: "active::ethical_anticipation",
            citation: Citation::new(BookPart::Ch5Reason, 186, 193, 234, 236),
            core_concepts: &[
                "Sublated immediacy of thinghood",
                "Parallel with Chapter IV Self-Consciousness",
                "Ethical Substance (Sittlichkeit)",
                "Free people as starlight of self-luminous points",
                "Reciprocal labor and customs (I see them as me, myself as them)",
                "Ancient wisdom on living by one's people's mores",
            ],
        },
        SectionCoverage {
            heading: "V.B Intro (2): Twofold Perspective (Lost vs. Unattained Ethical Life) & Roadmap of Active Reason",
            rust_module: "active::ethical_anticipation",
            citation: Citation::new(BookPart::Ch5Reason, 194, 203, 236, 240),
            core_concepts: &[
                "Limitation of merely immediate (an sich) ethical substance",
                "Lost ethical vitality vs. not-yet-attained ethos",
                "Pursuit of Happiness (Glück)",
                "Self-oriented side of morality's genesis",
                "Division between found reality and singular purpose",
            ],
        },
    ]
}

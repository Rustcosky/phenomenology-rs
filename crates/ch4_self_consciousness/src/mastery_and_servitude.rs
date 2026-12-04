//! # IV.A. Self-Consciousness Dependent and Independent: Mastery and Servitude (`IV.¶23–46`, `[M127–M136]`)
//!
//! *"A self-conscious being exists in and for itself in and through its
//! existing thus for another self-conscious being: it exists only as a being
//! that's recognized."* (`IV.¶23 [M127]`)
//!
//! This module translates the complete dialectic of **IV.A**:
//!
//! 1. **Pure Concept of Recognition** (*Anerkennung*, `IV.¶23–29 [M127–M129]`):
//!    the ambiguous double movement (*gedoppelte Bewegung*) in which
//!    self-consciousness "gets outside itself," sublates its otherness in a
//!    double sense, restores the other and lets it go free, and realizes that
//!    **unilateral action is useless** — mirroring Chapter III's interplay of
//!    forces, now *for the extremes themselves*.
//! 2. **Unequal Extremes & Life-and-Death Struggle** (*Kampf auf Leben und Tod*,
//!    `IV.¶30–36 [M129–M132]`): proving detachment from mere life; why avoiding
//!    risk yields only legal "personhood" (`IV.¶34`); why **killing the
//!    opponent** commits an [`AbstractNegation`] that obliterates recognition
//!    (`IV.¶35`); and how discovering that *life is as essential as pure
//!    self-consciousness* splits immediate unity into **Master** (*Herr*) and
//!    **Servant** (*Knecht*, `IV.¶36`).
//! 3. **Mastery & Its Reversal** (`IV.¶37–41 [M132–M134]`): the two syllogisms
//!    mediating Master, Servant, and Thing (yielding **Enjoyment** / *Genuß*
//!    for the Master), followed by the devastating reversal: the Master's truth
//!    proves to be an *unessential, dependent consciousness*!
//! 4. **Servitude's Truth** (`IV.¶42–46 [M134–M136]`): the Servant attains
//!    genuine independent selfhood through **three indispensable moments**:
//!    - **Absolute Fear** (*Furcht* — trembling before Death, the *Absolute
//!      Master*, liquefying every fixed stability),
//!    - **Service** (*Dienst* — disciplining attachment to natural existence
//!      moment by moment), and
//!    - **Formative Labor** (*Arbeit* / *Bilden* — *"desire held in check,
//!      ephemerality arrested: work establishes form"*).
//!
//!    Crucially (`IV.¶46 [M136]`), formative labor *without* primal absolute
//!    fear yields only **Contumacy / Stubbornness** (*Eigensinn*) — *"a manner
//!    of freedom still mired in servility."*

use std::fmt;

use dialectic::{
    AbstractNegation, AnSich, BookPart, Citation, Comparison, FuerAnderes, FuerSich,
    InfinityAndSelfRelation, Moment, PhenomenologicalTrace, ShapeOfConsciousness, Sublate,
    Syllogism, TransitionKind,
};

use crate::desire_and_life::ConceptOfSpirit;

// ---------------------------------------------------------------------------
// 1. Pure Concept of Recognition (Anerkennung) — IV.¶23–29 [M127–M129]
// ---------------------------------------------------------------------------

/// One pole of the **double movement of Recognition** (*gedoppelte Bewegung*,
/// `IV.¶24–29 [M128–M129]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecognitionActor {
    pub name: String,
    /// Has "gotten outside itself" (*außer sich gekommen*), encountering itself
    /// in another self-consciousness (`IV.¶24`).
    pub outside_itself: bool,
    /// Sublates the alien otherness confronting it (`IV.¶25`).
    pub sublates_other: bool,
    /// Simultaneously sublates itself — doing to itself what it demands of the
    /// other (`IV.¶25, 27`).
    pub sublates_self: bool,
    /// Supersedes its own presence in the other and **lets the other go free**
    /// (*entläßt das Andere wieder frei*, `IV.¶26`).
    pub lets_other_go_free: bool,
}

impl RecognitionActor {
    /// Constructs an actor performing the complete reciprocal movement of
    /// pure recognition (`IV.¶26–29`).
    pub fn reciprocal(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            outside_itself: true,
            sublates_other: true,
            sublates_self: true,
            lets_other_go_free: true,
        }
    }

    /// Constructs a unilateral actor demanding recognition without doing to
    /// itself what it demands of the other (`IV.¶27, 39`).
    pub fn unilateral(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            outside_itself: true,
            sublates_other: true,
            sublates_self: false,
            lets_other_go_free: false,
        }
    }

    /// Whether this actor performs the full internal double return (`IV.¶26`).
    pub const fn completes_own_double_movement(&self) -> bool {
        self.outside_itself && self.sublates_other && self.sublates_self && self.lets_other_go_free
    }
}

/// Evaluative verdict on an attempted act of recognition (`IV.¶27–30 [M128–M130]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecognitionStatus {
    /// Unilateral action is useless: neither has power over an independent
    /// self-consciousness unless what it does to the other, the other does to
    /// itself (`IV.¶27`).
    UselessUnilateralAction,
    /// One-sided and unequal: one gets all the recognition, the other does all
    /// the recognizing (`IV.¶30, 39`).
    UnequalOneSided {
        recognized: String,
        recognizing: String,
    },
    /// Genuine reciprocal recognition: *"It is as reciprocally self-recognizing
    /// entities that they recognize themselves"* (`IV.¶29`).
    MutualRecognition,
}

/// Pure conceptual analysis of **Recognition** (*Anerkennung*, `IV.¶23–29 [M127–M129]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureRecognition;

impl PureRecognition {
    /// Demonstrates `IV.¶27 [M128–M129]`: unilateral action by one self-consciousness
    /// upon another fails because what must happen can come to pass only via both.
    pub fn evaluate(first: &RecognitionActor, second: &RecognitionActor) -> RecognitionStatus {
        let first_full = first.completes_own_double_movement();
        let second_full = second.completes_own_double_movement();

        match (first_full, second_full) {
            (true, true) => RecognitionStatus::MutualRecognition,
            (false, true) if first.sublates_other && !first.sublates_self => {
                RecognitionStatus::UnequalOneSided {
                    recognized: first.name.clone(),
                    recognizing: second.name.clone(),
                }
            }
            (true, false) if second.sublates_other && !second.sublates_self => {
                RecognitionStatus::UnequalOneSided {
                    recognized: second.name.clone(),
                    recognizing: first.name.clone(),
                }
            }
            _ => RecognitionStatus::UselessUnilateralAction,
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Life-and-Death Struggle (Kampf auf Leben und Tod) — IV.¶30–36 [M129–M132]
// ---------------------------------------------------------------------------

/// One of two immediate singular self-consciousnesses confronting each other as
/// animate life-forms prior to proving detachment from life (`IV.¶31–36 [M130–M132]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combatant {
    pub label: String,
    /// Risks its own life to show it is not bound to immediate existence (`IV.¶33–34`).
    pub stakes_life: bool,
    /// Aims at the death of the other to abolish its own alienated essence (`IV.¶33–34`).
    pub seeks_others_death: bool,
    /// Discovers in the face of death that life is essential and submits (`IV.¶36`).
    pub yields_to_preserve_life: bool,
    /// Whether this combatant survives the struggle (`IV.¶35`).
    pub alive: bool,
}

impl Combatant {
    /// A combatant who refuses to risk life (`IV.¶34`).
    pub fn risk_averse(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            stakes_life: false,
            seeks_others_death: false,
            yields_to_preserve_life: false,
            alive: true,
        }
    }

    /// A combatant who stakes life unconditionally without yielding (`IV.¶33–36`).
    pub fn uncompromising(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            stakes_life: true,
            seeks_others_death: true,
            yields_to_preserve_life: false,
            alive: true,
        }
    }

    /// A combatant who stakes life yet recoils before absolute death, discovering
    /// that life is as essential as pure self-consciousness (`IV.¶36`).
    pub fn yielding_for_life(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            stakes_life: true,
            seeks_others_death: true,
            yields_to_preserve_life: true,
            alive: true,
        }
    }
}

/// Outcome of simulating the **Life-and-Death Struggle** (`IV.¶33–36 [M130–M132]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StruggleOutcome {
    /// Neither risked life (`IV.¶34 [M131]`): may be recognized as a legal
    /// `"person"`, yet lacks the truth of independent self-consciousness.
    MerePersonhood {
        participants: (String, String),
        truth_of_independence_attained: bool,
    },
    /// **Abstract negation by death** (`IV.¶35 [M131–M132]`): killing the
    /// opponent (or mutual slaughter) destroys the recognizing consciousness,
    /// collapsing the mediating link into inert, mutually indifferent things.
    AbstractNegationByDeath {
        killed: Vec<String>,
        survivor: Option<String>,
        recognition_achieved: bool,
    },
    /// Asymmetric resolution preserving life (`IV.¶36 [M132]`): splits
    /// immediate unity into an independent **Master** (*Herr*) and a dependent
    /// **Servant** (*Knecht*).
    AsymmetricEmergence {
        master_label: String,
        servant_label: String,
        life_proved_essential: bool,
    },
}

/// Simulates the encounter between two immediate self-consciousnesses
/// (`IV.¶31–36 [M130–M132]`), contrasting risk-aversion (`MerePersonhood`),
/// lethal **murder** (`AbstractNegationByDeath`), and survival-preserving
/// subordination (`AsymmetricEmergence`).
pub fn simulate_struggle(first: Combatant, mut second: Combatant) -> StruggleOutcome {
    if !first.stakes_life && !second.stakes_life {
        return StruggleOutcome::MerePersonhood {
            participants: (first.label, second.label),
            truth_of_independence_attained: false,
        };
    }

    // If neither yields (or lethal blows strike home), death commits Abstract Negation (IV.¶35).
    if (!first.yields_to_preserve_life && !second.yields_to_preserve_life)
        || !first.alive
        || !second.alive
    {
        let mut killed = Vec::new();
        let survivor;

        if first.stakes_life && second.stakes_life && !first.yields_to_preserve_life && !second.yields_to_preserve_life {
            // In a fight to actual death without surrender, at least one (or both) is annihilated.
            second.alive = false;
            let dead_label = second.label.clone();
            AbstractNegation::annihilate(second);
            killed.push(dead_label);
            survivor = Some(first.label);
        } else if !first.alive {
            let dead = first.label.clone();
            AbstractNegation::annihilate(first);
            killed.push(dead);
            survivor = if second.alive {
                Some(second.label)
            } else {
                let dead2 = second.label.clone();
                AbstractNegation::annihilate(second);
                killed.push(dead2);
                None
            };
        } else {
            let dead = second.label.clone();
            AbstractNegation::annihilate(second);
            killed.push(dead);
            survivor = Some(first.label);
        }

        return StruggleOutcome::AbstractNegationByDeath {
            killed,
            survivor,
            recognition_achieved: false,
        };
    }

    // Asymmetric survival: one holds fast to pure being-for-self (Master),
    // the other holds onto life as essential (Servant) (IV.¶36).
    if second.yields_to_preserve_life && !first.yields_to_preserve_life {
        StruggleOutcome::AsymmetricEmergence {
            master_label: first.label,
            servant_label: second.label,
            life_proved_essential: true,
        }
    } else if first.yields_to_preserve_life && !second.yields_to_preserve_life {
        StruggleOutcome::AsymmetricEmergence {
            master_label: second.label,
            servant_label: first.label,
            life_proved_essential: true,
        }
    } else {
        // Both shrink back from death without establishing dominance.
        StruggleOutcome::MerePersonhood {
            participants: (first.label, second.label),
            truth_of_independence_attained: false,
        }
    }
}

/// Contradiction uncovered in the **Life-and-Death Struggle** (`IV.¶35–36 [M131–M132]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StruggleContradiction {
    /// Natural death is an *abstract negation* that destroys the very
    /// recognizing consciousness required for self-certainty; self-consciousness
    /// learns that life is as essential as pure self-consciousness.
    DeathDestroysRecognition,
}

impl fmt::Display for StruggleContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StruggleContradiction::DeathDestroysRecognition => write!(
                f,
                "Killing the opponent achieves only abstract negation: natural death annihilates recognition and leaves inert, indifferent extremes; life proves as essential as pure self-consciousness"
            ),
        }
    }
}

/// Shape representing the **Life-and-Death Struggle** (`IV.¶30–36 [M129–M132]`)
/// emerging directly from [`ConceptOfSpirit`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifeAndDeathStruggle {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub spirit_concept: Moment<ConceptOfSpirit>,
    pub first: Combatant,
    pub second: Combatant,
}

impl LifeAndDeathStruggle {
    /// Enters IV.A from [`ConceptOfSpirit`]: pure recognition initially appears
    /// as two immediate singular individuals confronting each other in life
    /// (`IV.¶30–33`).
    pub fn from_spirit_concept(spirit: ConceptOfSpirit) -> Self {
        // Preserve the Chapter III handoff while keeping the full ConceptOfSpirit as a Moment.
        let understanding_truth = spirit.understanding_truth.clone();
        Self {
            understanding_truth,
            spirit_concept: Moment::preserve("ConceptOfSpirit", spirit),
            first: Combatant::uncompromising("Self-Consciousness I (staked all)"),
            second: Combatant::yielding_for_life("Self-Consciousness II (held to life)"),
        }
    }
}

impl Sublate<LifeAndDeathStruggle> for ConceptOfSpirit {
    fn sublate(self, _trace: &mut PhenomenologicalTrace) -> LifeAndDeathStruggle {
        LifeAndDeathStruggle::from_spirit_concept(self)
    }
}

impl ShapeOfConsciousness for LifeAndDeathStruggle {
    const NAME: &'static str = "Life-and-Death Struggle (Kampf auf Leben und Tod)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 30, 36, 129, 132);

    type Certainty = (&'static str, &'static str);
    type Truth = &'static str;
    type Contradiction = StruggleContradiction;
    type Next = MasterAndServant;

    fn certainty(&self) -> &Self::Certainty {
        &(
            "Demonstrate pure existence-for-self by staking own life",
            "Seek the death of the other to abolish alienated essence",
        )
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(StruggleContradiction::DeathDestroysRecognition)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // First log the pure concept of Recognition (IV.¶23–29) and futility of unilateralism.
        let unilateral_verdict = PureRecognition::evaluate(
            &RecognitionActor::unilateral("A"),
            &RecognitionActor::unilateral("B"),
        );
        let mutual_verdict = PureRecognition::evaluate(
            &RecognitionActor::reciprocal("A"),
            &RecognitionActor::reciprocal("B"),
        );
        trace.record(
            Citation::new(BookPart::Ch4SelfConsciousness, 23, 29, 127, 129),
            TransitionKind::Recollection,
            "Pure Concept of Recognition (Anerkennung)",
            "Self-consciousness exists in and for itself only as recognized",
            format!(
                "Unilateral action fails ({unilateral_verdict:?}); genuine reciprocity ({mutual_verdict:?}) requires double movement mirroring the interplay of forces"
            ),
            "Pure recognition initially manifests as unequal extremes: the recognized and the recognizing",
        );

        // Demonstrate the abstract negation of lethal combat (IV.¶35), then resolve asymmetrically (IV.¶36).
        let lethal_demo = simulate_struggle(
            Combatant::uncompromising("Lethal-I"),
            Combatant::uncompromising("Lethal-II"),
        );
        let outcome = simulate_struggle(self.first, self.second);

        let (master_name, servant_name) = match outcome {
            StruggleOutcome::AsymmetricEmergence {
                master_label,
                servant_label,
                ..
            } => (master_label, servant_label),
            _ => (
                "Master (Herr)".to_string(),
                "Servant (Knecht)".to_string(),
            ),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            "Each seeks to prove pure freedom by risking life and aiming at the other's death",
            format!(
                "Lethal struggle yields {lethal_demo:?} — abstract negation destroying recognition rather than conscious sublation"
            ),
            format!(
                "Life proves as essential as pure self-consciousness: immediate unity splits into Master ({master_name}) and Servant ({servant_name})"
            ),
        );

        MasterAndServant {
            understanding_truth: self.understanding_truth,
            spirit_concept: self.spirit_concept,
            master: Master {
                name: master_name,
                recognized_by: servant_name.clone(),
                enjoys_prepared_thing: true,
                does_to_self_what_he_does_to_other: false,
            },
            servant: Servant {
                name: servant_name,
                fear: FearExperience::AbsoluteFearOfDeath,
                service: ServiceDiscipline::DutifulService,
                labor: FormativeLabor::FormedWork {
                    artifact: "Cultivated, shaped independent world".to_string(),
                    inhibited_desire: true,
                    arrested_ephemerality: true,
                },
            },
            independent_thing: IndependentThing {
                description: "Thinghood (Dingheit): independent being bound to life".to_string(),
                worked_upon: true,
                annihilated_by_servant: false,
            },
        }
    }
}

impl Sublate<MasterAndServant> for LifeAndDeathStruggle {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> MasterAndServant {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// 3. Mastery (Herrschaft) & Servitude (Knechtschaft) — IV.¶37–46 [M132–M136]
// ---------------------------------------------------------------------------

/// Thinghood (*Dingheit*, `IV.¶37–38 [M132–M133]`): the independent material
/// world that holds sway over the Servant and is shaped rather than annihilated
/// by the Servant's labor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndependentThing {
    pub description: String,
    pub worked_upon: bool,
    pub annihilated_by_servant: bool,
}

/// The **Master** (*Herr*, `IV.¶36–41 [M132–M134]`): independent consciousness
/// for whom pure existence-for-self is essential, relating to things via the
/// Servant for **Enjoyment** (*Genuß*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Master {
    pub name: String,
    pub recognized_by: String,
    /// Achieves what immediate desire failed to achieve: purely negative
    /// enjoyment of the thing prepared by the Servant (`IV.¶38`).
    pub enjoys_prepared_thing: bool,
    /// Missing moment of genuine recognition: the Master does NOT do to himself
    /// what he does to the Servant (`IV.¶39`).
    pub does_to_self_what_he_does_to_other: bool,
}

/// The dialectical **Reversal of Mastery** (`IV.¶39–41 [M133–M134]`):
/// the Master's objectified "truth" proves to be an unessential, dependent
/// consciousness!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasteryReversal {
    pub recognition_is_one_sided: bool,
    pub truth_of_master_is_dependent_servant: bool,
    pub enjoys_fleetingly_without_objective_duration: bool,
}

impl Master {
    /// Tests the Master's certainty of independent existence-for-self against
    /// the object in which he finds his truth (`IV.¶39–41 [M133–M134]`).
    pub const fn examine_mastery_reversal(&self) -> MasteryReversal {
        MasteryReversal {
            recognition_is_one_sided: !self.does_to_self_what_he_does_to_other,
            truth_of_master_is_dependent_servant: !self.does_to_self_what_he_does_to_other,
            enjoys_fleetingly_without_objective_duration: self.enjoys_prepared_thing,
        }
    }
}

/// The first essential moment of Servitude: **Fear** (*Furcht*, `IV.¶42, 46 [M134–M136]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FearExperience {
    /// No existential fear undergone.
    None,
    /// Merely a measure of anxiety about this or that particular — leaves
    /// negativity external to consciousness (`IV.¶42, 46`).
    PartialAnxiety,
    /// **Primal Absolute Fear** (*Furcht des Todes, des absoluten Herrn*):
    /// trembled to its very core, setting every steady fiber atremble and
    /// liquefying everything fixed into pure existence-for-self (`IV.¶42, 46`).
    AbsoluteFearOfDeath,
}

/// The second essential moment of Servitude: **Service** (*Dienst*, `IV.¶42, 46 [M134–M136]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceDiscipline {
    /// No discipline of obedient service.
    None,
    /// Sublates attachment to natural existence moment by moment in concrete
    /// dutiful service (`IV.¶42, 46`).
    DutifulService,
}

/// The third essential moment of Servitude: **Formative Labor** (*Arbeit* / *Bilden*,
/// `IV.¶43–46 [M135–M136]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormativeLabor {
    /// Has not yet externalized itself into enduring objective form.
    None,
    /// *"Work is desire held in check, ephemerality arrested: work establishes
    /// form"* (*gehemmte Begierde, aufgehaltenes Verschwinden, oder sie bildet*,
    /// `IV.¶43`).
    FormedWork {
        artifact: String,
        inhibited_desire: bool,
        arrested_ephemerality: bool,
    },
}

/// Result of evaluating the **Servant's** dialectical maturation across the
/// three moments of `IV.¶42–46 [M134–M136]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServitudeOutcome {
    /// Neither absolute fear nor formative labor present: still immersed in
    /// unreflective natural dependence.
    UnformedServility,
    /// Absolute fear without the discipline of dutiful service (`IV.¶46`):
    /// clings to formulaic activities without broadening into noetic reality.
    FormulaicFear,
    /// Absolute fear + service without formative labor (`IV.¶46`):
    /// fear remains inward and mute; consciousness does not become present to itself.
    InwardMuteFear,
    /// **Contumacy / Stubbornness** (*Eigensinn*, `IV.¶46 [M136]`):
    /// formative labor *without* primal absolute fear (or with mere partial
    /// anxiety) leaves consciousness with a vacant sense of self — *"a manner
    /// of freedom still mired in servility"*, skill confined to "this or that"
    /// without mastering universal form!
    Contumacy { reason: &'static str },
    /// **True Independent Selfhood** (`IV.¶44–46 [M135–M136]`):
    /// Absolute Fear internalizes pure existence-for-self, Service disciplines
    /// natural attachment, and Formative Labor externalizes that negativity
    /// into enduring form, destroying the alien power before which it trembled
    /// and attaining a *sense of its own self* (*eigener Sinn*).
    TrueIndependentSelfhood { formed_artifact: String },
}

/// The **Servant** (*Knecht*, `IV.¶36, 41–46 [M132, M134–M136]`):
/// dependent consciousness whose truth — through Absolute Fear, Service, and
/// Formative Labor — reverses into genuine independent selfhood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Servant {
    pub name: String,
    pub fear: FearExperience,
    pub service: ServiceDiscipline,
    pub labor: FormativeLabor,
}

impl Servant {
    /// Evaluates the Servant's maturation according to Hegel's strict necessity
    /// matrix in `IV.¶42–46 [M134–M136]`.
    pub fn evaluate_selfhood(&self) -> ServitudeOutcome {
        match (&self.fear, &self.service, &self.labor) {
            (
                FearExperience::AbsoluteFearOfDeath,
                ServiceDiscipline::DutifulService,
                FormativeLabor::FormedWork {
                    artifact,
                    inhibited_desire: true,
                    arrested_ephemerality: true,
                },
            ) => ServitudeOutcome::TrueIndependentSelfhood {
                formed_artifact: artifact.clone(),
            },
            (
                FearExperience::None | FearExperience::PartialAnxiety,
                _,
                FormativeLabor::FormedWork { .. },
            ) => ServitudeOutcome::Contumacy {
                reason: "Formative activity without primal absolute fear yields only contumacy/stubbornness (Eigensinn): a manner of freedom still mired in servility, skilled only in 'this or that'",
            },
            (FearExperience::AbsoluteFearOfDeath, ServiceDiscipline::None, _) => {
                ServitudeOutcome::FormulaicFear
            }
            (
                FearExperience::AbsoluteFearOfDeath,
                ServiceDiscipline::DutifulService,
                FormativeLabor::None,
            ) => ServitudeOutcome::InwardMuteFear,
            _ => ServitudeOutcome::UnformedServility,
        }
    }
}

/// Immanent contradiction / dialectical reversal of **Mastery and Servitude**
/// (`IV.¶39–46 [M133–M136]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasteryServitudeReversal {
    pub mastery_reversal: MasteryReversal,
    pub servitude_outcome: ServitudeOutcome,
}

impl fmt::Display for MasteryServitudeReversal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Dialectical reversal of Mastery & Servitude: Master's truth is an unessential dependent consciousness (one_sided={}), while Servant's maturation yields {:?}",
            self.mastery_reversal.recognition_is_one_sided, self.servitude_outcome
        )
    }
}

/// The complete **Mastery and Servitude** relation (`IV.¶36–46 [M132–M136]`),
/// containing both syllogisms of Mastery (`IV.¶37–38`), the Master's reversal
/// (`IV.¶39–41`), and the Servant's threefold liberation (`IV.¶42–46`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasterAndServant {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub spirit_concept: Moment<ConceptOfSpirit>,
    pub master: Master,
    pub servant: Servant,
    pub independent_thing: IndependentThing,
}

impl MasterAndServant {
    /// **First Syllogism of Mastery** (`IV.¶38 [M132–M133]`):
    /// `Master -> IndependentThing -> Servant`:
    /// Master holds sway over independent being (proved in struggle), which
    /// forms the chain binding the Servant; hence Master holds sway over Servant.
    pub fn syllogism_master_holds_servant_via_thing(&self) -> String {
        let syllogism = Syllogism::new(
            self.master.name.as_str(),
            self.independent_thing.description.as_str(),
            self.servant.name.as_str(),
        );
        syllogism.mediate(|master, thing, servant| {
            format!(
                "{master} is sovereign over ({thing}), which holds sway over {servant}; thus {master} dominates {servant}"
            )
        })
    }

    /// **Second Syllogism of Mastery** (`IV.¶38 [M133]`):
    /// `Master -> Servant (Work) -> IndependentThing (Enjoyment)`:
    /// Servant works upon the thing without annihilating its independence,
    /// interposing labor so the Master enjoys the thing purely negatively.
    pub fn syllogism_master_enjoys_thing_via_servant(&self) -> String {
        let syllogism = Syllogism::new(
            self.master.name.as_str(),
            self.servant.name.as_str(),
            self.independent_thing.description.as_str(),
        );
        syllogism.mediate(|master, servant, thing| {
            format!(
                "{master} interposes {servant} to work upon ({thing}), reserving pure negative Enjoyment (Genuss) for himself"
            )
        })
    }
}

impl ShapeOfConsciousness for MasterAndServant {
    const NAME: &'static str = "Mastery and Servitude (Herrschaft und Knechtschaft)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 37, 46, 132, 136);

    type Certainty = (&'static str, &'static str);
    type Truth = &'static str;
    type Contradiction = MasteryServitudeReversal;
    type Next = FormativeSelfhood;

    fn certainty(&self) -> &Self::Certainty {
        &(
            "Master: purely independent existence-for-self enjoying things via Servant",
            "Servant: dependent consciousness bound to thinghood and the Master's will",
        )
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(MasteryServitudeReversal {
            mastery_reversal: self.master.examine_mastery_reversal(),
            servitude_outcome: self.servant.evaluate_selfhood(),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let syl1 = self.syllogism_master_holds_servant_via_thing();
        let syl2 = self.syllogism_master_enjoys_thing_via_servant();
        let reversal = self.master.examine_mastery_reversal();
        let outcome = self.servant.evaluate_selfhood();

        // Log IV.¶37–41: Mastery's syllogisms and dialectical reversal.
        trace.record(
            Citation::new(BookPart::Ch4SelfConsciousness, 37, 41, 132, 134),
            TransitionKind::Reversal,
            "Mastery (Herrschaft)",
            format!("Two syllogisms of mastery: [{syl1}] and [{syl2}]"),
            format!(
                "One-sided recognition (one_sided={}): Master's objectified truth is an unessential, dependent consciousness, reversing what Mastery meant to be"
                , reversal.recognition_is_one_sided
            ),
            "The truth of independent consciousness proves to be the servile consciousness",
        );

        let formed_artifact = match &outcome {
            ServitudeOutcome::TrueIndependentSelfhood { formed_artifact } => {
                formed_artifact.clone()
            }
            _ => "Unfinished work".to_string(),
        };

        // Log IV.¶42–46: Servitude's three moments (Absolute Fear, Service, Formative Labor)
        // and contrast with Contumacy / Stubbornness (Eigensinn).
        trace.record(
            Citation::new(BookPart::Ch4SelfConsciousness, 42, 46, 134, 136),
            TransitionKind::Sublation,
            "Servitude (Knechtschaft)",
            "Dependent consciousness viewing existence-for-self as external in the Master",
            format!(
                "Through Absolute Fear of Death (liquefying all fixed being), Dutiful Service, and Formative Labor (desire held in check, arresting ephemerality), Servant overturns alienation -> {outcome:?} (contrasted with Contumacy/Eigensinn when absolute fear is absent)"
            ),
            "Servant rediscovers its own mind externalized in enduring objective form — preparing the unity of form and being-for-self in Thinking",
        );

        FormativeSelfhood {
            understanding_truth: self.understanding_truth,
            spirit_concept: self.spirit_concept,
            master_as_external_for_self: Moment::preserve(
                "MasterExistenceForSelf",
                FuerAnderes::new(self.master.name),
            ),
            formed_object_is_self: FuerSich::new(formed_artifact),
            in_itself_equals_form: AnSich::new(
                "Thinghood shaped in work is in substance none other than consciousness itself",
            ),
            absolute_fear_endured: self.servant.fear == FearExperience::AbsoluteFearOfDeath,
            service_disciplined: self.servant.service == ServiceDiscipline::DutifulService,
            formative_labor_completed: matches!(
                outcome,
                ServitudeOutcome::TrueIndependentSelfhood { .. }
            ),
        }
    }
}

impl Sublate<FormativeSelfhood> for MasterAndServant {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> FormativeSelfhood {
        self.experience(trace)
    }
}

/// Culminating result of **IV.A** (`IV.¶45–47 [M135–M137]`):
/// the servile consciousness has internalized existence-for-self in absolute
/// fear, disciplined itself in service, and externalized its own mind into the
/// enduring form of shaped objects — holding apart only the two moments
/// (formed thinghood vs. conscious being-for-self) whose implicit identity
/// births **Thinking** (*Denken*) in **IV.B**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormativeSelfhood {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub spirit_concept: Moment<ConceptOfSpirit>,
    pub master_as_external_for_self: Moment<FuerAnderes<String>>,
    pub formed_object_is_self: FuerSich<String>,
    pub in_itself_equals_form: AnSich<&'static str>,
    pub absolute_fear_endured: bool,
    pub service_disciplined: bool,
    pub formative_labor_completed: bool,
}

impl FormativeSelfhood {
    /// Confirms all three indispensable moments of `IV.¶42–46` were realized.
    pub const fn all_three_moments_realized(&self) -> bool {
        self.absolute_fear_endured && self.service_disciplined && self.formative_labor_completed
    }
}

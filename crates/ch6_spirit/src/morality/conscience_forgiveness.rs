//! **VI.C.c Conscience; The Beautiful Soul; Evil and Its Forgiveness**
//! (*Das Gewissen, die schöne Seele, das Böse und seine Verzeihung*,
//! `VI.328–396`, `[M415–M443]`).
//!
//! Culmination of **Chapter VI: Spirit**. Fleeing the hypocritical dissemblance
//! (*Verstellung*) of the Moral World-View, Spirit returns into immediate
//! concrete self-certainty as **Conscience** (*das Gewissen*), traversing four
//! move-enforced dialectical shapes before breaking open into **Chapter VII:
//! Religion**:
//!
//! 1. [`ConcreteConscience`] (`VI.328–369`, `[M415–M430]`): Third form of
//!    Spirit's self (after the Ethical Legal Person and the Self of Total
//!    Freedom), elevating *die Sache selbst* from predicate to **Subject**
//!    (`VI.344`). Conscience acts directly out of conviction despite the
//!    impossibility of exhaustively weighing infinitely ramifying circumstances
//!    (`VI.345–346`), exercises the *"majesty of absolute autarchy: the power
//!    to bind and to loose"* (`VI.357`), and relies on **Speech** (*Sprache*,
//!    `VI.364–369`) — stating *"I am acting from conviction of my duty"* — as
//!    the communal medium of recognition.
//! 2. [`BeautifulSoul`] (`VI.370–375`, `[M430–M433]`): Moral genius conducting
//!    inner divine service and communal mutual admiration (`VI.370–371`),
//!    withdrawing into pure `I = I` intuition and recoiling in dread from the
//!    defilement of concrete action until it pines away, *"dissipating like a
//!    wisp of smoke in the air"* (*verglimmt als ein gestaltloser Dunst, der
//!    sich in Luft auflöst*, `VI.375`).
//! 3. [`ActingVsJudgingCollision`] (`VI.376–387`, `[M433–M438]`): Concrete
//!    **Acting Consciousness** (*handelndes Bewußtsein*) inserts particular
//!    motives into empty duty and is condemned as **Evil** and **Hypocritical**;
//!    yet passive **Judging Consciousness** (*urteilendes Bewußtsein*) unmasks
//!    every deed as a **moral valet** (*Kammerdiener* — *"No man is a hero to
//!    his valet—not because the former isn't a hero but because the latter is a
//!    valet"*, `VI.386`), proving itself equally ignoble and hypocritical by
//!    substituting lofty words for deeds (`VI.382–387`).
//! 4. [`ConfessionAndHardHeart`] -> [`dialectic::ReconciledSpirit`]
//!    (`VI.388–396`, `[M438–M443]`): Recognizing their equality, the actor
//!    confesses ***"This I am"*** (*Ich bin's*, `VI.389`); the judge first
//!    clings to a **Hard Heart** (*hartes Herz*), turning the tables and
//!    approaching moralistic derangement (`VI.389–391`); finally the hard
//!    heart breaks (*"When spirit's wounds heal, they leave no lasting scars"*,
//!    `VI.392`), culminating in mutual **Forgiveness** and the **Reconciliatory
//!    "Yes!"** (*das versöhnende Ja*): *"This is the deity resplendent amidst
//!    those who know themselves as pure knowing"* (`VI.396 [M443]`).

use std::fmt;

use dialectic::{
    AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, FuerSich,
    LegalStatusOutcome, Moment, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage,
    ShapeOfConsciousness, SpeculativeProposition, Sublate, TransitionKind,
};

use super::misrepresentation::MoralDissemblance;

/// Speculative inversion of law and self in Conscience (`VI.340 [M419–M420]`).
pub const LAW_FOR_SAKE_OF_SELF_MAXIM: &str =
    "It is the law that exists for the sake of the self, not the self that exists for the sake \
     of the law.";

/// Sovereign formula of conscience's autarchy (`VI.357 [M426]`).
pub const ABSOLUTE_AUTARCHY_FORMULA: &str =
    "Empowered by self-certainty, it has all the majesty of absolute autarchy: the power to bind \
     and to loose.";

/// Spoken assurance validating conscientious action in universal recognition (`VI.366–369`).
pub const SPOKEN_CONVICTION_ASSURANCE: &str =
    "I am acting from conviction of my duty — my knowing and willing self.";

/// Dissolution image of the melancholy Beautiful Soul (`VI.375 [M433]`).
pub const BEAUTIFUL_SOUL_DISSOLUTION_IMAGE: &str =
    "In moments as transparently pure as these this melancholy beautiful soul languishes away, \
     dissipating like a wisp of smoke in the air.";

/// Hegel's celebrated psychological valet aphorism (`VI.386 [M437–M438]`).
pub const VALET_APHORISM: &str =
    "No man is a hero to his valet—not because the former isn't a hero but because the latter is \
     a valet";

/// Confession of Acting Consciousness upon intuiting its equality with the Judge (`VI.389 [M438]`).
pub const CONFESSION_UTTERANCE: &str = "This I am";

/// Healing power of reconciled Spirit (`VI.392 [M440]`).
pub const WOUNDS_WITHOUT_SCARS: &str =
    "When spirit's wounds heal, they leave no lasting scars";

/// Climax of Chapter VI: the Reconciliatory "Yes!" and the Appearing God (`VI.396 [M443]`).
pub const RECONCILIATORY_YES_DEITY: &str =
    "The reconciliatory Yes! within which both I's abandon their confrontational way of life is \
     the presence of an I that has expanded into a duality, an I that, amidst its complete \
     externalization and vis-à-vis its complete opposite, retains its identity and \
     self-certainty. This is the deity resplendent amidst those who know themselves as pure \
     knowing.";

// ============================================================================
// Stage 1: Concrete Conscience & Language as Medium of Recognition (VI.328–369)
// ============================================================================

/// The three forms of **Self** (*Selbst*) emerging across Spirit's three worlds
/// (`VI.330–331 [M416–M417]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpiritSelfForm {
    /// **VI.A Ethical World -> Legal Status**: the `'person'` (*Person*) — a
    /// substantively vacuous point at rest within abstract legal recognition (`VI.330`).
    EthicalLegalPerson,
    /// **VI.B Culture -> Total Freedom**: the self of universal will — recognized
    /// as willed and known by all, yet yielding no positive content or world (`VI.330`).
    TotalFreedomSelf,
    /// **VI.C Morality -> Conscience**: self-certain Spirit whose immediate certainty
    /// supplies substantive content for empty duty as an existent presence (`VI.330–331`).
    ConscienceSelf,
}

/// Structural diagnosis of each of Spirit's three forms of self (`VI.330–331`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritSelfDiagnosis {
    /// Which form of self is diagnosed.
    pub form: SpiritSelfForm,
    /// Whether this self supplies positive substantive content from within itself.
    pub provides_substantive_content: bool,
    /// Whether this self attains direct existent presence as concrete moral reality.
    pub directly_existent_presence: bool,
    /// Summary grounded in `VI.330–331`.
    pub characterization: &'static str,
}

impl SpiritSelfForm {
    /// Diagnoses the structural powers and limits of each of Spirit's three selves (`VI.330–331`).
    pub const fn diagnose(self) -> SpiritSelfDiagnosis {
        match self {
            SpiritSelfForm::EthicalLegalPerson => SpiritSelfDiagnosis {
                form: self,
                provides_substantive_content: false,
                directly_existent_presence: false,
                characterization: "Substantively vacuous personhood: a point at rest within \
                                   abstract legal status (VI.330).",
            },
            SpiritSelfForm::TotalFreedomSelf => SpiritSelfDiagnosis {
                form: self,
                provides_substantive_content: false,
                directly_existent_presence: false,
                characterization: "Universal general will recognized by all, yet lacking \
                                   independent objective form and yielding no positive world (VI.330).",
            },
            SpiritSelfForm::ConscienceSelf => SpiritSelfDiagnosis {
                form: self,
                provides_substantive_content: true,
                directly_existent_presence: true,
                characterization: "Third form of self: concrete moral Spirit supplying content \
                                   for empty duty directly through self-certainty (VI.330–331).",
            },
        }
    }
}

/// Recollection of **the Abiding Concern** (*die Sache selbst*, Ch. `V.C.a`)
/// elevated in Conscience from a mere predicate to a **Subject** mastering all
/// three moments of Spirit (`VI.344 [M421]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbidingConcernSubject {
    /// In `V.C.a`, *die Sache selbst* was merely a predicate of straightforward
    /// consciousness; in Conscience it is for the first time a **Subject** (`VI.344`).
    pub elevated_from_predicate_to_subject: bool,
    /// Ethical realm's moment: basic substantiality / substantive status (`VI.344`).
    pub ethical_substantiality: &'static str,
    /// Cultural realm's moment: outward existential presence (`VI.344`).
    pub cultural_outward_presence: &'static str,
    /// Moral realm's moment: self-knowing nature of thought (`VI.344`).
    pub moral_thought_essence: &'static str,
}

impl AbidingConcernSubject {
    /// Unifies the three moments of Spirit inside the Subject of Conscience (`VI.344`).
    pub const fn unify_moments() -> Self {
        Self {
            elevated_from_predicate_to_subject: true,
            ethical_substantiality: "Basic substantiality (Substanz) of the ethical realm",
            cultural_outward_presence: "Outward existential presence (Dasein) of the cultural realm",
            moral_thought_essence: "Self-knowing nature of thought (Wesen des Denkens) of the moral realm",
        }
    }
}

/// Endlessly ramifying concrete circumstances confronting conscientious action
/// (`VI.345–346 [M421–M422]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RamifyingCircumstances {
    /// Extending backward through all kinds of causal conditions (`VI.346`).
    pub backward_causal_conditions: &'static str,
    /// Extending sideways into all sorts of circumambient complications (`VI.346`).
    pub sideways_complications: &'static str,
    /// Extending forward into all manner of consequences (`VI.346`).
    pub forward_consequences: &'static str,
}

/// Verdict on attempting to weigh every concrete circumstance exhaustively
/// before acting (`VI.345–346 [M421–M422]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExhaustiveWeighingVerdict {
    /// Comprehensive weighing of endlessly ramifying circumstances is impossible (`VI.346`).
    pub exhaustive_weighing_possible: bool,
    /// Pretending to weigh all circumstances exhaustively is *idle pretense* (`VI.346`).
    pub pretending_exhaustiveness_is_idle: bool,
    /// Conscience knows its grasp is incomplete yet deems it *sufficiently complete*
    /// precisely because it is *what it knows* (`VI.346`).
    pub incomplete_knowledge_deemed_sufficiently_complete: bool,
}

impl RamifyingCircumstances {
    /// Evaluates whether conscientious action can exhaustively compare all
    /// backward, sideways, and forward circumstances (`VI.345–346`).
    pub const fn attempt_exhaustive_weighing(&self) -> ExhaustiveWeighingVerdict {
        ExhaustiveWeighingVerdict {
            exhaustive_weighing_possible: false,
            pretending_exhaustiveness_is_idle: true,
            incomplete_knowledge_deemed_sufficiently_complete: true,
        }
    }
}

/// Hegel's three concrete paradigms proving that vacuous pure duty + individual
/// conviction can consecrate *any* capricious content (`VI.352–353 [M424–M425]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConscientiousReinterpretationCase {
    /// Financial self-enrichment — called *imposture* by others (`VI.352`).
    FinancialSelfAdvancement,
    /// Overbearing force against others — called *outrageous and unjust* (`VI.352`).
    ViolentSelfAssertion,
    /// Flight from danger — called *dastardly* by others, contrasted against
    /// *mettlesome* courage (`VI.352–353`).
    CowardlySelfPreservation,
}

/// Result of stamping a concrete act with individualistic conscientious
/// conviction (`VI.351–353 [M423–M425]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConscientiousVerdict {
    /// The concrete action reinterpreted.
    pub case: ConscientiousReinterpretationCase,
    /// How external observers characterize the deed (`VI.352`).
    pub external_label_by_others: &'static str,
    /// The dutiful rationale embosomed within the actor's conviction (`VI.352`).
    pub actors_conscientious_duty_claim: &'static str,
    /// Whether the actor possesses genuine subjective conviction (`VI.353`).
    pub enjoys_full_subjective_conviction: bool,
}

impl ConscientiousReinterpretationCase {
    /// Applies conscientious conviction to any of Hegel's three cases (`VI.352–353`).
    pub const fn interpret_by_conscience(self) -> ConscientiousVerdict {
        match self {
            ConscientiousReinterpretationCase::FinancialSelfAdvancement => ConscientiousVerdict {
                case: self,
                external_label_by_others: "Imposture / fraud",
                actors_conscientious_duty_claim: "Duty to take care of oneself and one's family \
                                                  and secure opportunities to be useful to those in need",
                enjoys_full_subjective_conviction: true,
            },
            ConscientiousReinterpretationCase::ViolentSelfAssertion => ConscientiousVerdict {
                case: self,
                external_label_by_others: "Outrageous and unjust",
                actors_conscientious_duty_claim: "Duty to assert one's independence vis-à-vis others",
                enjoys_full_subjective_conviction: true,
            },
            ConscientiousReinterpretationCase::CowardlySelfPreservation => ConscientiousVerdict {
                case: self,
                external_label_by_others: "Dastardly (cowardice)",
                actors_conscientious_duty_claim: "Duty to preserve one's own life and thereby the \
                                                  possibility of being useful to one's fellows \
                                                  (whereas mettlesome courage violates both)",
                enjoys_full_subjective_conviction: true,
            },
        }
    }
}

/// Audit of the attempt to constrain conscience's arbitrariness by preferring
/// the **common good** over the **individual good** (`VI.354–356 [M424–M425]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommonGoodVsIndividualDutyAudit {
    /// The common good already exists independently in right and law — external to
    /// individual conviction (`VI.355`).
    pub common_good_already_external_in_law: bool,
    /// Opposed to individual interest, the common good is itself specific/one-sided,
    /// so conscience claims plenary authority to add, subtract, ignore, or comply (`VI.355`).
    pub conscience_claims_plenary_authority_over_law: bool,
    /// Caring for oneself simultaneously serves the common good because individual
    /// reality lives in association with others (`VI.356`).
    pub individual_good_intertwined_with_common_good: bool,
    /// Calculating utility for the common good falls into arbitrariness; conscience
    /// cuts short all calculation and decides on its own (`VI.356`).
    pub cuts_short_utilitarian_calculation: bool,
}

impl CommonGoodVsIndividualDutyAudit {
    /// Audits the common-good constraint against autarchic conscience (`VI.354–356`).
    pub const fn audit() -> Self {
        Self {
            common_good_already_external_in_law: true,
            conscience_claims_plenary_authority_over_law: true,
            individual_good_intertwined_with_common_good: true,
            cuts_short_utilitarian_calculation: true,
        }
    }
}

/// Evolution of **Speech** (*Sprache*) across Spirit's four moments (`VI.364–365 [M428–M429]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpiritSpeechEpoch {
    /// **VI.A Ethical Spirit**: authoritative command, simple law, and grieving /
    /// tears shed over necessity (`VI.365`).
    EthicalWorld,
    /// **VI.B World of Culture**: distorted, distorting, conflicted language of
    /// disruption (*Rameau's Nephew*, `VI.365`).
    WorldOfCulture,
    /// **VI.C.a–b Moral World-View**: **mute** (*stumm*), closed up within inner
    /// being where self and existence are only externally linked (`VI.365`).
    MoralWorldView,
    /// **VI.C.c Conscience**: **Spoken Conviction** (*Aussprache*) — pure `I = I`
    /// directly present to others, understood as it understands itself (`VI.364–366`).
    Conscience,
}

/// Profile of speech in a given epoch of Spirit (`VI.364–365`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritSpeechProfile {
    /// Historical-conceptual epoch of Spirit.
    pub epoch: SpiritSpeechEpoch,
    /// Whether Spirit possesses explicit vocal self-presence in this shape.
    pub is_articulate: bool,
    /// Characteristic voice / idiom (`VI.364–365`).
    pub voice: &'static str,
}

impl SpiritSpeechEpoch {
    /// Returns the speech profile of each spiritual epoch (`VI.364–365`).
    pub const fn profile(self) -> SpiritSpeechProfile {
        match self {
            SpiritSpeechEpoch::EthicalWorld => SpiritSpeechProfile {
                epoch: self,
                is_articulate: true,
                voice: "Authoritative law, simple command, and grieving tantamount to tears shed \
                        over necessity (VI.365).",
            },
            SpiritSpeechEpoch::WorldOfCulture => SpiritSpeechProfile {
                epoch: self,
                is_articulate: true,
                voice: "Distorted, distorting, conflicted language of disruption (VI.365).",
            },
            SpiritSpeechEpoch::MoralWorldView => SpiritSpeechProfile {
                epoch: self,
                is_articulate: false,
                voice: "Mute (stumm): closed up within inner being with no existent self-presence (VI.365).",
            },
            SpiritSpeechEpoch::Conscience => SpiritSpeechProfile {
                epoch: self,
                is_articulate: true,
                voice: "Speech of conviction (Aussprache): pure I = I merging directly with other \
                        selves as universally recognized self-consciousness (VI.364–366).",
            },
        }
    }
}

/// Dismissal of external skepticism questioning the sincerity of conscience's
/// spoken assurance (`VI.368–369 [M429–M430]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SincerityScrupleDismissal {
    /// Asking *"is inner intention at variance with professed duty?"* is meaningless
    /// when addressed to conscience (`VI.368`).
    pub scruple_meaningless_against_conscience: bool,
    /// Voicing assurance sublates the self's specialness and acknowledges universal
    /// parity of all selves (`VI.369`).
    pub voicing_assurance_sublates_specialness: bool,
    /// Universality resides not in the indifferent content, but in the *form* of
    /// speech (`VI.369`).
    pub universality_lies_in_form_of_speech: bool,
}

/// **Language as the Medium of Recognition** (*Sprache*, `VI.364–369 [M428–M430]`):
/// publicly voicing *"I am acting from conviction of my duty"* validates action
/// in the element of universal self-consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenConviction {
    /// Public utterance (*Ausspruch* / *Versicherung*, `VI.366–369`).
    pub utterance: &'static str,
    /// Specific content of the deed is per se indifferent (`VI.369`).
    pub specific_content_indifferent: bool,
    /// Self-consciousness directly present to others as `I = I` (`VI.364`).
    pub pure_i_present_to_others: FuerAnderes<&'static str>,
    /// Dismissal of sincerity scruples (`VI.368–369`).
    pub scruple_dismissal: SincerityScrupleDismissal,
}

impl SpokenConviction {
    /// Issues conscience's public assurance of conviction (`VI.366–369`).
    pub const fn declare() -> Self {
        Self {
            utterance: SPOKEN_CONVICTION_ASSURANCE,
            specific_content_indifferent: true,
            pure_i_present_to_others: FuerAnderes::new(
                "Self separating itself from itself in speech as pure I = I understood by all",
            ),
            scruple_dismissal: SincerityScrupleDismissal {
                scruple_meaningless_against_conscience: true,
                voicing_assurance_sublates_specialness: true,
                universality_lies_in_form_of_speech: true,
            },
        }
    }
}

/// Disparity opening between a definite external deed and universal recognition
/// (`VI.358–363 [M426–M428]`): because both actor and public are free of any
/// fixed obligation, others must deem the unvoiced deed *evil* to preserve
/// their own freedom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeedRecognitionGap {
    /// A definite deed lasts in external existence and differs from universal
    /// self-consciousness (`VI.359`).
    pub definite_deed_lasts_externally: bool,
    /// Actor is always one step removed, shifting out of any fixed stance (`VI.360`).
    pub actor_shifts_away_from_fixed_deed: bool,
    /// Others not only cannot tell whether the deed is good or evil — they must
    /// deem it *evil* to sustain their own selves (`VI.361`).
    pub others_must_deem_unvoiced_deed_evil: bool,
    /// Absent spoken cognizance, the act appears as mere gratification of appetite (`VI.362`).
    pub unvoiced_act_reduces_to_appetite: bool,
}

/// Explicit certainty of [`ConcreteConscience`] (`VI.332–369`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConscienceCertainty {
    /// Immediate self-certainty is directly duty and truth (`VI.332, 338`).
    pub self_certainty_is_direct_duty: bool,
    /// Sovereign autarchy over every specific duty (`VI.357`).
    pub autarchy_formula: &'static str,
    /// Public spoken conviction secures universal recognition (`VI.366–369`).
    pub spoken_conviction_validates_action: bool,
}

/// Immanent contradiction of [`ConcreteConscience`] (`VI.359–369`): its pure
/// autarchy renders every concrete content indifferent and dissolves external
/// objectivity into pure verbal self-assurance (`I = I`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConscienceArbitrarinessContradiction {
    /// Any capricious content (fraud, injustice, cowardice) can be stamped as duty (`VI.350–353`).
    pub capricious_content_passes_as_duty: bool,
    /// Others cannot recognize the bare deed and must suspect it as evil (`VI.359–361`).
    pub bare_deed_fails_recognition: bool,
    /// Retreating from the stain of specific deeds into pure spoken conviction
    /// empties consciousness into self-contemplating purity (`VI.369–370`).
    pub collapses_into_pure_verbal_self_contemplation: bool,
}

impl fmt::Display for ConscienceArbitrarinessContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Conscience Contradiction (VI.345–369 [M421–M430]): absolute autarchy renders every \
             specific content arbitrary while bare deeds fail recognition, driving conscience out \
             of external actuality into pure verbal self-assurance and inner divine service."
        )
    }
}

/// **VI.C.c Stage 1 — Concrete Conscience** (*Das Gewissen*, `VI.328–369`,
/// `[M415–M430]`): Spirit's third form of self, knowing duty immediately in the
/// concrete situation and validating it through **Speech**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcreteConscience {
    /// Preserved Moral Dissemblance (`VI.304–327`).
    pub dissemblance: Moment<MoralDissemblance>,
    /// Speculative inversion: law exists for the sake of the self (`VI.340`).
    pub law_for_self: SpeculativeProposition<&'static str, &'static str>,
    /// *Die Sache selbst* elevated from predicate to Subject (`VI.344`).
    pub abiding_concern: AbidingConcernSubject,
    /// Infinitely ramifying concrete circumstances (`VI.345–346`).
    pub circumstances: RamifyingCircumstances,
    /// Failure of the common-good constraint (`VI.354–356`).
    pub common_good_audit: CommonGoodVsIndividualDutyAudit,
    /// Gap between external deed and universal recognition (`VI.358–363`).
    pub deed_gap: DeedRecognitionGap,
    /// Spoken conviction as medium of recognition (`VI.364–369`).
    pub spoken_conviction: SpokenConviction,
    /// Explicit certainty claimed by Conscience.
    certainty: ConscienceCertainty,
}

impl ConcreteConscience {
    /// Awakens from the collapse of [`MoralDissemblance`] (`VI.328–369`) by move.
    pub fn awaken_from_dissemblance(dissemblance: MoralDissemblance) -> Self {
        Self {
            dissemblance: Moment::preserve("MoralDissemblance", dissemblance),
            law_for_self: SpeculativeProposition::new(
                "Law and Duty",
                "The Self-Certain I",
                LAW_FOR_SAKE_OF_SELF_MAXIM,
            ),
            abiding_concern: AbidingConcernSubject::unify_moments(),
            circumstances: RamifyingCircumstances {
                backward_causal_conditions: "Endlessly ramifying prior causal conditions",
                sideways_complications: "Circumambient social and moral complications",
                forward_consequences: "Unforeseeable chains of future consequences",
            },
            common_good_audit: CommonGoodVsIndividualDutyAudit::audit(),
            deed_gap: DeedRecognitionGap {
                definite_deed_lasts_externally: true,
                actor_shifts_away_from_fixed_deed: true,
                others_must_deem_unvoiced_deed_evil: true,
                unvoiced_act_reduces_to_appetite: true,
            },
            spoken_conviction: SpokenConviction::declare(),
            certainty: ConscienceCertainty {
                self_certainty_is_direct_duty: true,
                autarchy_formula: ABSOLUTE_AUTARCHY_FORMULA,
                spoken_conviction_validates_action: true,
            },
        }
    }
}

impl DeterminateNegation for ConcreteConscience {
    type Negated = BeautifulSoul;

    fn determinate_negate(self) -> Self::Negated {
        BeautifulSoul::withdraw_from_actuality(self)
    }
}

impl Sublate<BeautifulSoul> for ConcreteConscience {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> BeautifulSoul {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for ConcreteConscience {
    const NAME: &'static str = "VI.C.c Concrete Conscience & Speech (Das Gewissen)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 328, 369, 415, 430);

    type Certainty = ConscienceCertainty;
    type Truth = SpokenConviction;
    type Contradiction = ConscienceArbitrarinessContradiction;
    type Next = BeautifulSoul;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let weighing = self.circumstances.attempt_exhaustive_weighing();
        if !weighing.exhaustive_weighing_possible
            && self.deed_gap.others_must_deem_unvoiced_deed_evil
            && self.spoken_conviction.specific_content_indifferent
        {
            Comparison::Contradiction(ConscienceArbitrarinessContradiction {
                capricious_content_passes_as_duty: true,
                bare_deed_fails_recognition: true,
                collapses_into_pure_verbal_self_contemplation: true,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 328, 344, 415, 421),
            TransitionKind::Sublation,
            "VI.C.c Conscience as Third Form of Self and Subject of die Sache selbst",
            "Duty exists for the sake of the self; conscience acts directly out of self-certainty \
             without casuistic duty-testing, uniting ethical substance, culture, and moral thought.",
            "Duty declines to a moment of being-for-other, yet concrete reality remains an \
             infinitely ramifying web outside simple conviction.",
            "Conscience assumes sovereign power to choose content out of its own natural \
             individuality.",
        );

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 345, 357, 421, 426),
            TransitionKind::Inversion,
            "VI.C.c Incomplete Circumstances, Capricious Content & Absolute Autarchy",
            "Conscience decides directly without idle exhaustive weighing, exercising the majesty \
             of absolute autarchy — the power to bind and to loose.",
            "Because pure duty accommodates any content, fraud, injustice, and cowardice alike \
             enjoy full conscientious conviction; the common good cannot restrain autarchy.",
            "Specific content becomes utterly indifferent, leaving recognition dependent on form \
             rather than bare deeds.",
        );

        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("Unexpected correspondence"),
        };

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 358, 369, 426, 430),
            TransitionKind::Reversal,
            Self::NAME,
            "Speech (Sprache) makes pure I = I directly present to others: stating 'I am acting \
             from conviction of my duty' validates action in universal self-consciousness.",
            contradiction,
            "Elevated into sovereign moral genius contemplating its own pure speech, conscience \
             withdraws from concrete action into the etherealized Beautiful Soul (die schöne Seele).",
        );

        self.determinate_negate()
    }
}

// ============================================================================
// Stage 2: Moral Genius & The Beautiful Soul (VI.370–375)
// ============================================================================

/// Solitary and communal **Divine Service** of **Moral Genius**
/// (*moralische Genialität*, `VI.370–372 [M430–M431]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralGeniusAndDivineService {
    /// Knows the inner voice of its direct knowledge to be divine (`VI.370`).
    pub inner_voice_held_divine: bool,
    /// Action reduces to internal divine service contemplating its own divinity (`VI.370`).
    pub internal_divine_service: bool,
    /// Communal bond consists solely in mutual assurances of conscientiousness,
    /// delight in mutually reflected purity, and basking in excellence (`VI.371`).
    pub mutual_admiration_community: bool,
    /// Overcoming disparity between hidden inner God and manifest self anticipates
    /// **Religion** — the community's speech about its spirit (`VI.372`).
    pub anticipates_religion: bool,
}

/// Error returned whenever the Beautiful Soul tries to engage concrete action
/// (`VI.375 [M432–M433]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DreadOfDefilement {
    /// Lacks the strength to externalize itself (*Kraft der Entäußerung*) and make
    /// itself into a thing (`VI.375`).
    pub lacks_strength_to_externalize: bool,
    /// Cannot bear the burden of being (*das Sein zu ertragen*, `VI.375`).
    pub cannot_bear_burden_of_being: bool,
    /// Flees contact with the real to preserve the purity of its heart (`VI.375`).
    pub flees_real_to_preserve_purity_of_heart: bool,
    /// Narcissistic effeteness and pining away (`VI.375`).
    pub narcissistic_effeteness: &'static str,
}

/// Explicit certainty of [`BeautifulSoul`] (`VI.370–375`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeautifulSoulCertainty {
    /// Holds its transparent pure `I = I` to be divine splendor (`VI.370, 373`).
    pub pure_heart_is_divine_splendor: bool,
    /// Abstains from action to avoid defilement by reality (`VI.375`).
    pub preserves_purity_by_abstaining_from_action: bool,
}

/// Immanent contradiction of [`BeautifulSoul`] (`VI.373–375 [M431–M433]`):
/// refined to supreme purity, consciousness becomes its most impoverished form,
/// mirroring Unhappy Consciousness and fading away like smoke into thin air.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeautifulSoulVoidContradiction {
    /// Most impoverished form of consciousness, undermining consciousness itself (`VI.373`).
    pub self_consciousness_undermines_consciousness: bool,
    /// Parallels **Unhappy Consciousness** (Ch. `IV.B`), though now conceptually aware (`VI.374`).
    pub echoes_unhappy_consciousness_conceptually: bool,
    /// Fabricated world is merely fading sounds whose echo returns solely to itself (`VI.374`).
    pub hollow_echo_returning_to_self: bool,
    /// Exact dissolution image (`VI.375`).
    pub dissolution_image: &'static str,
}

impl fmt::Display for BeautifulSoulVoidContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Beautiful Soul Collapse (VI.373–375 [M431–M433]): lacking the strength to externalize \
             itself and bear the burden of being, it produces only a hollow echo and pines away — {}",
            self.dissolution_image
        )
    }
}

/// **VI.C.c Stage 2 — The Beautiful Soul** (*Die schöne Seele*, `VI.370–375`,
/// `[M430–M433]` — Novalis / Jacobi / Goethe's *Wilhelm Meister*): recoiling
/// from the stain of concrete action to preserve the purity of its heart, until
/// it dissipates like a formless mist into thin air.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeautifulSoul {
    /// Preserved Concrete Conscience (`VI.328–369`).
    pub conscience: Moment<ConcreteConscience>,
    /// Moral genius, solitary and communal divine service, and anticipation of Religion (`VI.370–372`).
    pub moral_genius: MoralGeniusAndDivineService,
    /// Pure `I = I` intuition dissolving all externality (`VI.373–374`).
    pub pure_i_intuition: FuerSich<&'static str>,
    /// Dread of concrete action (`VI.375`).
    pub dread: DreadOfDefilement,
    /// Explicit certainty of the Beautiful Soul.
    certainty: BeautifulSoulCertainty,
}

impl BeautifulSoul {
    /// Withdraws from [`ConcreteConscience`] into pure inner self-contemplation (`VI.370–375`).
    pub fn withdraw_from_actuality(conscience: ConcreteConscience) -> Self {
        Self {
            conscience: Moment::preserve("ConcreteConscience", conscience),
            moral_genius: MoralGeniusAndDivineService {
                inner_voice_held_divine: true,
                internal_divine_service: true,
                mutual_admiration_community: true,
                anticipates_religion: true,
            },
            pure_i_intuition: FuerSich::new(
                "Transparent I = I in which all life and substance dissolve into airy abstractions",
            ),
            dread: DreadOfDefilement {
                lacks_strength_to_externalize: true,
                cannot_bear_burden_of_being: true,
                flees_real_to_preserve_purity_of_heart: true,
                narcissistic_effeteness: BEAUTIFUL_SOUL_DISSOLUTION_IMAGE,
            },
            certainty: BeautifulSoulCertainty {
                pure_heart_is_divine_splendor: true,
                preserves_purity_by_abstaining_from_action: true,
            },
        }
    }

    /// Attempts to engage concrete action (`VI.375 [M432–M433]`): invariably fails
    /// because the Beautiful Soul recoils in dread from defiling its inner splendor!
    pub fn attempt_concrete_action(&self, _proposed_deed: &str) -> Result<(), DreadOfDefilement> {
        Err(self.dread.clone())
    }
}

impl DeterminateNegation for BeautifulSoul {
    type Negated = ActingVsJudgingCollision;

    fn determinate_negate(self) -> Self::Negated {
        ActingVsJudgingCollision::erupt_from_beautiful_soul(self)
    }
}

impl Sublate<ActingVsJudgingCollision> for BeautifulSoul {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ActingVsJudgingCollision {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for BeautifulSoul {
    const NAME: &'static str = "VI.C.c The Beautiful Soul (Die schöne Seele)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 370, 375, 430, 433);

    type Certainty = BeautifulSoulCertainty;
    type Truth = DreadOfDefilement;
    type Contradiction = BeautifulSoulVoidContradiction;
    type Next = ActingVsJudgingCollision;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.dread.lacks_strength_to_externalize && self.dread.flees_real_to_preserve_purity_of_heart {
            Comparison::Contradiction(BeautifulSoulVoidContradiction {
                self_consciousness_undermines_consciousness: true,
                echoes_unhappy_consciousness_conceptually: true,
                hollow_echo_returning_to_self: true,
                dissolution_image: BEAUTIFUL_SOUL_DISSOLUTION_IMAGE,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("Unexpected correspondence"),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Externalization,
            Self::NAME,
            "Moral genius conducts solitary and communal divine service of mutually reflected \
             purity, preserving its pure heart from the stain of action.",
            contradiction,
            "Conscience regarded in its actual reality splits into the concrete collision of \
             Acting Consciousness (Evil/Hypocrisy) vs. Judging Consciousness (Moral Valet).",
        );

        self.determinate_negate()
    }
}

// ============================================================================
// Stage 3: Acting Consciousness vs. Judging Consciousness (VI.376–387)
// ============================================================================

/// Refutation of the commonplace excuse (La Rochefoucauld) that hypocrisy pays
/// tribute to virtue by assuming its mask (`VI.379 [M434–M435]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HypocrisyMaskRefutation {
    /// Does assuming duty's guise prove hidden respect for virtue? No (`VI.379`).
    pub mask_honors_virtue: bool,
    /// Using duty and virtue as an external tool demonstrates *contempt* for them
    /// and exposes their lack of substance (`VI.379`).
    pub demonstrates_contempt_for_duty: bool,
}

/// Self-refutation of evil's defiant appeal to *"my own inner law"* (`VI.380 [M435]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvilSelfAdmission {
    /// Claiming *"I act according to my own private law against the common weal"*
    /// directly admits to doing others wrong (`VI.380`).
    pub admits_doing_others_wrong: bool,
    /// Directly confesses being evil without needing external unmasking (`VI.380`).
    pub directly_admits_being_evil: bool,
}

/// **Acting Consciousness** (*handelndes Bewußtsein*, `VI.376–380 [M433–M435]`):
/// acts concretely by supplying content from natural individuality, placing
/// self-certainty above universal duty and thereby incurring condemnation as
/// **Evil** (*böse*) and **Hypocritical** (*heuchlerisch*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActingConsciousness {
    /// Concrete deed drawing purposive content from natural individuality (`VI.377`).
    pub concrete_deed: &'static str,
    /// Places particular self-certainty above universal duty (`VI.378`).
    pub prioritizes_particular_self_over_universal: bool,
    /// Condemned as **Evil** by universal duty-bound consciousness (`VI.378`).
    pub judged_evil: bool,
    /// Condemned as **Hypocritical** for declaring its act conscientious (`VI.378`).
    pub judged_hypocritical: bool,
}

impl ActingConsciousness {
    /// Refutes the excuse that hypocrisy honors duty by wearing its guise (`VI.379`).
    pub const fn test_mask_of_virtue_excuse() -> HypocrisyMaskRefutation {
        HypocrisyMaskRefutation {
            mask_honors_virtue: false,
            demonstrates_contempt_for_duty: true,
        }
    }

    /// Evaluates defiant insistence on *"my own private law and conscience"*
    /// against the common weal (`VI.380`): directly confesses evil!
    pub const fn assert_private_inner_law() -> EvilSelfAdmission {
        EvilSelfAdmission {
            admits_doing_others_wrong: true,
            directly_admits_being_evil: true,
        }
    }
}

/// Backfire of dogged moralistic condemnation (`VI.381 [M435–M436]`): inveighing
/// against evil pits the judge's law as a *particular law*, conceding equal
/// right to the other!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoggedJudgmentBackfire {
    /// Reduces universal duty to one *particular law* contending against another (`VI.381`).
    pub reduces_universal_law_to_particular_law: bool,
    /// Accomplishes the exact opposite of its intent by conceding equal right to
    /// the evil consciousness (`VI.381`).
    pub concedes_equal_right_to_evil: bool,
}

/// Concrete facets of noble human action that **Judging Consciousness** reduces
/// to hidden selfish motives (`VI.385 [M437]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConcreteDeedAspect {
    /// Action elicits public praise and fame (`VI.385`).
    ElicitsPublicPraise,
    /// Action fulfills and elevates the agent's social station (`VI.385`).
    FulfillsAndElevatesStation,
    /// Action yields joy, self-esteem, and satisfaction in life (`VI.385`).
    YieldsJoyAndSelfEsteem,
}

/// Psychological reduction performed by the **Moral Valet** (*Kammerdiener*,
/// `VI.385–386 [M437–M438]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValetReduction {
    /// Concrete aspect of the hero's deed.
    pub deed_aspect: ConcreteDeedAspect,
    /// Hidden selfish inner motive imputed by the judge (`VI.385`).
    pub imputed_selfish_motive: &'static str,
    /// Hegel's aphorism exposing the valet's own smallness (`VI.386`).
    pub aphorism: &'static str,
    /// No actual deed can escape valet-criticism because particularity is integral
    /// to every concrete action (`VI.386`).
    pub no_actual_deed_can_elude_valet: bool,
}

/// Verdict proving **Judging Consciousness** is **just as ignoble and
/// hypocritical** as the acting consciousness it condemns (`VI.382–383, 387`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgeHypocrisyVerdict {
    /// Preserves purity solely because *it doesn't do anything* (`VI.382`).
    pub stays_pure_only_by_inaction: bool,
    /// Wants lofty sentiments and words not backed by deeds to count as an actual deed (`VI.382, 387`).
    pub substitutes_words_for_deeds: bool,
    /// Dissecting actions to belabor their inner inconsistency is *ignoble* (*niederträchtig*, `VI.387`).
    pub is_ignoble: bool,
    /// Passing off feckless, vain judgmentalism as superior sagacity is *hypocritical* (`VI.387`).
    pub is_hypocritical: bool,
    /// Reality is at variance with speech in *both* actor and judge, placing them on a par (`VI.383, 388`).
    pub puts_judge_on_a_par_with_actor: bool,
}

/// **Judging Consciousness** (*urteilendes Bewußtsein*, `VI.378, 381–387`,
/// `[M434–M438]`): abstains from concrete action, preserves spotless purity in
/// universal thought, and plays **moral valet** (*Kammerdiener*) to every agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgingConsciousness {
    /// Abstains from action's conflict, making its sole act passing judgment (`VI.382`).
    pub abstains_from_action: bool,
    /// Celebrated valet aphorism (`VI.386`).
    pub valet_aphorism: &'static str,
    /// Exposure of the judge's own ignobility and hypocrisy (`VI.382–383, 387`).
    pub hypocrisy_verdict: JudgeHypocrisyVerdict,
}

impl JudgingConsciousness {
    /// Evaluates dogged condemnation (`VI.381`): backfires by reducing universal
    /// law to a contending particular law.
    pub const fn inveigh_doggedly_against_evil() -> DoggedJudgmentBackfire {
        DoggedJudgmentBackfire {
            reduces_universal_law_to_particular_law: true,
            concedes_equal_right_to_evil: true,
        }
    }

    /// Plays **moral valet** (*Kammerdiener*, `VI.385–386`) to any concrete deed,
    /// stripping away its universal aspect and reflecting it into a selfish inner motive.
    pub const fn play_moral_valet(deed_aspect: ConcreteDeedAspect) -> ValetReduction {
        let imputed_selfish_motive = match deed_aspect {
            ConcreteDeedAspect::ElicitsPublicPraise => "glory-seeking (Ruhmsucht)",
            ConcreteDeedAspect::FulfillsAndElevatesStation => "ambition (Ehrgeiz)",
            ConcreteDeedAspect::YieldsJoyAndSelfEsteem => {
                "striving for personal happiness, inner moral vanity, and delight in one's own \
                 excellence"
            }
        };

        ValetReduction {
            deed_aspect,
            imputed_selfish_motive,
            aphorism: VALET_APHORISM,
            no_actual_deed_can_elude_valet: true,
        }
    }
}

/// Explicit certainty claimed by the polarized collision (`VI.378–387`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionCertainty {
    /// Actor claims concrete conscientious action is true duty (`VI.378`).
    pub actor_claims_concrete_conscience: bool,
    /// Judge claims pure universal condemnation is superior righteousness (`VI.378, 387`).
    pub judge_claims_superior_purity: bool,
}

/// Immanent contradiction of [`ActingVsJudgingCollision`] (`VI.380–387`):
/// both sides prove equally hypocritical — reality contradicts speech in the
/// actor via selfish particularity, and in the judge via sheer inaction!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutualHypocrisyContradiction {
    /// Actor's private-law defiance confesses evil (`VI.380`).
    pub actor_defiance_admits_evil: bool,
    /// Judge's valet-criticism is ignoble and substitutes words for deeds (`VI.382–387`).
    pub judge_equally_ignoble_and_hypocritical: bool,
    /// Both extremes discover their structural parity (`VI.383, 388`).
    pub parity_of_actor_and_judge_exposed: bool,
}

impl fmt::Display for MutualHypocrisyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Acting vs. Judging Collision (VI.376–387 [M433–M438]): actor's private-law defiance \
             admits evil, while the judging moral valet ('{}') proves equally ignoble and \
             hypocritical by substituting lofty words for deeds — establishing their parity.",
            VALET_APHORISM
        )
    }
}

/// **VI.C.c Stage 3 — Collision of Acting Consciousness vs. Judging
/// Consciousness** (*handelndes* vs. *urteilendes Bewußtsein*, `VI.376–387`,
/// `[M433–M438]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActingVsJudgingCollision {
    /// Preserved Beautiful Soul (`VI.370–375`).
    pub beautiful_soul: Moment<BeautifulSoul>,
    /// Concrete Acting Consciousness judged Evil and Hypocritical (`VI.376–380`).
    pub actor: ActingConsciousness,
    /// Passive Judging Consciousness playing Moral Valet (`VI.381–387`).
    pub judge: JudgingConsciousness,
    /// Explicit certainty of the polarized pair.
    certainty: CollisionCertainty,
}

impl ActingVsJudgingCollision {
    /// Erupts from [`BeautifulSoul`] when conscience is considered in its actual
    /// engagement with action (`VI.376–387`).
    pub fn erupt_from_beautiful_soul(beautiful_soul: BeautifulSoul) -> Self {
        Self {
            beautiful_soul: Moment::preserve("BeautifulSoul", beautiful_soul),
            actor: ActingConsciousness {
                concrete_deed: "Concrete conscientious action imbued with individual motive",
                prioritizes_particular_self_over_universal: true,
                judged_evil: true,
                judged_hypocritical: true,
            },
            judge: JudgingConsciousness {
                abstains_from_action: true,
                valet_aphorism: VALET_APHORISM,
                hypocrisy_verdict: JudgeHypocrisyVerdict {
                    stays_pure_only_by_inaction: true,
                    substitutes_words_for_deeds: true,
                    is_ignoble: true,
                    is_hypocritical: true,
                    puts_judge_on_a_par_with_actor: true,
                },
            },
            certainty: CollisionCertainty {
                actor_claims_concrete_conscience: true,
                judge_claims_superior_purity: true,
            },
        }
    }
}

impl DeterminateNegation for ActingVsJudgingCollision {
    type Negated = ConfessionAndHardHeart;

    fn determinate_negate(self) -> Self::Negated {
        ConfessionAndHardHeart::confess_equality(self)
    }
}

impl Sublate<ConfessionAndHardHeart> for ActingVsJudgingCollision {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ConfessionAndHardHeart {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for ActingVsJudgingCollision {
    const NAME: &'static str = "VI.C.c Acting Consciousness vs. Judging Consciousness (Moral Valet)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 376, 387, 433, 438);

    type Certainty = CollisionCertainty;
    type Truth = JudgeHypocrisyVerdict;
    type Contradiction = MutualHypocrisyContradiction;
    type Next = ConfessionAndHardHeart;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let evil_admission = ActingConsciousness::assert_private_inner_law();
        if evil_admission.directly_admits_being_evil
            && self.judge.hypocrisy_verdict.is_hypocritical
            && self.judge.hypocrisy_verdict.puts_judge_on_a_par_with_actor
        {
            Comparison::Contradiction(MutualHypocrisyContradiction {
                actor_defiance_admits_evil: true,
                judge_equally_ignoble_and_hypocritical: true,
                parity_of_actor_and_judge_exposed: true,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("Unexpected correspondence"),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            "Judging consciousness condemns concrete action as evil and hypocritical while \
             preserving its own universal purity.",
            contradiction,
            "Intuiting that the judge has placed himself on a par with him, the acting \
             consciousness openly confesses 'This I am', inaugurating the trial of the Hard Heart \
             and Forgiveness.",
        );

        self.determinate_negate()
    }
}

// ============================================================================
// Stage 4: Confession, The Hard Heart, Forgiveness & Reconciliatory "Yes!" (VI.388–396)
// ============================================================================

/// Open **Confession** (*Bekenntnis*) of Acting Consciousness upon intuiting its
/// equality with the Judge (`VI.388–389 [M438–M439]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confession {
    /// Exact words of confession (`"This I am"` / *Ich bin's*, `VI.389`).
    pub utterance: &'static str,
    /// Moved by intuiting equality — NOT by humiliation or self-abasement (`VI.388`).
    pub is_humiliation_or_self_abasement: bool,
    /// Intuits equality with the judge and anticipates reciprocal confession (`VI.388`).
    pub anticipates_reciprocal_confession: bool,
    /// Renounces insular particularity and affirms continuity with the other (`VI.390`).
    pub renounces_insular_particularity: bool,
}

/// Pathology of the unreconciled Beautiful Soul if its **Hard Heart** refuses to
/// break (`VI.391 [M439–M440]`): degenerates into **moralistic derangement**
/// (*Verrücktheit*) and wastes away into a spiritless unity of sheer being.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralisticDerangement {
    /// Caught between its pure self and the need to externalize into reality (`VI.391`).
    pub trapped_in_unreconciled_immediacy: bool,
    /// Degenerates into and wastes away in moralistic derangement / madness (`VI.391`).
    pub degenerates_into_derangement: bool,
    /// Achieves only a *spiritless unity of sheer being*, not spiritual recognition (`VI.391`).
    pub achieves_only_spiritless_unity_of_sheer_being: bool,
}

/// **The Hard Heart** (*das harte Herz*, `VI.389–391 [M438–M440]`): the Judge
/// rebuffs the actor's confession with stiff-necked silence, turning the tables
/// and enacting the highest rebellion of Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardHeartRebuff {
    /// Refuses reciprocal confession and disavows continuity (`VI.389`).
    pub rebuffs_communion_with_silence: bool,
    /// Tables are turned: now the confessor is rejected and the *judge* is in the wrong (`VI.389`).
    pub tables_turned_judge_in_wrong: bool,
    /// Peak indignation: pure thought/knowledge itself (not a thing like wealth!)
    /// refuses communion (`VI.390`).
    pub pure_thought_itself_refuses_communion: bool,
    /// Fails to recognize Spirit's absolute mastery to repudiate and undo any deed (`VI.390`).
    pub denies_spirit_mastery_over_deed: bool,
    /// Contradicts himself by trusting his own spoken judgment while rejecting the
    /// other's spoken repudiation (`VI.390`).
    pub contradicts_own_reliance_on_speech: bool,
    /// In renouncing Spirit, the Hard Heart is *forsaken by Spirit* (`VI.390`).
    pub forsaken_by_spirit: bool,
}

impl HardHeartRebuff {
    /// Simulates what happens if the hard-hearted Beautiful Soul persists unbroken
    /// (`VI.391 [M439–M440]`): moralistic derangement and spiritless unity of sheer being!
    pub const fn simulate_unbroken_persistence(&self) -> MoralisticDerangement {
        MoralisticDerangement {
            trapped_in_unreconciled_immediacy: true,
            degenerates_into_derangement: true,
            achieves_only_spiritless_unity_of_sheer_being: true,
        }
    }
}

/// **Breaking of the Hard Heart & Mutual Forgiveness** (*Brechen des harten
/// Herzens und Verzeihung*, `VI.392–393 [M440–M441]`): *"When spirit's wounds
/// heal, they leave no lasting scars."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakingOfHardHeartAndForgiveness {
    /// The hard heart breaks and rises to commonality (`VI.392`).
    pub hard_heart_broken: bool,
    /// Healing maxim (`VI.392`).
    pub wounds_without_scars: &'static str,
    /// Confessor demonstrates Spirit's power over *actual reality* (taking back the deed, `VI.392`).
    pub confessor_demonstrates_power_over_actuality: bool,
    /// Judge breaking with judgmentalism demonstrates Spirit's power over its *set
    /// way of conceiving* (`VI.392`).
    pub judge_demonstrates_power_over_set_conceiving: bool,
    /// Judge recognizes as *good* the concrete action previously stereotyped as `'evil'` (`VI.393`).
    pub stereotyped_evil_action_recognized_as_good: bool,
    /// Mutual forgiveness constitutes reciprocal recognition = **Absolute Spirit** (`VI.393`).
    pub reciprocal_recognition_is_absolute_spirit: bool,
}

/// **The Reconciliatory "Yes!"** (*das versöhnende Ja*, `VI.394–396 [M441–M443]`):
/// pure universal knowing and pure singular knowing sublate their confrontation
/// into the `I` expanded into a duality — *"the deity resplendent amidst those
/// who know themselves as pure knowing."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconciliatoryYes {
    /// Both extremes refined to pure self-knowledge filling the entire compass of
    /// the self (`VI.394–395`).
    pub pure_knowing_duality: SpeculativeProposition<FuerSich<&'static str>, FuerSich<&'static str>>,
    /// Each extreme sublates itself from within by recognizing that resisting
    /// equality contradicts its own pure universality (`VI.396`).
    pub both_extremes_sublate_themselves_from_within: bool,
    /// Presence of an `I` expanded into a duality retaining identity in absolute
    /// otherness (`VI.396`).
    pub i_expanded_into_duality: bool,
    /// Iconic culmination sentence handing Spirit directly to **Chapter VII: Religion** (`VI.396`).
    pub appearing_deity_proclamation: &'static str,
}

/// Explicit certainty of the Hard Heart before breaking (`VI.389–390`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardHeartCertainty {
    /// Judge attempts to preserve spotless inner beauty by refusing communion (`VI.389`).
    pub judge_clings_to_uncommunicative_purity: bool,
    /// Confessor has already spoken `"This I am"` (`VI.389`).
    pub confessor_spoke_equality: bool,
}

/// Immanent contradiction breaking the Hard Heart (`VI.389–392 [M438–M440]`):
/// by refusing to recognize spoken confession while staking its own certainty on
/// spoken judgment, the Hard Heart contradicts itself and is forsaken by Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardHeartContradiction {
    /// Tables turned: judge stands in the wrong (`VI.389`).
    pub judge_now_in_the_wrong: bool,
    /// Rejects spoken repudiation while relying solely on spoken judgment (`VI.390`).
    pub contradicts_own_spoken_certainty: bool,
    /// Unbroken persistence terminates in moralistic derangement (`VI.391`).
    pub unbroken_leads_to_derangement: bool,
}

impl fmt::Display for HardHeartContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Hard Heart Contradiction (VI.389–391 [M438–M440]): rejecting '{}' flips the tables \
             against the judge, contradicts his own reliance on spoken judgment, leaves him \
             forsaken by Spirit, and threatens moralistic derangement until the Hard Heart breaks.",
            CONFESSION_UTTERANCE
        )
    }
}

/// **VI.C.c Stage 4 — Confession, The Hard Heart, and Mutual Forgiveness**
/// (`VI.388–396`, `[M438–M443]`): consumes the collision of Acting and Judging
/// Consciousness and culminates in [`ReconciledSpirit`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfessionAndHardHeart {
    /// Preserved Acting vs. Judging Collision (`VI.376–387`).
    pub collision: Moment<ActingVsJudgingCollision>,
    /// Acting consciousness's open confession (`"This I am"`, `VI.388–389`).
    pub confession: Confession,
    /// Judging consciousness's initial Hard Heart rebuff (`VI.389–391`).
    pub hard_heart: HardHeartRebuff,
    /// Explicit certainty prior to the breaking of the Hard Heart.
    certainty: HardHeartCertainty,
}

impl ConfessionAndHardHeart {
    /// Moves [`ActingVsJudgingCollision`] into open [`Confession`] met initially by
    /// the [`HardHeartRebuff`] (`VI.388–391`).
    pub fn confess_equality(collision: ActingVsJudgingCollision) -> Self {
        Self {
            collision: Moment::preserve("ActingVsJudgingCollision", collision),
            confession: Confession {
                utterance: CONFESSION_UTTERANCE,
                is_humiliation_or_self_abasement: false,
                anticipates_reciprocal_confession: true,
                renounces_insular_particularity: true,
            },
            hard_heart: HardHeartRebuff {
                rebuffs_communion_with_silence: true,
                tables_turned_judge_in_wrong: true,
                pure_thought_itself_refuses_communion: true,
                denies_spirit_mastery_over_deed: true,
                contradicts_own_reliance_on_speech: true,
                forsaken_by_spirit: true,
            },
            certainty: HardHeartCertainty {
                judge_clings_to_uncommunicative_purity: true,
                confessor_spoke_equality: true,
            },
        }
    }

    /// Breaks the Hard Heart, enacts mutual **Forgiveness** (`VI.392–393`), and
    /// pronounces the **Reconciliatory "Yes!"** (`VI.394–396`).
    pub fn break_hard_heart_and_forgive(
        self,
    ) -> (
        LegalStatusOutcome,
        BreakingOfHardHeartAndForgiveness,
        ReconciliatoryYes,
    ) {
        let legal_status = self
            .collision
            .into_inner()
            .beautiful_soul
            .into_inner()
            .conscience
            .into_inner()
            .dissemblance
            .into_inner()
            .moral_worldview
            .into_inner()
            .spirit_certainty
            .into_inner()
            .legal_status
            .into_inner();

        let forgiveness = BreakingOfHardHeartAndForgiveness {
            hard_heart_broken: true,
            wounds_without_scars: WOUNDS_WITHOUT_SCARS,
            confessor_demonstrates_power_over_actuality: true,
            judge_demonstrates_power_over_set_conceiving: true,
            stereotyped_evil_action_recognized_as_good: true,
            reciprocal_recognition_is_absolute_spirit: true,
        };

        let yes = ReconciliatoryYes {
            pure_knowing_duality: SpeculativeProposition::new(
                FuerSich::new("Universal Pure Knowing (Perspicacious Dutifulness)"),
                FuerSich::new("Singular Pure Knowing (Self-Certain Individuality)"),
                "I = I: The reconciliatory Yes! — reciprocal recognition comprising Absolute Spirit",
            ),
            both_extremes_sublate_themselves_from_within: true,
            i_expanded_into_duality: true,
            appearing_deity_proclamation: RECONCILIATORY_YES_DEITY,
        };

        (legal_status, forgiveness, yes)
    }
}

impl DeterminateNegation for ConfessionAndHardHeart {
    type Negated = ReconciledSpirit;

    fn determinate_negate(self) -> Self::Negated {
        let (legal_status, forgiveness, yes) = self.break_hard_heart_and_forgive();
        let reconciliatory_yes = yes.pure_knowing_duality.recoil().comprehend(|_, _| {
            AnUndFuerSich::new(yes.appearing_deity_proclamation.to_string())
        });

        ReconciledSpirit {
            ethical_truth: legal_status.ethical_substance,
            confession_and_forgiveness_achieved: forgiveness.hard_heart_broken
                && forgiveness.reciprocal_recognition_is_absolute_spirit,
            reconciliatory_yes,
        }
    }
}

impl Sublate<ReconciledSpirit> for ConfessionAndHardHeart {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ReconciledSpirit {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for ConfessionAndHardHeart {
    const NAME: &'static str =
        "VI.C.c Confession, The Hard Heart, Forgiveness & Reconciliatory 'Yes!'";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 388, 396, 438, 443);

    type Certainty = HardHeartCertainty;
    type Truth = ReconciliatoryYes;
    type Contradiction = HardHeartContradiction;
    type Next = ReconciledSpirit;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let derangement = self.hard_heart.simulate_unbroken_persistence();
        if self.hard_heart.tables_turned_judge_in_wrong
            && self.hard_heart.contradicts_own_reliance_on_speech
            && derangement.degenerates_into_derangement
        {
            Comparison::Contradiction(HardHeartContradiction {
                judge_now_in_the_wrong: true,
                contradicts_own_spoken_certainty: true,
                unbroken_leads_to_derangement: true,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("Unexpected correspondence"),
        };

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 388, 391, 438, 440),
            TransitionKind::Reversal,
            "VI.C.c Confession ('This I am') and the Hard Heart (Hartes Herz)",
            "Acting consciousness confesses 'This I am' out of intuited equality, expecting \
             reciprocal confession in speech.",
            contradiction,
            "The tables turn completely against the stiff-necked Hard Heart, forcing it either \
             into moralistic derangement or to break open into mutual forgiveness.",
        );

        let reconciled = self.determinate_negate();

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 392, 396, 440, 443),
            TransitionKind::Reconciliation,
            Self::NAME,
            "Universal dutifulness and singular individuality confront one another as pure \
             self-knowings filling the entire compass of the self.",
            "Resisting equality with its absolute counterpart contradicts each extreme's own \
             pure universality, sublating both from within.",
            format!(
                "{WOUNDS_WITHOUT_SCARS}. Mutual forgiveness pronounces the Reconciliatory 'Yes!' \
                 — {} — handing ReconciledSpirit directly to Chapter VII: Religion.",
                reconciled.reconciliatory_yes.actual()
            ),
        );

        reconciled
    }
}

/// Returns exact contiguous [`SectionCoverage`] entries for `VI.328–396`
/// (`[M415–M443]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.C.c Conscience as Third Form of Self, Concrete Action & die Sache selbst as Subject",
            rust_module: "morality::conscience_forgiveness",
            citation: Citation::new(BookPart::Ch6Spirit, 328, 344, 415, 421),
            core_concepts: &[
                "Conscience (Das Gewissen)",
                "Three Forms of Spirit's Self (Person, Total Freedom, Conscience)",
                "Law Exists for the Sake of the Self",
                "Communal Element of Recognition",
                "Abiding Concern (die Sache selbst) Elevated to Subject",
            ],
        },
        SectionCoverage {
            heading: "VI.C.c Ramifying Circumstances, Arbitrariness of Content & Majesty of Absolute Autarchy",
            rust_module: "morality::conscience_forgiveness",
            citation: Citation::new(BookPart::Ch6Spirit, 345, 357, 421, 426),
            core_concepts: &[
                "Infinitely Ramifying Circumstances (Backward, Sideways, Forward)",
                "Impossibility of Exhaustive Weighing",
                "Capricious Reinterpretation (Imposture, Injustice, Cowardice)",
                "Failure of Common-Good Constraint",
                "Majesty of Absolute Autarchy: Power to Bind and to Loose",
            ],
        },
        SectionCoverage {
            heading: "VI.C.c Disparity of Deed vs. Recognition & Speech (Sprache) as Medium of Recognition",
            rust_module: "morality::conscience_forgiveness",
            citation: Citation::new(BookPart::Ch6Spirit, 358, 369, 426, 430),
            core_concepts: &[
                "Disparity Between Definite Deed and Universal Recognition",
                "Evolution of Speech Across Spirit's Worlds",
                "Speech as Spirit's Existent Presence (I = I)",
                "Public Utterance of Conviction (Aussprache)",
                "Dismissal of Sincerity Scruples",
            ],
        },
        SectionCoverage {
            heading: "VI.C.c Moral Genius, Inner Divine Service & The Beautiful Soul (Die schöne Seele)",
            rust_module: "morality::conscience_forgiveness",
            citation: Citation::new(BookPart::Ch6Spirit, 370, 375, 430, 433),
            core_concepts: &[
                "Moral Genius (Moralische Genialität)",
                "Solitary and Communal Divine Service",
                "Anticipation of Religion",
                "Beautiful Soul (Die schöne Seele)",
                "Dread of Action and Dissipation Like a Wisp of Smoke",
            ],
        },
        SectionCoverage {
            heading: "VI.C.c Acting Consciousness vs. Judging Consciousness, Evil, Hypocrisy & Moral Valet",
            rust_module: "morality::conscience_forgiveness",
            citation: Citation::new(BookPart::Ch6Spirit, 376, 387, 433, 438),
            core_concepts: &[
                "Acting Consciousness (Handelndes Bewußtsein) as Evil and Hypocritical",
                "Refutation of Mask-of-Virtue Excuse",
                "Defiance of Private Law Confesses Evil",
                "Judging Consciousness (Urteilendes Bewußtsein) and Passive Hypocrisy",
                "Moral Valet (Kammerdiener): No Man Is a Hero to His Valet",
            ],
        },
        SectionCoverage {
            heading: "VI.C.c Confession, The Hard Heart, Mutual Forgiveness & The Reconciliatory 'Yes!'",
            rust_module: "morality::conscience_forgiveness",
            citation: Citation::new(BookPart::Ch6Spirit, 388, 396, 438, 443),
            core_concepts: &[
                "Confession of Equality ('This I am' / Ich bin's)",
                "The Hard Heart (Das harte Herz) and Moralistic Derangement",
                "Breaking of the Hard Heart",
                "Wounds of Spirit Heal Without Lasting Scars",
                "Mutual Forgiveness (Verzeihung)",
                "Reconciliatory 'Yes!' (Das versöhnende Ja) and Appearing Deity",
            ],
        },
    ]
}

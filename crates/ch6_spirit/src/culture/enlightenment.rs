//! **VI.B.2. Enlightenment** (`VI.170–240`, `[M356–M385]`):
//! - **Introduction** (`VI.170–173`, `[M356–M357]`): Pure Insight compiles a
//!   formal synopsis of Culture's witty discourse, extinguishing individual
//!   vanity into common insight before entering the lists against Faith.
//! - **VI.B.2.a. Enlightenment's Struggle with Superstition** (`VI.174–224`,
//!   `[M357–M379]`): silent **infection** (*Ansteckung*) spreading like perfume
//!   until the idol shatters (*Rameau's Nephew*); overt struggle's
//!   self-contradiction; refutation of **priestly deception** (*Priestertrug*)
//!   and Frederick the Great's 1778 prize question; Enlightenment's triple
//!   distortion of Faith's object, cognitive ground, and sacrifice alongside
//!   its legitimate exposure of Faith's double standard ("two sets of eyes,
//!   two pairs of ears, two voices"); plundered heaven leaving Faith as
//!   **Enlightenment Unsatisfied** mourning its lost spiritual world.
//! - **VI.B.2.b. The Truth of Enlightenment** (`VI.225–240`, `[M379–M385]`):
//!   Enlightenment's victorious split into **Deism** (*être suprême* —
//!   predicateless pure thought) vs. **Materialism** (predicateless pure
//!   materiality abstracted from sensation), their speculative **Cartesian
//!   identity** (*"thinking is thinghood, thinghood is thinking"*), and their
//!   positive synthesis in **Utility** (*Nützlichkeit*) — uniting `AnSich`,
//!   `FuerAnderes`, and `FuerSich` and transplanting heaven to the earth below,
//!   yet still remaining in the form of an *object* rather than *subject*.

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, FuerAnderes, FuerSich,
    LegalStatusOutcome, Moment, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, TransitionKind,
};

use super::faith_and_pure_insight::PureConsciousnessPolarity;

/// Diderot's depiction of the shattered idol after Pure Insight's silent
/// infection (`VI.181` `[M360]`).
pub const SHATTERED_IDOL_QUOTE: &str =
    "one fine morning it gives its 'comrade' a little nudge and—crash! smash!—the idol lies shattered on the ground";

/// Cartesian speculative identity uniting Deism and Materialism (`VI.233` `[M382]`).
pub const CARTESIAN_IDENTITY_PROPOSITION: &str =
    "thinking is thinghood, thinghood is thinking";

// ---------------------------------------------------------------------------
// VI.B.2 Intro: Formal Synopsis of Culture's Witty Discourse (VI.170–173)
// ---------------------------------------------------------------------------

/// Pure Insight's first move against the actual world of Culture (`VI.170–173`, `[M356–M357]`):
/// because Culture already feels itself "broken on the wheel with all its bones
/// shattered", Pure Insight simply compiles a **montage / formal synopsis** of
/// Culture's flashes of wit, making judgmental one-upmanship "everywhere old-hat"
/// and extinguishing individual vanity into insight common to all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CulturalWitSynopsis {
    pub collected_witticisms: Vec<&'static str>,
    pub individual_vanity_extinguished: bool,
    pub sole_remaining_adversary_is_faith: bool,
}

impl CulturalWitSynopsis {
    /// Compiles Culture's random flashes of brilliance into a universal picture (`VI.171–173`).
    pub fn compile() -> Self {
        Self {
            collected_witticisms: vec![
                "State power becomes wealth; the monarch is an empty title",
                "Nobility is base, depravity is cultivated freedom",
                "Benefactor arrogance perches over an abyss of client indignation",
                "Everything solidified is dissolving and being broken on the wheel",
            ],
            individual_vanity_extinguished: true,
            sole_remaining_adversary_is_faith: true,
        }
    }
}

// ---------------------------------------------------------------------------
// VI.B.2.a: Three Fronts of Superstition & Silent Infection (VI.174–181)
// ---------------------------------------------------------------------------

/// Enlightenment's diagnosis of the three fronts constituting the "dominion of
/// error" (`VI.175–176`, `[M357–M358]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DominionOfErrorFront {
    /// The common ruck of ingenuous, unreflective conscious beings — the *direct*
    /// target of Pure Insight because reason is already latently present in them!
    GuilelessMasses,
    /// Treacherous priesthood jealously guarding a monopoly on insight (`VI.175`).
    InsidiousPriesthood,
    /// Despotism: an artificial, conceptually vapid union of real and ideal,
    /// despising both masses and priests yet sharing their superstition (`VI.175`).
    ColludingDespotism,
}

impl DominionOfErrorFront {
    /// Returns whether Enlightenment can engage this front directly (`VI.176`).
    pub const fn directly_engageable_by_pure_insight(self) -> bool {
        matches!(self, Self::GuilelessMasses)
    }
}

/// Phase progression of Pure Insight's **silent infection** (*Ansteckung*)
/// through the unresisting element of Faith (`VI.177–181`, `[M359–M360]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InfectionStage {
    /// Gentle diffusion, like a fragrance wafting through an unresisting atmosphere (`VI.179`).
    FragranceDiffusion,
    /// Permeation of the vital marrow of spiritual life; belated resistance only
    /// confirms and aggravates the infection (`VI.180`).
    VitalMarrowPermeated,
    /// "One fine morning it gives its 'comrade' a little nudge and—crash! smash!—
    /// the idol lies shattered on the ground"; new serpent of wisdom sloughs off
    /// its withered skin (`VI.181`).
    IdolShatteredPainlessly,
}

/// Executable model of Pure Insight's silent **infection** (*Ansteckung*) of
/// Faith (`VI.177–181`, `[M359–M360]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SilentInfection {
    pub stage: InfectionStage,
    pub target_front: DominionOfErrorFront,
    pub resistance_attempted: bool,
    pub idol_quote: &'static str,
}

impl SilentInfection {
    /// Begins the silent fragrance-like diffusion into the guileless masses (`VI.178–179`).
    pub const fn begin() -> Self {
        Self {
            stage: InfectionStage::FragranceDiffusion,
            target_front: DominionOfErrorFront::GuilelessMasses,
            resistance_attempted: false,
            idol_quote: SHATTERED_IDOL_QUOTE,
        }
    }

    /// Advances infection into the vital marrow of consciousness (`VI.180`).
    pub fn permeate_vital_marrow(mut self) -> Self {
        self.stage = InfectionStage::VitalMarrowPermeated;
        self
    }

    /// Attempting remedial resistance after permeation only aggravates the
    /// disease and proves the infection has already succeeded (`VI.180`).
    pub fn attempt_resistance(&mut self) -> &'static str {
        self.resistance_attempted = true;
        "Resistance comes too late and merely aggravates the infection, confirming Pure Insight already inhabits consciousness's vital marrow"
    }

    /// Completes the silent revolution: the idol collapses painlessly without
    /// blood by noon, and the new serpent of wisdom sloughs off its withered skin (`VI.181`).
    pub fn nudge_comrade_and_shatter_idol(mut self) -> Self {
        self.stage = InfectionStage::IdolShatteredPainlessly;
        self
    }
}

// ---------------------------------------------------------------------------
// Priestly Deception Critique & Frederick the Great's 1778 Question (VI.182–191)
// ---------------------------------------------------------------------------

/// Domain of knowledge tested against the claim of mass deception (`VI.190–191`, `[M364]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeceptionDomain {
    /// Sensuous things and contingent particular events: brass sold as gold,
    /// counterfeit currency, a lost battle reported as won (`VI.191`).
    ContingentSensuousFacts,
    /// A people's essential absolute self-certainty (where consciousness finds
    /// itself directly in Trust / *Vertrauen*, `VI.188–191`).
    EssentialSelfCertaintyOfAPeople,
}

/// Verdict on Enlightenment's **priestly-deception** (*Priestertrug*) thesis
/// and Frederick the Great's 1778 Berlin Academy prize question
/// (*"Whether it is permissible to deceive a people"*, `VI.190–191`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriestlyDeceptionVerdict {
    pub domain: DeceptionDomain,
    pub deception_possible: bool,
    pub enlightenment_self_contradictory: bool,
    pub reason: &'static str,
}

impl PriestlyDeceptionVerdict {
    /// Evaluates whether deception is conceptually possible in `domain` (`VI.190–191`).
    pub const fn evaluate(domain: DeceptionDomain) -> Self {
        match domain {
            DeceptionDomain::ContingentSensuousFacts => Self {
                domain,
                deception_possible: true,
                enlightenment_self_contradictory: false,
                reason: "Brass can be sold as gold, counterfeit currency passed, or a lost battle proclaimed won for a time",
            },
            DeceptionDomain::EssentialSelfCertaintyOfAPeople => Self {
                domain,
                deception_possible: false,
                enlightenment_self_contradictory: true,
                reason: "Impossible to delude a people about its own essential self-certainty: Enlightenment contradicts itself by calling Faith's essence both consciousness's own creation and an alien changeling conjured by priestly hocus-pocus",
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Faith's Three Moments: Enlightenment's Calumny vs. Legitimate Exposure (VI.192–222)
// ---------------------------------------------------------------------------

/// The three moments of Faith's consciousness attacked by Enlightenment
/// (`VI.192–200`, `[M364–M368]` and revisited from self-consciousness's right in
/// `VI.215–221`, `[M374–M377]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaithMoment {
    /// **1. Object / Divine Being**: pure thinking set forth in representation (`VI.193–195`, `VI.215–217`).
    AbsoluteDivineObject,
    /// **2. Ground of Knowledge**: self-authenticating Spirit vs. contingent historical reports (`VI.196–197`, `VI.218`).
    GroundOfKnowledge,
    /// **3. Action & Sacrifice**: relinquishing pleasure/possessions (fasting, butter/eggs, Origen, `VI.198–200`, `VI.219–221`).
    ActionAndSacrifice,
}

/// Complete dialectical audit of one of Faith's three moments: showing BOTH
/// Enlightenment's unfair distortion (*calumny*, `VI.192–200`) AND the
/// undeniable inner inconsistency in Faith that Enlightenment legitimately
/// forces into the open (`VI.211–221`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaithMomentTrial {
    pub moment: FaithMoment,
    /// How Enlightenment distorts and slanders Faith (`VI.193–200`).
    pub enlightenment_calumny: &'static str,
    /// Faith's wounded divine right against the distortion (`VI.195`, `VI.197`, `VI.200`, `VI.211`).
    pub faith_rebuttal: &'static str,
    /// How Enlightenment nevertheless exposes an actual split already lurking
    /// inside Faith itself (`VI.215–221`).
    pub enlightenment_legitimate_exposure: &'static str,
    /// Enlightenment's own symmetric one-sidedness / blindness (`VI.216–221`).
    pub enlightenment_own_onesidedness: &'static str,
}

impl FaithMomentTrial {
    /// Runs the double-sided phenomenological trial of `moment` (`VI.192–221`).
    pub const fn examine(moment: FaithMoment) -> Self {
        match moment {
            FaithMoment::AbsoluteDivineObject => Self {
                moment,
                enlightenment_calumny: "Reduces Faith's eternal divine spirit to a hunk of stone, a block of wood with unseeing eyes, bread dough, or a mere mental fabrication",
                faith_rebuttal: "Faith does not worship stone, wood, or dough as sensuous things; it reveres the divine being of pure thought in Trust",
                enlightenment_legitimate_exposure: "Faith lacks the uniting Concept and in fact leaves sensuous images and finite representations standing independently beside its pure beyond",
                enlightenment_own_onesidedness: "Isolates finite reality as spiritless matter-of-fact being and calls the absolute an empty predicateless void",
            },
            FaithMoment::GroundOfKnowledge => Self {
                moment,
                enlightenment_calumny: "Accuses Faith of grounding certitude on contingent historical fragments less reliable than newspaper reports — paper, copyists, and dead letters",
                faith_rebuttal: "Spirit is its own best witness in the individual and the community; seeking historical corroboration already proves contamination by Enlightenment",
                enlightenment_legitimate_exposure: "Because Faith's absolute appears representationally in finite historical events, Faith does harbor contingency and cannot keep it cleanly separated",
                enlightenment_own_onesidedness: "Forgets its own pure self-mediating knowing and recognizes only external mediation via an alien third term",
            },
            FaithMoment::ActionAndSacrifice => Self {
                moment,
                enlightenment_calumny: "Mocks fasting and giving away butter, eggs, or property without monetary return as foolish and wrongheaded",
                faith_rebuttal: "Exposes Enlightenment's own grossly impure intention: preaching inward high-mindedness while treating meals and possessions as ends in themselves and calling actual renunciation foolish",
                enlightenment_legitimate_exposure: "Particular abstentions (fasting or Origen's self-mutilation) and token offerings are incongruous with universal desire and let Faith cling to property while buying privilege in the beyond",
                enlightenment_own_onesidedness: "Severs inward intention from actual deed, excusing natural appetites as already justified by mere inner high-mindedness",
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Enlightenment's Positive Teaching & Faith's Plundered Heaven (VI.202–224)
// ---------------------------------------------------------------------------

/// The three moments of Enlightenment's positive teaching once superstition is
/// banished (`VI.202–210`, `[M368–M372]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnlightenmentPositiveDoctrine {
    /// 1. Predicateless absolute vacuum (`être suprême`, `VI.202`).
    pub vacuous_etre_supreme: &'static str,
    /// 2. Restored sense-certainty returned as a *result* and absolute truth (`VI.203–204`).
    pub restored_sense_certainty: &'static str,
    /// 3. Proto-Utility: man in the garden eating from the tree of knowledge,
    ///    moderation serving excess, "one hand washes the other", religion as the
    ///    most useful of all (`VI.205–209`).
    pub utilitarian_reciprocity: &'static str,
    /// Faith's verdict: flatly jejune and abhorrent (`VI.210`).
    pub faith_finds_it_flatly_jejune: bool,
}

impl EnlightenmentPositiveDoctrine {
    /// Constructs Enlightenment's positive teaching from `VI.202–210`.
    pub const fn formulate() -> Self {
        Self {
            vacuous_etre_supreme: "Predicateless, unknown, and unknowable être suprême — any predicate would spawn monsters of superstition",
            restored_sense_certainty: "Sense-certainty reinstated not naively, but as negative proof's absolute truth: sensuous finite things exist absolutely in themselves",
            utilitarian_reciprocity: "Everything exists in itself and for others; man walks the earth as a garden, moderation serves continuous excess, one hand washes the other, and religion is the most useful utility of all",
            faith_finds_it_flatly_jejune: true,
        }
    }
}

/// Faith's unthought double standard exposed and dissolved by Enlightenment
/// (`VI.222–224`, `[M377–M379]`): two sets of eyes, two pairs of ears, two
/// voices — slumbering vs. waking consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlunderedFaithOutcome {
    pub double_standard_eliminated: bool,
    pub heaven_plundered_and_returned_to_earth: bool,
    pub faith_becomes_enlightenment_unsatisfied: bool,
    pub enlightenment_is_enlightenment_satisfied: bool,
    pub bereft_yearning_ambushes_satisfaction: bool,
}

/// Contradiction of **Enlightenment's Struggle with Superstition** (`VI.174–224`):
/// Enlightenment wins over Faith because Faith cannot deny self-consciousness's
/// right to unite its split double standard — yet in reducing Faith to bereft
/// yearning (**Enlightenment Unsatisfied**), Enlightenment discovers the same
/// vacuous blemish inside **Enlightenment Satisfied** itself!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnlightenmentStruggleContradiction {
    pub faith_reduced_to_empty_yearning: bool,
    pub satisfied_and_unsatisfied_share_same_void: bool,
    pub enlightenment_must_resolve_internal_schism: bool,
    pub summary: &'static str,
}

impl fmt::Display for EnlightenmentStruggleContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **VI.B.2.a Enlightenment's Struggle with Superstition** (`VI.170–224`, `[M356–M379]`):
/// consumes [`PureConsciousnessPolarity`], compiles Culture's synopsis, executes
/// silent infection and overt dialectical battle against Faith, and collapses
/// both antagonists into Satisfied vs. Unsatisfied Enlightenment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnlightenmentStruggle {
    pub polarity: Moment<PureConsciousnessPolarity>,
    pub synopsis: CulturalWitSynopsis,
    pub infection: SilentInfection,
    pub trials: [FaithMomentTrial; 3],
    pub positive_doctrine: EnlightenmentPositiveDoctrine,
    pub plundered_faith: PlunderedFaithOutcome,
    pub certainty_claim: String,
}

impl EnlightenmentStruggle {
    /// Initiates and executes Enlightenment's complete confrontation with Faith (`VI.170–224`).
    pub fn engage(polarity: PureConsciousnessPolarity) -> Self {
        let synopsis = CulturalWitSynopsis::compile();
        let mut infection = SilentInfection::begin().permeate_vital_marrow();
        let _ = infection.attempt_resistance();
        let infection = infection.nudge_comrade_and_shatter_idol();

        let trials = [
            FaithMomentTrial::examine(FaithMoment::AbsoluteDivineObject),
            FaithMomentTrial::examine(FaithMoment::GroundOfKnowledge),
            FaithMomentTrial::examine(FaithMoment::ActionAndSacrifice),
        ];

        Self {
            polarity: Moment::preserve("PureConsciousnessPolarity", polarity),
            synopsis,
            infection,
            trials,
            positive_doctrine: EnlightenmentPositiveDoctrine::formulate(),
            plundered_faith: PlunderedFaithOutcome {
                double_standard_eliminated: true,
                heaven_plundered_and_returned_to_earth: true,
                faith_becomes_enlightenment_unsatisfied: true,
                enlightenment_is_enlightenment_satisfied: true,
                bereft_yearning_ambushes_satisfaction: true,
            },
            certainty_claim: "Enlightenment vanquishes superstition and priestly deceit, establishing finite sense-certainty and a predicateless Supreme Being".to_string(),
        }
    }
}

impl ShapeOfConsciousness for EnlightenmentStruggle {
    const NAME: &'static str = "Enlightenment's Struggle with Superstition";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 174, 224, 357, 379);

    type Certainty = String;
    type Truth = PlunderedFaithOutcome;
    type Contradiction = EnlightenmentStruggleContradiction;
    type Next = EnlightenmentSchism;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.plundered_faith.faith_becomes_enlightenment_unsatisfied
            && self.plundered_faith.bereft_yearning_ambushes_satisfaction
        {
            Comparison::Contradiction(EnlightenmentStruggleContradiction {
                faith_reduced_to_empty_yearning: true,
                satisfied_and_unsatisfied_share_same_void: true,
                enlightenment_must_resolve_internal_schism: true,
                summary: "Vanquished Faith becomes Enlightenment Unsatisfied (empty yearning for a plundered heaven), exposing the exact same vacuous beyond inside Enlightenment Satisfied",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "Enlightenment internalizes its conflict with Faith and splits victoriously into two warring camps: Deism vs. Materialism",
        );

        EnlightenmentSchism::split_from_struggle(self)
    }
}

// ---------------------------------------------------------------------------
// VI.B.2.b: Deism vs. Materialism -> Cartesian Identity -> Utility (VI.225–240)
// ---------------------------------------------------------------------------

/// The two warring camps into which victorious Enlightenment divides (`VI.227–233`, `[M380–M382]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnlightenmentCamp {
    /// **Deism** (*Être Suprême*): starts from pure thought beyond finite
    /// consciousness -> predicateless, unknowable pure thought (`VI.230–231`).
    DeismPureThought,
    /// **Materialism** (pure materiality): starts from sensuous being and
    /// abstracts from seeing, feeling, tasting -> predicateless pure
    /// abstraction (which is itself pure thought!, `VI.229–232`).
    MaterialismPureMatter,
}

impl EnlightenmentCamp {
    /// Reveals the inner conceptual identity of each camp (`VI.229–233`):
    /// both arrive at the EXACT SAME predicateless, undifferentiated abstraction!
    pub const fn underlying_abstraction(self) -> &'static str {
        match self {
            Self::DeismPureThought | Self::MaterialismPureMatter => {
                "Predicateless, internally undifferentiated pure abstraction (pure being = pure thought)"
            }
        }
    }

    /// Shows the missing step where each camp gets bogged down (`VI.231–232`).
    pub const fn where_camp_gets_bogged_down(self) -> &'static str {
        match self {
            Self::DeismPureThought => {
                "Fails to notice that its simple pure thinking is itself pure being, and that even a negative judgment's copula ('is') binds the beyond to consciousness"
            }
            Self::MaterialismPureMatter => {
                "Abstracts from seeing, tasting, and feeling to reach pure materiality (an entity of pure thought), yet fails to step from the purely positive to pure negativity of thought"
            }
        }
    }
}

/// Contradiction of Enlightenment's schism between **Deism** and **Materialism**
/// (`VI.225–233`, `[M379–M382]`): what one camp calls an abomination and the
/// other calls plain foolishness are *conceptually identical* — pure being and
/// pure thought collapse via Cartesian metaphysics into **Utility**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampSchismContradiction {
    pub split_proves_victory: bool,
    pub deism_equals_materialism: bool,
    pub cartesian_identity: &'static str,
    pub summary: &'static str,
}

impl fmt::Display for CampSchismContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// Enlightenment divided into the two warring camps of **Deism** and
/// **Materialism** (`VI.225–233`, `[M379–M382]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnlightenmentSchism {
    pub struggle: Moment<EnlightenmentStruggle>,
    pub camp_a: EnlightenmentCamp,
    pub camp_b: EnlightenmentCamp,
    pub speculative_identity: SpeculativeProposition<EnlightenmentCamp, EnlightenmentCamp>,
    pub certainty_claim: String,
}

impl EnlightenmentSchism {
    /// Splits victorious Enlightenment into Deism and Materialism (`VI.227–233`).
    pub fn split_from_struggle(struggle: EnlightenmentStruggle) -> Self {
        Self {
            struggle: Moment::preserve("EnlightenmentStruggle", struggle),
            camp_a: EnlightenmentCamp::DeismPureThought,
            camp_b: EnlightenmentCamp::MaterialismPureMatter,
            speculative_identity: SpeculativeProposition::new(
                EnlightenmentCamp::DeismPureThought,
                EnlightenmentCamp::MaterialismPureMatter,
                CARTESIAN_IDENTITY_PROPOSITION,
            ),
            certainty_claim: "Deism (predicateless Supreme Being) and Materialism (predicateless pure Matter) represent irreconcilable metaphysical camps".to_string(),
        }
    }

    /// Executes the Cartesian speculative recoil (`VI.230–233`): proves both
    /// camps have the identical bare abstraction, differing solely in starting point.
    pub fn prove_identity_of_deism_and_materialism(&self) -> bool {
        self.camp_a.underlying_abstraction() == self.camp_b.underlying_abstraction()
    }
}

impl ShapeOfConsciousness for EnlightenmentSchism {
    const NAME: &'static str = "Enlightenment Schism (Deism vs. Materialism)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 225, 233, 379, 382);

    type Certainty = String;
    type Truth = &'static str;
    type Contradiction = CampSchismContradiction;
    type Next = UtilityWorld;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.prove_identity_of_deism_and_materialism() {
            Comparison::Contradiction(CampSchismContradiction {
                split_proves_victory: true,
                deism_equals_materialism: true,
                cartesian_identity: CARTESIAN_IDENTITY_PROPOSITION,
                summary: "Deism (predicateless pure thought) and Materialism (pure matter abstracted from sensation) are the exact same bare abstraction — thinking is thinghood, thinghood is thinking",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        let recoiled = self.speculative_identity.clone().recoil();
        let unified_thesis = recoiled.comprehend(|m, d| {
            format!(
                "{m:?} <-> {d:?}: {} -> Utility (Nützlichkeit)",
                CARTESIAN_IDENTITY_PROPOSITION
            )
        });
        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            unified_thesis,
        );

        UtilityWorld::emerge_from_schism(self)
    }
}

// ---------------------------------------------------------------------------
// Utility (Nützlichkeit): Reconciliation of Both Worlds (VI.234–240)
// ---------------------------------------------------------------------------

/// One full cycle of **Utility's** restless turnover (`VI.234–236`, `[M382–M384]`):
/// `AnSich` (self-inhering thing) -> `FuerAnderes` (at the disposal of others)
/// -> `FuerSich` (self-relatedness returning from utility) -> back to `AnSich`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityTurnover {
    pub in_itself: AnSich<&'static str>,
    pub for_other: FuerAnderes<&'static str>,
    pub for_self: FuerSich<&'static str>,
    pub still_in_form_of_object: bool,
}

impl UtilityTurnover {
    /// Performs the move-driven conceptual turnover of a useful thing (`VI.235–236`).
    pub fn cycle() -> Self {
        let seed = AnSich::new("Subsisting thing (self-inhering)");
        let for_other = seed
            .clone()
            .externalize(|_| "At the disposal of another (being-for-other)");
        let for_self = for_other
            .clone()
            .return_into_self(|_| "Return to self-relatedness (being-for-self)");
        Self {
            in_itself: seed,
            for_other,
            for_self,
            still_in_form_of_object: true,
        }
    }
}

/// Contradiction of **Utility** (`VI.236–240`, `[M383–M385]`):
/// Utility reconciles the actual world of Culture and the ideal world of Faith
/// (*"heaven transplanted to the earth below"*, `VI.240`), uniting truth and
/// self-certainty — YET usefulness still appears as the *predicate of an object*
/// out there rather than as *subject per se*!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityObjectFormContradiction {
    pub heaven_transplanted_to_earth: bool,
    pub still_predicate_of_object_not_subject: bool,
    pub turnover_does_not_yet_close_into_pure_self: bool,
    pub summary: &'static str,
}

impl fmt::Display for UtilityObjectFormContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// Handoff token produced by **VI.B.2 Enlightenment** (`VI.170–240`) and
/// consumed by **VI.B.3 Total Freedom and Terror** (`VI.241–269`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnlightenmentTruthOutcome {
    pub legal_status: Moment<LegalStatusOutcome>,
    pub utility_world: Moment<UtilityWorld>,
    pub reconciled_both_worlds: AnUndFuerSich<String>,
    pub heaven_transplanted_to_earth: bool,
    pub object_veil_ready_to_collapse: bool,
}

/// **Utility** (*Nützlichkeit*, `VI.234–240`, `[M382–M385]`):
/// the positive truth of the Enlightenment and of the entire preceding dualized
/// sphere — uniting Culture's individual self-certainty with Faith's
/// self-inherent truth (*"both worlds are reconciled, with heaven transplanted
/// to the earth below"*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityWorld {
    pub schism: Moment<EnlightenmentSchism>,
    pub turnover: UtilityTurnover,
    pub reconciles_culture_and_faith: bool,
    pub heaven_transplanted_to_earth: bool,
    pub certainty_claim: String,
}

impl UtilityWorld {
    /// Emerges as the positive synthesis once Deism and Materialism merge (`VI.234–240`).
    pub fn emerge_from_schism(schism: EnlightenmentSchism) -> Self {
        Self {
            schism: Moment::preserve("EnlightenmentSchism", schism),
            turnover: UtilityTurnover::cycle(),
            reconciles_culture_and_faith: true,
            heaven_transplanted_to_earth: true,
            certainty_claim: "Utility reconciles Culture's self-certainty and Faith's truth — everything exists in itself solely by being seen through and existing for another; heaven is transplanted to the earth below".to_string(),
        }
    }
}

impl Sublate<EnlightenmentTruthOutcome> for UtilityWorld {
    /// Sublates Utility's thin object-form so self-consciousness can directly
    /// reappropriate all objectivity as its own universal will in Total Freedom (`VI.240–241`).
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> EnlightenmentTruthOutcome {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "Utility's restless turnover sheds its last representational veil of objecthood, ushering in the revolutionary shape of Total Freedom",
        );

        let legal_status = self
            .schism
            .get()
            .struggle
            .get()
            .polarity
            .get()
            .legal_status
            .clone();

        EnlightenmentTruthOutcome {
            legal_status,
            utility_world: Moment::preserve("UtilityWorld", self),
            reconciled_both_worlds: AnUndFuerSich::new(
                "Utility: reconciliation of Culture's self-certainty and Faith's self-inherency — heaven transplanted to the earth below".to_string(),
            ),
            heaven_transplanted_to_earth: true,
            object_veil_ready_to_collapse: true,
        }
    }
}

impl ShapeOfConsciousness for UtilityWorld {
    const NAME: &'static str = "Utility (Nützlichkeit — Truth of Enlightenment)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 234, 240, 382, 385);

    type Certainty = String;
    type Truth = AnUndFuerSich<String>;
    type Contradiction = UtilityObjectFormContradiction;
    type Next = EnlightenmentTruthOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.turnover.still_in_form_of_object {
            Comparison::Contradiction(UtilityObjectFormContradiction {
                heaven_transplanted_to_earth: self.heaven_transplanted_to_earth,
                still_predicate_of_object_not_subject: true,
                turnover_does_not_yet_close_into_pure_self: true,
                summary: "Utility reconciles Culture and Faith in transparent reciprocity, yet usefulness still appears as the predicate of an object rather than directly as the self-conscious Subject itself",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.sublate(trace)
    }
}

/// Executes **VI.B.2 Enlightenment** (`VI.170–240`, `[M356–M385]`):
/// Formal Synopsis of Culture -> Struggle with Superstition (Infection,
/// Priestly Deception Critique, Triple Trial, Plundered Heaven) -> Deism vs.
/// Materialism Schism -> Utility -> [`EnlightenmentTruthOutcome`].
pub fn run(
    input: PureConsciousnessPolarity,
    trace: &mut PhenomenologicalTrace,
) -> EnlightenmentTruthOutcome {
    let synopsis = CulturalWitSynopsis::compile();
    trace.record(
        Citation::new(BookPart::Ch6Spirit, 170, 173, 356, 357),
        TransitionKind::Critique,
        "VI.B.2 Enlightenment: Formal Synopsis of Culture",
        "Pure Insight confronts Culture's witty discourse",
        "Culture already feels itself broken on the wheel; individual flashes of wit are merely capricious vanity",
        format!(
            "Compiling {} trenchant witticisms extinguishes individual vanity into common insight, leaving Faith as Enlightenment's sole adversary",
            synopsis.collected_witticisms.len()
        ),
    );

    let struggle = EnlightenmentStruggle::engage(input);
    let schism = struggle.experience(trace);
    let utility = schism.experience(trace);
    utility.experience(trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.170–240` (`[M356–M385]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.B.2. Enlightenment: Formal Synopsis of Culture's Witty Discourse",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 170, 173, 356, 357),
            core_concepts: &[
                "Formal synopsis / montage of culture's wit",
                "Extinguishing individual critic's vanity into common insight",
                "Faith as Enlightenment's distinctive adversary",
            ],
        },
        SectionCoverage {
            heading: "VI.B.2.a. Three Fronts of Superstition and Pure Insight's Silent Infection",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 174, 181, 357, 360),
            core_concepts: &[
                "Dominion of error (guileless masses, priesthood, despotism)",
                "Silent infection (Ansteckung) like perfume through air",
                "Shattered idol (Diderot) and new serpent of wisdom",
            ],
        },
        SectionCoverage {
            heading: "Overt Struggle, Faith as Trust, and Critique of Priestly Deception",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 182, 191, 360, 364),
            core_concepts: &[
                "Enlightenment battling itself in battling Faith",
                "Faith as Trust (Vertrauen) and communal spirit",
                "Refutation of priestly deception (Priestertrug)",
                "Frederick the Great's 1778 question on deceiving a people",
            ],
        },
        SectionCoverage {
            heading: "Enlightenment's Triple Misunderstanding of Faith's Object, Ground, and Sacrifice",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 192, 201, 364, 368),
            core_concepts: &[
                "Stone, wood, and bread dough calumny",
                "Historical testimony / newspaper reports vs. self-witnessing Spirit",
                "Mockery of fasting, butter/eggs, and property renunciation",
                "Enlightenment's impure intention exposed",
            ],
        },
        SectionCoverage {
            heading: "Enlightenment's Positive Teaching: Vacuous Être Suprême, Sense-Certainty, and Proto-Utility",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 202, 210, 368, 372),
            core_concepts: &[
                "Predicateless vacuum (être suprême)",
                "Restored sense-certainty as negative-proof truth",
                "Garden of utility, moderation serving excess, one hand washes the other",
                "Faith's abhorrence at flatly jejune wisdom",
            ],
        },
        SectionCoverage {
            heading: "Faith's Double Standard Exposed: Plundered Heaven and Enlightenment Unsatisfied",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 211, 224, 372, 379),
            core_concepts: &[
                "Faith's divine right vs. self-consciousness's absolute human right",
                "Token sacrifice and Origen's abstention",
                "Double standard (two sets of eyes, two voices; slumbering vs. waking)",
                "Plundered heaven returned to Earth",
                "Enlightenment Satisfied vs. Enlightenment Unsatisfied (bereft yearning)",
            ],
        },
        SectionCoverage {
            heading: "VI.B.2.b. The Truth of Enlightenment: Deism vs. Materialism and Their Cartesian Identity",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 225, 233, 379, 382),
            core_concepts: &[
                "Victorious split into two camps",
                "Deism (predicateless pure thought) vs. Materialism (pure materiality)",
                "Cartesian identity: thinking is thinghood, thinghood is thinking",
                "Copula 'is' in negative judgment",
            ],
        },
        SectionCoverage {
            heading: "Utility (Nützlichkeit): Reconciliation of Both Worlds and Heaven Transplanted to Earth",
            rust_module: "culture::enlightenment",
            citation: Citation::new(BookPart::Ch6Spirit, 234, 240, 382, 385),
            core_concepts: &[
                "Utility (Nützlichkeit) uniting AnSich, FuerAnderes, and FuerSich",
                "Reconciliation of Culture's self-certainty and Faith's truth",
                "Heaven transplanted to the earth below",
                "Remaining form of objecthood ready to collapse into Subject",
            ],
        },
    ]
}

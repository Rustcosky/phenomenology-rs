//! # IV.B. The Freedom of Self-Consciousness: Stoicism, Skepticism, and the Unhappy Consciousness (`IV.¶47–95`, `[M136–M157]`)
//!
//! Uniting the Servant's shaped objective form (*Form*) with the Master's
//! presence-to-self (*Fürsichsein*) gives birth to **Thinking** (*Denken*,
//! `IV.¶47–49 [M136–M138]`): moving in **concepts** (*Begriffe*) rather than
//! alien representations (*Vorstellungen*), consciousness declares *"I think,
//! and thus am I free."*
//!
//! This module executes the entire dialectic of **IV.B**:
//!
//! 1. **Thinking Self-Consciousness** (`IV.¶47–49 [M136–M138]`): Concept vs.
//!    Representation.
//! 2. **Stoicism** (`IV.¶50–54 [M138–M140]`): abstract freedom in pure thought
//!    — whether **on the throne** (Marcus Aurelius) or **in chains**
//!    (Epictetus) — withdrawing from living reality and collapsing into
//!    contentless tautology (`"reasonableness"`) and tedious edification
//!    (*Langeweile*) when asked for a criterion of the true and the good.
//! 3. **Skepticism** (`IV.¶55–62 [M140–M144]`): actualizing the negativity
//!    Stoicism merely conceived, dissolving every fixed determinacy while
//!    falling into **performative self-contradiction** (declaring seeing,
//!    hearing, and ethics null while living by them) and oscillating like
//!    **squabbling contrarious brats** (`A` vs. `B`).
//! 4. **The Unhappy Consciousness** (*Das unglückliche Bewußtsein*,
//!    `IV.¶63–95 [M144–M157]`): internalizing Skepticism's split inside ONE
//!    self divided between the **Unchangeable / Immutable** (*Unwandelbares*)
//!    and the **Changeable / Variable** (*Wandelbares*), traversing its three
//!    concrete orientations toward the incarnate beyond:
//!    - **Phase 1 — Pure Consciousness / Devotion** (*Andacht*, `IV.¶73–77
//!      [M147–M150]`): *"musical mentation"* (*musikalisches Denken*) yearning
//!      for the incarnate beyond, reaching only the **empty grave** (*das Grab
//!      seines Lebens*).
//!    - **Phase 2 — Desire, Work & Giving Thanks** (*Danksagung*, `IV.¶78–83
//!      [M150–M152]`): working upon a **world rendered inviolable** (*geheiligte
//!      Welt*) lent as a *"gift from afar"*, disclaiming agency by giving thanks
//!      — yet discovering that the very act of thanking asserts its own stubborn
//!      particularity!
//!    - **Phase 3 — Ascetic Self-Mortification & the Mediator** (*Vermittler*,
//!      `IV.¶84–95 [M152–M157]`): brooding miserably over its **animal
//!      functions**, then executing a concrete fourfold self-renunciation
//!      (will, property, enjoyment, alien uncomprehended ritual) through the
//!      **Syllogism of the Mediator**, discovering in that authentic surrender
//!      the unity of singular and universal will -> the dawn of **Reason**
//!      ([`RationalCertainty`]): *"consciousness's certainty that in its very
//!      individuality it exists wholly within itself—that it is all reality."*

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerAnderes, FuerSich, InfinityAndSelfRelation, Moment,
    PhenomenologicalTrace, RationalCertainty, ShapeOfConsciousness, Sublate, Syllogism,
    TransitionKind,
};

use crate::mastery_and_servitude::FormativeSelfhood;

// ---------------------------------------------------------------------------
// 1. Emergence of Thinking Self-Consciousness (Denken) — IV.¶47–49 [M136–M138]
// ---------------------------------------------------------------------------

/// Contrast between **Representation** (*Vorstellung*) and **Concept**
/// (*Begriff*) drawn in `IV.¶48 [M137]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CognitiveMode {
    /// Imagery, physical depiction, or matter-of-fact external existence:
    /// consciousness must go out of its way to remind itself that what is
    /// represented is its own representation.
    Representation,
    /// Conceptual thinking: distinct self-inhering being directly evident to
    /// consciousness as no different from itself — *"I think, and thus am I free."*
    Concept,
}

/// Thinking self-consciousness bridging IV.A (`FormativeSelfhood`) into
/// **Stoicism** (`IV.¶47–49 [M136–M138]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinkingSelfConsciousness {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    pub mode: CognitiveMode,
    pub unity_of_form_and_for_self: FuerSich<&'static str>,
}

impl ThinkingSelfConsciousness {
    /// Emerges from [`FormativeSelfhood`] (`IV.¶47 [M136–M137]`):
    /// implicitly (*für uns*), the thinghood shaped in work (`Form`) and
    /// presence-to-self beheld in the Master (`Fürsichsein`) are one and the
    /// same substance — **Thinking** (*Denken*).
    pub fn from_formative_selfhood(selfhood: FormativeSelfhood) -> Self {
        let understanding_truth = selfhood.understanding_truth.clone();
        Self {
            understanding_truth,
            formative_selfhood: Moment::preserve("FormativeSelfhood", selfhood),
            mode: CognitiveMode::Concept,
            unity_of_form_and_for_self: FuerSich::new(
                "I think, and thus am I free: form shaped in work is consciousness itself",
            ),
        }
    }

    /// Returns `true` iff the cognitive mode leaves consciousness directly at
    /// home with itself without needing to remind itself that the object is its
    /// own (`IV.¶48 [M137]`).
    pub const fn is_immediately_at_home_with_self(mode: CognitiveMode) -> bool {
        matches!(mode, CognitiveMode::Concept)
    }
}

impl Sublate<ThinkingSelfConsciousness> for FormativeSelfhood {
    fn sublate(self, _trace: &mut PhenomenologicalTrace) -> ThinkingSelfConsciousness {
        ThinkingSelfConsciousness::from_formative_selfhood(self)
    }
}

impl Sublate<Stoicism> for ThinkingSelfConsciousness {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> Stoicism {
        trace.record(
            Citation::new(BookPart::Ch4SelfConsciousness, 47, 49, 136, 138),
            TransitionKind::Sublation,
            "Thinking Self-Consciousness (Denken)",
            "Immediate unity of being-in-itself (form shaped in labor) and being-for-itself in conceptual thought",
            "Initially grasps this unity only generally as an all-inclusive abstract essence, not yet unfolded into living complexity",
            "Emerges historically as Stoicism: freedom in pure thought indifferent to particular existence",
        );

        Stoicism {
            understanding_truth: self.understanding_truth,
            formative_selfhood: self.formative_selfhood,
            station: SocialStation::InChains,
            withdrawn_into_pure_thought: true,
            natural_existence_left_free: true,
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Stoicism (Stoizismus) — IV.¶50–54 [M138–M140]
// ---------------------------------------------------------------------------

/// Particular external station toward which Stoicism maintains impassive
/// indifference (`IV.¶51 [M138–M139]`): Marcus Aurelius *on the throne* or
/// Epictetus *in chains*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialStation {
    /// Imperial mastery (Marcus Aurelius): does not find its truth in the slave.
    OnTheThrone,
    /// Enslavement (Epictetus): does not find its truth in the master's will.
    InChains,
}

/// Stoicism's reply when pressed for a definite criterion of the true and the
/// good (`IV.¶53 [M139–M140]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoicCriterionAnswer {
    pub question_asked: String,
    pub tautological_formula: &'static str,
    pub uplifting_generalities: &'static [&'static str],
    pub has_determinate_content: bool,
    pub becomes_tedious: bool,
}

/// Immanent contradiction of **Stoicism** (`IV.¶52–54 [M139–M140]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoicContradiction {
    /// Freedom in thought alone is only the *concept* of freedom, not living
    /// freedom: indifferent to natural existence, it leaves particularity intact
    /// outside itself and collapses into contentless tautology and tedium.
    ContentlessAbstractionAndTedium {
        formula: &'static str,
        negation_of_otherness_complete: bool,
    },
}

impl fmt::Display for StoicContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoicContradiction::ContentlessAbstractionAndTedium {
                formula,
                negation_of_otherness_complete,
            } => write!(
                f,
                "Stoicism withdraws from living reality into pure form: asked for a criterion of truth/goodness it offers only '{formula}' (complete_negation={negation_of_otherness_complete}), which yields no definite content and soon becomes tedious"
            ),
        }
    }
}

/// **Stoicism** (*Stoizismus*, `IV.¶50–54 [M138–M140]`):
/// freedom in pure thought — *"be it on the throne or in chains"* — withdrawing
/// from the tumult of existence into abstract impassivity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stoicism {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    pub station: SocialStation,
    pub withdrawn_into_pure_thought: bool,
    /// Because Stoic freedom is indifferent to natural existence, natural
    /// existence is left equally free outside it (`IV.¶52`).
    pub natural_existence_left_free: bool,
}

impl Stoicism {
    /// Demonstrates `IV.¶51 [M138–M139]`: regardless of whether consciousness is
    /// `OnTheThrone` or `InChains`, Stoicism claims equal abstract freedom by
    /// withdrawing into pure thought.
    pub const fn claims_impassive_freedom_in(&self, _station: SocialStation) -> bool {
        self.withdrawn_into_pure_thought
    }

    /// Queries Stoicism for a general criterion of truth or goodness (`IV.¶53 [M139–M140]`).
    ///
    /// Divorced from the multifariousness of things, Stoicism has no content
    /// except what is externally given and can respond only with the contentless
    /// tautology `"The true and the good shall consist of reasonableness"` —
    /// uplifting generalities that **soon become rather tedious** (*Langeweile*).
    pub fn ask_criterion(&self, question: &str) -> StoicCriterionAnswer {
        StoicCriterionAnswer {
            question_asked: question.to_string(),
            tautological_formula: "The true and the good shall consist of reasonableness",
            uplifting_generalities: &["truth", "goodness", "wisdom", "virtue"],
            has_determinate_content: false,
            becomes_tedious: true,
        }
    }
}

impl ShapeOfConsciousness for Stoicism {
    const NAME: &'static str = "Stoicism (Stoizismus)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 50, 54, 138, 140);

    type Certainty = SocialStation;
    type Truth = &'static str;
    type Contradiction = StoicContradiction;
    type Next = Skepticism;

    fn certainty(&self) -> &Self::Certainty {
        &self.station
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let answer = self.ask_criterion("What, then, is good and true?");
        Comparison::Contradiction(StoicContradiction::ContentlessAbstractionAndTedium {
            formula: answer.tautological_formula,
            negation_of_otherness_complete: false,
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let answer = self.ask_criterion("What, then, is good and true?");
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            format!(
                "Freedom in pure thought whether on the throne or in chains; criterion offered: '{}' (tedious={})",
                answer.tautological_formula, answer.becomes_tedious
            ),
            contradiction,
            "Merely abstract withdrawal gives way to Skepticism, which actively realizes the negativity Stoicism only conceived",
        );

        Skepticism::new(self.understanding_truth, self.formative_selfhood)
    }
}

impl Sublate<Skepticism> for Stoicism {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> Skepticism {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// 3. Skepticism (Skeptizismus) — IV.¶55–62 [M140–M144]
// ---------------------------------------------------------------------------

/// One concrete instance of Skepticism's **performative self-contradiction**
/// (`IV.¶60–61 [M142–M143]`): its words deny what its lived actions rely upon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkepticalPerformativeAct {
    pub domain: &'static str,
    pub verbal_denial: &'static str,
    pub lived_action: &'static str,
}

impl SkepticalPerformativeAct {
    /// Returns `true` because words and actions directly contradict one another.
    pub fn contradicts_itself(&self) -> bool {
        !self.verbal_denial.is_empty() && !self.lived_action.is_empty()
    }
}

/// The two poles of the **squabbling contrarious brats** (*Gezänke
/// eigensinniger Jungen*, `IV.¶61 [M143]`): one says `A` when the other says
/// `B`, and `B` when the other says `A`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SquabblePole {
    A,
    B,
}

impl SquabblePole {
    /// Always utters the opposite of whatever was just asserted.
    pub const fn contradict(self) -> Self {
        match self {
            SquabblePole::A => SquabblePole::B,
            SquabblePole::B => SquabblePole::A,
        }
    }
}

/// Models the restless self-contradicting oscillation of **Skepticism**
/// (`IV.¶61 [M143]`): show it consistency and it points out inconsistency;
/// confront it with what it just said and it points out consistency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquabblingChildren {
    pub current_claim: SquabblePole,
    pub self_contradictions_committed: usize,
}

impl SquabblingChildren {
    /// Begins with an initial assertion `A`.
    pub const fn new() -> Self {
        Self {
            current_claim: SquabblePole::A,
            self_contradictions_committed: 0,
        }
    }

    /// Responds to an opponent's claim by contradicting it, thereby
    /// contradicting its own prior stance whenever the opponent mirrors it.
    pub fn respond_to(&mut self, opponent_says: SquabblePole) -> SquabblePole {
        let reply = opponent_says.contradict();
        if reply != self.current_claim {
            self.self_contradictions_committed += 1;
        }
        self.current_claim = reply;
        reply
    }

    /// Runs `rounds` of mutual squabbling, returning `(opponent, skeptic)` pairs.
    pub fn oscillate(&mut self, rounds: usize) -> Vec<(SquabblePole, SquabblePole)> {
        let mut history = Vec::with_capacity(rounds);
        let mut opponent = SquabblePole::A;
        for _ in 0..rounds {
            let reply = self.respond_to(opponent);
            history.push((opponent, reply));
            opponent = reply;
        }
        history
    }
}

impl Default for SquabblingChildren {
    fn default() -> Self {
        Self::new()
    }
}

/// Immanent contradiction of **Skepticism** (`IV.¶59–62 [M142–M144]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkepticalContradiction {
    /// Claims immutable *ataraxia* while living in bewildered empirical
    /// contingency, contradicting its own words with every act and oscillating
    /// like squabbling children.
    PerformativeSelfContradiction {
        contradictions_documented: usize,
        squabble_reversals: usize,
    },
}

impl fmt::Display for SkepticalContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkepticalContradiction::PerformativeSelfContradiction {
                contradictions_documented,
                squabble_reversals,
            } => write!(
                f,
                "Skepticism commits {contradictions_documented} performative self-contradiction(s) and {squabble_reversals} dialectical reversal(s): proclaiming all perception and ethics null while living by them, oscillating between immutable universality and bewildered contingency inside ONE consciousness"
            ),
        }
    }
}

/// **Skepticism** (*Skeptizismus*, `IV.¶55–62 [M140–M144]`):
/// actualizes the negativity Stoicism merely conceived, actively dissolving
/// every fixed determination while plunging into performative self-contradiction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skepticism {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    /// Claimed serenity (*ataraxia*) of thought thinking itself (`IV.¶59`).
    pub claims_ataraxia: bool,
    /// Documented domains in which Skepticism's deeds refute its words (`IV.¶60–61`).
    pub performative_acts: Vec<SkepticalPerformativeAct>,
    /// The "squabbling brats" oscillation (`IV.¶61`).
    pub squabble: SquabblingChildren,
}

impl Skepticism {
    /// Constructs Skepticism from Stoicism's breakdown (`IV.¶55–61`).
    pub fn new(
        understanding_truth: Moment<InfinityAndSelfRelation>,
        formative_selfhood: Moment<FormativeSelfhood>,
    ) -> Self {
        let mut squabble = SquabblingChildren::new();
        squabble.oscillate(4);

        Self {
            understanding_truth,
            formative_selfhood,
            claims_ataraxia: true,
            performative_acts: vec![
                SkepticalPerformativeAct {
                    domain: "Sensuous perception",
                    verbal_denial: "Proclaims the nothingness of seeing, hearing, and so on",
                    lived_action: "All the while is itself seeing, hearing, and acting perceptually",
                },
                SkepticalPerformativeAct {
                    domain: "Ethical conduct",
                    verbal_denial: "Declares ethical principles to be null and void",
                    lived_action: "Empowers those very ethical principles to rule its conduct",
                },
                SkepticalPerformativeAct {
                    domain: "Self-conception",
                    verbal_denial: "Claims immutable, universally self-consistent ataraxia",
                    lived_action: "Acts as a contingent, particular, bewildered empirical life",
                },
            ],
            squabble,
        }
    }

    /// Verifies that every recorded skeptical stance suffers a performative
    /// self-contradiction (`IV.¶60–61`).
    pub fn all_acts_performative_contradictions(&self) -> bool {
        !self.performative_acts.is_empty()
            && self
                .performative_acts
                .iter()
                .all(SkepticalPerformativeAct::contradicts_itself)
    }
}

impl ShapeOfConsciousness for Skepticism {
    const NAME: &'static str = "Skepticism (Skeptizismus)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 55, 62, 140, 144);

    type Certainty = Vec<SkepticalPerformativeAct>;
    type Truth = &'static str;
    type Contradiction = SkepticalContradiction;
    type Next = UnhappyConsciousness;

    fn certainty(&self) -> &Self::Certainty {
        &self.performative_acts
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let count = self
            .performative_acts
            .iter()
            .filter(|a| a.contradicts_itself())
            .count();
        Comparison::Contradiction(SkepticalContradiction::PerformativeSelfContradiction {
            contradictions_documented: count,
            squabble_reversals: self.squabble.self_contradictions_committed,
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            "Active infinite negativity claiming immutable serenity (ataraxia) by dissolving every fixed determinacy",
            contradiction,
            "Both conflicting poles (immutable self-consistency and contingent variability) coalesce inside ONE internally dualized self -> the Unhappy Consciousness",
        );

        UnhappyConsciousness::new(self.understanding_truth, self.formative_selfhood)
    }
}

impl Sublate<UnhappyConsciousness> for Skepticism {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> UnhappyConsciousness {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// 4. The Unhappy Consciousness (Das unglückliche Bewußtsein) — IV.¶63–95 [M144–M157]
// ---------------------------------------------------------------------------

/// The two irreconcilable poles internalized inside the **Unhappy Consciousness**
/// (`IV.¶63–65 [M144–M145]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnhappyPole {
    /// **The Unchangeable / Immutable** (*das Unwandelbare*): simple,
    /// universal, deemed essential yet alien beyond.
    Unchangeable,
    /// **The Changeable / Variable** (*das Wandelbare*): multifarious,
    /// singular, deemed unessential — the pole with which the Unhappy
    /// Consciousness identifies itself.
    Changeable,
}

/// Proof of `IV.¶65 [M145]`: *"in this struggle victory over the enemy is
/// sooner defeat: to have gained the one is to lose whatever was gained in its
/// counterpart."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VictoryIsDefeat {
    pub pole_pursued: UnhappyPole,
    pub opposing_pole_regenerated: UnhappyPole,
    pub peace_attained: bool,
}

/// Paradox of the **Incarnate Immutable** (`IV.¶69–70 [M146–M147]`):
/// taking on the form of a single sensuous actual individual makes the beyond
/// *more* remote, vanished into *"a time long ago and a place far away"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncarnationParadox {
    pub seems_closer_by_incarnation: bool,
    pub opaquely_sensuous_and_intransigent: bool,
    pub vanished_in_time_and_place: &'static str,
    pub hope_fulfilled_in_present: bool,
}

/// Immanent contradiction of the bifurcated **Unhappy Consciousness** (`IV.¶63–72 [M144–M147]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnhappyBifurcationContradiction {
    /// Internally split into Unchangeable and Changeable: every victory is
    /// defeat, and incarnating the immutable leaves it vanished in time and space.
    InternalSplitAndRemoteIncarnation,
}

impl fmt::Display for UnhappyBifurcationContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnhappyBifurcationContradiction::InternalSplitAndRemoteIncarnation => write!(
                f,
                "Consciousness is dualized within itself into Unchangeable essence and Changeable nullity: victory is defeat, and the incarnate beyond vanishes in a time long ago and a place far away"
            ),
        }
    }
}

/// **The Unhappy Consciousness** (*Das unglückliche Bewußtsein*,
/// `IV.¶63–72 [M144–M147]`):
/// brings together inside a single consciousness the two conflicting minds that
/// Skepticism kept apart, initiating its threefold quest for solidarity with
/// the **incarnate immutable** (`IV.¶72`):
///
/// 1. [`Devotion`] (*Andacht* / pure consciousness, `IV.¶73–77`),
/// 2. [`SanctifiedWorkAndGratitude`] (desire, work & giving thanks, `IV.¶78–83`),
/// 3. [`AsceticSelfMortification`] (self-mortification & the **Mediator**
///    syllogism -> [`RationalCertainty`], `IV.¶84–95`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnhappyConsciousness {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    pub essential_pole: UnhappyPole,
    pub self_identified_pole: UnhappyPole,
    pub knows_itself_as_their_unity: bool,
}

impl UnhappyConsciousness {
    /// Enters the Unhappy Consciousness from Skepticism (`IV.¶62–64`).
    pub fn new(
        understanding_truth: Moment<InfinityAndSelfRelation>,
        formative_selfhood: Moment<FormativeSelfhood>,
    ) -> Self {
        Self {
            understanding_truth,
            formative_selfhood,
            essential_pole: UnhappyPole::Unchangeable,
            self_identified_pole: UnhappyPole::Changeable,
            knows_itself_as_their_unity: false,
        }
    }

    /// Executes `IV.¶65 [M145]`: striving to triumph in either pole immediately
    /// regenerates its counterpart — **victory is defeat**.
    pub const fn struggle_for(target: UnhappyPole) -> VictoryIsDefeat {
        let regenerated = match target {
            UnhappyPole::Unchangeable => UnhappyPole::Changeable,
            UnhappyPole::Changeable => UnhappyPole::Unchangeable,
        };
        VictoryIsDefeat {
            pole_pursued: target,
            opposing_pole_regenerated: regenerated,
            peace_attained: false,
        }
    }

    /// Executes `IV.¶69–70 [M146–M147]`: conceiving the immutable as an actual
    /// singular individual makes it opaquely sensuous and already vanished.
    pub const fn incarnate_beyond(&self) -> IncarnationParadox {
        IncarnationParadox {
            seems_closer_by_incarnation: true,
            opaquely_sensuous_and_intransigent: true,
            vanished_in_time_and_place: "a time long ago and a place far away",
            hope_fulfilled_in_present: false,
        }
    }
}

impl ShapeOfConsciousness for UnhappyConsciousness {
    const NAME: &'static str = "Unhappy Consciousness (Das unglückliche Bewußtsein)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 63, 72, 144, 147);

    type Certainty = (UnhappyPole, UnhappyPole);
    type Truth = &'static str;
    type Contradiction = UnhappyBifurcationContradiction;
    type Next = Devotion;

    fn certainty(&self) -> &Self::Certainty {
        &(UnhappyPole::Unchangeable, UnhappyPole::Changeable)
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(UnhappyBifurcationContradiction::InternalSplitAndRemoteIncarnation)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let struggle = Self::struggle_for(UnhappyPole::Unchangeable);
        let incarnation = self.incarnate_beyond();

        trace.record(
            Self::CITATION,
            TransitionKind::Externalization,
            Self::NAME,
            "One self internally split between Unchangeable essence and Changeable nullity, seeking solidarity with the incarnate immutable",
            format!(
                "Victory is defeat (peace_attained={}); incarnate immutable vanishes into '{}' (hope_fulfilled={})",
                struggle.peace_attained,
                incarnation.vanished_in_time_and_place,
                incarnation.hope_fulfilled_in_present
            ),
            "Enters Phase 1 of its threefold quest: Pure Consciousness / Devotion (Andacht)",
        );

        Devotion {
            understanding_truth: self.understanding_truth,
            formative_selfhood: self.formative_selfhood,
            musical_mentation: true,
            reaches_concept: false,
            infinite_longing: FuerAnderes::new(
                "Jumbled clanging of bells and pleasant whiff of incense: pure sentiment yearning for the vanished beyond".to_string(),
            ),
        }
    }
}

impl Sublate<Devotion> for UnhappyConsciousness {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> Devotion {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// Phase 1 of Unhappy Consciousness: Devotion (Andacht) — IV.¶73–77 [M147–M150]
// ---------------------------------------------------------------------------

/// Result of seeking the incarnate immutable through pure feeling / devotion
/// (`IV.¶75–77 [M148–M150]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DevotionSearchResult {
    /// The actual singular beyond has already flown; all consciousness holds
    /// in any present moment is the **empty grave of its life** (*das Grab
    /// seines Lebens*), which as a mere actual thing cannot even be permanently
    /// possessed!
    EmptyGrave {
        essence_has_already_flown: bool,
        grave_can_be_permanently_possessed: bool,
        ready_to_seek_universal_individuality: bool,
    },
}

/// Immanent contradiction of Phase 1 (**Devotion**, `IV.¶73–77 [M147–M150]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DevotionContradiction {
    /// Musical mentation never reaches the Concept; striving to grasp the
    /// sensuous incarnate beyond finds only the empty grave and casts
    /// consciousness back into its own painful self-feeling.
    EmptyGraveAndUnreachedConcept,
}

impl fmt::Display for DevotionContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DevotionContradiction::EmptyGraveAndUnreachedConcept => write!(
                f,
                "Devotion ('musical mentation' of bells and incense) never reaches the Concept; seeking the incarnate immutable as a sensuous singular finds only the empty grave of its life"
            ),
        }
    }
}

/// **Unhappy Consciousness — Phase 1: Pure Feeling / Devotion** (*Andacht*,
/// `IV.¶73–77 [M147–M150]`):
/// stands midway between Stoic abstraction and Skeptical individuality as
/// *"musical mentation"* (*musikalisches Denken*), yearning for the vanished
/// incarnate beyond until it confronts the **empty grave**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Devotion {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    /// *"Jumbled clanging of bells or a pleasant whiff of incense, a sort of
    /// musical mentation"* (`IV.¶75`).
    pub musical_mentation: bool,
    /// Never arrives at the **Concept** (*Begriff*) — the sole objectivity
    /// immanent within thought (`IV.¶75`).
    pub reaches_concept: bool,
    pub infinite_longing: FuerAnderes<String>,
}

impl Devotion {
    /// Searches for the incarnate immutable as an actual sensuous individual
    /// (`IV.¶76–77 [M149–M150]`): finds only the **empty grave**!
    pub const fn seek_incarnate_immutable(&self) -> DevotionSearchResult {
        DevotionSearchResult::EmptyGrave {
            essence_has_already_flown: true,
            grave_can_be_permanently_possessed: false,
            ready_to_seek_universal_individuality: true,
        }
    }
}

impl ShapeOfConsciousness for Devotion {
    const NAME: &'static str = "Unhappy Consciousness I: Devotion (Andacht)";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 73, 77, 147, 150);

    type Certainty = FuerAnderes<String>;
    type Truth = &'static str;
    type Contradiction = DevotionContradiction;
    type Next = SanctifiedWorkAndGratitude;

    fn certainty(&self) -> &Self::Certainty {
        &self.infinite_longing
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(DevotionContradiction::EmptyGraveAndUnreachedConcept)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let search = self.seek_incarnate_immutable();
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            "Pure inner feeling ('musical mentation' of bells and incense) longing for union with the incarnate immutable",
            format!("{contradiction} -> {search:?}"),
            "Feeling itself as an actual self-sentient individual returns consciousness to Phase 2: Desire, Work, and Giving Thanks",
        );

        SanctifiedWorkAndGratitude {
            understanding_truth: self.understanding_truth,
            formative_selfhood: self.formative_selfhood,
            world: SanctifiedWorld {
                inconsequential_side: "Mutable external actuality to be worked upon",
                inviolable_side: "World rendered inviolable (geheiligte Welt): incarnation of the universal immutable",
            },
            capabilities_as_gift_from_afar: true,
            gratitude_acts: Vec::new(),
        }
    }
}

impl Sublate<SanctifiedWorkAndGratitude> for Devotion {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SanctifiedWorkAndGratitude {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// Phase 2 of Unhappy Consciousness: Desire, Work & Giving Thanks — IV.¶78–83 [M150–M152]
// ---------------------------------------------------------------------------

/// Actual reality broken in two (`IV.¶79 [M150]`): inconsequential on one
/// side, yet a **world rendered inviolable** (*geheiligte Welt*) on the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanctifiedWorld {
    pub inconsequential_side: &'static str,
    pub inviolable_side: &'static str,
}

/// The devastating irony of **Giving Thanks** (*Danksagung*, `IV.¶82–83 [M151–M152]`):
/// even while disclaiming its own agency and crediting the immutable's gift,
/// consciousness *actually* willed, worked, and enjoyed — and the very act of
/// thanking is its own particular action, doing even *more* than the immutable!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GratitudeIrony {
    pub task_performed: String,
    pub immutable_sacrificed_surface: bool,
    pub renunciation_claimed_by_thanks: bool,
    pub consciousness_actually_willed_and_enjoyed: bool,
    pub thanking_asserts_stubborn_particularity: bool,
    pub self_deception_exposed: bool,
}

/// Immanent contradiction of Phase 2 (**Desire, Work & Giving Thanks**,
/// `IV.¶78–83 [M150–M152]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GratitudeContradiction {
    /// Giving thanks fails to extinguish particularity: consciousness refuses
    /// to be deceived by its own verbal renunciation because thanking itself is
    /// its own particular deed.
    ThankingAssertsStubbornParticularity { acts_performed: usize },
}

impl fmt::Display for GratitudeContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GratitudeContradiction::ThankingAssertsStubbornParticularity { acts_performed } => write!(
                f,
                "After {acts_performed} act(s) of labor and giving thanks: disclaiming agency as a 'gift from afar' still reflects back into singular individuality, for willing, working, enjoying, and thanking are consciousness's own stubbornly particular deeds"
            ),
        }
    }
}

/// **Unhappy Consciousness — Phase 2: Desire, Work, and Giving Thanks**
/// (*Danksagung*, `IV.¶78–83 [M150–M152]`):
/// works upon a sanctified world lent as a *"gift from afar"* by the immutable
/// and renounces credit by giving thanks — only to unmask its own particularity
/// in the very act of thanking!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanctifiedWorkAndGratitude {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    pub world: SanctifiedWorld,
    /// Attributes its own active capacities to a *"gift from afar"*
    /// (*eine fremde Gabe*, `IV.¶80`).
    pub capabilities_as_gift_from_afar: bool,
    pub gratitude_acts: Vec<GratitudeIrony>,
}

impl SanctifiedWorkAndGratitude {
    /// Works upon the sanctified world, enjoys its fruit, and attempts to
    /// efface its own agency by **giving thanks** (`IV.¶80–83 [M150–M152]`).
    ///
    /// Executes Hegel's exact reversal: the immutable surrenders only something
    /// superficial (its incarnate surface), whereas the individual claims to
    /// surrender its essential agency — yet the very act of thanking proves
    /// consciousness's own independent willing and exposes the deception!
    pub fn labor_and_give_thanks(&mut self, task: &str) -> GratitudeIrony {
        let irony = GratitudeIrony {
            task_performed: task.to_string(),
            immutable_sacrificed_surface: true,
            renunciation_claimed_by_thanks: true,
            consciousness_actually_willed_and_enjoyed: true,
            thanking_asserts_stubborn_particularity: true,
            self_deception_exposed: true,
        };
        self.gratitude_acts.push(irony.clone());
        irony
    }
}

impl ShapeOfConsciousness for SanctifiedWorkAndGratitude {
    const NAME: &'static str = "Unhappy Consciousness II: Sanctified Work and Giving Thanks";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 78, 83, 150, 152);

    type Certainty = SanctifiedWorld;
    type Truth = &'static str;
    type Contradiction = GratitudeContradiction;
    type Next = AsceticSelfMortification;

    fn certainty(&self) -> &Self::Certainty {
        &self.world
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(GratitudeContradiction::ThankingAssertsStubbornParticularity {
            acts_performed: self.gratitude_acts.len(),
        })
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        if self.gratitude_acts.is_empty() {
            self.labor_and_give_thanks("Tilling and enjoying the sanctified world");
        }
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            "Works on a world rendered inviolable ('gift from afar') and disclaims credit via Giving Thanks (Danksagung)",
            contradiction,
            "Refusing to be deceived by verbal gratitude, consciousness exposes the enemy in his truest form — entering Phase 3: Ascetic Self-Mortification and the Mediator",
        );

        AsceticSelfMortification {
            understanding_truth: self.understanding_truth,
            formative_selfhood: self.formative_selfhood,
            animal_function_fixations: Vec::new(),
            enemy_regenerated_in_defeat: true,
            brooding_and_impoverished: true,
        }
    }
}

impl Sublate<AsceticSelfMortification> for SanctifiedWorkAndGratitude {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> AsceticSelfMortification {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// Phase 3 of Unhappy Consciousness: Self-Mortification & Mediator — IV.¶84–95 [M152–M157]
// ---------------------------------------------------------------------------

/// Result of attempting to defeat singular individuality by attacking its
/// **animal functions** (`IV.¶87 [M153–M154]`): obsessing over them makes the
/// basest trivia what matters most, regenerating the enemy in every defeat!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsceticLoopResult {
    pub animal_function: &'static str,
    pub becomes_what_matters_most: bool,
    pub enemy_regenerated: bool,
    pub feels_forever_defiled: bool,
    pub personality_description: &'static str,
}

/// Concrete fourfold **Self-Renunciation** carried out through the **Mediator**
/// (`IV.¶90–91 [M154–M155]`): unlike deceptive verbal gratitude, authentic
/// sacrifice actually relinquishes inner will, external property, enjoyment,
/// and self-chosen intelligibility.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfRenunciation {
    /// Surrenders freedom of decision / will (and guilt) to the Mediator's
    /// counsel (*Rat*, `IV.¶90`).
    pub surrendered_will_and_decision: bool,
    /// Disowns external possessions acquired by toil (`IV.¶90`).
    pub surrendered_property: bool,
    /// Abjures enjoyment via **fasting and penance** (*Fasten und Kasteiungen*, `IV.¶90`).
    pub abjured_enjoyment_via_fasting_and_penance: bool,
    /// Lets itself be moved by an alien tongue / activities it does not
    /// understand — exchanging self-purpose for *"alien gibberish"* (`IV.¶90–91`).
    pub performed_alien_uncomprehended_ritual: bool,
}

impl SelfRenunciation {
    /// Constructs a complete, authenticated fourfold sacrifice (`IV.¶90–91`).
    pub const fn complete_sacrifice() -> Self {
        Self {
            surrendered_will_and_decision: true,
            surrendered_property: true,
            abjured_enjoyment_via_fasting_and_penance: true,
            performed_alien_uncomprehended_ritual: true,
        }
    }

    /// Constructs a merely verbal / partial renunciation (like Phase 2's
    /// gratitude) that holds onto property, decision, or self-purpose (`IV.¶91`).
    pub const fn deceptive_verbal_only() -> Self {
        Self {
            surrendered_will_and_decision: false,
            surrendered_property: false,
            abjured_enjoyment_via_fasting_and_penance: false,
            performed_alien_uncomprehended_ritual: false,
        }
    }

    /// Returns `true` iff all four moments of `IV.¶90–91` are genuinely carried
    /// out, turning immediate self-consciousness into a *thing* (*Ding*) and
    /// eliminating the deception of merely heartfelt gratitude.
    pub const fn is_authentic_sacrifice(&self) -> bool {
        self.surrendered_will_and_decision
            && self.surrendered_property
            && self.abjured_enjoyment_via_fasting_and_penance
            && self.performed_alien_uncomprehended_ritual
    }
}

/// The **Mediator / Minister** (*Vermittler / Diener*, `IV.¶89–94 [M154–M156]`):
/// the conscious middle term of the syllogism connecting the Unchangeable
/// essence with the wretched singular consciousness, receiving its concrete
/// sacrifice and pronouncing implicit absolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mediator {
    pub role: &'static str,
    pub gives_counsel: bool,
    pub represents_both_extremes: bool,
}

impl Mediator {
    /// Instantiates the mediating minister/priest (`IV.¶89–90`).
    pub const fn minister() -> Self {
        Self {
            role: "Intermediator / Minister (Vermittler / Diener)",
            gives_counsel: true,
            represents_both_extremes: true,
        }
    }

    /// Evaluates the **Syllogism of the Mediator** (`IV.¶89–95 [M154–M157]`):
    /// `Syllogism<ImmutableEssence, Mediator, SingularConsciousness>`.
    pub fn mediate_syllogism(
        self,
        sacrifice: &SelfRenunciation,
    ) -> MediationOutcome {
        let syllogism = Syllogism::new(
            AnSich::new("Unchangeable Universal Essence"),
            self,
            FuerSich::new("Wretched Singular Consciousness"),
        );

        syllogism.mediate(|universal, mediator, singular| {
            if !sacrifice.is_authentic_sacrifice() {
                return MediationOutcome::DeceptiveRenunciationRemaining {
                    reason: "Without actual surrender of will, property, enjoyment, and self-purpose, deception persists: consciousness still clings to its particular identity",
                };
            }

            MediationOutcome::AbsolutionAndUniversalWill {
                syllogism_summary: format!(
                    "({}) <-- [{}] --> ({}): authentic sacrifice turns singular I into a thing, simultaneously affirming the will as universal will",
                    universal.implicit(),
                    mediator.role,
                    singular.explicit()
                ),
                i_alienated_into_thing: true,
                universal_will_affirmed: true,
                action_is_individual_and_universal: true,
            }
        })
    }
}

/// Outcome of closing the **Syllogism of the Mediator** (`IV.¶91–95 [M155–M157]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediationOutcome {
    /// Partial or merely verbal sacrifice fails to overcome self-deception (`IV.¶91`).
    DeceptiveRenunciationRemaining { reason: &'static str },
    /// Authentic fourfold sacrifice implicitly absolves wretchedness (`IV.¶92–95`):
    /// surrendering particular will simultaneously affirms the **universal will**
    /// (*allgemeiner Wille*), dawning as **Reason**!
    AbsolutionAndUniversalWill {
        syllogism_summary: String,
        i_alienated_into_thing: bool,
        universal_will_affirmed: bool,
        action_is_individual_and_universal: bool,
    },
}

/// Immanent contradiction of Phase 3 (**Ascetic Self-Mortification**,
/// `IV.¶84–88 [M152–M154]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsceticContradiction {
    /// Brooding over animal functions regenerates the enemy in every defeat;
    /// only concrete surrender through the Mediator's syllogism turns negative
    /// self-obliteration into positive unity with universal will.
    BroodingRegeneratesEnemyUntilMediatedSurrender { fixations_count: usize },
}

impl fmt::Display for AsceticContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AsceticContradiction::BroodingRegeneratesEnemyUntilMediatedSurrender {
                fixations_count,
            } => write!(
                f,
                "Fixating on {fixations_count} animal function(s) traps consciousness brooding over itself, as miserable as it is pitiably impoverished; only concrete fourfold surrender through the Mediator turns self-negation into universal will"
            ),
        }
    }
}

/// **Unhappy Consciousness — Phase 3: Ascetic Self-Mortification and the
/// Mediator** (`IV.¶84–95 [M152–M157]`):
/// culminates Chapter IV by bridging wretched ascetic self-brooding through the
/// **Syllogism of the Mediator** into **Reason** ([`RationalCertainty`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsceticSelfMortification {
    pub understanding_truth: Moment<InfinityAndSelfRelation>,
    pub formative_selfhood: Moment<FormativeSelfhood>,
    pub animal_function_fixations: Vec<&'static str>,
    pub enemy_regenerated_in_defeat: bool,
    pub brooding_and_impoverished: bool,
}

impl AsceticSelfMortification {
    /// Obsesses over one of its **animal functions** (*tierische Funktionen*,
    /// `IV.¶87 [M153–M154]`), proving that attacking bodily particularity makes
    /// the basest trivia what matters most and regenerates the enemy in defeat.
    pub fn mortify_animal_function(&mut self, function: &'static str) -> AsceticLoopResult {
        self.animal_function_fixations.push(function);
        self.enemy_regenerated_in_defeat = true;
        self.brooding_and_impoverished = true;

        AsceticLoopResult {
            animal_function: function,
            becomes_what_matters_most: true,
            enemy_regenerated: true,
            feels_forever_defiled: true,
            personality_description:
                "a personality impacted within itself and its piddling activity, brooding away over itself, as miserable as it is pitiably impoverished",
        }
    }

    /// Submits a concrete [`SelfRenunciation`] to the [`Mediator`] (`IV.¶89–95`).
    pub fn surrender_through_mediator(&self, sacrifice: &SelfRenunciation) -> MediationOutcome {
        Mediator::minister().mediate_syllogism(sacrifice)
    }
}

impl ShapeOfConsciousness for AsceticSelfMortification {
    const NAME: &'static str = "Unhappy Consciousness III: Ascetic Self-Mortification & Mediator";
    const CITATION: Citation = Citation::new(BookPart::Ch4SelfConsciousness, 84, 95, 152, 157);

    type Certainty = Vec<&'static str>;
    type Truth = &'static str;
    type Contradiction = AsceticContradiction;
    type Next = RationalCertainty;

    fn certainty(&self) -> &Self::Certainty {
        &self.animal_function_fixations
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            AsceticContradiction::BroodingRegeneratesEnemyUntilMediatedSurrender {
                fixations_count: self.animal_function_fixations.len(),
            },
        )
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // Phase 3a: Obsession with animal functions (IV.¶84–88).
        if self.animal_function_fixations.is_empty() {
            self.mortify_animal_function("eating and bodily appetites");
            self.mortify_animal_function("unbidden sensuous impulses");
        }

        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        // Phase 3b: Concrete fourfold sacrifice through the Syllogism of the Mediator (IV.¶89–95).
        let sacrifice = SelfRenunciation::complete_sacrifice();
        let outcome = self.surrender_through_mediator(&sacrifice);

        let (summary, singular_will_surrendered) = match outcome {
            MediationOutcome::AbsolutionAndUniversalWill {
                syllogism_summary,
                universal_will_affirmed,
                ..
            } => (syllogism_summary, universal_will_affirmed),
            MediationOutcome::DeceptiveRenunciationRemaining { reason } => (reason.to_string(), false),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Reconciliation,
            Self::NAME,
            "Views its actual reality as nullity, brooding over animal functions, then executes concrete fourfold sacrifice (will, property, enjoyment, alien ritual) via the Mediator",
            contradiction,
            format!(
                "{summary} -> Dawning of Reason: consciousness's certainty that in its very individuality it exists wholly within itself — that it is all reality (IV.¶95 [M157])"
            ),
        );

        let labor_formed_selfhood = self.formative_selfhood.get().all_three_moments_realized();

        RationalCertainty {
            understanding_truth: self.understanding_truth,
            labor_formed_selfhood,
            singular_will_surrendered,
            category_certainty_of_all_reality: FuerSich::new(
                "Reason (Vernunft): consciousness's certainty that in its very individuality it exists wholly within itself — that it is all reality (IV.¶95 [M157])".to_string(),
            ),
        }
    }
}

impl Sublate<RationalCertainty> for AsceticSelfMortification {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> RationalCertainty {
        self.experience(trace)
    }
}

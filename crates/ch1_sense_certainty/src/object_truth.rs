//! # Stage 1 — Truth in the Object: `Now`, `Here`, and Language (`I.6–11`, `[M70–M72]`)
//!
//! Having split internally into essential `Object` and unessential `Knowing` (`I.5`),
//! sense-certainty's object is now tested *immanently* — as it exists within
//! sense-certainty itself (`I.6`, `[M70–M71]`) — in the twofold form of the
//! *This* (`das Diese`):
//!
//! - **The `Now` experiment (`I.7–8`, `[M71–M72]`)**: *"Now is night"* is written
//!   down (a truth loses nothing by being recorded or preserved). Inspected at
//!   noon, the recorded truth has **gone stale** (*schal geworden*). Yet the
//!   `Now` itself endures through negation of night and day as a **mediated
//!   simplicity** — a **universal** (*ein Allgemeines*): neither this nor that,
//!   a "non-this", yet indifferently both.
//! - **Language as the more truthful (`I.9`, `[M72]`)**: Even when we attempt to
//!   utter the sensuous singular (*Meinen*), we say `"this"` or `"It is"` — the
//!   universal. In speaking, we directly refute what we mean (*die Sprache ist
//!   das Wahrhaftere*).
//! - **The `Here` experiment (`I.10`, `[M72]`)**: *"Here is a tree"*; no sooner
//!   do I turn around than it vanishes into its contrary: *"Here isn't a tree,
//!   but a house."* The `Here` itself endures indifferently as a universal.
//! - **Mediated pure being (`I.11`, `[M72]`)**: Sheer being remains only as
//!   abstract, mediated universal; private *Meinen* alone still resists, forcing
//!   the reversal into the `I` (`I.12`).

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, DeterminateNegation, MethodOfExperience, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, SpeculativeProposition, Sublate, TransitionKind,
};

use crate::immediacy::{EssenceSplit, SheerBeing};
use crate::meaning_in_i::MeaningInTheI;

/// Hegel's explicit definition of the **Universal** (*das Allgemeine*, `I.8`, `[M72]`):
///
/// *"A simplex entity of this sort, existing via negation, as neither this nor
/// that but as a 'non-this,' and which nonetheless is this or that indifferently,
/// is what we call a universal."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Universal {
    /// Name of the mediated simplicity (`"Now"`, `"Here"`, `"I"`, `"This"`).
    pub name: &'static str,
    /// Remains simple (*einfach*) despite mediation.
    pub simplex: bool,
    /// Exists via negation — as a `"non-this"` (*ein Nicht-dieses*).
    pub mediated_by_negation: bool,
    /// Concrete determinations to which it remains utterly indifferent (*gleichgültig*).
    pub indifferent_instances: Vec<String>,
}

impl Universal {
    /// Constructs a mediated universal indifferent to the listed concrete instances (`I.8`).
    pub fn new(name: &'static str, instances: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            name,
            simplex: true,
            mediated_by_negation: true,
            indifferent_instances: instances.into_iter().map(Into::into).collect(),
        }
    }

    /// Returns `true` if this universal satisfies Hegel's exact criteria at `I.8`:
    /// simplex, mediated through negation, and indifferent across multiple instances.
    pub fn is_mediated_simplicity(&self) -> bool {
        self.simplex && self.mediated_by_negation && self.indifferent_instances.len() >= 2
    }
}

impl fmt::Display for Universal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Universal<{}> (simplex, non-this, indifferent to [{}])",
            self.name,
            self.indifferent_instances.join(", ")
        )
    }
}

/// Sensuous temporal determination claimed as the content of `Now` (`I.7–8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemporalContent {
    Night,
    Noon,
    Day,
    Other(&'static str),
}

impl fmt::Display for TemporalContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemporalContent::Night => f.write_str("night"),
            TemporalContent::Noon => f.write_str("noon"),
            TemporalContent::Day => f.write_str("day"),
            TemporalContent::Other(s) => f.write_str(s),
        }
    }
}

/// Immediate temporal certainty: *"Now is `<content>`"* (`I.7`, `[M71]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmediateNow {
    pub content: TemporalContent,
}

impl ImmediateNow {
    /// Asserts an immediate temporal truth, e.g., `"Now is night"` (`I.7`).
    pub const fn new(content: TemporalContent) -> Self {
        Self { content }
    }

    /// Records the immediate truth in writing (`I.7`, `[M71]`):
    /// *"A truth can lose nothing by being recorded any more than by being retained."*
    pub const fn write_down(self) -> WrittenNowTruth {
        WrittenNowTruth {
            recorded: self.content,
            preserved_intact: true,
        }
    }
}

/// A written-down temporal assertion (`I.7`, `[M71]`), preserved (*aufbewahrt*)
/// so it can be re-examined at another time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrittenNowTruth {
    pub recorded: TemporalContent,
    pub preserved_intact: bool,
}

impl WrittenNowTruth {
    /// Looks again at the recorded truth at `observed_at` (`I.7–8`, `[M71–M72]`).
    ///
    /// Inspecting `"Now is night"` at `TemporalContent::Noon` reveals that the
    /// recorded truth has **gone stale** (*schal geworden*), proving that `Now`
    /// endures only as a mediated [`UniversalNow`].
    pub fn inspect_at(self, observed_at: TemporalContent) -> NowTestOutcome {
        if self.recorded != observed_at {
            let universal = UniversalNow {
                negated_instances: vec![self.recorded, observed_at],
                universal: Universal::new(
                    "Now",
                    [self.recorded.to_string(), observed_at.to_string()],
                ),
            };
            NowTestOutcome::GoneStale(StaleTruth {
                recorded: self.recorded,
                observed_at,
                universal_now: universal,
            })
        } else {
            NowTestOutcome::StillTemporarilyMatches {
                recorded: self.recorded,
            }
        }
    }
}

/// Result of inspecting a written-down `Now` assertion (`I.7–8`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NowTestOutcome {
    /// The recorded truth (`"Now is night"`) has gone stale (*schal geworden*) at `observed_at`.
    GoneStale(StaleTruth),
    /// Inspected at the identical time before temporal shift occurred.
    StillTemporarilyMatches { recorded: TemporalContent },
}

/// A written truth that has **gone stale** (*schal geworden*, `I.7–8`, `[M71–M72]`),
/// disclosing `Now` as a mediated universal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleTruth {
    pub recorded: TemporalContent,
    pub observed_at: TemporalContent,
    pub universal_now: UniversalNow,
}

impl fmt::Display for StaleTruth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Written truth 'Now is {}' inspected at {} has gone stale (schal geworden) -> {}",
            self.recorded, self.observed_at, self.universal_now
        )
    }
}

/// The determinate result of the `Now` dialectic (`I.8`, `[M72]`):
/// `Now` preserves itself through the negation of night and day alike — neither
/// night nor day, yet indifferently both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversalNow {
    pub negated_instances: Vec<TemporalContent>,
    pub universal: Universal,
}

impl UniversalNow {
    /// Verifies that `Now` is neither any single time nor destroyed by change,
    /// persisting indifferently across negated temporal instances (`I.8`).
    pub fn is_neither_yet_indifferently_both(&self) -> bool {
        self.universal.is_mediated_simplicity() && self.negated_instances.len() >= 2
    }
}

impl fmt::Display for UniversalNow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.universal)
    }
}

impl DeterminateNegation for ImmediateNow {
    type Negated = UniversalNow;

    /// Determinately negates immediate `Now` via the canonical `Night -> Noon`
    /// (or contrasting temporal) test (`I.7–8`).
    fn determinate_negate(self) -> Self::Negated {
        let contrasting = match self.content {
            TemporalContent::Night => TemporalContent::Noon,
            TemporalContent::Noon | TemporalContent::Day => TemporalContent::Night,
            TemporalContent::Other(_) => TemporalContent::Noon,
        };
        match self.write_down().inspect_at(contrasting) {
            NowTestOutcome::GoneStale(stale) => stale.universal_now,
            NowTestOutcome::StillTemporarilyMatches { recorded } => UniversalNow {
                negated_instances: vec![recorded, TemporalContent::Day],
                universal: Universal::new("Now", [recorded.to_string(), "day".to_string()]),
            },
        }
    }
}

/// Sensuous spatial determination claimed as the content of `Here` (`I.10`, `[M72]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialContent {
    Tree,
    House,
    Other(&'static str),
}

impl fmt::Display for SpatialContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpatialContent::Tree => f.write_str("a tree"),
            SpatialContent::House => f.write_str("a house"),
            SpatialContent::Other(s) => f.write_str(s),
        }
    }
}

/// Immediate spatial certainty: *"Here is `<content>`"* (`I.10`, `[M72]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmediateHere {
    pub content: SpatialContent,
}

impl ImmediateHere {
    /// Asserts an immediate spatial truth, e.g., `"Here is a tree"` (`I.10`).
    pub const fn new(content: SpatialContent) -> Self {
        Self { content }
    }

    /// Turns around (*Ich wende mich um*, `I.10`, `[M72]`):
    /// `"Here is a tree"` immediately vanishes into `"Here isn't a tree, but a house"`.
    pub fn turn_around(self, new_view: SpatialContent) -> HereTestOutcome {
        if self.content != new_view {
            let universal = UniversalHere {
                negated_instances: vec![self.content, new_view],
                universal: Universal::new(
                    "Here",
                    [self.content.to_string(), new_view.to_string()],
                ),
            };
            HereTestOutcome::TurnedIntoContrary {
                vanished: self.content,
                contrary: new_view,
                universal_here: universal,
            }
        } else {
            HereTestOutcome::UnchangedView { view: self.content }
        }
    }
}

/// Outcome of turning around during the `Here` experiment (`I.10`, `[M72]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HereTestOutcome {
    /// The first truth vanished and turned into its contrary (`"Here isn't a tree, but a house"`).
    TurnedIntoContrary {
        vanished: SpatialContent,
        contrary: SpatialContent,
        universal_here: UniversalHere,
    },
    /// Consciousness did not turn to a different spatial content.
    UnchangedView { view: SpatialContent },
}

/// The determinate result of the `Here` dialectic (`I.10`, `[M72]`):
/// `Here` abides despite the vanishing of tree and house alike, indifferent to both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversalHere {
    pub negated_instances: Vec<SpatialContent>,
    pub universal: Universal,
}

impl UniversalHere {
    /// Verifies that `Here` abides indifferently across vanishing spatial contents (`I.10`).
    pub fn abides_indifferently(&self) -> bool {
        self.universal.is_mediated_simplicity() && self.negated_instances.len() >= 2
    }
}

impl fmt::Display for UniversalHere {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.universal)
    }
}

impl DeterminateNegation for ImmediateHere {
    type Negated = UniversalHere;

    /// Determinately negates immediate `Here` via the canonical `Tree -> House`
    /// turn-around (`I.10`).
    fn determinate_negate(self) -> Self::Negated {
        let contrary = match self.content {
            SpatialContent::Tree => SpatialContent::House,
            SpatialContent::House => SpatialContent::Tree,
            SpatialContent::Other(_) => SpatialContent::House,
        };
        match self.turn_around(contrary) {
            HereTestOutcome::TurnedIntoContrary { universal_here, .. } => universal_here,
            HereTestOutcome::UnchangedView { view } => UniversalHere {
                negated_instances: vec![view, SpatialContent::House],
                universal: Universal::new("Here", [view.to_string(), "a house".to_string()]),
            },
        }
    }
}

/// Words by which sense-certainty attempts to utter the singular, all of which
/// belong inherently to the universal (`I.9`, `I.14`, `[M72–M73]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniversalWord {
    This,
    ItIs,
    Now,
    Here,
    I,
}

impl UniversalWord {
    /// Exact spoken expression.
    pub const fn lexeme(self) -> &'static str {
        match self {
            UniversalWord::This => "this",
            UniversalWord::ItIs => "It is",
            UniversalWord::Now => "now",
            UniversalWord::Here => "here",
            UniversalWord::I => "I",
        }
    }

    /// The universal meaning that language inevitably expresses (`I.9`, `I.14`).
    pub const fn expressed_universal(self) -> &'static str {
        match self {
            UniversalWord::This => "the universal This (all thises)",
            UniversalWord::ItIs => "being at large (Sein überhaupt)",
            UniversalWord::Now => "the universal Now (all nows)",
            UniversalWord::Here => "the universal Here (all heres)",
            UniversalWord::I => "the universal I (all I's)",
        }
    }
}

/// Attempt to voice a privately meant sensuous singular (`I.9`, `[M72]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtteranceAttempt {
    pub meant_singular: &'static str,
    pub spoken_word: UniversalWord,
}

/// Immediate self-refutation of private *Meinen* by language (`I.9`, `[M72]`):
/// *"It is language, as we see, that's the more truthful; in speaking, we
/// ourselves directly refute what we thus mean."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefutedMeaning {
    pub meant_singular: &'static str,
    pub spoken_lexeme: &'static str,
    pub expressed_universal: &'static str,
    /// Speculative recoil showing the claimed singular passing immediately into universality.
    pub speculative_recoil: SpeculativeProposition<&'static str, &'static str>,
}

impl UtteranceAttempt {
    /// Constructs an attempt to say a privately meant singular via `spoken_word`.
    pub const fn new(meant_singular: &'static str, spoken_word: UniversalWord) -> Self {
        Self {
            meant_singular,
            spoken_word,
        }
    }

    /// Speaks the word: language immediately refutes private *Meinen* and utters
    /// the universal instead (`I.9`, `[M72]`).
    pub fn speak(self) -> RefutedMeaning {
        let prop = SpeculativeProposition::new(
            self.meant_singular,
            self.spoken_word.expressed_universal(),
            "In uttering 'this', language directly refutes private meaning (Meinen) into the universal.",
        )
        .recoil();

        RefutedMeaning {
            meant_singular: self.meant_singular,
            spoken_lexeme: self.spoken_word.lexeme(),
            expressed_universal: self.spoken_word.expressed_universal(),
            speculative_recoil: prop,
        }
    }
}

impl RefutedMeaning {
    /// Confirms that speaking refuted private meaning (*die Sprache ist das Wahrhaftere*, `I.9`).
    pub fn meaning_refuted_by_language(&self) -> bool {
        self.meant_singular != self.expressed_universal
            && self.speculative_recoil.subject == self.expressed_universal
    }
}

impl fmt::Display for RefutedMeaning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Meant '{}', spoke '{}' -> expressed {} (language refutes Meinen)",
            self.meant_singular, self.spoken_lexeme, self.expressed_universal
        )
    }
}

/// Result of Stage 1 for pure being (`I.11`, `[M72]`):
///
/// Sheer being remains the essence, *not* in immediacy, but as being to which
/// negation and mediation are indispensable — abstract, pure universal — leaving
/// private *Meinen* alone opposed to the contentually indifferent `Now` and `Here`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediatedPureBeing {
    pub universal_now: Moment<UniversalNow>,
    pub universal_here: Moment<UniversalHere>,
    pub negation_indispensable: bool,
    pub private_meaning_resists_universal: bool,
}

/// Immanent contradiction of Stage 1 (`I.6–11`, `[M70–M72]`):
/// the Object, posited as immediate singular essence, proves to be a mediated
/// universal in both its temporal (`Now`) and spatial (`Here`) forms, while
/// language itself immediately refutes private meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectContradiction {
    pub now_stale: StaleTruth,
    pub here_contrary: String,
    pub language_refutation: RefutedMeaning,
}

impl fmt::Display for ObjectContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}; {}; {}",
            self.now_stale, self.here_contrary, self.language_refutation
        )
    }
}

/// Stage 1 Shape of Consciousness: **Truth Posited in the Object** (`I.6–11`, `[M70–M72]`).
///
/// Tests sense-certainty's own claim (`I.5–6`) that the Object is the immediate,
/// unmediated essence by asking *"What is this 'This'?"* in its twofold form as
/// `Now` (`"Now is night"`) and `Here` (`"Here is a tree"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectAsEssence {
    method: Moment<MethodOfExperience>,
    sheer_being: Moment<SheerBeing>,
    essence_split: EssenceSplit,
    immediate_now: ImmediateNow,
    immediate_here: ImmediateHere,
}

impl ObjectAsEssence {
    /// Enters Stage 1 directly from the split discovered in `ImmediateSenseCertainty` (`I.5–6`).
    pub fn from_essence_split(
        method: Moment<MethodOfExperience>,
        sheer_being: Moment<SheerBeing>,
        essence_split: EssenceSplit,
    ) -> Self {
        Self {
            method,
            sheer_being,
            essence_split,
            immediate_now: ImmediateNow::new(TemporalContent::Night),
            immediate_here: ImmediateHere::new(SpatialContent::Tree),
        }
    }

    /// Returns the immediate `Now` claim currently held by Stage 1 (`"Now is night"`).
    pub const fn immediate_now(&self) -> ImmediateNow {
        self.immediate_now
    }

    /// Returns the immediate `Here` claim currently held by Stage 1 (`"Here is a tree"`).
    pub const fn immediate_here(&self) -> ImmediateHere {
        self.immediate_here
    }

    /// Runs the `Now` experiment (`I.7–8`): writes down `"Now is night"` and
    /// inspects it at noon.
    pub fn test_now_at_noon(&self) -> NowTestOutcome {
        self.immediate_now
            .write_down()
            .inspect_at(TemporalContent::Noon)
    }

    /// Runs the `Here` experiment (`I.10`): turns around from `"Here is a tree"`
    /// to `"Here is a house"`.
    pub fn test_here_turn_around(&self) -> HereTestOutcome {
        self.immediate_here.turn_around(SpatialContent::House)
    }

    /// Runs the language test (`I.9`): tries to utter the meant sensuous singular `"this"`.
    pub fn test_language_utterance(&self) -> RefutedMeaning {
        UtteranceAttempt::new("this singular sensuous object", UniversalWord::This).speak()
    }
}

impl ShapeOfConsciousness for ObjectAsEssence {
    const NAME: &'static str = "Stage 1: Truth in the Object (Der Gegenstand als das Wesen)";
    const CITATION: Citation = Citation::new(BookPart::Ch1SenseCertainty, 6, 11, 70, 72);

    type Certainty = EssenceSplit;
    type Truth = MediatedPureBeing;
    type Contradiction = ObjectContradiction;
    type Next = MeaningInTheI;

    fn certainty(&self) -> &Self::Certainty {
        &self.essence_split
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let now_stale = match self.test_now_at_noon() {
            NowTestOutcome::GoneStale(stale) => stale,
            NowTestOutcome::StillTemporarilyMatches { .. } => return Comparison::Corresponds,
        };

        let here_contrary = match self.test_here_turn_around() {
            HereTestOutcome::TurnedIntoContrary {
                vanished,
                contrary,
                universal_here,
            } => format!(
                "Turned around: 'Here is {}' vanished into 'Here isn't {}, but {}' -> {}",
                vanished, vanished, contrary, universal_here
            ),
            HereTestOutcome::UnchangedView { .. } => return Comparison::Corresponds,
        };

        let language_refutation = self.test_language_utterance();

        Comparison::Contradiction(ObjectContradiction {
            now_stale,
            here_contrary,
            language_refutation,
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let now_stale = match self.test_now_at_noon() {
            NowTestOutcome::GoneStale(stale) => stale,
            NowTestOutcome::StillTemporarilyMatches { .. } => StaleTruth {
                recorded: self.immediate_now.content,
                observed_at: TemporalContent::Noon,
                universal_now: self.immediate_now.determinate_negate(),
            },
        };
        let universal_now = now_stale.universal_now.clone();

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 6, 8, 70, 72),
            TransitionKind::DeterminateNegation,
            "Stage 1a: The 'Now' Experiment (Das Jetzt)",
            "What is Now? 'Now is night' — written down as immediate, essential truth.",
            now_stale.to_string(),
            "Now endures through negation of night and day alike: a mediated simplicity — a Universal.",
        );

        let lang_ref = self.test_language_utterance();
        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 9, 9, 72, 72),
            TransitionKind::Critique,
            "Language as the More Truthful (Die Sprache ist das Wahrhaftere)",
            "We mean (meinen) a unique sensuous singular when we say 'this' or 'It is'.",
            lang_ref.to_string(),
            "Language belongs to the universal and directly refutes private Meinen; a meant sensuous singular can never be spoken.",
        );

        let universal_here = match self.test_here_turn_around() {
            HereTestOutcome::TurnedIntoContrary {
                vanished,
                contrary,
                universal_here,
            } => {
                trace.record(
                    Citation::new(BookPart::Ch1SenseCertainty, 10, 11, 72, 72),
                    TransitionKind::DeterminateNegation,
                    "Stage 1b: The 'Here' Experiment & Mediated Pure Being (Das Hier)",
                    format!("'Here is {}' asserted as immediate spatial essence.", vanished),
                    format!(
                        "Turning around turns 'Here is {}' into 'Here isn't {}, but {}'.",
                        vanished, vanished, contrary
                    ),
                    "Here abides indifferently as a universal; sheer being becomes abstract, mediated universal, opposed only by private Meinen.",
                );
                universal_here
            }
            HereTestOutcome::UnchangedView { .. } => self.immediate_here.determinate_negate(),
        };

        let mediated_being = MediatedPureBeing {
            universal_now: Moment::preserve("UniversalNow", universal_now),
            universal_here: Moment::preserve("UniversalHere", universal_here),
            negation_indispensable: true,
            private_meaning_resists_universal: true,
        };

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 12, 12, 72, 72),
            TransitionKind::Reversal,
            "Reversal from Object to Knowing / I (Umkehrung)",
            "Object was essential and Knowing unessential; yet the Object turned into an unessential universal.",
            "The relation of Knowledge and Object reverses: truth is expelled from the Object and pushed back into the I (Meinen).",
            "Sense-certainty now locates its truth in the object as MY (meinem) object: 'the object exists because I know of it.'",
        );

        MeaningInTheI::from_object_reversal(self.method, self.sheer_being, mediated_being)
    }
}

impl Sublate<MeaningInTheI> for ObjectAsEssence {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> MeaningInTheI {
        self.experience(trace)
    }
}

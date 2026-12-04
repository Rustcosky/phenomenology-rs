//! # History of Sense-Certainty, Eleusinian Mysteries, Critique of Sensuous Realism & Transition to Perception (`I.21–24`, `[M76–M79]`)
//!
//! Draws the complete experiential conclusion of Chapter I and exposes the
//! self-contradiction of dogmatic sensuous realism:
//!
//! - **History & Forgetting Cycle (`I.21`, `[M76]`)**: The dialectic of
//!   sense-certainty is simply the history of its experience — natural
//!   consciousness constantly reaches the universal, forgets it, and begins
//!   anew. Dogmatically asserting (even as "universal experience" or the result
//!   of Skepticism) that sensuous external `This`es hold exclusive truth says
//!   the exact opposite of what is meant.
//! - **The Eleusinian Mysteries & Animal Wisdom (`I.22`, `[M77–M78]`)**:
//!   Anticipating the practical sphere, Hegel sends defenders of sensuous
//!   reality back to the most elementary school of wisdom — the ancient
//!   **Eleusinian Mysteries of Ceres and Bacchus** (eating bread and drinking
//!   wine). Even **animals** prove deeply initiated into this wisdom: they do
//!   not stand in awe before sensuous things as inviolable `AnSich` beings, but
//!   despairing of their reality and certain of their nullity (*Nichtigkeit*),
//!   fall right to and **eat them up** — and all of nature celebrates these
//!   open mysteries.
//! - **Saying *"This Piece of Paper"* (`I.23`, `[M78]`)**: Attempting to say
//!   *"this piece of paper"* on which I am writing (or rather *have written*)
//!   `"this"` is impossible; language belongs inherently to the universal, so
//!   in the attempt to describe it exhaustively the paper would **crumble away**
//!   (*vermodern*) before completion, leaving successors speaking of something
//!   that no longer exists.
//! - **The "Inexpressible", Language's Divine Nature & Perception (`I.24`, `[M78–M79]`)**:
//!   What is praised as *"inexpressible"* (*das Unaussprechliche*) is simply the
//!   untrue, irrational, merely meant (*bloß Gemeinte*). Saying `"actual thing"`
//!   or `"this piece of paper"` predicates only the most general generality.
//!   Even when pointing tries to assist language — whose **divine nature**
//!   instantly inverts private meaning into the universal — I point out a `Here`
//!   of many `Here`s, a simplex togetherness: thus I grasp it as it truly is,
//!   and instead of knowing something immediate, **I perceive** (*nehme ich wahr*
//!   / *Wahr-nehmen*), yielding [`MediatedUniversalThis`].

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, MediatedUniversalThis, MethodOfExperience, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, SpeculativeProposition, Sublate, TransitionKind,
};

use crate::immediacy::SheerBeing;
use crate::meaning_in_i::UniversalI;
use crate::object_truth::MediatedPureBeing;
use crate::ostensive_pointing::{ReflectedHereComplex, ReflectedNowPlurality};

// ---------------------------------------------------------------------------
// I.21: History of Sense-Certainty & Critique of Sensuous Realism / Skepticism
// ---------------------------------------------------------------------------

/// Natural consciousness's recurring experiential history (`I.21`, `[M76]`):
/// it repeatedly reaches the universal, forgets this result, and starts over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenseCertaintyHistory {
    pub cycles_forgotten_and_restarted: usize,
    pub experienced_truth: &'static str,
}

impl SenseCertaintyHistory {
    /// Records `cycles` iterations of natural consciousness arriving at the
    /// universal, forgetting it, and restarting sense-certainty from the beginning (`I.21`).
    pub const fn new(cycles: usize) -> Self {
        Self {
            cycles_forgotten_and_restarted: cycles,
            experienced_truth: "The This is a universal — the complete contrary of immediate sensuous realism",
        }
    }

    /// Simulates natural consciousness forgetting the result and starting over once more (`I.21`).
    pub fn forget_and_restart(&mut self) {
        self.cycles_forgotten_and_restarted += 1;
    }
}

/// The dogmatic tenet — asserted as "universal experience," philosophical
/// doctrine, or the ultimate conclusion of **Skepticism** (`I.21`, `[M76]`) —
/// that external things taken as sensuous `This`es have exclusive truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensuousRealismDogma {
    pub claimed_authority: &'static str,
    pub proposition: &'static str,
}

/// Immanent refutation of dogmatic sensuous realism (`I.21`, `[M76]`):
/// whoever asserts it does not know what they are saying, because universal
/// experience constantly sublates every immediate `This` into its contrary
/// and thereby demonstrates universality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvertedSpeechRefutation {
    pub dogma_claimed: &'static str,
    pub actual_universal_experience: &'static str,
    pub speculative_inversion: SpeculativeProposition<&'static str, &'static str>,
}

impl SensuousRealismDogma {
    /// Constructs the canonical sensuous-realist / skeptical assertion critiqued at `I.21`.
    pub const fn canonical() -> Self {
        Self {
            claimed_authority: "Universal experience, philosophical tenet, and ultimate conclusion of Skepticism",
            proposition: "The reality or being of external things taken as sensuous 'thises' has exclusive truth for consciousness",
        }
    }

    /// Refutes the dogma by confronting it with actual universal experience (`I.21`).
    pub fn refute_by_universal_experience(&self) -> InvertedSpeechRefutation {
        let inversion = SpeculativeProposition::new(
            "Sensuous This has exclusive immediate truth",
            "The This is universally experienced as a Universal",
            "What is universally experienced is the exact contrary of sensuous realism.",
        )
        .recoil();

        InvertedSpeechRefutation {
            dogma_claimed: self.proposition,
            actual_universal_experience: "Every moment of consciousness sublates 'here is a tree' / 'now is noon' into 'here is a house' and sublates that in turn: the This is a universal.",
            speculative_inversion: inversion,
        }
    }
}

// ---------------------------------------------------------------------------
// I.22: Eleusinian Mysteries of Ceres and Bacchus & Animal Wisdom
// ---------------------------------------------------------------------------

/// A sensuous thing offered to consciousness as supposedly inviolable being
/// (`AnSich`), specifically the bread of **Ceres** and wine of **Bacchus** (`I.22`, `[M77–M78]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SensuousThing {
    /// Bread of Ceres in the Eleusinian Mysteries (`I.22`).
    BreadOfCeres,
    /// Wine of Bacchus in the Eleusinian Mysteries (`I.22`).
    WineOfBacchus,
    /// Any other sensuous item encountered in practical life or nature.
    Other(&'static str),
}

impl fmt::Display for SensuousThing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SensuousThing::BreadOfCeres => f.write_str("the bread of Ceres"),
            SensuousThing::WineOfBacchus => f.write_str("the wine of Bacchus"),
            SensuousThing::Other(s) => f.write_str(s),
        }
    }
}

/// Practical enactment of the **nullity** (*Nichtigkeit*) of sensuous things (`I.22`, `[M77–M78]`):
/// the supposedly inviolable `AnSich<SensuousThing>` has been *consumed* by move!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NullityEnacted {
    pub actor: &'static str,
    pub consumed_thing: SensuousThing,
    pub despair_of_sensuous_being: bool,
    pub reality_annulled_in_practice: bool,
}

impl fmt::Display for NullityEnacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} despairs of the inviolable being of {} and consumes it, enacting its nullity (Nichtigkeit)",
            self.actor, self.consumed_thing
        )
    }
}

/// The ancient **Eleusinian Mysteries of Ceres and Bacchus** (`I.22`, `[M77–M78]`):
/// the most elementary school of wisdom, teaching the secret of eating bread
/// and drinking wine — moving beyond mere doubt (*Zweifel*) to **despair**
/// (*Verzweiflung*) of the being of sensuous things.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EleusinianMysteries;

impl EleusinianMysteries {
    /// An initiate into the mysteries of Ceres and Bacchus eats the bread or
    /// drinks the wine, consuming its purported `AnSich` independence (`I.22`).
    pub fn initiate_consumes(thing: AnSich<SensuousThing>) -> NullityEnacted {
        let consumed = thing.into_inner();
        NullityEnacted {
            actor: "Eleusinian initiate of Ceres and Bacchus",
            consumed_thing: consumed,
            despair_of_sensuous_being: true,
            reality_annulled_in_practice: true,
        }
    }

    /// All of nature celebrates these open mysteries continuously (`I.22`).
    pub fn all_of_nature_celebrates(thing: AnSich<SensuousThing>) -> NullityEnacted {
        let consumed = thing.into_inner();
        NullityEnacted {
            actor: "All of Nature celebrating the open mysteries",
            consumed_thing: consumed,
            despair_of_sensuous_being: true,
            reality_annulled_in_practice: true,
        }
    }
}

/// **Animal Wisdom** (`I.22`, `[M78]`):
///
/// *"Even animals aren't excluded from this wisdom but prove themselves deeply
/// initiated into it; for they don't stand in awe of sensuous things as though
/// before inviolable beings, but, despairing of their having any such reality
/// and certain of their insignificance, they fall right to and eat them up."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimalWisdom {
    pub species: &'static str,
    pub stands_in_awe_of_sensuous_things: bool,
    pub certain_of_sensuous_nullity: bool,
}

impl AnimalWisdom {
    /// Constructs an animal deeply initiated into the practical nullity of sensuous things (`I.22`).
    pub const fn initiated_animal(species: &'static str) -> Self {
        Self {
            species,
            stands_in_awe_of_sensuous_things: false,
            certain_of_sensuous_nullity: true,
        }
    }

    /// The animal falls right to and eats up the sensuous thing (`AnSich<SensuousThing>`),
    /// consuming its supposed independent being by Rust move semantics (`I.22`).
    pub fn fall_to_and_eat(&self, thing: AnSich<SensuousThing>) -> NullityEnacted {
        let consumed = thing.into_inner();
        NullityEnacted {
            actor: self.species,
            consumed_thing: consumed,
            despair_of_sensuous_being: !self.stands_in_awe_of_sensuous_things,
            reality_annulled_in_practice: self.certain_of_sensuous_nullity,
        }
    }
}

// ---------------------------------------------------------------------------
// I.23-24: Saying "This Piece of Paper", The "Inexpressible", Language's Divine Nature
// ---------------------------------------------------------------------------

/// The challenge to **say "this piece of paper"** (*dieses Stück Papier*, `I.23`, `[M78]`):
/// on which I am now writing `"this"` — or rather *have written* it!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThisPieceOfPaperChallenge {
    pub meant_object: &'static str,
    pub realist_predicates: Vec<&'static str>,
}

/// Outcome of attempting to exhaustively say *"this piece of paper"* (`I.23`, `[M78]`):
/// inaccessible through language (which belongs to the inherently universal),
/// the paper would **crumble away** (*vermodern*) before the description could
/// be completed, leaving others confessing they speak of what no longer exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrumbledPaperOutcome {
    pub meant_object: &'static str,
    pub inaccessible_to_language: bool,
    pub crumbled_away_before_completion: bool,
    pub spoken_predicates_all_universal: Vec<&'static str>,
    pub successor_confession: &'static str,
}

impl ThisPieceOfPaperChallenge {
    /// Constructs the canonical `"this piece of paper"` challenge from `I.23`.
    pub fn canonical() -> Self {
        Self {
            meant_object: "this piece of paper on which I am writing (or have written) 'this'",
            realist_predicates: vec![
                "actual thing",
                "external (sensuous) object",
                "utterly unique, wholly personal, individual thing",
                "a single thing",
                "this piece of paper",
            ],
        }
    }

    /// Attempts to express the meant singular piece of paper in language (`I.23–24`).
    pub fn attempt_to_say(self) -> CrumbledPaperOutcome {
        CrumbledPaperOutcome {
            meant_object: self.meant_object,
            inaccessible_to_language: true,
            crumbled_away_before_completion: true,
            spoken_predicates_all_universal: self.realist_predicates,
            successor_confession: "Handed on to others who must confess they are talking about a thing that no longer even exists; every spoken phrase ('actual thing', 'this piece of paper') invokes only the universal.",
        }
    }
}

impl fmt::Display for CrumbledPaperOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Attempt to say '{}' fails: paper crumbles away before completion; spoken terms [{}] are all universal",
            self.meant_object,
            self.spoken_predicates_all_universal.join(", ")
        )
    }
}

/// Critique of the **"inexpressible"** (*das Unaussprechliche*) and celebration
/// of **language's divine nature** (*göttliche Natur der Sprache*, `I.24`, `[M78–M79]`):
///
/// - The "inexpressible" is simply the **untrue, irrational, merely meant**.
/// - Predicating `"actual thing"` or `"a single thing"` states the **most general
///   of all generalities**, equating the thing with everything else rather than
///   differentiating it.
/// - Language's **divine nature** directly inverts private meaning (*Meinen*)
///   into the universal, not letting private meaning have its say.
/// - Assisting language by pointing to this piece of paper points it out as a
///   `Here` of many `Here`s — a simplex togetherness — initiating **Perception**
///   (*Wahr-nehmen* / taking-truly).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InexpressibleAndDivineLanguage {
    pub inexpressible_verdict: &'static str,
    pub most_general_generality_irony: &'static str,
    pub divine_nature_of_language: &'static str,
    pub pointed_paper_is_universal_here: &'static str,
    pub transition_to_perception: &'static str,
}

impl InexpressibleAndDivineLanguage {
    /// Formulates Hegel's concluding verdict at `I.24` (`[M78–M79]`).
    pub const fn verdict() -> Self {
        Self {
            inexpressible_verdict: "What is called 'inexpressible' is precisely what is untrue, irrational, merely meant (das Unwahre, Unvernünftige, bloß Gemeinte).",
            most_general_generality_irony: "Calling it an 'actual thing' or 'a single thing' predicates the most general of all generalities — its identity with everything else rather than its difference.",
            divine_nature_of_language: "Language has the divine nature of instantaneously inverting (verkehren) private meaning into the universal, not letting mere Meinen have its say.",
            pointed_paper_is_universal_here: "Pointing to this piece of paper points it out as a Here of other Heres — a simplex togetherness of many Heres: a universal.",
            transition_to_perception: "Thus I grasp it as it truly is (nehme ich es auf, wie es in Wahrheit ist): instead of knowing something immediate, I perceive (nehme ich wahr / Wahr-nehmen).",
        }
    }
}

// ---------------------------------------------------------------------------
// Final Shape of Chapter I -> Sublation into MediatedUniversalThis (Perception)
// ---------------------------------------------------------------------------

/// Immanent contradiction exposing dogmatic sensuous realism across `I.21–24`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensuousRealismContradiction {
    pub universal_experience_refutation: InvertedSpeechRefutation,
    pub eleusinian_bread: NullityEnacted,
    pub eleusinian_wine: NullityEnacted,
    pub animal_feast: NullityEnacted,
    pub crumbled_paper: CrumbledPaperOutcome,
    pub divine_language: InexpressibleAndDivineLanguage,
}

impl fmt::Display for SensuousRealismContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Sensuous realism contradicts universal experience ({}); {}; {}; {}; {}",
            self.universal_experience_refutation.actual_universal_experience,
            self.eleusinian_bread,
            self.animal_feast,
            self.crumbled_paper,
            self.divine_language.divine_nature_of_language
        )
    }
}

/// Concluding Shape of Chapter I: **History of Sense-Certainty, Critique of
/// Sensuous Realism, and Transition to Perception (*Wahrnehmen*)** (`I.21–24`, `[M76–M79]`).
///
/// Sublating this shape yields [`MediatedUniversalThis`], handing consciousness
/// directly to Chapter II: Perception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensuousHistoryAndCritique {
    method: Moment<MethodOfExperience>,
    sheer_being: Moment<SheerBeing>,
    mediated_being: Moment<MediatedPureBeing>,
    universal_i: Moment<UniversalI>,
    reflected_now: Moment<ReflectedNowPlurality>,
    reflected_here: Moment<ReflectedHereComplex>,
    history: SenseCertaintyHistory,
    dogma: SensuousRealismDogma,
}

impl SensuousHistoryAndCritique {
    /// Enters the closing reflective movement directly from Stage 3's ostensive pointing (`I.21`).
    pub fn from_ostensive_pointing(
        method: Moment<MethodOfExperience>,
        sheer_being: Moment<SheerBeing>,
        mediated_being: Moment<MediatedPureBeing>,
        universal_i: Moment<UniversalI>,
        reflected_now: Moment<ReflectedNowPlurality>,
        reflected_here: Moment<ReflectedHereComplex>,
    ) -> Self {
        Self {
            method,
            sheer_being,
            mediated_being,
            universal_i,
            reflected_now,
            reflected_here,
            history: SenseCertaintyHistory::new(1),
            dogma: SensuousRealismDogma::canonical(),
        }
    }

    /// Returns the accumulated history of sense-certainty (`I.21`).
    pub const fn history(&self) -> &SenseCertaintyHistory {
        &self.history
    }

    /// Runs the complete critique of sensuous realism across `I.21–24`.
    pub fn run_critique(&self) -> SensuousRealismContradiction {
        let universal_experience_refutation = self.dogma.refute_by_universal_experience();
        let eleusinian_bread =
            EleusinianMysteries::initiate_consumes(AnSich::new(SensuousThing::BreadOfCeres));
        let eleusinian_wine =
            EleusinianMysteries::initiate_consumes(AnSich::new(SensuousThing::WineOfBacchus));
        let animal = AnimalWisdom::initiated_animal("Animal initiated into Eleusinian wisdom");
        let animal_feast = animal.fall_to_and_eat(AnSich::new(SensuousThing::BreadOfCeres));
        let crumbled_paper = ThisPieceOfPaperChallenge::canonical().attempt_to_say();
        let divine_language = InexpressibleAndDivineLanguage::verdict();

        SensuousRealismContradiction {
            universal_experience_refutation,
            eleusinian_bread,
            eleusinian_wine,
            animal_feast,
            crumbled_paper,
            divine_language,
        }
    }
}

impl ShapeOfConsciousness for SensuousHistoryAndCritique {
    const NAME: &'static str =
        "Critique of Sensuous Realism & Transition to Perception (Wahrnehmen)";
    const CITATION: Citation = Citation::new(BookPart::Ch1SenseCertainty, 21, 24, 76, 79);

    type Certainty = SensuousRealismDogma;
    type Truth = MediatedUniversalThis;
    type Contradiction = SensuousRealismContradiction;
    type Next = MediatedUniversalThis;

    fn certainty(&self) -> &Self::Certainty {
        &self.dogma
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.run_critique())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let critique = self.run_critique();

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 21, 22, 76, 78),
            TransitionKind::Critique,
            "History of Sense-Certainty & Eleusinian Mysteries of Ceres and Bacchus",
            self.dogma.proposition,
            format!(
                "{}; {}; {}; {}.",
                critique.universal_experience_refutation.actual_universal_experience,
                critique.eleusinian_bread,
                critique.eleusinian_wine,
                critique.animal_feast
            ),
            "Practical life, animals, and all of nature refute inviolable sensuous reality by despairing of its being and consuming it.",
        );

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 23, 24, 78, 78),
            TransitionKind::Inversion,
            "This Piece of Paper, the 'Inexpressible', and Language's Divine Nature",
            "Sensuous realists claim absolute certainty for 'this unique piece of paper' and exalt the 'inexpressible'.",
            format!(
                "{}; {} {}",
                critique.crumbled_paper,
                critique.divine_language.inexpressible_verdict,
                critique.divine_language.divine_nature_of_language
            ),
            "The 'inexpressible' is merely the untrue and irrational; language's divine nature instantaneously inverts private Meinen into the universal.",
        );

        let universal_now = format!(
            "{} [mediated from {}]",
            self.reflected_now.get(),
            self.mediated_being.get().universal_now.get()
        );
        let universal_here = format!(
            "{} [mediated from {}]",
            self.reflected_here.get(),
            self.mediated_being.get().universal_here.get()
        );
        let universal_i = self.universal_i.get().to_string();
        let negated_immediacy = AnSich::new(format!(
            "Determinate negation of bare '{}' into a mediated sensuous universal — simplex togetherness of many Heres and Nows taken truly (Wahr-nehmen / Perception)",
            self.sheer_being.get().utterance
        ));

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 24, 24, 78, 79),
            TransitionKind::Sublation,
            "Taking-Truly: Transition from Sense-Certainty to Perception (Wahr-nehmen)",
            "Assisting language by pointing to 'this piece of paper' in hopes of arresting immediacy.",
            critique.divine_language.pointed_paper_is_universal_here,
            critique.divine_language.transition_to_perception,
        );

        MediatedUniversalThis {
            method: self.method,
            universal_now,
            universal_here,
            universal_i,
            negated_immediacy,
        }
    }
}

impl Sublate<MediatedUniversalThis> for SensuousHistoryAndCritique {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> MediatedUniversalThis {
        self.experience(trace)
    }
}

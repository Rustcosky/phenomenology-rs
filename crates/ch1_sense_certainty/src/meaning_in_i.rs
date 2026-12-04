//! # Stage 2 — Truth in the `I` / Meaning (*Meinen*) (`I.12–14`, `[M72–M73]`)
//!
//! Expelled from the Object yet not yet sublated (`I.12`, `[M72]`),
//! sense-certainty reverses the relation of Knowledge and Object:
//!
//! - **Reversal into *Meinen* (`I.12`, `[M72]`)**: The Object (now an unessential
//!   universal) yields primacy to the **`I` / Knowing**. Truth resides in the
//!   object as **my** (*meinem*) object, in **meaning** (*Meinen*): *"the object
//!   exists because I know of it."*
//! - **The `I`-clash (`I.13`, `[M73]`)**: Certainty anchors ephemeral `Now`s and
//!   `Here`s in firsthand seeing (`"Now it is day, because I see it"`, `"Here is
//!   a tree, because I see it"`). Yet **another `I`** sees a house and asserts
//!   `"Here isn't a tree, but a house"`. Both enjoy the exact same authentication
//!   (firsthand seeing) and equal confidence — yet **each vanishes in the other**.
//! - **The Universal `I` & Rejoinder to *A Priori* Deduction (`I.14`, `[M73]`)**:
//!   What endures is **`I` as universal** — a simplex seeing mediated by negation
//!   of any given tree or house, indifferent to what instantiates it. Saying
//!   `"I, this one and only I"` utters **all `I`s**. Likewise, challenging
//!   philosophical Science to deduce *"this thing"* or *"this person"* *a priori*
//!   collapses as soon as the challenger is asked simply to *say* which "this" is
//!   meant.

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, DeterminateNegation, FuerSich, MethodOfExperience, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind,
};

use crate::immediacy::SheerBeing;
use crate::object_truth::{
    MediatedPureBeing, RefutedMeaning, SpatialContent, TemporalContent, Universal, UniversalWord,
    UtteranceAttempt,
};
use crate::ostensive_pointing::WholeOfSenseCertainty;

/// The mode of direct sensuous authentication (*Beglaubigung*, `I.13`, `[M73]`):
/// firsthand seeing, hearing, and so on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Authentication {
    FirsthandSeeing,
    FirsthandHearing,
}

impl fmt::Display for Authentication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Authentication::FirsthandSeeing => f.write_str("firsthand seeing (Unmittelbarkeit des Sehens)"),
            Authentication::FirsthandHearing => f.write_str("firsthand hearing (Unmittelbarkeit des Hörens)"),
        }
    }
}

/// A single, privately asserting `I` holding fast to a sensuous `Now` and `Here`
/// via immediate perception (`I.13`, `[M73]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SingleI {
    pub speaker: &'static str,
    pub authentication: Authentication,
    pub asserted_now: TemporalContent,
    pub asserted_here: SpatialContent,
    pub completely_certain: bool,
}

impl SingleI {
    /// Constructs a confident singular `I` authenticating its claim through direct seeing.
    pub const fn seeing(
        speaker: &'static str,
        asserted_now: TemporalContent,
        asserted_here: SpatialContent,
    ) -> Self {
        Self {
            speaker,
            authentication: Authentication::FirsthandSeeing,
            asserted_now,
            asserted_here,
            completely_certain: true,
        }
    }

    /// Formulates this `I`'s spatial claim (`I.13`): e.g. `"Here is a tree, because I see it"`.
    pub fn spatial_assertion(&self) -> String {
        format!(
            "{}: 'Here is {}, because I experience it via {}'",
            self.speaker, self.asserted_here, self.authentication
        )
    }

    /// Formulates this `I`'s temporal claim (`I.13`): e.g. `"Now it is day, because I see it"`.
    pub fn temporal_assertion(&self) -> String {
        format!(
            "{}: 'Now it is {}, because I experience it via {}'",
            self.speaker, self.asserted_now, self.authentication
        )
    }
}

/// Confrontation between two equally authenticated singular `I`s (`I.13`, `[M73]`):
/// `I₁` asserts *"Here is a tree"*, while `I₂` asserts *"Here isn't a tree, but a house"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IClash {
    pub first_i: SingleI,
    pub other_i: SingleI,
}

/// Result when two equally authenticated singular `I`s vanish in one another (`I.13–14`, `[M73]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutualVanishing {
    pub first_claim: String,
    pub other_claim: String,
    pub shared_authentication: Authentication,
    pub universal_i: UniversalI,
}

/// Outcome of confronting two singular `I`s (`I.13–14`, `[M73]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IClashOutcome {
    /// Both `I`s share identical authentication yet each vanishes in the other,
    /// leaving only the enduring [`UniversalI`].
    MutualVanishing(Box<MutualVanishing>),
    /// The two `I`s happened to assert the same spatial and temporal content.
    TemporarilyCoinciding { shared_here: SpatialContent },
}

impl IClash {
    /// Creates a confrontation between two singular `I`s (`I.13`).
    pub const fn new(first_i: SingleI, other_i: SingleI) -> Self {
        Self { first_i, other_i }
    }

    /// Executes the confrontation (`I.13–14`, `[M73]`):
    /// both truths rest on identical firsthand seeing, yet each vanishes in the other,
    /// disclosing `I` as a universal (`UniversalI`).
    pub fn confront(self) -> IClashOutcome {
        if self.first_i.authentication == self.other_i.authentication
            && self.first_i.asserted_here != self.other_i.asserted_here
        {
            let first_claim = self.first_i.spatial_assertion();
            let other_claim = self.other_i.spatial_assertion();
            let shared_authentication = self.first_i.authentication;
            let universal_i = UniversalI::from_vanishing_views(
                self.first_i.asserted_here,
                self.other_i.asserted_here,
            );
            IClashOutcome::MutualVanishing(Box::new(MutualVanishing {
                first_claim,
                other_claim,
                shared_authentication,
                universal_i,
            }))
        } else {
            IClashOutcome::TemporarilyCoinciding {
                shared_here: self.first_i.asserted_here,
            }
        }
    }
}

/// The determinate result of Stage 2 (`I.14`, `[M73]`):
/// **`I` as Universal** (*Ich als Allgemeines*), whose seeing is not tied to
/// tree or house, but is a **simplex seeing** (*einfaches Sehen*) mediated by
/// negation of particular houses/trees and indifferent to whatever instantiates it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversalI {
    pub simplex_seeing: &'static str,
    pub negated_views: Vec<SpatialContent>,
    pub universal: Universal,
    pub spoken_i_refutation: RefutedMeaning,
}

impl UniversalI {
    /// Derives `UniversalI` from two mutually vanishing firsthand views (`I.13–14`).
    pub fn from_vanishing_views(first: SpatialContent, second: SpatialContent) -> Self {
        let spoken_i_refutation =
            UtteranceAttempt::new("I, this one and only singular I", UniversalWord::I).speak();
        Self {
            simplex_seeing: "Simplex seeing mediated by negation of any given house or tree",
            negated_views: vec![first, second],
            universal: Universal::new("I", [first.to_string(), second.to_string()]),
            spoken_i_refutation,
        }
    }

    /// Confirms that saying `"I, this one and only I"` speaks all `I`s — a universal (`I.14`).
    pub fn speaks_all_is(&self) -> bool {
        self.universal.is_mediated_simplicity()
            && self.spoken_i_refutation.meaning_refuted_by_language()
    }
}

impl fmt::Display for UniversalI {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} — {}", self.universal, self.simplex_seeing)
    }
}

impl DeterminateNegation for IClash {
    type Negated = UniversalI;

    /// Determinately negates the clash of competing singular `I`s into [`UniversalI`] (`I.13–14`).
    fn determinate_negate(self) -> Self::Negated {
        let first = self.first_i.asserted_here;
        match self.confront() {
            IClashOutcome::MutualVanishing(vanishing) => vanishing.universal_i,
            IClashOutcome::TemporarilyCoinciding { .. } => {
                let contrary = match first {
                    SpatialContent::Tree => SpatialContent::House,
                    SpatialContent::House => SpatialContent::Tree,
                    SpatialContent::Other(_) => SpatialContent::House,
                };
                UniversalI::from_vanishing_views(first, contrary)
            }
        }
    }
}

/// The philosophical challenge to deduce, construct, or determine *a priori*
/// `"this" thing` or `"this" person` (`I.14`, `[M73]` — Hegel's famous rejoinder
/// to Wilhelm Traugott Krug's challenge to deduce his pen).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AprioriDeductionChallenge {
    pub demanded_singular: &'static str,
}

/// Hegel's immanent rejoinder (`I.14`, `[M73]`): it is only fitting that the
/// challenger first *say* which `'this thing'` or `'this person'` is meant —
/// which is impossible because language expresses only the universal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengerImpossibility {
    pub demanded_singular: &'static str,
    pub counter_demand: &'static str,
    pub impossible_to_say: bool,
}

impl AprioriDeductionChallenge {
    /// Creates the canonical challenge to deduce `"this" thing` or `"this" person` (`I.14`).
    pub const fn new(demanded_singular: &'static str) -> Self {
        Self { demanded_singular }
    }

    /// Turns the challenge back on the challenger: first *say* which `'this'` you mean! (`I.14`).
    pub const fn demand_challenger_say_which(self) -> ChallengerImpossibility {
        ChallengerImpossibility {
            demanded_singular: self.demanded_singular,
            counter_demand: "Say which 'this thing' or 'this person' is meant — yet to say a sheer singular is impossible.",
            impossible_to_say: true,
        }
    }
}

impl fmt::Display for ChallengerImpossibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Challenge to deduce {} a priori fails: {}",
            self.demanded_singular, self.counter_demand
        )
    }
}

/// Sense-certainty's reversed certainty posture in Stage 2 (`I.12–13`, `[M72–M73]`):
/// truth retreats into *my* (`meinem`) object, into *meaning* (`Meinen`), anchored
/// in explicit self-related seeing (`FuerSich`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateMeaningPosture {
    pub principle: &'static str,
    pub object_now_unessential: bool,
    pub anchor_i: FuerSich<SingleI>,
}

/// Immanent contradiction of Stage 2 (`I.12–14`, `[M72–M73]`):
/// firsthand seeing authenticates rival `I`s equally, causing each singular `I`
/// to vanish in the other and exposing `I` itself as a universal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IContradiction {
    pub first_claim: String,
    pub other_claim: String,
    pub shared_authentication: Authentication,
    pub universal_i: UniversalI,
    pub deduction_rejoinder: ChallengerImpossibility,
}

impl fmt::Display for IContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Both [{}] and [{}] rest identically on {}, yet each vanishes in the other -> {}; {}",
            self.first_claim,
            self.other_claim,
            self.shared_authentication,
            self.universal_i,
            self.deduction_rejoinder
        )
    }
}

/// Stage 2 Shape of Consciousness: **Truth in the `I` / Meaning (*Meinen*)**
/// (`I.12–14`, `[M72–M73]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeaningInTheI {
    method: Moment<MethodOfExperience>,
    sheer_being: Moment<SheerBeing>,
    mediated_being: Moment<MediatedPureBeing>,
    posture: PrivateMeaningPosture,
    other_i: SingleI,
}

impl MeaningInTheI {
    /// Constructs Stage 2 immediately upon the reversal out of Stage 1 (`I.12`).
    pub fn from_object_reversal(
        method: Moment<MethodOfExperience>,
        sheer_being: Moment<SheerBeing>,
        mediated_being: MediatedPureBeing,
    ) -> Self {
        let this_i = SingleI::seeing("This I", TemporalContent::Day, SpatialContent::Tree);
        let other_i = SingleI::seeing("Another I", TemporalContent::Day, SpatialContent::House);

        Self {
            method,
            sheer_being,
            mediated_being: Moment::preserve("MediatedPureBeing", mediated_being),
            posture: PrivateMeaningPosture {
                principle: "The object exists because I know of it (my [meinem] object / Meinen)",
                object_now_unessential: true,
                anchor_i: FuerSich::new(this_i),
            },
            other_i,
        }
    }

    /// Returns the rival `I` witnessing a house where `This I` sees a tree (`I.13`).
    pub const fn other_i(&self) -> &SingleI {
        &self.other_i
    }

    /// Executes the `I`-clash between `This I` (tree) and `Another I` (house) (`I.13`).
    pub fn test_i_clash(&self) -> IClashOutcome {
        IClash::new(self.posture.anchor_i.explicit().clone(), self.other_i.clone()).confront()
    }

    /// Executes Hegel's rejoinder to the *a priori* deduction challenge (`I.14`).
    pub const fn test_apriori_challenge(&self) -> ChallengerImpossibility {
        AprioriDeductionChallenge::new("'this' thing or 'this' person").demand_challenger_say_which()
    }
}

impl ShapeOfConsciousness for MeaningInTheI {
    const NAME: &'static str = "Stage 2: Truth in the I / Meaning (Das Ich und das Meinen)";
    const CITATION: Citation = Citation::new(BookPart::Ch1SenseCertainty, 12, 14, 72, 73);

    type Certainty = PrivateMeaningPosture;
    type Truth = UniversalI;
    type Contradiction = IContradiction;
    type Next = WholeOfSenseCertainty;

    fn certainty(&self) -> &Self::Certainty {
        &self.posture
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        match self.test_i_clash() {
            IClashOutcome::MutualVanishing(vanishing) => Comparison::Contradiction(IContradiction {
                first_claim: vanishing.first_claim,
                other_claim: vanishing.other_claim,
                shared_authentication: vanishing.shared_authentication,
                universal_i: vanishing.universal_i,
                deduction_rejoinder: self.test_apriori_challenge(),
            }),
            IClashOutcome::TemporarilyCoinciding { .. } => Comparison::Corresponds,
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let clash = IClash::new(self.posture.anchor_i.explicit().clone(), self.other_i.clone());
        let contradiction_desc = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("No clash"),
        };
        let universal_i = clash.determinate_negate();

        trace.record(
            Citation::new(BookPart::Ch1SenseCertainty, 13, 14, 73, 73),
            TransitionKind::DeterminateNegation,
            Self::NAME,
            "Force of truth lies in firsthand seeing: 'Now it is day / Here is a tree, because I see it.'",
            contradiction_desc,
            "I itself proves to be a Universal — simplex seeing indifferent to tree or house; saying 'I' speaks all I's.",
        );

        WholeOfSenseCertainty::from_universal_i(
            self.method,
            self.sheer_being,
            self.mediated_being,
            Moment::preserve("UniversalI", universal_i),
        )
    }
}

impl Sublate<WholeOfSenseCertainty> for MeaningInTheI {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> WholeOfSenseCertainty {
        self.experience(trace)
    }
}

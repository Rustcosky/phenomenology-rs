//! # Critique of "Natural Philosophizing" (Genius & Common Sense) and Spirit's Slow Maturation
//!
//! Covers **Preface ¶93–100 `[M49–M57]`**:
//! - Critique of **unreasoning smugness** and the **shoe-and-foot prejudice** (`P.93`, `[M49–M50]`):
//!   nobody thinks eyes, fingers, leather, last, and a foot make one a shoemaker, yet everyone
//!   assumes innate reason entitles them to philosophize without study — forgetting that
//!   philosophy engenders the living truth of every science.
//! - Critique of **"natural philosophizing"** (`P.94–96`, `[M50–M51]`):
//!   - **Genius / heavenly revelation** ("chicory for coffee"): neither fish nor fowl, trite
//!     prose or demented rhetoric.
//!   - **Sound common sense** (*gesunder Menschenverstand*): trivial catechisms and old saws
//!     appealing to "innocence of the heart" and the **oracle within** (feeling), calling
//!     reason "sophistry" or "idle daydreaming" — thereby **trampling underfoot the roots of
//!     humanity** (which exists truly only in an actually realized **community of minds**;
//!     remaining under the sway of private feeling is **antihuman and bestial**).
//! - The false **"royal road" to scientific wisdom** (play on Euclid, `P.97`, `[M51–M52]`):
//!   reviews, prefaces, first paragraphs, or high priests launching skyrockets and meteoric
//!   aperçus vs. **strenuous conceptual effort** winning true universal reason.
//! - Historical solace (**Plato's *Parmenides***, Aristotle's speculative depth, genuine
//!   philosophical ecstasy as pure conception, `P.98`, `[M52–M53]`).
//! - **Truth wins through when its time has come** (`P.99`, `[M53–M56]`): the good-natured
//!   **public** vs. self-appointed **spokespersons** ("the dead burying their dead" [Matt. 8:22],
//!   "the feet of those who will carry thee out are already at the door" [Acts 5:9]), and
//!   the quiet slower effect securing posterity.
//! - **Self-forgetting of the individual** in Spirit's collective work (`P.100`, `[M57]`),
//!   yielding [`dialectic::PrefaceResult`].

use std::fmt;

use dialectic::{
    AnUndFuerSich, BookPart, Citation, Comparison, Moment, PhenomenologicalTrace, PrefaceResult,
    ShapeOfConsciousness, Sublate, TransitionKind,
};

use crate::speculative_proposition::SpeculativeMethodEstablished;

// ---------------------------------------------------------------------------
// P.93 [M49–M50]: Unreasoning Smugness & the Shoe-and-Foot Prejudice
// ---------------------------------------------------------------------------

/// Contradiction in the prevailing prejudice that philosophy requires no study (`P.93`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoeAndFootContradiction {
    pub craft_analogy: &'static str,
    pub forgotten_foundation: &'static str,
}

impl fmt::Display for ShoeAndFootContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Shoe-and-foot prejudice ({}): overlooks that {}",
            self.craft_analogy, self.forgotten_foundation
        )
    }
}

/// **Unreasoning Smugness** (`P.93`, `[M49–M50]`):
/// concedes that shoemaking requires strenuous learning even though one possesses eyes,
/// fingers, leather, last, and a foot as measure — yet claims innate reason alone qualifies
/// anyone to philosophize and pass sentence without study.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoeAndFootPrejudice {
    pub speculative_method: Moment<SpeculativeMethodEstablished>,
    pub has_innate_reason: bool,
    pub underwent_strenuous_study: bool,
}

impl ShoeAndFootPrejudice {
    /// Constructs the prevailing unstudied prejudice (`P.93`).
    pub fn new(speculative_method: Moment<SpeculativeMethodEstablished>) -> Self {
        Self {
            speculative_method,
            has_innate_reason: true,
            underwent_strenuous_study: false,
        }
    }
}

impl ShapeOfConsciousness for ShoeAndFootPrejudice {
    const NAME: &'static str = "Unreasoning Smugness (Shoe-and-Foot Prejudice)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 93, 93, 49, 50);

    type Certainty = bool;
    type Truth = NaturalPhilosophizing;
    type Contradiction = ShoeAndFootContradiction;
    type Next = NaturalPhilosophizing;

    fn certainty(&self) -> &Self::Certainty {
        &self.has_innate_reason
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.underwent_strenuous_study {
            Comparison::Contradiction(ShoeAndFootContradiction {
                craft_analogy: "Having eyes, fingers, leather, last, and a foot as measure does not make one a shoemaker; innate reason alone does not make one a philosopher",
                forgotten_foundation: "whatever living truth any special science has is engendered by philosophy, without which other sciences have no vitality, spirit, or truth",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Philosophy pursued as serious conceptual business".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            "Innate reason entitles everyone to philosophize and judge philosophy without study",
            contradiction,
            "Must reestablish philosophy as serious business, exposing the twin pretenses of Natural Philosophizing (Genius & Common Sense, P.94–96)",
        );

        NaturalPhilosophizing::sound_common_sense(self.speculative_method)
    }
}

// ---------------------------------------------------------------------------
// P.94–96 [M50–M51]: "Natural Philosophizing" (Genius & Sound Common Sense)
// ---------------------------------------------------------------------------

/// The two counterfeit substitutes for long philosophical cultivation (`P.94–96`, `[M50–M51]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NaturalPhilosophizingMode {
    /// **Genius & direct revelations from heaven** (`P.94`):
    /// offered as a substitute for cultivation like **chicory for coffee**; unable to focus on
    /// a single abstract proposition, churning out neither fish nor fowl — trite prose or
    /// demented rhetoric.
    GeniusRevelationChicory,
    /// **Sound common sense** (*gesunder Menschenverstand*, `P.95–96`):
    /// spouts trivial rhetorical truths (catechisms, old saws), points to "innocence of the
    /// heart" and the **oracle within** (feeling), dismisses cultivated reason as "sophistry"
    /// or "idle daydreaming", and refuses dialogue with anyone lacking the same inner feeling.
    SoundCommonSenseOracleWithin,
}

/// Contradiction of natural philosophizing (`P.94–96`):
/// either chaotic arbitrary rhetoric or **trampling underfoot the roots of humanity**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NaturalPhilosophizingContradiction {
    /// Genius avoiding concepts produces arbitrary concoctions (neither poetry nor philosophy) (`P.94`).
    NeitherFishNorFowl {
        substitute_metaphor: &'static str,
        output_quality: &'static str,
    },
    /// Appealing to private feeling ("the oracle within") refuses rational agreement and
    /// **tramples underfoot the roots of humanity** — which exists only in an actually realized
    /// **community of minds** — making private feeling **antihuman and bestial** (`P.96`).
    TramplesRootsOfHumanity {
        dismissive_epithets: [&'static str; 2],
        humanity_principle: &'static str,
        verdict_on_private_feeling: &'static str,
    },
}

impl fmt::Display for NaturalPhilosophizingContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NaturalPhilosophizingContradiction::NeitherFishNorFowl {
                substitute_metaphor,
                output_quality,
            } => write!(
                f,
                "Genius substitute ({}) avoids conception and produces {}",
                substitute_metaphor, output_quality
            ),
            NaturalPhilosophizingContradiction::TramplesRootsOfHumanity {
                dismissive_epithets,
                humanity_principle,
                verdict_on_private_feeling,
            } => write!(
                f,
                "Dismissing reason as {:?} and appealing to the oracle within tramples underfoot \
                 the roots of humanity ({}) — {}",
                dismissive_epithets, humanity_principle, verdict_on_private_feeling
            ),
        }
    }
}

/// **"Natural Philosophizing"** (`P.94–96`, `[M50–M51]`):
/// refuses the long path of cultivation in favor of either inspired genius or uncultivated
/// common sense appealing to the private oracle of feeling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalPhilosophizing {
    pub speculative_method: Moment<SpeculativeMethodEstablished>,
    pub mode: NaturalPhilosophizingMode,
    /// True only when a mind presses toward rational agreement in a community of minds (`P.96`).
    pub presses_toward_community_of_minds: bool,
}

impl NaturalPhilosophizing {
    /// Constructs the Genius / heavenly-revelation variant (`P.94`).
    pub fn genius_revelation(speculative_method: Moment<SpeculativeMethodEstablished>) -> Self {
        Self {
            speculative_method,
            mode: NaturalPhilosophizingMode::GeniusRevelationChicory,
            presses_toward_community_of_minds: false,
        }
    }

    /// Constructs the Sound Common Sense / oracle-within variant (`P.95–96`).
    pub fn sound_common_sense(speculative_method: Moment<SpeculativeMethodEstablished>) -> Self {
        Self {
            speculative_method,
            mode: NaturalPhilosophizingMode::SoundCommonSenseOracleWithin,
            presses_toward_community_of_minds: false,
        }
    }
}

impl ShapeOfConsciousness for NaturalPhilosophizing {
    const NAME: &'static str = "Natural Philosophizing (Genius Inspiration & Sound Common Sense)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 94, 96, 50, 51);

    type Certainty = NaturalPhilosophizingMode;
    type Truth = RoyalRoadCritique;
    type Contradiction = NaturalPhilosophizingContradiction;
    type Next = RoyalRoadCritique;

    fn certainty(&self) -> &Self::Certainty {
        &self.mode
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.presses_toward_community_of_minds {
            return Comparison::Corresponds;
        }
        match self.mode {
            NaturalPhilosophizingMode::GeniusRevelationChicory => Comparison::Contradiction(
                NaturalPhilosophizingContradiction::NeitherFishNorFowl {
                    substitute_metaphor: "as good a substitute for philosophical cultivation as chicory is for coffee",
                    output_quality: "neither fish nor fowl, poetry nor philosophy — trite prose or demented rhetoric",
                },
            ),
            NaturalPhilosophizingMode::SoundCommonSenseOracleWithin => Comparison::Contradiction(
                NaturalPhilosophizingContradiction::TramplesRootsOfHumanity {
                    dismissive_epithets: ["sophistry", "idle daydreaming"],
                    humanity_principle: "Humanity's very nature is to press toward agreement in an actually realized community of minds",
                    verdict_on_private_feeling: "To remain under the sway of private feeling is antihuman, is bestial",
                },
            ),
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Enters the rational community of minds".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            format!("Natural philosophizing via {:?}", self.mode),
            contradiction,
            "Genuine humanity exists only in a community of minds won through strenuous conceptual effort — there is no 'royal road' to Science (P.96–97)",
        );

        RoyalRoadCritique::new(self.speculative_method)
    }
}

// ---------------------------------------------------------------------------
// P.97 [M51–M52]: No "Royal Road" to Scientific Wisdom
// ---------------------------------------------------------------------------

/// The two false shortcuts satirized as a **"royal road" to scientific wisdom** (play on
/// Euclid's "There is no royal road to geometry", `P.97`, `[M51–M52]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FalseRoyalRoad {
    /// Casual dress road: rely on common sense + read book reviews, prefaces, and first paragraphs.
    CasualReviewsAndPrefaces,
    /// High-priest road: devotees of the Eternal/Holy/Infinite launching "meteoric aperçus"
    /// and skyrockets that never herald the empyrean.
    HighPriestsAndSkyrockets,
}

/// Critique of false shortcuts affirming that true ideas and scientific insight are won
/// **only by strenuous conceptual effort** (`P.97`, `[M51–M52]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoyalRoadCritique {
    pub speculative_method: Moment<SpeculativeMethodEstablished>,
    pub rejected_shortcuts: [FalseRoyalRoad; 2],
    pub cultivated_universality: AnUndFuerSich<&'static str>,
}

impl RoyalRoadCritique {
    /// Constructs the royal-road critique (`P.97`).
    pub fn new(speculative_method: Moment<SpeculativeMethodEstablished>) -> Self {
        Self {
            speculative_method,
            rejected_shortcuts: [
                FalseRoyalRoad::CasualReviewsAndPrefaces,
                FalseRoyalRoad::HighPriestsAndSkyrockets,
            ],
            cultivated_universality: AnUndFuerSich::new(
                "Universality integral to knowledge in its cultivated state — common property of self-conscious reason at large, won solely by strenuous conceptual effort",
            ),
        }
    }
}

impl Sublate<ScientificVindication> for RoyalRoadCritique {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ScientificVindication {
        trace.record(
            Citation::new(BookPart::Preface, 97, 97, 51, 52),
            TransitionKind::Critique,
            "No Royal Road to Scientific Wisdom (Euclid Play)",
            "Casual reviews/prefaces or high-priest skyrockets claim instant access to the inner sanctum",
            "Neither casual commonplaces nor meteoric aperçus disclose the wellspring of essentiality or herald the empyrean",
            "True scientific insight is won only by strenuous conceptual effort, yielding the common property of self-conscious reason (P.97)",
        );

        ScientificVindication::mature(self)
    }
}

// ---------------------------------------------------------------------------
// P.98–100 [M52–M57]: Plato's Parmenides, Organic Maturation, Self-Forgetting
// ---------------------------------------------------------------------------

/// Historical precedents giving Hegel solace that conceptual Science will receive a fair
/// hearing (`P.98`, `[M52–M53]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AncientDialecticalSolace {
    /// Contrast: periods mistaking Plato's scientifically worthless myths for his excellence.
    pub rejected_platonic_myths: &'static str,
    /// **Plato's *Parmenides***: "surely the greatest artistic achievement of ancient dialectic",
    /// regarded as the positive expression of divine life.
    pub platos_parmenides: &'static str,
    /// **Aristotle**: esteemed for his speculative depth.
    pub aristotles_speculative_depth: &'static str,
    /// Genuine philosophical ecstasy properly understood as **conception in its purity**.
    pub true_ecstasy_as_pure_conception: &'static str,
}

/// Contrast between the **public** and its self-appointed **spokespersons / reviewers**
/// (`P.99`, `[M53–M56]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicVsSpokespersons {
    /// Truth wins through when its time has come — never too soon, never for an unripe public.
    pub truth_appears_only_when_ripe: bool,
    /// Good-natured public: inclined to blame itself when a work is not yet to its liking.
    pub public_attitude: &'static str,
    /// Self-appointed spokespersons: certain of their own competence, blaming the author —
    /// "the dead burying their dead" (Matt. 8:22); "the feet of those who will carry thee out
    /// are already at the door" (Acts 5:9).
    pub spokespersons_attitude: &'static str,
    /// A quieter, slower effect puts publicity into proper focus and decides posterity.
    pub slower_posterity_effect: &'static str,
}

/// **Self-forgetting of the individual** in an age where Spirit at large has grown strong
/// (`P.100`, `[M57]`): the individual's part in Spirit's collective work is small; he must
/// forget himself, strive to do what he can, and demand less for himself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndividualSelfForgetting {
    pub spirit_strength_grows: bool,
    pub individual_forgets_self: bool,
    pub ethos: &'static str,
}

/// Final movement of the Preface (`P.98–100`, `[M52–M57]`):
/// historical vindication of conceptual Science, trust in Spirit's slow organic maturation,
/// and the individual's humble self-forgetting — culminating in [`PrefaceResult`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScientificVindication {
    pub royal_road_critique: Moment<RoyalRoadCritique>,
    pub ancient_solace: AncientDialecticalSolace,
    pub public_and_time: PublicVsSpokespersons,
    pub individual_ethos: IndividualSelfForgetting,
}

impl ScientificVindication {
    /// Constructs the culminating scientific vindication of `P.98–100` `[M52–M57]`.
    pub fn mature(critique: RoyalRoadCritique) -> Self {
        Self {
            royal_road_critique: Moment::preserve("RoyalRoadCritique", critique),
            ancient_solace: AncientDialecticalSolace {
                rejected_platonic_myths: "Plato's scientifically worthless myths are not where his philosophical excellence lies",
                platos_parmenides: "Plato's Parmenides — the greatest artistic achievement of ancient dialectic, true revelation of divine life",
                aristotles_speculative_depth: "Aristotle's philosophy esteemed for its speculative depth",
                true_ecstasy_as_pure_conception: "Properly understood, philosophical ecstasy was meant to be conception in its purity",
            },
            public_and_time: PublicVsSpokespersons {
                truth_appears_only_when_ripe: true,
                public_attitude: "Good-naturedly inclined to blame itself when a philosophical work is difficult",
                spokespersons_attitude: "Certain of their own competence, blaming the author — the dead burying their dead (Matt. 8:22) while the feet that will carry them out are already at the door (Acts 5:9)",
                slower_posterity_effect: "A quieter, slower effect outlasts grandiose publicity and contemptuous dismissal, awarding posterity to truth",
            },
            individual_ethos: IndividualSelfForgetting {
                spirit_strength_grows: true,
                individual_forgets_self: true,
                ethos: "As Spirit at large grows strong in its refined abundance, the individual forgets himself in Spirit's collective work",
            },
        }
    }
}

impl Sublate<PrefaceResult> for ScientificVindication {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PrefaceResult {
        trace.record(
            Citation::new(BookPart::Preface, 98, 100, 52, 57),
            TransitionKind::Reconciliation,
            "Spirit's Organic Maturation & Individual Self-Forgetting in Science",
            "Truth wins through when its time has come (vindicated by Plato's Parmenides and Aristotle), never too soon or for an unripe public",
            "Flashy spokespersons bury their own dead while the quiet work of Spirit advances beyond individual vanity",
            "The individual forgets himself in Spirit's collective work; Preface concludes with Science, Substance-as-Subject, and Speculative Method ready for the Introduction",
        );

        PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![
                Moment::preserve(
                    "OrganicUnityOfSystems",
                    "Bud, blossom, and fruit are mutually necessary moments of one living whole; Truth is the result with its becoming (P.1–19)".to_string(),
                ),
                Moment::preserve(
                    "SubstanceIsEquallySubject",
                    "Living substance mediates its becoming-other with itself through the gravity, pains, patience, and toil of the negative; Spirit knowing itself as Spirit is Science (P.20–30)".to_string(),
                ),
                Moment::preserve(
                    "BildungAndPowerOfNegative",
                    "Individual assimilates World-Spirit's inorganic nature; the familiar is not yet known; Spirit endures death and liquefies fixed thoughts into fluid Concepts (P.31–48)".to_string(),
                ),
                Moment::preserve(
                    "BacchanalianRevelAndSpeculativeRhythm",
                    "Truth is neither minted coin nor dead mathematical quantity, but the Bacchanalian revel and self-specifying Nous / Speculative Rhythm (P.49–79)".to_string(),
                ),
                Moment::preserve(
                    "SpeculativeProposition",
                    "Subject founders into substantive predicate under Gegenstoß recoil ('God is being', 'The real is the universal'); dialectical movement supersedes formal proof (P.80–92)".to_string(),
                ),
                Moment::preserve(
                    "CommunityOfMindsAndSelfForgetting",
                    "Humanity exists in a community of minds won by strenuous conceptual effort; truth matures in its own time as the individual forgets himself in Spirit's work (P.93–100)".to_string(),
                ),
            ],
        }
    }
}

/// Executes the complete sixth movement of the Preface (`P.93–100`, `[M49–M57]`),
/// producing the inter-chapter handoff [`PrefaceResult`].
pub fn execute(
    method: SpeculativeMethodEstablished,
    trace: &mut PhenomenologicalTrace,
) -> PrefaceResult {
    let smugness = ShoeAndFootPrejudice::new(Moment::preserve(
        "SpeculativeMethodEstablished",
        method,
    ));
    let natural_phil = smugness.experience(trace);
    let royal_road = natural_phil.experience(trace);
    let vindication = royal_road.sublate(trace);
    vindication.sublate(trace)
}

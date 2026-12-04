//! V.A.c **Observation of the Relation of Self-Consciousness to Its Immediate
//! Matter-of-Fact Reality: Physiognomy and Phrenology** (`V.119–185`, `[M206–M233]`):
//!
//! 1. **Embodied Individuality & Organs of Enactment** (`V.119–125`, `[M206–M209]`):
//!    the individual's body unites innate determinate being and self-expressive
//!    formation, yet organs of enactment (speaking mouth, laboring hand) express
//!    the inner *both too much and too little*.
//! 2. **Physiognomy (Lavater) & Lichtenberg's Refutation** (`V.126–143`, `[M209–M216]`):
//!    contrasted with astrology and palmistry (Solon vs. the Hand as *"the
//!    living architect of his fortune"*), physiognomy inverts deed and intent,
//!    conjecturing merely "intended" capacities (`V.136–139`), until refuted by
//!    Lichtenberg's famous *"box on the ear"* (`V.140`) and the decisive truth:
//!    **The true being of a man lies in his Deed (*Tat*)** (`V.141–143`).
//! 3. **Phrenology (Gall / *Schädellehre*)** (`V.144–173`, `[M216–M228]`):
//!    retreating from speaking countenance to a wholly inert bare thing — the
//!    ossified skull-bone (**`CaputMortuum`**, `V.153`). Refutes mechanical
//!    pushing vs. bone self-formation, pre-established harmony (grape shape vs.
//!    wine taste), Hamlet over Yorick's skull (`V.160`), bumps and hollows
//!    (`V.164`), imaginary "natural phrenology" (`V.165`), and the self-defeating
//!    evasion into mere *Possibility* / *"innate tendency"* (`V.166–168`: *"this
//!    bone means X ... but then again it doesn't"*), reaching the abject extreme
//!    that necessitates reversal (`V.171–173`).
//! 4. **Retrospect, the Infinite Judgment, and Reversal into Self-Actualization**
//!    (`V.174–185`, `[M228–M233]`): articulates the **Infinite Judgment**
//!    (**"The being of Spirit is a bone"** / *Das Sein des Geistes ist ein
//!    Knochen*, Fuss & Dobbins *"the being of the mind is a bone"*, `V.178`),
//!    contrasts crude representational fixation (`V.181–185`, culminating in
//!    nature's conjunction of the organs of generation and urination, `V.185`)
//!    with speculative self-sublation (`V.179–180`), and inverts passive
//!    Observation into active Self-Actualization ([`ObservationalOutcome`]).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerAnderes, FuerSich, Moment, ObservationalOutcome,
    PhenomenologicalTrace, RationalCertainty, SectionCoverage, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, TransitionKind,
};

use super::logical_psychological::EmbodiedIndividualityReady;

// ===========================================================================
// Part 1: Embodied Individuality & Organs of Enactment (V.119–125, [M206–M209])
// ===========================================================================

/// Organs through which inner individuality enacts itself outwardly (`V.123`, `[M208]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganOfEnactment {
    SpeakingMouth,
    LaboringHand,
    Legs,
}

/// The double paradox of active externalization in speech and labor (`V.123–125`, `[M208–M209]`):
/// speaking and laboring express the inner **both too much and too little**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionParadox {
    pub organ: OrganOfEnactment,
    /// Inner bursts forth directly, obliterating the contrast between inner and expression (`V.123`).
    pub expresses_too_much: &'static str,
    /// Spoken word and completed act pass into an alien element twisted by others,
    /// dissimulation, or ineptitude (`V.123–124`).
    pub expresses_too_little: &'static str,
}

impl fmt::Display for ExpressionParadox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} expresses the inner BOTH too much ({}) AND too little ({})",
            self.organ, self.expresses_too_much, self.expresses_too_little
        )
    }
}

/// **Observation of Embodied Individuality** (`V.119–125`, `[M206–M209]`):
/// investigates the individual's own body as the nexus of innate fixed being
/// and self-expressive formation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbodiedBodyObservation {
    pub certainty_claim: &'static str,
    pub innate_body: AnSich<&'static str>,
    pub active_organs: [OrganOfEnactment; 3],
    ready: EmbodiedIndividualityReady,
}

impl EmbodiedBodyObservation {
    /// Begins V.A.c by turning inward to the individual's own immediate body (`V.119–122`).
    pub fn begin(ready: EmbodiedIndividualityReady) -> Self {
        Self {
            certainty_claim: "The individual's own body and active organs provide an observable \
                              expression of inner individuality",
            innate_body: ready.innate_corporeal_immediacy.clone(),
            active_organs: [
                OrganOfEnactment::SpeakingMouth,
                OrganOfEnactment::LaboringHand,
                OrganOfEnactment::Legs,
            ],
            ready,
        }
    }

    /// Demonstrates the "too much / too little" paradox for any active organ (`V.123–124`).
    pub fn evaluate_organ(organ: OrganOfEnactment) -> ExpressionParadox {
        ExpressionParadox {
            organ,
            expresses_too_much: "the inner itself bursts forth directly, leaving no contrast \
                                 between inner and expression",
            expresses_too_little: "once externalized in speech or completed act, it falls at the \
                                   mercy of an alien transformative element that twists its meaning",
        }
    }
}

impl ShapeOfConsciousness for EmbodiedBodyObservation {
    const NAME: &'static str = "V.A.c.1 Embodied Individuality & Organs of Enactment";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 119, 125, 206, 209);

    type Certainty = &'static str;
    type Truth = &'static str;
    type Contradiction = ExpressionParadox;
    type Next = PhysiognomyObservation;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(Self::evaluate_organ(OrganOfEnactment::SpeakingMouth))
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim,
            contradiction,
            "Seeking an outer that stays inside the individual as a self-supervised sign, \
             observation turns to Physiognomy (V.125–131)",
        );
        PhysiognomyObservation::new(self.ready)
    }
}

// ===========================================================================
// Part 2: Physiognomy (Lavater) & Lichtenberg's Refutation (V.126–143, [M209–M216])
// ===========================================================================

/// Comparison of pseudo-sciences claiming to predict character or fate (`V.127–128`, `[M209–M210]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivinatoryArt {
    /// Relates an outer (birth constellation) indifferently to another outer (fate).
    Astrology,
    /// Relates lines of the hand to fate — shortcutting Solon's rule of judging
    /// only after a complete life; yet the Hand itself is *"the living architect
    /// of his fortune"* (`V.128`).
    Palmistry,
    /// Lavater's project: claims a *necessary* inner-to-outer law linking
    /// countenance, voice, and handwriting to inner character (`V.127–136`).
    Physiognomy,
}

/// Self-supervised expressive intermediaries examined by physiognomy (`V.130–131`, `[M211]`):
/// the "visible invisibility" of mind that the individual can equally discard as a mask (`V.134`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysiognomicIntermediary {
    HandLines,
    VocalTimbreAndResonance,
    Handwriting,
    CountenanceAndBearing,
}

/// Concrete public **Deed** (*Tat*, `V.141–143`, `[M215–M216]`):
/// simple, universal, public, and unambiguous — sublating both dead facial
/// features and the spurious infinity of conjectured "intentions" or "capacities".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deed {
    Murder,
    Theft,
    GoodDeed,
    CourageousAct,
    HonestConduct,
}

impl Deed {
    /// `V.141`: A deed is not a mere sign pointing to something hidden; it IS
    /// the genuine article (*die Sache selbst* of character) — *"the individual
    /// human being is what the act is."*
    pub const fn is_genuine_being_of_individual(&self) -> bool {
        true
    }
}

/// The physiognomist's judgment contrasting an individual's honest deeds with
/// his facial demeanor (`V.140`, `[M215]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysiognomistJudgment {
    pub observed_deed: Deed,
    pub conjectured_inner_intent: &'static str,
    pub accusation: &'static str,
}

/// Georg Christoph **Lichtenberg's famous refutation** of Lavater's physiognomy
/// (`V.133, V.139–140, V.143`, `[M212, M214–M216]`):
/// - Bold move (`V.133`): a single bold resolve makes a man incomprehensible for eons.
/// - Weather folklore (`V.139`): no better than *"It always rains at our annual fair"*
///   and *"every time I hang out my wash"*.
/// - The **Box on the Ear** (`V.140`): refutes the core premise of physiognomy
///   palpably by proving that one's face is an external object one can get one's
///   hands on, while true being lies solely in the **Deed** (`V.141–143`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LichtenbergRefutation {
    pub bold_move_quote: &'static str,
    pub huckster_and_housewife_law: &'static str,
    pub judgment: PhysiognomistJudgment,
    pub palpable_retort: &'static str,
    pub true_being_thesis: &'static str,
}

impl LichtenbergRefutation {
    /// Executes Lichtenberg's refutation against a physiognomist who maligns
    /// an honest actor based on his countenance (`V.140–143`).
    pub fn refute_physiognomist(observed_deed: Deed) -> Self {
        Self {
            bold_move_quote: "Suppose a physiognomist did for once take the measure of a man; \
                              a simple bold move on that man's part is all it would take to make \
                              himself incomprehensible again for eons (V.133)",
            huckster_and_housewife_law: "It always rains at our annual fair — and every time \
                                         I hang out my wash (V.139)",
            judgment: PhysiognomistJudgment {
                observed_deed,
                conjectured_inner_intent: "rascal at heart (hypothetical capacity)",
                accusation: "Of course you behave like an honest guy, but I can tell from your \
                             demeanor that you're forcing yourself to do so and are a rascal at heart (V.140)",
            },
            palpable_retort: "A good box on the ear — demonstrating that facial appearance is \
                              not a sacrosanct latent inner being, but an outer object one can \
                              get one's hands on (V.140, V.143)",
            true_being_thesis: "The true being of a man lies in his deed (V.141 [M215])",
        }
    }
}

/// Contradiction destroying Physiognomy (`V.133–143`, `[M212–M216]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysiognomyContradiction {
    pub inverted_deed_and_intent: bool,
    pub countenance_discardable_as_mask: bool,
    pub lichtenberg: LichtenbergRefutation,
}

impl fmt::Display for PhysiognomyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Physiognomy inverts deed and intention into baseless conjecture ('speaking its mind'); \
             refuted by Lichtenberg's retort ({}) because {}",
            self.lichtenberg.palpable_retort, self.lichtenberg.true_being_thesis
        )
    }
}

/// **Physiognomy** (`V.126–143`, `[M209–M216]`):
/// treats actual deeds as peripheral externality and tries to read "intended"
/// inner character and hypothetical capacities off facial mien, voice, hand
/// lines, and handwriting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysiognomyObservation {
    pub certainty_claim: &'static str,
    pub hand_architect_motto: &'static str,
    pub intermediaries: [PhysiognomicIntermediary; 4],
    pub compared_arts: [DivinatoryArt; 3],
    pub actual_deed: Deed,
    ready: EmbodiedIndividualityReady,
}

impl PhysiognomyObservation {
    fn new(ready: EmbodiedIndividualityReady) -> Self {
        Self {
            certainty_claim: "A person's true inner character and capacities are revealed not by \
                              external deeds, but by countenance, voice, handwriting, and hand lines",
            hand_architect_motto: "The hand is the living architect of his fortune (V.128 [M210])",
            intermediaries: [
                PhysiognomicIntermediary::HandLines,
                PhysiognomicIntermediary::VocalTimbreAndResonance,
                PhysiognomicIntermediary::Handwriting,
                PhysiognomicIntermediary::CountenanceAndBearing,
            ],
            compared_arts: [
                DivinatoryArt::Astrology,
                DivinatoryArt::Palmistry,
                DivinatoryArt::Physiognomy,
            ],
            actual_deed: Deed::HonestConduct,
            ready,
        }
    }

    /// Contrasts physiognomy's conjectured intention with the primacy of the
    /// actual [`Deed`] (`V.141–142`).
    pub fn deed_supersedes_mien(&self) -> bool {
        self.actual_deed.is_genuine_being_of_individual()
    }
}

impl ShapeOfConsciousness for PhysiognomyObservation {
    const NAME: &'static str = "V.A.c.2 Physiognomy (Lavater vs. Lichtenberg & the Deed)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 126, 143, 209, 216);

    type Certainty = &'static str;
    type Truth = Deed;
    type Contradiction = PhysiognomyContradiction;
    type Next = PhrenologyObservation;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(PhysiognomyContradiction {
            inverted_deed_and_intent: true,
            countenance_discardable_as_mask: true,
            lichtenberg: LichtenbergRefutation::refute_physiognomist(self.actual_deed.clone()),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            self.certainty_claim,
            contradiction,
            "Abandoning the speaking sign and volatile countenance, observation retreats to a \
             wholly inert, mute bare thing — the Skull-Bone in Phrenology (V.144–145)",
        );
        PhrenologyObservation::new(
            self.ready,
            Moment::preserve("PrimacyOfTheDeed", self.actual_deed),
        )
    }
}

// ===========================================================================
// Part 3: Phrenology / Skull-Science (Gall) (V.144–173, [M216–M228])
// ===========================================================================

/// Bodily organs auditioned and discarded in phrenology's search for a causal
/// locus of self-consciousness (`V.147–153`, `[M217–M220]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodilyLocusCandidate {
    /// External instruments mediating external objects (eliminated, `V.147`).
    WorkOrSexOrgan,
    /// Animal-reactive viscera: liver (colloquial anger, Plato's seat of
    /// irrational prophecy) and heart (eliminated, `V.149`).
    LiverOrHeart,
    /// Living internal presence-to-self; spinal cord/back ironically dismissed
    /// because citing the back as locus of knowing/acting "proves too much" (`V.150–152`).
    BrainAndSpinalCord,
    /// The fixed, lifeless bone extreme opposite the living brain (`V.151–153`).
    SkullBone,
}

/// The ossified skull-bone (`V.152–160`, `[M219–M223]`):
/// *"just as the brain is the living noggin, the skull is the **caput mortuum**"* (`V.153`).
/// It is neither an organ (we do not murder, steal, or write poetry with the
/// skull, `V.152, V.160`) nor a speaking sign (unlike a post on a desert island;
/// even Hamlet's meditations over Yorick's skull belong to Hamlet, not the bone, `V.160`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaputMortuum {
    pub is_organ_of_action: bool,
    pub is_speaking_sign: bool,
    pub hamlet_yorick_note: &'static str,
    pub cranial_features: Vec<CranialFeature>,
}

/// A bump or hollow on the skull arbitrarily paired with a mental abstraction
/// (`V.163–165`, `[M224–M226]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CranialFeature {
    pub location: &'static str,
    pub shape: CranialTopography,
    pub alleged_trait: &'static str,
}

/// One always has a convenient choice between bumps and hollows (`V.164`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CranialTopography {
    Bump,
    Hollow,
    FlatPatch,
}

/// Causal indeterminacy between brain and skull (`V.154–157`, `[M220–M221]`):
/// - Does the soft brain push the skull, or does the harder living skull bone
///   constrain the brain? (`V.154`)
/// - Organic pre-established harmony leaves form and quality mutually independent
///   (just as the shape of a grape and the taste of wine are independent, `V.155`).
/// - Does a "stimulus" swell (like a *cantharides plaster*) or shrivel (like *vinegar*)? (`V.157`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkullCausalityFailure {
    pub mechanical_push_direction_undecidable: bool,
    pub grape_shape_vs_wine_taste_independence: bool,
    pub stimulus_swells_or_shrivels_undecidable: &'static str,
}

/// Distinction between empty **Imaginary Possibility** and genuine **Conceptual
/// Possibility** (`V.165`, `[M225]`), satirized via "natural phrenology":
/// the unfaithful wife's *husband* having the bump on his forehead, or
/// *"the flying cow that was caressed by the crab that was riding the donkey"*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PossibilityKind {
    /// Mere fanciful association in imagination (cannot ground any law).
    ImaginaryPossibility,
    /// Genuine inner conceptual necessity (impossible for a dead bone to signify Spirit).
    ConceptualPossibility,
}

/// The phrenologist's fatal retreat from **Actuality** to **Possibility /
/// Propensity** (`V.166–168`, `[M225–M227]`):
/// when reality contradicts a cranial law (just as when the weather is fine on
/// washday), the phrenologist appeals to *"Man is free"* and claims an *"innate
/// tendency"* that *"ought"* to have manifested — uttering pure self-cancellation:
/// *"this particular bone means X ... but then again it doesn't."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropensityEvasion {
    pub alleged_trait: &'static str,
    pub observed_in_actuality: bool,
    pub phrenologist_excuse: &'static str,
    pub self_cancelling_utterance: &'static str,
}

impl CaputMortuum {
    /// Constructs the dead skull-bone analyzed in `V.153–168`.
    pub fn ossified_skull() -> Self {
        Self {
            is_organ_of_action: false,
            is_speaking_sign: false,
            hamlet_yorick_note: "All sorts of ideas can occur to us like Hamlet over Yorick's \
                                 skull, yet the bone itself is an impassive thing expressing \
                                 nothing beyond being a bone (V.160 [M222–M223])",
            cranial_features: vec![
                CranialFeature {
                    location: "protuberance behind the ear",
                    shape: CranialTopography::Bump,
                    alleged_trait: "murderous proclivity / craftiness",
                },
                CranialFeature {
                    location: "frontal bone",
                    shape: CranialTopography::Bump,
                    alleged_trait: "wit / poetic talent (or in 'natural phrenology', cuckoldry)",
                },
                CranialFeature {
                    location: "parietal indentation",
                    shape: CranialTopography::Hollow,
                    alleged_trait: "theft (equally assignable to any bump or hollow, V.164)",
                },
            ],
        }
    }

    /// Tests whether a cranial bump conceptually entails a mental trait (`V.165`).
    pub const fn conceptual_connection_to_spirit(&self, mode: PossibilityKind) -> bool {
        match mode {
            // Imagination can link anything — even a flying cow caressed by a crab on a donkey!
            PossibilityKind::ImaginaryPossibility => true,
            // Conceptually, a lifeless bone can NEVER contain or express Spirit.
            PossibilityKind::ConceptualPossibility => false,
        }
    }

    /// Demonstrates the self-defeating evasion into *"innate tendency"* when
    /// actual conduct contradicts the bump (`V.166–168`).
    pub fn evade_counterexample(&self, trait_name: &'static str) -> PropensityEvasion {
        PropensityEvasion {
            alleged_trait: trait_name,
            observed_in_actuality: false,
            phrenologist_excuse: "Man is free: he really 'should' have this quality and has an \
                                  innate tendency toward it (just as the housewife says it really \
                                  'should' be raining on washday, V.166–167)",
            self_cancelling_utterance: "This particular bone means X ... but then again it doesn't (V.168)",
        }
    }
}

/// The devastating contradiction of Phrenology (`V.153–173`, `[M219–M228]`),
/// culminating in the palpable retort of `V.171` and the threshold of reversal
/// (`V.172–173`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhrenologyContradiction {
    pub causality_failure: SkullCausalityFailure,
    pub sand_grains_arbitrariness: &'static str,
    pub propensity_evasion: PropensityEvasion,
    pub palpable_retort: &'static str,
    pub threshold_of_reversal: &'static str,
}

impl fmt::Display for PhrenologyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Phrenology renounces reason: {}; evasion collapses into '{}'; retort: {} ({})",
            self.sand_grains_arbitrariness,
            self.propensity_evasion.self_cancelling_utterance,
            self.palpable_retort,
            self.threshold_of_reversal
        )
    }
}

/// **Phrenology (*Schädellehre* / Gall)** (`V.144–173`, `[M216–M228]`):
/// asserts that *"the reality and living presence of a human being is his skull"*
/// (`V.158`), representing the lowest, most ossified extreme of Observational Reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhrenologyObservation {
    pub certainty_claim: &'static str,
    pub audited_loci: [BodilyLocusCandidate; 4],
    pub skull: CaputMortuum,
    pub causality_failure: SkullCausalityFailure,
    ready: EmbodiedIndividualityReady,
    deed_truth: Moment<Deed>,
}

impl PhrenologyObservation {
    fn new(ready: EmbodiedIndividualityReady, deed_truth: Moment<Deed>) -> Self {
        Self {
            certainty_claim: "The reality and living presence of a human being is his skull (V.158): \
                              mental traits correspond causally to cranial bumps and hollows",
            audited_loci: [
                BodilyLocusCandidate::WorkOrSexOrgan,
                BodilyLocusCandidate::LiverOrHeart,
                BodilyLocusCandidate::BrainAndSpinalCord,
                BodilyLocusCandidate::SkullBone,
            ],
            skull: CaputMortuum::ossified_skull(),
            causality_failure: SkullCausalityFailure {
                mechanical_push_direction_undecidable: true,
                grape_shape_vs_wine_taste_independence: true,
                stimulus_swells_or_shrivels_undecidable:
                    "Undecided whether stimulus causes swelling (cantharides plaster) or \
                     shriveling (vinegar) (V.157)",
            },
            ready,
            deed_truth,
        }
    }
}

impl ShapeOfConsciousness for PhrenologyObservation {
    const NAME: &'static str = "V.A.c.3 Phrenology (Gall / Skull-Bone Caput Mortuum)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 144, 173, 216, 228);

    type Certainty = &'static str;
    type Truth = &'static str;
    type Contradiction = PhrenologyContradiction;
    type Next = InfiniteJudgmentSpiritIsBone;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(PhrenologyContradiction {
            causality_failure: self.causality_failure.clone(),
            sand_grains_arbitrariness: "Assigning mental traits to skull loci is as arbitrary as \
                                        each child of Israel picking a grain of sand on the seashore \
                                        or blaming rain on roast pork for dinner (V.163–164)",
            propensity_evasion: self.skull.evade_counterexample("murderous proclivity"),
            palpable_retort: "Bashing in the skull of the one making the judgment, to demonstrate \
                              as palpably as his knowledge that a bone is not a human being's true \
                              reality (V.171 [M227–M228])",
            threshold_of_reversal: "Like the Jewish people at the threshold of salvation, a spirit \
                                    is all the greater, the greater the opposition from which it \
                                    finds its way back to itself (V.173 [M228])",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            self.certainty_claim,
            contradiction,
            "At its abject nadir, observational reason finally articulates openly what it meant \
             all along: the Infinite Judgment 'The being of Spirit is a bone' (V.173–178)",
        );
        InfiniteJudgmentSpiritIsBone::new(
            self.ready,
            self.deed_truth,
            Moment::preserve("CaputMortuum", self.skull),
        )
    }
}

// ===========================================================================
// Part 4: Retrospect, the Infinite Judgment & Reversal (V.174–185, [M228–M233])
// ===========================================================================

/// Retrospect of the five stages traversed by Observational Reason (`V.174–177`, `[M228–M230]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationalRetrospect {
    pub stages: [&'static str; 5],
}

impl ObservationalRetrospect {
    /// Summarizes the progression recounted by Hegel in `V.174–177`.
    pub const fn full_arc() -> Self {
        Self {
            stages: [
                "1. Inorganic nature: sensuous things dissolve into pure process & universal materialities (V.174)",
                "2. Organic nature: process exists as unitary life, yet free only latently (V.174–175)",
                "3. Pure self-consciousness: fixed laws of thought collapse into unitary thinking self (V.176)",
                "4. Psychology & Physiognomy: external world and speaking countenance prove indifferent signs (V.176)",
                "5. Phrenology: observation falls back upon a lifeless bare thing — the bone (V.177)",
            ],
        }
    }
}

/// Subject extreme of the Infinite Judgment (`V.178–180`): Spirit / Self-Consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritBeing(pub FuerSich<&'static str>);

/// Predicate extreme of the Infinite Judgment (`V.178–180`): the lifeless Bone / Thinghood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoneThing(pub AnSich<&'static str>);

/// Hegel's notorious paragraph `V.185` (`[M233]`): comparing a consciousness
/// that grasps the infinite judgment yet remains stuck at representational
/// thinking to nature's naïve combination of the highest and lowest organs!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatureOrganConjunction {
    /// Highest fulfillment of natural life: generation — analogous to the
    /// **Infinite Judgment comprehended conceptually** (life comprehending itself).
    OrganOfGeneration,
    /// Lowest function: urination — analogous to remaining at **representational
    /// consciousness** while uttering the infinite judgment (*"functioning on a
    /// par with pissing"*, `V.185`).
    OrganOfUrination,
}

/// The two diametrically opposed ways of reading the Infinite Judgment
/// `"The being of Spirit is a bone"` (`V.179–185`, `[M230–M233]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfiniteJudgmentReading {
    /// **Nonconceptual Representational Reading** (`V.181–185`): holds Self and
    /// Bone rigidly apart as fixed independent things while equating them
    /// (camouflaging the garishness with brain fibers, sign, or cause/effect) —
    /// degenerating to the lowest representational absurdity (`OrganOfUrination`).
    RepresentationalFixation {
        brain_fibers_excuse_fails: bool,
        nature_analogy: NatureOrganConjunction,
        hegel_verdict: &'static str,
    },
    /// **Speculative Self-Sublating Reading** (`V.179–180`): grasps the infinite
    /// judgment (*"the self is a thing"*) through its speculative recoil —
    /// Thinghood IS Self-Consciousness! Immediacy (`Sein`) transitions into
    /// negativity (`Fürsichsein`), inverting passive Observation into active
    /// Self-Actualization (`OrganOfGeneration`).
    SpeculativeSelfSublation {
        recoiled_truth: &'static str,
        nature_analogy: NatureOrganConjunction,
        inverted_stance: &'static str,
    },
}

/// Contradiction driving the great **Reversal of Observational Reason**
/// (`V.178–185`, `[M230–M233]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfiniteJudgmentReversal {
    pub sentence: &'static str,
    pub crude_reading: InfiniteJudgmentReading,
    pub speculative_reading: InfiniteJudgmentReading,
}

impl fmt::Display for InfiniteJudgmentReversal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Infinite Judgment '{}' self-sublates: taken representationally it degenerates into \
             crude absurdity (V.185); grasped speculatively, Thinghood IS Self-Consciousness, \
             inverting passive observation into active self-creation (V.179–180)",
            self.sentence
        )
    }
}

/// **The Infinite Judgment: "The being of Spirit is a bone"**
/// (*Das Sein des Geistes ist ein Knochen*, `V.174–185`, `[M228–M233]`):
/// the culminating speculative proposition of Observational Reason, whose
/// self-sublating recoil reverses passive Observation into Active Reason
/// (`V.B`, [`ObservationalOutcome`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfiniteJudgmentSpiritIsBone {
    /// Canonical speculative proposition uniting Spirit and Bone (`V.178`).
    pub proposition: SpeculativeProposition<SpiritBeing, BoneThing>,
    /// Five-stage retrospect of Observational Reason (`V.174–177`).
    pub retrospect: ObservationalRetrospect,
    /// Exact Fuss & Dobbins phrasing (`V.178`): `"the being of the mind is a bone"`.
    pub fuss_dobbins_phrasing: &'static str,
    /// Canonical German original (`[M230]`): `"Das Sein des Geistes ist ein Knochen"`.
    pub german_original: &'static str,
    rational_certainty: Moment<RationalCertainty>,
    deed_truth: Moment<Deed>,
    caput_mortuum: Moment<CaputMortuum>,
}

impl InfiniteJudgmentSpiritIsBone {
    /// Canonical text for [`ObservationalOutcome::infinite_judgment_spirit_is_bone`].
    pub const CANONICAL_SENTENCE: &'static str = "The being of Spirit is a bone";

    fn new(
        ready: EmbodiedIndividualityReady,
        deed_truth: Moment<Deed>,
        caput_mortuum: Moment<CaputMortuum>,
    ) -> Self {
        let proposition = SpeculativeProposition::new(
            SpiritBeing(FuerSich::new("The being of Spirit (Self-Consciousness)")),
            BoneThing(AnSich::new("a bone (lifeless immediate Thinghood)")),
            Self::CANONICAL_SENTENCE,
        );
        Self {
            proposition,
            retrospect: ObservationalRetrospect::full_arc(),
            fuss_dobbins_phrasing: "the being of the mind is a bone",
            german_original: "Das Sein des Geistes ist ein Knochen",
            rational_certainty: ready.rational_certainty,
            deed_truth,
            caput_mortuum,
        }
    }

    /// Evaluates the crude representational reading (`V.181–185`, `[M231–M233]`).
    pub fn representational_reading(&self) -> InfiniteJudgmentReading {
        InfiniteJudgmentReading::RepresentationalFixation {
            brain_fibers_excuse_fails: true,
            nature_analogy: NatureOrganConjunction::OrganOfUrination,
            hegel_verdict: "Remaining at representation while cognizant of this infinite judgment \
                            is functioning on a par with pissing (V.185 [M233])",
        }
    }

    /// Evaluates the speculative self-sublating reading (`V.179–180`, `[M230–M231]`):
    /// executes the speculative recoil (`Bone -> Spirit`) showing that immediate
    /// Thinghood sublates itself into active presence-to-self (`Fürsichsein`).
    pub fn speculative_reading(&self) -> InfiniteJudgmentReading {
        InfiniteJudgmentReading::SpeculativeSelfSublation {
            recoiled_truth: "Thinghood IS Self-Consciousness: the Category transitions from \
                             immediate being (Sein) to active presence-to-self (Fürsichsein)",
            nature_analogy: NatureOrganConjunction::OrganOfGeneration,
            inverted_stance: "Consciousness no longer seeks to find itself passively in given \
                              things, but to create itself through its own activity (V.180)",
        }
    }

    /// Executes the speculative recoil (*Gegenstoß*) of `"The being of Spirit is a bone"`
    /// (`V.178–180`), flipping predicate and subject to reveal that Thinghood is
    /// Self-Consciousness!
    pub fn execute_speculative_recoil(
        self,
    ) -> (
        SpeculativeProposition<BoneThing, SpiritBeing>,
        Moment<RationalCertainty>,
        Moment<Deed>,
        Moment<CaputMortuum>,
    ) {
        (
            self.proposition.recoil(),
            self.rational_certainty,
            self.deed_truth,
            self.caput_mortuum,
        )
    }
}

impl Sublate<ObservationalOutcome> for InfiniteJudgmentSpiritIsBone {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ObservationalOutcome {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for InfiniteJudgmentSpiritIsBone {
    const NAME: &'static str = "V.A.c.4 Infinite Judgment: 'The being of Spirit is a bone'";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 174, 185, 228, 233);

    type Certainty = SpeculativeProposition<SpiritBeing, BoneThing>;
    type Truth = ObservationalOutcome;
    type Contradiction = InfiniteJudgmentReversal;
    type Next = ObservationalOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.proposition
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(InfiniteJudgmentReversal {
            sentence: Self::CANONICAL_SENTENCE,
            crude_reading: self.representational_reading(),
            speculative_reading: self.speculative_reading(),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        let sentence = self.proposition.sentence;

        // Speculative recoil: Bone (immediate Thinghood) <-> Spirit (Self-Consciousness)
        let (recoiled, rational_certainty, deed_truth, caput_mortuum) =
            self.execute_speculative_recoil();

        let mediated_inversion = recoiled.comprehend(|bone, spirit| {
            let alienated_thing: FuerAnderes<String> = bone.0.externalize(|b| {
                format!(
                    "{} recoils into {} (sublating '{}' and preserving deed {:?}, caput mortuum organ={})",
                    b,
                    spirit.0.explicit(),
                    sentence,
                    deed_truth.get(),
                    caput_mortuum.get().is_organ_of_action
                )
            });
            alienated_thing.return_into_self(|mediated| {
                format!(
                    "Observation inverted into Active Self-Actualization: consciousness no longer \
                     seeks to find itself in immediately given things, but to create itself through \
                     its own activity [{}]",
                    mediated
                )
            })
        });

        trace.record(
            Self::CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            sentence,
            contradiction,
            "Category passes from immediate being to presence-to-self: passive Observation \
             inverts into Active Self-Actualization of Rational Self-Consciousness (V.180 -> V.B)",
        );

        ObservationalOutcome {
            rational_certainty,
            infinite_judgment_spirit_is_bone: Self::CANONICAL_SENTENCE,
            observation_inverted_into_action: mediated_inversion,
        }
    }
}

/// Runs **V.A.c Physiognomy and Phrenology** (`V.119–185`, `[M206–M233]`),
/// culminating in the Infinite Judgment and producing [`ObservationalOutcome`].
pub fn run(
    input: EmbodiedIndividualityReady,
    trace: &mut PhenomenologicalTrace,
) -> ObservationalOutcome {
    let body = EmbodiedBodyObservation::begin(input);
    let physiognomy = body.experience(trace);
    let phrenology = physiognomy.experience(trace);
    let infinite_judgment = phrenology.experience(trace);
    infinite_judgment.sublate(trace)
}

/// Paragraph coverage for **V.A.c Physiognomy and Phrenology** (`V.119–185`, `[M206–M233]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.A.c Embodied Individuality: Innate vs. Formed Body and the Paradox of Organs of Enactment",
            rust_module: "observational::physiognomy_phrenology",
            citation: Citation::new(BookPart::Ch5Reason, 119, 125, 206, 209),
            core_concepts: &[
                "Innate vs. Formed Body",
                "Speaking Mouth & Laboring Hand",
                "Expressing Inner Both Too Much and Too Little",
            ],
        },
        SectionCoverage {
            heading: "V.A.c Physiognomy: Hand, Countenance, Lichtenberg's Refutation, and the Primacy of the Deed",
            rust_module: "observational::physiognomy_phrenology",
            citation: Citation::new(BookPart::Ch5Reason, 126, 143, 209, 216),
            core_concepts: &[
                "Astrology, Palmistry, and Solon",
                "The Hand as Living Architect of Fortune",
                "Countenance vs. Discardable Mask",
                "Lichtenberg's Bold Move & Box on the Ear",
                "True Being of Man Is His Deed (Tat)",
            ],
        },
        SectionCoverage {
            heading: "V.A.c Phrenology: Caput Mortuum, Cranial Bumps vs. Possibility, and the Extreme of Reified Spirit",
            rust_module: "observational::physiognomy_phrenology",
            citation: Citation::new(BookPart::Ch5Reason, 144, 173, 216, 228),
            core_concepts: &[
                "Brain vs. Skull as Caput Mortuum",
                "Mechanical Causality & Pre-Established Harmony Critique",
                "Hamlet over Yorick's Skull",
                "Bumps and Hollows / Imaginary vs. Conceptual Possibility",
                "Evasion into Propensity ('Means X ... Yet Doesn't')",
                "Threshold of Reversal",
            ],
        },
        SectionCoverage {
            heading: "V.A.c Retrospect, the Infinite Judgment ('The being of Spirit is a bone'), and Reversal into Self-Actualization",
            rust_module: "observational::physiognomy_phrenology",
            citation: Citation::new(BookPart::Ch5Reason, 174, 185, 228, 233),
            core_concepts: &[
                "Five-Stage Retrospect of Observation",
                "Infinite Judgment: The Being of Spirit Is a Bone",
                "Speculative Recoil: Thinghood Is Self-Consciousness",
                "Generation vs. Urination Analogy (V.185)",
                "Reversal from Passive Observation into Active Self-Actualization",
            ],
        },
    ]
}

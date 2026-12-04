//! Part II of Chapter VIII (`VIII.¶25–36`, `[M523–M528]`):
//! **The Existence of Science in Time, the Sublation of Time, Experience as
//! Substance Becoming Subject, and the Recollection of Modern Philosophy**.
//!
//! Having attained the pure element of Science (`VIII.¶21–24`), Hegel addresses
//! why Science cannot appear in time before Spirit completes its phenomenological
//! labor (`VIII.¶25–27`), formulates his famous thesis that **"Time is the Concept
//! itself that is there"** (*Die Zeit ist der Begriff selbst, der da ist*) — which
//! Spirit **annuls / sublates** (*tilgt die Zeit*) once it comprehends itself
//! (`VIII.¶28–30`) — and traces the actual historical-philosophical trajectory of
//! modern thought (`VIII.¶31–36`):
//!
//! - Crude Religious Community struggling with alien essence (`VIII.¶31`),
//! - **Descartes & Spinoza**: unity of thought and extension / Oriental substance
//!   bereft of self (`VIII.¶32`),
//! - **Leibniz / Enlightenment Individualism**: recoil in horror from selfless
//!   substance, asserting individuality (`VIII.¶32`),
//! - **Culture, Utility, Total Freedom -> Kant & Fichte**: `I = I` shifting essence
//!   from thought-and-extension to thought-and-time (`VIII.¶33`),
//! - **Schelling**: critique of the empty **abyss of the absolute** (*Abgrund des
//!   Absoluten*) where content is externally snatched or annihilated (`VIII.¶34`),
//! - **True Spirit's Strength**: neither abstract inwardness nor abyssal submersion,
//!   but self-distantiation staying self-same amidst otherness (`VIII.¶35–36`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, ShapeOfConsciousness, SpeculativeProposition, Sublate,
    TransitionKind,
};

use crate::reconciliation::AbsoluteKnowingStandpoint;

// ---------------------------------------------------------------------------
// Citations for Part II (VIII.¶25–36, [M523–M528])
// ---------------------------------------------------------------------------

/// `VIII.¶25–27 [M523–M524]`: Priority of noetic substance over conceptual form;
/// concealment in representational consciousness; order of whole vs. moments.
pub const CIT_SUBSTANCE_PRIOR_TO_CONCEPT: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 25, 27, 523, 524);

/// `VIII.¶28 [M524–M525]`: *"Time is conceptual being itself..."* and its sublation
/// (*Tilgung der Zeit*) when Conception grasps itself.
pub const CIT_TIME_IS_CONCEPT: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 28, 28, 524, 525);

/// `VIII.¶29–30 [M525–M526]`: *"Nothing is known that isn't in experience"*,
/// substance becoming subject, and consummation of World-Spirit.
pub const CIT_EXPERIENCE_AND_WORLD_SPIRIT: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 29, 30, 525, 526);

/// `VIII.¶31 [M526]`: Actual history of the crude religious community turning from
/// alien externalism toward its own world and presence.
pub const CIT_CRUDE_RELIGIOUS_COMMUNITY: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 31, 31, 526, 526);

/// `VIII.¶32 [M526]`: Observation -> Descartes & Spinoza (thought/extension,
/// substance without self) -> recoil in horror -> Leibnizian individuality.
pub const CIT_DESCARTES_SPINOZA_LEIBNIZ: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 32, 32, 526, 526);

/// `VIII.¶33 [M526–M527]`: Culture, Utility, Total Freedom -> Kant & Fichte (`I = I`),
/// shifting from thought-and-extension to thought-and-time.
pub const CIT_KANT_FICHTE_I_EQUALS_I: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 33, 33, 526, 527);

/// `VIII.¶34 [M527]`: Critique of Schelling's empty abyss of the absolute
/// (*Abgrund des Absoluten*).
pub const CIT_SCHELLING_ABYSS_CRITIQUE: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 34, 34, 527, 527);

/// `VIII.¶35–36 [M527–M528]`: Spirit's true strength: staying self-same in
/// self-distantiation and letting differentiated content animate itself into unity.
pub const CIT_SPIRIT_STRENGTH: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 35, 36, 527, 528);

// ===========================================================================
// 1. Priority of Noetic Substance Over Conceptual Form (VIII.¶25–27)
// ===========================================================================

/// Contrasts the temporal order of priority between **Consciousness** and
/// **Conceptual Knowing** (`VIII.¶26–27 [M524]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WholeVsMomentsOrder {
    /// In conscious / representational existence, the uncomprehended whole (undeveloped
    /// noetic substance) exists *prior* to its articulated moments (`VIII.¶27`).
    WholeBeforeMomentsInConsciousness,
    /// In self-knowing Conception (*Begriff*), the abstract moments appear *earlier*
    /// than the fully fleshed-out whole, which emerges through their dynamic (`VIII.¶27`).
    MomentsBeforeWholeInConcept,
}

/// Models why Science does not appear in time before Spirit completes its
/// formative work (`VIII.¶25–27 [M523–M524]`):
/// - Noetic substance exists first as undeveloped simplicity (*an sich*).
/// - Its manifestation in representational consciousness is actually a **concealment**,
///   because substance there is bereft of its fully activated self.
/// - Self-consciousness begins with abstract moments and progressively wrests the
///   entire edifice of substance's determinations into itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubstancePriorToConcept {
    pub undeveloped_substance: AnSich<&'static str>,
    pub representation_is_concealment: bool,
    pub consciousness_order: WholeVsMomentsOrder,
    pub conceptual_order: WholeVsMomentsOrder,
    pub wrested_determinations: Vec<&'static str>,
}

impl SubstancePriorToConcept {
    /// Constructs the asymmetry between undeveloped substance and emerging concept (`VIII.¶25–27`).
    pub fn new() -> Self {
        Self {
            undeveloped_substance: AnSich::new(
                "noetic substance in undeveloped simplicity — inner self of a spirit not yet explicitly actualized",
            ),
            representation_is_concealment: true,
            consciousness_order: WholeVsMomentsOrder::WholeBeforeMomentsInConsciousness,
            conceptual_order: WholeVsMomentsOrder::MomentsBeforeWholeInConcept,
            wrested_determinations: vec![
                "immediate thinghood",
                "relational specificity",
                "universal essence",
                "self-conscious subjectivity",
            ],
        }
    }

    /// Transitions into the dialectic of Time as the existing Concept (`VIII.¶28`).
    pub fn confront_time(
        self,
        standpoint: AbsoluteKnowingStandpoint,
        trace: &mut PhenomenologicalTrace,
    ) -> TimeAsExistingConcept {
        trace.record(
            CIT_SUBSTANCE_PRIOR_TO_CONCEPT,
            TransitionKind::Sublation,
            "Noetic Substance Prior to Conceptual Form",
            "In actual reality, undeveloped substance appears first in representational consciousness as an uncomprehended whole",
            "Manifestation in representation is actually a concealment, because substance there lacks its activated self; self-consciousness starts only with meager abstract moments",
            "Through its dynamic, self-consciousness wrests the entire edifice of substance into itself, revealing why Spirit unfolds in Time",
        );

        TimeAsExistingConcept {
            standpoint,
            substance_priority: Moment::preserve("SubstancePriorToConcept", self),
            thesis: "Time is the Concept itself that is there (Die Zeit ist der Begriff selbst, der da ist)",
            concept_fully_grasped: false,
        }
    }
}

impl Default for SubstancePriorToConcept {
    fn default() -> Self {
        Self::new()
    }
}

// ===========================================================================
// 2. Time as the Existing Concept & the Sublation of Time (VIII.¶28–30)
// ===========================================================================

/// Immanent contradiction of Spirit still appearing in alien Time (`VIII.¶28 [M525]`):
/// so long as Spirit has not grasped its pure Concept, Time confronts it externally
/// as its **destiny and necessity** (*Schicksal und Notwendigkeit*) — a vaguely
/// intuited "external" self rather than the self comprehended by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalDestinyContradiction {
    pub thesis: &'static str,
    pub necessity_of_incomplete_spirit: &'static str,
}

impl fmt::Display for TemporalDestinyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} — while uncomprehended, Time remains {}",
            self.thesis, self.necessity_of_incomplete_spirit
        )
    }
}

/// **Time as the Concept Itself** (`VIII.¶28 [M524–M525]`):
/// *"Time is conceptual being itself, matter-of-factly presenting itself to
/// consciousness as something vaguely intuited, on account of which spirit emerges
/// perforce in the course of time, doing so as long as it doesn't have a full grasp
/// of its pure conceptual nature, hasn't, in other words, annulled time."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeAsExistingConcept {
    pub standpoint: AbsoluteKnowingStandpoint,
    pub substance_priority: Moment<SubstancePriorToConcept>,
    pub thesis: &'static str,
    pub concept_fully_grasped: bool,
}

impl ShapeOfConsciousness for TimeAsExistingConcept {
    const NAME: &'static str = "Time as the Existing Concept (Die Zeit als daseiender Begriff)";
    const CITATION: Citation = CIT_TIME_IS_CONCEPT;

    type Certainty = &'static str;
    type Truth = SublatedTime;
    type Contradiction = TemporalDestinyContradiction;
    type Next = SublatedTime;

    fn certainty(&self) -> &Self::Certainty {
        &self.thesis
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.concept_fully_grasped {
            Comparison::Contradiction(TemporalDestinyContradiction {
                thesis: self.thesis,
                necessity_of_incomplete_spirit: "the destiny and necessity of incomplete Spirit, compelling self-consciousness to enrich consciousness and vindicate inner substance",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.sublate(trace)
    }
}

impl Sublate<SublatedTime> for TimeAsExistingConcept {
    /// **Cancels / annuls Time** (*tilgt die Zeit*, `VIII.¶28 [M525]`):
    /// in grasping itself, Conception sublates its temporal form, comprehends
    /// empty intuition, and becomes **comprehended and comprehending intuition**.
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SublatedTime {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Time already sublated".to_string(),
        };

        trace.record(
            CIT_TIME_IS_CONCEPT,
            TransitionKind::Sublation,
            Self::NAME,
            self.thesis,
            contradiction,
            "Grasping its pure Concept, Spirit annuls/sublates Time (tilgt die Zeit): empty temporal intuition becomes comprehended and comprehending intuition",
        );

        let experience_cycle = ExperienceCycle::complete();
        let world_spirit = WorldSpiritConsummation::complete();

        trace.record(
            CIT_EXPERIENCE_AND_WORLD_SPIRIT,
            TransitionKind::Recollection,
            "Experience Cycle & Consummation of World-Spirit",
            experience_cycle.maxim,
            "Substance cannot consummate itself as self-conscious Science until Spirit has first fulfilled itself objectively as World-Spirit (Weltgeist)",
            "Substance transforms into Subject, cycling back upon itself and reaching its presupposed beginning at the end; Science truly knows what Religion first expressed in time",
        );

        SublatedTime {
            standpoint: self.standpoint,
            substance_priority: self.substance_priority,
            time_annulled_by_concept: true,
            comprehended_intuition: AnUndFuerSich::new(
                "comprehended and comprehending intuition (begriffenes und begreifendes Anschauen)",
            ),
            experience_cycle,
            world_spirit,
        }
    }
}

/// The circular dynamic of Experience (`VIII.¶29 [M525]`):
/// *"Nothing is known that isn't in experience"* — transforming the implicit
/// (`AnSich`, substance) into the self-evident (`AnUndFuerSich`, subject/concept),
/// cycling back upon itself so that it presupposes its beginning and arrives at that
/// beginning only at the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperienceCycle {
    pub maxim: &'static str,
    pub substance_to_subject: AnUndFuerSich<&'static str>,
    pub reaches_beginning_only_at_end: bool,
}

impl ExperienceCycle {
    /// Enacts the experiential circle transforming substance into subject (`VIII.¶29`).
    pub fn complete() -> Self {
        let implicit_substance = AnSich::new("substance as implicit object of consciousness");
        let self_conscious_object = implicit_substance
            .externalize(|s| format!("{s} reflected through experience"))
            .sublate_into_actuality(|_| {
                "subject / sublated object: the Concept cycling back to its presupposed beginning"
            });

        Self {
            maxim: "Nothing is known that isn't in experience",
            substance_to_subject: self_conscious_object,
            reaches_beginning_only_at_end: true,
        }
    }
}

/// Consummation of **World-Spirit** (*Weltgeist*, `VIII.¶30 [M525–M526]`):
/// differentiates into intuited Concept (**Time**) and substantive content,
/// explaining why Religion articulates Spirit's content earlier in time than
/// Science, while only Science truly knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldSpiritConsummation {
    pub religion_precedes_science_in_time: bool,
    pub science_alone_truly_knows_spirit: bool,
    pub world_spirit_fulfilled: bool,
}

impl WorldSpiritConsummation {
    /// Constructs the fulfilled standpoint of World-Spirit (`VIII.¶30`).
    pub const fn complete() -> Self {
        Self {
            religion_precedes_science_in_time: true,
            science_alone_truly_knows_spirit: true,
            world_spirit_fulfilled: true,
        }
    }
}

/// Result of sublating Time (`VIII.¶28–30 [M525–M526]`): Time is no longer an alien
/// external destiny, but comprehended and comprehending intuition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SublatedTime {
    pub standpoint: AbsoluteKnowingStandpoint,
    pub substance_priority: Moment<SubstancePriorToConcept>,
    pub time_annulled_by_concept: bool,
    pub comprehended_intuition: AnUndFuerSich<&'static str>,
    pub experience_cycle: ExperienceCycle,
    pub world_spirit: WorldSpiritConsummation,
}

impl SublatedTime {
    /// Enters the historical-philosophical recollection of how Spirit advanced
    /// the form of its self-knowledge in actual history and modern philosophy (`VIII.¶31–36`).
    pub fn recollect_modern_philosophy(
        self,
        trace: &mut PhenomenologicalTrace,
    ) -> ModernPhilosophyRecollection {
        ModernPhilosophyRecollection::traverse(self, trace)
    }
}

// ===========================================================================
// 3. Actual History & Recollection of Modern Philosophy (VIII.¶31–36)
// ===========================================================================

/// Stage 1 of actual history (`VIII.¶31 [M526]`): the initial **crude religious
/// community**, whose way of life is harsher and more barbaric the deeper its inner
/// spirit, struggling with an alien content until it abandons externalistic ways
/// and turns to its own world and presence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrudeReligiousCommunity {
    pub alien_essence_struggle: &'static str,
    pub externalism_abandoned: bool,
    pub intellectual_world_animated_by_self: bool,
}

impl CrudeReligiousCommunity {
    /// Transitions from barbaric alienism to turning toward the actual world (`VIII.¶31`).
    pub const fn awaken_to_presence() -> Self {
        Self {
            alien_essence_struggle: "torpid self struggling harshly with an alien religious content in externalistic ways",
            externalism_abandoned: true,
            intellectual_world_animated_by_self: true,
        }
    }
}

/// Stage 2 (`VIII.¶32 [M526]`): **Descartes & Spinoza** — observation encounters
/// existence in the form of thought and affirms the abstract unity of **thinking
/// and being** / **extension and being** (reviving in purer thought the primal light
/// and substance of the Orient), yet without the self!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescartesAndSpinoza {
    pub unity_formula: SpeculativeProposition<&'static str, &'static str>,
    pub revives_oriental_substance: bool,
    pub lacks_self_consciousness: bool,
}

impl DescartesAndSpinoza {
    /// Constructs the Cartesian-Spinozist unity of thought and extension (`VIII.¶32`).
    pub const fn new() -> Self {
        Self {
            unity_formula: SpeculativeProposition::new(
                "Pure Thought",
                "Extension / Being (primal light purified)",
                "Abstract oneness of thinking and being, extension and being (Substance without Self)",
            ),
            revives_oriental_substance: true,
            lacks_self_consciousness: true,
        }
    }
}

impl Default for DescartesAndSpinoza {
    fn default() -> Self {
        Self::new()
    }
}

impl DeterminateNegation for DescartesAndSpinoza {
    type Negated = LeibnizianIndividuality;

    /// Spirit **recoils in horror** (*schaudert zurück*) from selfless substantiality
    /// and in opposition to it asserts **individuality** (Leibniz's monad / Enlightenment
    /// individualism, `VIII.¶32`).
    fn determinate_negate(self) -> Self::Negated {
        LeibnizianIndividuality {
            recoil_from_selfless_substance: true,
            monadic_individuality: FuerSich::new(
                "affirmation of individuality (Leibnizian monad / Enlightenment self) opposing abstract selfless substance",
            ),
        }
    }
}

/// Stage 3 (`VIII.¶32 [M526]`): **Leibniz & Enlightenment Individualism** — the
/// horrified recoil from Spinoza's selfless substance into affirmative individuality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeibnizianIndividuality {
    pub recoil_from_selfless_substance: bool,
    pub monadic_individuality: FuerSich<&'static str>,
}

impl DeterminateNegation for LeibnizianIndividuality {
    type Negated = KantFichteIEqualsI;

    /// Externalizing individuality through Culture, Utility, and Total Freedom brings
    /// to light Spirit's deepest thought: **`I = I`** (`VIII.¶33`).
    fn determinate_negate(self) -> Self::Negated {
        let externalized_in_culture: FuerAnderes<&'static str> = self
            .monadic_individuality
            .relate_to_other(|_| "individuality externalized through Culture, Utility, and Total Freedom");
        let self_identical_i = externalized_in_culture
            .return_into_self(|_| "I = I (self-reflecting dynamism of utter negativity)");

        KantFichteIEqualsI {
            pure_i_equals_i: self_identical_i,
            earlier_unity_thought_extension: "objective repose of extension (Descartes/Spinoza)",
            new_unity_thought_time: "restless variation of time coinciding internally with pure identity of the I (Kant/Fichte)",
            abstractly_opposed_to_non_i: true,
        }
    }
}

/// Stage 4 (`VIII.¶33 [M526–M527]`): **Culture, Utility, Total Freedom -> Kant & Fichte**:
/// Spirit utters its deepest thought, **`I = I`**, shifting the grasp of essence from
/// the **unity of thought and extension** (repose) to the **unity of thought and time**
/// (restless variation returning into self-identity).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KantFichteIEqualsI {
    pub pure_i_equals_i: FuerSich<&'static str>,
    pub earlier_unity_thought_extension: &'static str,
    pub new_unity_thought_time: &'static str,
    pub abstractly_opposed_to_non_i: bool,
}

impl KantFichteIEqualsI {
    /// Transitions to the critique of Schelling's undifferentiated identity (`VIII.¶34`).
    pub fn confront_schelling_identity(self) -> SchellingAbyssCritique {
        SchellingAbyssCritique {
            kant_fichte_moment: Moment::preserve("KantFichteIEqualsI", self),
            intellectual_intuition_claim: "A = A: substance present to itself alone as undifferentiated absolute oneness",
            content_externally_tossed_into_abyss: true,
        }
    }
}

/// Immanent contradiction of Schelling's abstract identity / intellectual intuition
/// (`VIII.¶34 [M527]`): substance without internal self-reflection as subject becomes
/// a contentless intuition or an **abyss of the absolute** (*Abgrund des Absoluten*)
/// into which contingent sensory content is externally tossed without necessity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbyssalAbsoluteContradiction {
    pub claim: &'static str,
    pub defect: &'static str,
}

impl fmt::Display for AbyssalAbsoluteContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.claim, self.defect)
    }
}

/// Stage 5 (`VIII.¶34 [M527]`): **Critique of Schelling's Intellectual Intuition
/// (`A = A` / Abyss of the Absolute)**:
/// Substance present to itself alone is contentless intuition; all determinate
/// diversity falls outside it in extraneous reflection, snatched externally from
/// sense perception and tossed into the abyss of the absolute without any clue as
/// to *how* and *why* differentiation arises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchellingAbyssCritique {
    pub kant_fichte_moment: Moment<KantFichteIEqualsI>,
    pub intellectual_intuition_claim: &'static str,
    pub content_externally_tossed_into_abyss: bool,
}

impl ShapeOfConsciousness for SchellingAbyssCritique {
    const NAME: &'static str = "Schellingian Identity / Abyss of the Absolute (A = A)";
    const CITATION: Citation = CIT_SCHELLING_ABYSS_CRITIQUE;

    type Certainty = &'static str;
    type Truth = TrueSelfDistantiatingSpirit;
    type Contradiction = AbyssalAbsoluteContradiction;
    type Next = TrueSelfDistantiatingSpirit;

    fn certainty(&self) -> &Self::Certainty {
        &self.intellectual_intuition_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.content_externally_tossed_into_abyss {
            Comparison::Contradiction(AbyssalAbsoluteContradiction {
                claim: self.intellectual_intuition_claim,
                defect: "Lacking self-reflection as Subject, all determinate content falls outside in extraneous reflection — either snatched randomly from sense perception or tossed into the abyss of the absolute without necessity",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Already mediated as Subject-Substance".to_string(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            self.intellectual_intuition_claim,
            contradiction,
            "Overcomes both abstract Fichtean inwardness and Schelling's abyssal absolute: Spirit is self-distantiating Subject-Substance",
        );

        let result = TrueSelfDistantiatingSpirit::from_critique(self.kant_fichte_moment);

        trace.record(
            CIT_SPIRIT_STRENGTH,
            TransitionKind::Sublation,
            "True Spirit's Strength: Self-Distantiating Subject-Substance",
            result.strength_of_spirit,
            "Neither dread of objectivity (Fichtean I entrenched against substance) nor submersion in an abyssal absolute (Spinoza/Schelling)",
            "Spirit stays self-same in distancing itself from itself, putting both Für-sich and An-sich in their place as Moments while watching differentiated content animate itself back to unity",
        );

        result
    }
}

/// Stage 6 (`VIII.¶35–36 [M527–M528]`): **True Spirit as Self-Distantiating
/// Subject-Substance**:
/// - Rejects withdrawal into pure inwardness (dread of being shut outside oneself).
/// - Rejects sheer submersion in substance with distinctness nullified.
/// - Embodies **Spirit's strength** (*Kraft des Geistes*): remaining self-same in
///   the very act of distancing itself from itself, putting both *für sich* and
///   *an sich* in their place as preserved [`Moment`]s, and exercising pure knowing's
///   seeming passivity as differentiated content animates itself from within and
///   returns to unity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrueSelfDistantiatingSpirit {
    pub kant_fichte_preserved: Moment<KantFichteIEqualsI>,
    pub strength_of_spirit: &'static str,
    pub presence_to_self_moment: Moment<FuerSich<&'static str>>,
    pub existence_in_self_moment: Moment<AnSich<&'static str>>,
    pub knowing_as_seeming_passivity: &'static str,
    pub subject_substance_unity: AnUndFuerSich<&'static str>,
}

impl TrueSelfDistantiatingSpirit {
    /// Constructs true self-distantiating Spirit (`VIII.¶35–36`).
    pub fn from_critique(kant_fichte_preserved: Moment<KantFichteIEqualsI>) -> Self {
        Self {
            kant_fichte_preserved,
            strength_of_spirit: "Spirit stays self-same in the very process of distancing itself from itself",
            presence_to_self_moment: Moment::preserve(
                "FuerSichAsMoment",
                FuerSich::new("self-consciousness no longer entrenched in dread against objectivity"),
            ),
            existence_in_self_moment: Moment::preserve(
                "AnSichAsMoment",
                AnSich::new("substance no longer an abyss swallowing distinctness"),
            ),
            knowing_as_seeming_passivity: "taking note of how differentiated content is animated from within and returns to a unity of its own",
            subject_substance_unity: AnUndFuerSich::new(
                "Subject emerging from Substance, making Substance object and content while sublating their alien distinctness",
            ),
        }
    }
}

/// Complete historical-philosophical recollection of Part II (`VIII.¶25–36 [M523–M528]`),
/// preserving Sublated Time and every milestone of modern philosophy up to True Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernPhilosophyRecollection {
    pub sublated_time: SublatedTime,
    pub crude_community: Moment<CrudeReligiousCommunity>,
    pub descartes_spinoza: Moment<DescartesAndSpinoza>,
    pub leibniz_individuality: Moment<LeibnizianIndividuality>,
    pub true_spirit: TrueSelfDistantiatingSpirit,
}

impl ModernPhilosophyRecollection {
    /// Traverses `VIII.¶31–36`, recording every philosophical critique and reversal
    /// in `trace`.
    pub fn traverse(sublated_time: SublatedTime, trace: &mut PhenomenologicalTrace) -> Self {
        let community = CrudeReligiousCommunity::awaken_to_presence();
        trace.record(
            CIT_CRUDE_RELIGIOUS_COMMUNITY,
            TransitionKind::Recollection,
            "Crude Religious Community Entering Actual History",
            "Initial community of absolute spirit struggles harshly with an alien content",
            "Externalistic, outlandish ways fail to overcome foreignness",
            "Abandoning externalism, consciousness turns to its own world and presence, animating the intellectual world with the actual self",
        );

        let descartes_spinoza = DescartesAndSpinoza::new();
        let ds_preserved = Moment::preserve("DescartesAndSpinoza", descartes_spinoza.clone());
        let leibniz = descartes_spinoza.determinate_negate();
        let leibniz_preserved = Moment::preserve("LeibnizianIndividuality", leibniz.clone());

        trace.record(
            CIT_DESCARTES_SPINOZA_LEIBNIZ,
            TransitionKind::Inversion,
            "Descartes & Spinoza (Thought/Extension) -> Recoil -> Leibniz (Individuality)",
            "Abstract oneness of thinking and being, extension and being — reviving the substance of the Orient",
            "Substance has no self; Spirit recoils in horror from selfless substantiality",
            "In opposition to selfless substance, Spirit affirms individuality (Leibnizian monad / Enlightenment self)",
        );

        let kant_fichte = leibniz.determinate_negate();
        trace.record(
            CIT_KANT_FICHTE_I_EQUALS_I,
            TransitionKind::Sublation,
            "Culture, Utility, Total Freedom -> Kant & Fichte (I = I)",
            "After externalizing individuality in Culture, Utility, and Total Freedom, Spirit openly affirms I = I",
            "Pure I = I stands in stark contrast with sheer variation; essence must shift from thought-and-extension (repose) to thought-and-time (restless variation)",
            "Restless variation coincides internally with pure self-identity of the I — pointing toward immediate unity of Subject and Substance",
        );

        let schelling = kant_fichte.confront_schelling_identity();
        let true_spirit = schelling.experience(trace);

        Self {
            sublated_time,
            crude_community: Moment::preserve("CrudeReligiousCommunity", community),
            descartes_spinoza: ds_preserved,
            leibniz_individuality: leibniz_preserved,
            true_spirit,
        }
    }
}

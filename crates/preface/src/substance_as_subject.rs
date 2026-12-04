//! # Substance Coequally as Subject, the Labor of the Negative, and Spirit as Science
//!
//! Covers **Preface ¶20–30 `[M14–M19]`**:
//! - Hegel's programmatic thesis: truth must be grasped and expressed **not only as substance,
//!   but coequally as subject** (`P.20`, `[M14]`), critiquing Spinoza's One Substance, abstract
//!   thought-universality (Descartes/Kant/Fichte), and Schelling's intellectual intuition.
//! - **Living substance** as pure simplex negativity, dualization (*Entzweiung*), and
//!   **self-reconstituting identity** — reflecting in otherness into self (`P.21`, `[M14]`).
//! - The **gravity, pains, patience, and toil of the negative** (*Ernst, Schmerz, Geduld und
//!   Arbeit des Negativen*) against "love at play with itself" (`P.22`, `[M14–M15]`).
//! - **Truth is an integral whole** (*das Ganze*) and essentially a **result** (`P.23`, `[M15–M16]`);
//!   mediation as self-identity in motion, exemplified by the **embryo vs. cultivated reason**
//!   (`P.24`, `[M16]`).
//! - Aristotle's **telic / purposive self-movement**: beginning = purpose = result (`P.25`, `[M16–M17]`).
//! - Critique of **anticipating the Absolute as subject** in propositions like "God is eternal"
//!   where `'God'` is initially a meaningless sound and fixed static point (`P.26–27`, `[M17–M18]`).
//! - Why any mere **axiom or principle** is false precisely insofar as it is only a beginning,
//!   and what **thorough immanent refutation** accomplishes (`P.28`, `[M18]`).
//! - **Spirit** (*Geist*) as the most sublime concept of the modern age, transitioning from
//!   `SpiritualSubstance` (in-itself) to **Science** as Spirit knowing itself as Spirit (`P.29–30`, `[M18–M19]`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind,
};

use crate::science_and_formalism::ScienceStandpointThreshold;

// ---------------------------------------------------------------------------
// P.20 [M14]: Three One-Sided Views of Substance vs. Subject
// ---------------------------------------------------------------------------

/// The three inadequate historical standpoints that fail to unite substance and subject
/// in living self-movement (`P.20`, `[M14]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneSidedSubstanceMode {
    /// Spinoza: God as the One Substance — shocked the age because self-consciousness
    /// is simply submerged rather than sustained.
    SpinozisticOneSubstance,
    /// Descartes, Kant, Fichte: holds fast to thought as thought, universality as such —
    /// still an undifferentiated, unmoved form of substantiality.
    AbstractThoughtUniversality,
    /// Schelling: unites thought with substantial being via immediate intellectual intuition —
    /// threatens to fall back into inert simplicity and portray reality unrealistically.
    ImmediateIntellectualIntuition,
}

/// Contradiction of grasping the Absolute as inert substance without active subjectivity (`P.20`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InertSubstanceContradiction {
    pub mode: OneSidedSubstanceMode,
    pub diagnosis: &'static str,
}

impl fmt::Display for InertSubstanceContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.mode, self.diagnosis)
    }
}

/// The standpoint that grasps truth solely as immediate substance (whether being, abstract
/// universality, or immediate intuition) rather than coequally as Subject (`P.20`, `[M14]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InertSubstanceStandpoint {
    pub prior_threshold: Moment<ScienceStandpointThreshold>,
    pub mode: OneSidedSubstanceMode,
}

impl InertSubstanceStandpoint {
    /// Creates an inert-substance standpoint from the threshold of Movement 1.
    pub fn new(
        prior_threshold: Moment<ScienceStandpointThreshold>,
        mode: OneSidedSubstanceMode,
    ) -> Self {
        Self {
            prior_threshold,
            mode,
        }
    }

    /// Diagnoses the specific deficiency of each historical mode (`P.20`).
    pub const fn diagnose(mode: OneSidedSubstanceMode) -> &'static str {
        match mode {
            OneSidedSubstanceMode::SpinozisticOneSubstance => {
                "Self-consciousness is simply submerged in the One Substance, not sustained"
            }
            OneSidedSubstanceMode::AbstractThoughtUniversality => {
                "Thought held fast as bare universality remains an unmoved, undifferentiated substantiality"
            }
            OneSidedSubstanceMode::ImmediateIntellectualIntuition => {
                "Construing immediacy/intuition directly as thought falls back into inert simplicity"
            }
        }
    }
}

impl ShapeOfConsciousness for InertSubstanceStandpoint {
    const NAME: &'static str = "Inert Substance (Without Subjectivity)";
    const CITATION: Citation = Citation::new(BookPart::Preface, 20, 20, 14, 14);

    type Certainty = OneSidedSubstanceMode;
    type Truth = LivingSubstanceAsSubject;
    type Contradiction = InertSubstanceContradiction;
    type Next = LivingSubstanceAsSubject;

    fn certainty(&self) -> &Self::Certainty {
        &self.mode
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(InertSubstanceContradiction {
            mode: self.mode,
            diagnosis: Self::diagnose(self.mode),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = Self::diagnose(self.mode);
        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            format!("Truth grasped merely as {:?}", self.mode),
            diag,
            "Everything hinges on grasping and expressing truth not only as substance, but coequally as subject",
        );

        LivingSubstanceAsSubject::instantiate(self.prior_threshold)
    }
}

// ---------------------------------------------------------------------------
// P.21–24 [M14–M16]: Living Substance, Labor of the Negative, Truth as Whole
// ---------------------------------------------------------------------------

/// The self-negating labor required to rescue divine life from collapsing into
/// insipid "love at play with itself" (`P.22`, `[M14–M15]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaborOfTheNegative {
    /// Gravity (*Ernst*) of confronting estrangement.
    pub gravity: bool,
    /// Pains (*Schmerz*) of self-bifurcation (*Entzweiung*).
    pub pains: bool,
    /// Patience (*Geduld*) to endure every necessary stage.
    pub patience: bool,
    /// Toil (*Arbeit*) of unfolding the complete spectrum of developed form.
    pub toil: bool,
}

impl LaborOfTheNegative {
    /// Full dialectical labor where form is unfolded as indispensably as essence (`P.22`).
    pub const fn full() -> Self {
        Self {
            gravity: true,
            pains: true,
            patience: true,
            toil: true,
        }
    }

    /// "Love at play with itself" — lacking the negative, it lapses into edification
    /// and even becomes ridiculous (`P.22`).
    pub const fn love_at_play_without_negative() -> Self {
        Self {
            gravity: false,
            pains: false,
            patience: false,
            toil: false,
        }
    }

    /// Returns `true` if this idea lapses into edification/ridiculousness for lacking any
    /// element of the negative (`P.22`).
    pub const fn lapses_into_edification(&self) -> bool {
        !(self.gravity && self.pains && self.patience && self.toil)
    }
}

/// An embryo is a human being *in itself* (`AnSich`), but not yet *for itself* (`FuerSich`);
/// only cultivated reason that has made of itself what it is in itself is actual (`P.24`, `[M16]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Embryo {
    pub implicit_humanity: &'static str,
}

/// Cultivated reason: a human being present to himself (`AnUndFuerSich`), internally poised
/// self-conscious freedom reconciled with opposition rather than brushing it aside (`P.24`, `[M16]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CultivatedReason {
    pub actualized_selfhood: String,
    pub reconciled_with_opposition: bool,
}

/// Enacts Hegel's famous developmental analogy (`P.24`, `[M16]`):
/// `AnSich<Embryo>` -> `FuerAnderes` (mediation / reflection-into-self) -> `AnUndFuerSich<CultivatedReason>`.
pub fn cultivate_embryo_into_reason(embryo: AnSich<Embryo>) -> AnUndFuerSich<CultivatedReason> {
    let mediated: FuerAnderes<String> = embryo.externalize(|e| {
        format!(
            "mediated self-reflection unfolding '{}' through opposition",
            e.implicit_humanity
        )
    });
    let explicit: FuerSich<String> =
        mediated.return_into_self(|m| format!("self-conscious freedom returned to simplicity via ({m})"));
    explicit.reconcile_with_in_itself(AnSich::new("human essence"), |active, essence| {
        CultivatedReason {
            actualized_selfhood: format!("{active} realizing {essence}"),
            reconciled_with_opposition: true,
        }
    })
}

/// Contrast between a bare direct generality ("all animals" ≠ zoology; bare words
/// "the divine / the absolute / eternal") and **Truth as an integral whole & result**
/// (`P.23`, `[M15–M16]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TruthAsWhole {
    /// Immediate beginning / bare word (e.g., "all animals"), which by itself is not zoology (`P.23`).
    pub bare_beginning: Moment<&'static str>,
    /// Process of mediation (turning-into-something-else and reintegrating it).
    pub mediation_process: Moment<String>,
    /// The resultant integral whole — the Absolute is essentially a *result* (`P.23`).
    pub resultant_whole: AnUndFuerSich<String>,
}

/// Living Substance grasped coequally as Subject (`P.21–24`, `[M14–M16]`):
/// pure simplex negativity bifurcating itself, negating indifferent diversity, and
/// constituting itself as self-reconstituting identity — reflecting in otherness into self.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivingSubstanceAsSubject {
    pub prior_threshold: Moment<ScienceStandpointThreshold>,
    pub labor: LaborOfTheNegative,
    pub truth_as_whole: TruthAsWhole,
    pub cultivated_reason: AnUndFuerSich<CultivatedReason>,
}

impl LivingSubstanceAsSubject {
    /// Instantiates living substance mediating its turning-into-something-else with itself (`P.21–24`).
    pub fn instantiate(prior_threshold: Moment<ScienceStandpointThreshold>) -> Self {
        let initial_substance = AnSich::new("immediate substantiality");
        // P.21: pure simplex negativity -> dualization (Anderswerden / Entzweiung)
        let dualized = initial_substance.externalize(|s| {
            format!("bifurcation/dualization setting '{s}' in tension with itself")
        });
        // P.21: negation of indifferent diversity -> reflection in otherness into self
        let self_reconstituted = dualized.return_into_self(|d| {
            format!("self-reconstituting identity reflecting into self through ({d})")
        });
        let mediation_summary = self_reconstituted.explicit().clone();
        let resultant_whole = self_reconstituted.reconcile_with_in_itself(
            AnSich::new("developed spectrum of form"),
            |subj, form| {
                format!("Integral whole: {subj} united with {form} (Truth is essentially a result)")
            },
        );

        let truth_as_whole = TruthAsWhole {
            bare_beginning: Moment::preserve(
                "BareGenerality",
                "\"all animals\" is not yet zoology; bare words merely voice immediate intuition",
            ),
            mediation_process: Moment::preserve("ReflectionIntoSelf", mediation_summary),
            resultant_whole,
        };

        let cultivated_reason = cultivate_embryo_into_reason(AnSich::new(Embryo {
            implicit_humanity: "human being in itself (an sich)",
        }));

        Self {
            prior_threshold,
            labor: LaborOfTheNegative::full(),
            truth_as_whole,
            cultivated_reason,
        }
    }

    /// Verifies that the negative has been genuinely borne (not skipped into "love at play").
    pub const fn bears_labor_of_negative(&self) -> bool {
        !self.labor.lapses_into_edification()
    }
}

impl Sublate<TelicSelfMovement> for LivingSubstanceAsSubject {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> TelicSelfMovement {
        trace.record(
            Citation::new(BookPart::Preface, 21, 24, 14, 16),
            TransitionKind::Sublation,
            "Living Substance as Subject & Truth as the Whole",
            "Truth is an integral whole, essentially a result, achieved only through the gravity, pains, patience, and toil of the negative",
            "Abhorrence of mediation mistakes reflection-into-self for an alien distortion of the Absolute",
            "Mediation is self-identity in motion (simplex becoming) — which is precisely Reason as purposive activity (telos)",
        );

        TelicSelfMovement::from_living_substance(self)
    }
}

// ---------------------------------------------------------------------------
// P.25 [M16–M17]: Reason as Purposive Activity (Aristotle's Telos)
// ---------------------------------------------------------------------------

/// Reason as **purposive activity** (*zweckmäßiges Tun*, citing Aristotle's account of nature,
/// `P.25`, `[M16–M17]`): unmoved yet self-moving *telos* in which the result equals the
/// beginning precisely because the beginning is telic (has `Self` integrally within it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelicSelfMovement {
    pub living_substance: Moment<LivingSubstanceAsSubject>,
    /// The unmoved yet self-moving telic beginning (`AnSich`).
    pub telic_beginning: &'static str,
    /// The unrest of the self realizing its purpose.
    pub realized_unrest: FuerSich<String>,
    /// Return into simple self-identity (`AnUndFuerSich`).
    pub cyclic_result: AnUndFuerSich<&'static str>,
}

impl TelicSelfMovement {
    /// Constructs Aristotle's cyclic self-moving purpose from [`LivingSubstanceAsSubject`] (`P.25`).
    pub fn from_living_substance(substance: LivingSubstanceAsSubject) -> Self {
        let purpose = "self-relating purposive actuality (telos)";
        let unrest = AnSich::new(purpose)
            .externalize(|p| format!("unfolding '{p}' through negativity"))
            .return_into_self(|m| format!("unrest of the self actualizing ({m})"));
        let result = AnUndFuerSich::new(purpose);
        Self {
            living_substance: Moment::preserve("LivingSubstanceAsSubject", substance),
            telic_beginning: purpose,
            realized_unrest: unrest,
            cyclic_result: result,
        }
    }

    /// Confirms Hegel's exact thesis (`P.25`): "The result is the same as the beginning
    /// precisely because the beginning is telic."
    pub fn result_equals_telic_beginning(&self) -> bool {
        *self.cyclic_result.actual() == self.telic_beginning
    }
}

impl Sublate<AnticipatorySubjectProposition> for TelicSelfMovement {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> AnticipatorySubjectProposition {
        trace.record(
            Citation::new(BookPart::Preface, 25, 25, 16, 17),
            TransitionKind::Sublation,
            "Reason as Purposive Activity (Aristotelian Telos)",
            "Purpose is unmoved yet self-moving — the result equals the beginning because the beginning is telic",
            "Ordinary speech tries to express this absolute-as-subject via anticipatory propositions ('God is eternal / love')",
            "Exposes why static subject-predicate anticipation prevents actual self-movement",
        );

        AnticipatorySubjectProposition::new(
            Moment::preserve("TelicSelfMovement", self),
            "God",
            vec!["eternal", "the world's moral compass", "love"],
        )
    }
}

// ---------------------------------------------------------------------------
// P.26–28 [M17–M18]: Anticipating the Absolute as Subject & Refuting Principles
// ---------------------------------------------------------------------------

/// Contradiction of anticipating the Absolute as a static grammatical subject (`P.26–27`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnticipatoryPredicationError {
    pub meaningless_name: &'static str,
    pub externally_attached_predicates: Vec<&'static str>,
}

impl fmt::Display for AnticipatoryPredicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Starting with '{}' as a meaningless sound and fixed static point while attaching \
             predicates {:?} externally prevents the subject from exhibiting intrinsic self-movement",
            self.meaningless_name, self.externally_attached_predicates
        )
    }
}

/// Propositions such as `'God is eternal'`, `'God is the world's moral compass'`,
/// `'God is love'` (`P.26–27`, `[M17–M18]`): anticipates the Absolute as subject, yet treats
/// it as a fixed point to which an external knower attaches predicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnticipatorySubjectProposition {
    pub telic_truth: Moment<TelicSelfMovement>,
    /// Initially a "meaningless sound, a sheer name" (`P.26`).
    pub bare_name: &'static str,
    /// Predicates providing the sole content only at the proposition's conclusion (`P.26`).
    pub predicates: Vec<&'static str>,
    /// True only if the movement belongs intrinsically to the subject itself (`P.27`).
    pub movement_intrinsic_to_subject: bool,
}

impl AnticipatorySubjectProposition {
    /// Constructs an anticipatory proposition where predicates are still attached externally (`P.26–27`).
    pub fn new(
        telic_truth: Moment<TelicSelfMovement>,
        bare_name: &'static str,
        predicates: Vec<&'static str>,
    ) -> Self {
        Self {
            telic_truth,
            bare_name,
            predicates,
            movement_intrinsic_to_subject: false,
        }
    }
}

impl ShapeOfConsciousness for AnticipatorySubjectProposition {
    const NAME: &'static str = "Anticipatory Subject Proposition ('God Is Eternal / Love')";
    const CITATION: Citation = Citation::new(BookPart::Preface, 26, 27, 17, 18);

    type Certainty = &'static str;
    type Truth = ImmanentPrincipleRefutation;
    type Contradiction = AnticipatoryPredicationError;
    type Next = ImmanentPrincipleRefutation;

    fn certainty(&self) -> &Self::Certainty {
        &self.bare_name
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.movement_intrinsic_to_subject {
            Comparison::Contradiction(AnticipatoryPredicationError {
                meaningless_name: self.bare_name,
                externally_attached_predicates: self.predicates.clone(),
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Intrinsic self-movement present".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            format!(
                "Posing '{}' as subject with predicates {:?}",
                self.bare_name, self.predicates
            ),
            contradiction,
            "Knowledge is real only as systemic Science; any bare axiom or principle is deficient precisely as a mere beginning (P.28)",
        );

        let principle = AxiomaticPrinciple {
            statement: "Immediate philosophical principle / foundation",
            is_only_beginning: true,
        };
        let developed = principle.determinate_negate();
        ImmanentPrincipleRefutation {
            prior_telic_movement: self.telic_truth,
            developed_exposition: developed,
        }
    }
}

/// A bare philosophical axiom or principle (`P.28`, `[M18]`): even when true, it is false
/// precisely to the extent that it is *merely* axiomatic or a beginning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxiomaticPrinciple {
    pub statement: &'static str,
    pub is_only_beginning: bool,
}

/// The positive result of a thorough, immanent refutation (`P.28`, `[M18]`):
/// exposes the deficiency of a bare principle *from within itself* rather than via
/// extraneous counterassurances, thereby developing the principle into a system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevelopedSystemExposition {
    pub refuted_beginning: Moment<AxiomaticPrinciple>,
    pub negative_exposure_of_onesidedness: &'static str,
    pub positive_development_of_content: &'static str,
}

impl DeterminateNegation for AxiomaticPrinciple {
    type Negated = DevelopedSystemExposition;

    fn determinate_negate(self) -> Self::Negated {
        DevelopedSystemExposition {
            refuted_beginning: Moment::preserve("MereBeginning", self),
            negative_exposure_of_onesidedness: "Refutes the principle's one-sided immediate form as a mere purpose/inception",
            positive_development_of_content: "Develops and remedies the deficiency from the principle itself into systemic Science",
        }
    }
}

/// Captures the double-edged insight of `P.28` `[M18]`: true positive exposition of a
/// beginning is simultaneously the immanent refutation of its one-sided immediacy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmanentPrincipleRefutation {
    pub prior_telic_movement: Moment<TelicSelfMovement>,
    pub developed_exposition: DevelopedSystemExposition,
}

impl Sublate<SelfKnowingSpirit> for ImmanentPrincipleRefutation {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SelfKnowingSpirit {
        let spiritual_substance = SpiritualSubstance::in_itself(self);
        spiritual_substance.sublate(trace)
    }
}

// ---------------------------------------------------------------------------
// P.29–30 [M18–M19]: Spirit as the Most Sublime Concept & Science as Spirit's Realm
// ---------------------------------------------------------------------------

/// **Spiritual Substance** (*geistige Substanz*, `P.29`, `[M18–M19]`):
/// Spirit as it exists *in itself* (evident at first only *for us*), containing the three
/// ontological moments that must become explicit *for itself*:
/// 1. Essence (`AnSich`)
/// 2. Relating / specificity (`FuerAnderes` & `FuerSich`)
/// 3. Abiding ongoingly within itself in its external existence (`AnUndFuerSich`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritualSubstance {
    pub refuted_principle: Moment<ImmanentPrincipleRefutation>,
    pub essence_in_itself: AnSich<&'static str>,
    pub relational_specificity: FuerAnderes<&'static str>,
    pub self_abiding_actuality_for_us: AnUndFuerSich<&'static str>,
}

impl SpiritualSubstance {
    /// Constructs Spirit at the stage where it is in-and-for-itself only *for us* (`P.29`).
    pub fn in_itself(refutation: ImmanentPrincipleRefutation) -> Self {
        Self {
            refuted_principle: Moment::preserve("ImmanentRefutation", refutation),
            essence_in_itself: AnSich::new("essence existing in itself (AnSich)"),
            relational_specificity: FuerAnderes::new(
                "relating and specificity involving otherness and self-related being",
            ),
            self_abiding_actuality_for_us: AnUndFuerSich::new(
                "abiding ongoingly within itself in its existence outside itself",
            ),
        }
    }
}

/// **Spirit knowing itself as Spirit = Science** (`P.29–30`, `[M19]`):
/// "Science is spirit's actual reality, and is the realm it fashions for itself in its own element."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfKnowingSpirit {
    pub spiritual_substance: Moment<SpiritualSubstance>,
    /// Spirit as an immediately mediated, sublated object reflected into itself (`P.29`).
    pub reflected_object_for_self: AnUndFuerSich<String>,
    /// Science as Spirit's own realm (`P.30`).
    pub science_realm: &'static str,
}

impl Sublate<SelfKnowingSpirit> for SpiritualSubstance {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> SelfKnowingSpirit {
        let reflected = AnUndFuerSich::new(format!(
            "Spirit knowing itself as Spirit: uniting '{}' and '{}' into self-generated pure conceiving",
            self.essence_in_itself.implicit(),
            self.relational_specificity.mediated()
        ));

        trace.record(
            Citation::new(BookPart::Preface, 28, 30, 18, 19),
            TransitionKind::Sublation,
            "Spirit as the Most Sublime Concept -> Science",
            "Truth is real only when systemic (substance is essentially subject), expressed explicitly as Spirit",
            "At first Spirit is only spiritual substance (evident in-and-for-itself solely to us, not yet to itself)",
            "Spirit knowing itself as Spirit in its own self-generated conceptual element IS Science (P.30)",
        );

        SelfKnowingSpirit {
            spiritual_substance: Moment::preserve("SpiritualSubstance", self),
            reflected_object_for_self: reflected,
            science_realm: "Science: spirit's actual reality fashioned in its own element",
        }
    }
}

/// Executes the complete second movement of the Preface (`P.20–30`, `[M14–M19]`).
pub fn execute(
    threshold: ScienceStandpointThreshold,
    trace: &mut PhenomenologicalTrace,
) -> SelfKnowingSpirit {
    let inert = InertSubstanceStandpoint::new(
        Moment::preserve("ScienceStandpointThreshold", threshold),
        OneSidedSubstanceMode::SpinozisticOneSubstance,
    );
    let living = inert.experience(trace);
    let telic = living.sublate(trace);
    let anticipatory = telic.sublate(trace);
    let refutation = anticipatory.experience(trace);
    refutation.sublate(trace)
}

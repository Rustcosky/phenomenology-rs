//! Chapter V Introduction (`V.1–16`, `[M158–M164]`) & V.A General Orientation
//! (`V.17–21`, `[M164–M166]`): Reason's Certainty of Being All Reality, the
//! Simple Category, Critique of Empty Idealism, and the Turn to Observation.
//!
//! Having surrendered its singular will in the Unhappy Consciousness through
//! the mediating intermediary (*Mitte*, `V.1`), self-consciousness grasps that
//! its singularity is inherently universal and turns its hitherto negative
//! posture toward otherness into a positive one (`V.2`). Yet immediate
//! Idealism merely *asserts* `"I am I"` as an unmediated assurance
//! (*Versicherung*, `V.3–7`), picks up species of categories empirically as if
//! found lying about in judgments (*"scientifically outrageous"*, `V.8–10`),
//! and collapses into radical empiricism oscillating between the unity of
//! apperception and an extraneous stimulus (*Anstoß* / thing-in-itself,
//! `V.14–16`). Actual reason knows its empty `"mine"` is not yet truth and
//! sets forth into the world as **Observational Reason** (`V.17–21`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, FuerSich, Moment,
    PhenomenologicalTrace, RationalCertainty, SectionCoverage, ShapeOfConsciousness, Sublate,
    Syllogism, TransitionKind,
};

/// Polarity of self-consciousness's orientation toward otherness (`V.2`, `[M158]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationToOtherness {
    /// Chapter IV posture: desiring, laboring over, withdrawing from, and
    /// nullifying the world while effacing itself.
    Negative,
    /// Chapter V posture: discovering the world as its own newly created
    /// actual world whose sustainment is its own truth and presence.
    Positive,
}

/// The mediating syllogism carried over from the Unhappy Consciousness (`V.1`, `[M158]`):
/// the intermediary (*Mitte*) joins the immutable universal and the self-renouncing
/// singular individual, attesting their unity as certainty of being all truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntermediaryReconciliation {
    pub syllogism: Syllogism<&'static str, &'static str, &'static str>,
    pub relation_to_world: RelationToOtherness,
}

impl IntermediaryReconciliation {
    /// Closes the intermediary syllogism of `V.1–2`, transforming negative
    /// alienation into positive rational certainty.
    pub fn reconcile(certainty: &RationalCertainty) -> Self {
        let syllogism = Syllogism::new(
            "Immutable Universal (reconciled, no longer an alien beyond)",
            "Intermediary Consciousness (attesting mutual reconciliation)",
            if certainty.singular_will_surrendered {
                "Self-renounced Individual (presence-to-self turned into matter-of-fact being)"
            } else {
                "Unreconciled Individual"
            },
        );
        Self {
            syllogism,
            relation_to_world: RelationToOtherness::Positive,
        }
    }
}

/// The forgotten experiential path (`V.4–5`, `[M158–M159]`) through which
/// self-consciousness actually *proved* itself to be all reality:
/// Chapters I–III dissolved otherness taken to exist *in itself*;
/// Chapter IV dissolved otherness taken to exist *merely for consciousness*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgottenPath {
    /// Chapters I–III (Sense-Certainty, Perception, Understanding): otherness
    /// as *in-itself* vanished.
    pub otherness_in_itself_vanished: bool,
    /// Chapter IV (Mastery/Servitude, Stoicism, Skepticism, Unhappy
    /// Consciousness): otherness as *merely for consciousness* vanished.
    pub otherness_for_consciousness_vanished: bool,
    /// Unified truth of both movements (`V.4`): what exists in itself exists
    /// only insofar as it is present to consciousness, and vice versa.
    pub unified_truth: &'static str,
}

impl ForgottenPath {
    /// Reconstructs *für uns* the path that abruptly emerging Idealism has
    /// forgotten (`V.4–5`).
    pub fn from_rational_certainty(rc: &RationalCertainty) -> Self {
        let u = rc.understanding_truth.get();
        Self {
            otherness_in_itself_vanished: u.curtain_drawn_back && u.law_of_inversion_grasped,
            otherness_for_consciousness_vanished: rc.labor_formed_selfhood
                && rc.singular_will_surrendered,
            unified_truth: "What exists in itself exists only as present to consciousness, \
                            and what is present to consciousness exists in itself",
        }
    }
}

/// Competing unmediated assurance standing alongside dogmatic Idealism (`V.6`, `[M159]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterAssurance {
    pub claim: &'static str,
}

/// Immanent breakdown of immediate, path-forgetting Idealism (`V.5–7`, `[M159–M160]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssuranceDeadlock {
    pub idealism_assurance: &'static str,
    pub rival_assurance: CounterAssurance,
}

impl fmt::Display for AssuranceDeadlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Unmediated assurance '{}' sanctions rival assurance '{}' with equal validity \
             because it forgot the experiential path that proves it",
            self.idealism_assurance, self.rival_assurance.claim
        )
    }
}

/// **Immediate / Dogmatic Idealism** (`V.3–7`, `[M158–M160]`):
/// asserts `"I am I"` and `"I am all reality"` outright without recollecting
/// the dialectical path behind it, reducing rational truth to bare assurance
/// (*Versicherung*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyIdealism {
    certainty_claim: &'static str,
    recollects_experiential_path: bool,
    forgotten_path: ForgottenPath,
    reconciliation: IntermediaryReconciliation,
    rational_certainty: Moment<RationalCertainty>,
}

impl EmptyIdealism {
    /// Emerges directly from Chapter IV's [`RationalCertainty`] (`V.1–3`).
    pub fn from_chapter_four(input: RationalCertainty) -> Self {
        let reconciliation = IntermediaryReconciliation::reconcile(&input);
        let forgotten_path = ForgottenPath::from_rational_certainty(&input);
        Self {
            certainty_claim: "I am I: my object and essence is I — I am all reality",
            recollects_experiential_path: false,
            forgotten_path,
            reconciliation,
            rational_certainty: Moment::preserve("RationalCertainty", input),
        }
    }

    /// Inspects the forgotten phenomenological path witnessed *für uns*.
    pub fn forgotten_path(&self) -> &ForgottenPath {
        &self.forgotten_path
    }

    /// Inspects the intermediary reconciliation inherited from Chapter IV.
    pub fn reconciliation(&self) -> &IntermediaryReconciliation {
        &self.reconciliation
    }
}

impl ShapeOfConsciousness for EmptyIdealism {
    const NAME: &'static str = "Immediate Idealism (Bare Assurance)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 1, 7, 158, 160);

    type Certainty = &'static str;
    type Truth = ForgottenPath;
    type Contradiction = AssuranceDeadlock;
    type Next = CategoryDialectic;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.recollects_experiential_path {
            Comparison::Corresponds
        } else {
            Comparison::Contradiction(AssuranceDeadlock {
                idealism_assurance: self.certainty_claim,
                rival_assurance: CounterAssurance {
                    claim: "There is for me an other; something besides me is my object and essence",
                },
            })
        }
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
            "Truth of Reason emerges reflectively as the Simple Category: \
             the simplex unity of self-consciousness and being (V.7–8)",
        );
        CategoryDialectic::new(
            self.rational_certainty,
            Moment::preserve("ForgottenPath", self.forgotten_path),
        )
    }
}

/// How an Idealism attempts to obtain the multiplicity of categories (`V.9–11`, `[M160–M161]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryDerivation {
    /// Kant's procedure (`V.10`): merely collecting categories as if "found
    /// lying about" in the table of judgments and giving an assurance of their
    /// count — *"scientifically outrageous"* (*eine Schmach der Wissenschaft*).
    EmpiricallyCollectedFromJudgments { asserted_count: usize },
    /// Speculative derivation (`V.9, V.11`): grasping the pure category as
    /// negative unity that differentiates itself into species and sublates
    /// them into singular individuality.
    ImmanentNegativeUnity,
}

/// Result of testing a category derivation for scientific necessity (`V.10`, `[M161]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CategoryDerivationVerdict {
    /// Merely finding categories empirically where pure necessity ought to be
    /// demonstrated.
    ScientificOutrage(&'static str),
    /// Genuine conceptual unfolding: Pure Category -> Species -> Singular Individuality.
    NecessaryUnfolding {
        genus: &'static str,
        species: &'static str,
        negative_unity_schema: &'static str,
    },
}

/// The **Simple Category** (*einfache Kategorie*, `V.8–12`, `[M160–M162]`):
/// the simplex oneness of self-consciousness (`FuerSich`) and matter-of-fact
/// being (`AnSich`), unfolding through species of categories into singular
/// individuality (*Einzelheit*), the pure *schema* transitioning to external
/// reality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleCategory {
    pub being_in_itself: AnSich<&'static str>,
    pub self_consciousness_for_itself: FuerSich<&'static str>,
    pub singular_schema: &'static str,
}

impl SimpleCategory {
    /// Evaluates a proposed derivation of the multiplicity of categories (`V.9–11`).
    pub fn evaluate_derivation(mode: CategoryDerivation) -> CategoryDerivationVerdict {
        match mode {
            CategoryDerivation::EmpiricallyCollectedFromJudgments { asserted_count: _ } => {
                CategoryDerivationVerdict::ScientificOutrage(
                    "Collecting categories as though found lying about in judgments is \
                     scientifically outrageous: where can the understanding demonstrate pure \
                     necessity if not in its own instance? (V.10 [M161])",
                )
            }
            CategoryDerivation::ImmanentNegativeUnity => {
                CategoryDerivationVerdict::NecessaryUnfolding {
                    genus: "Pure Category (simplex unity of self-consciousness and being)",
                    species: "Multiplicity of Categories (transparent diversity contradicting pure oneness)",
                    negative_unity_schema: "Singular Individuality (negative unity excluding both \
                                            immediate oneness and diversity; pure schema toward external reality)",
                }
            }
        }
    }
}

/// The double role played by pure consciousness and its object (`V.13`, `[M162]`):
/// consciousness alternates between serene unity and bustling pursuit of
/// otherness while its object takes the complementary role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsciousnessRole {
    /// Serene, simple unity certain of possessing truth (while object diversifies).
    SereneUnity,
    /// Bustling movement pursuing looming otherness through every moment (while
    /// object stands as pure essence).
    BustlingPursuit,
}

impl ConsciousnessRole {
    /// Switches roles between consciousness and object (`V.13`, `[M162]`).
    pub const fn switch(self) -> Self {
        match self {
            ConsciousnessRole::SereneUnity => ConsciousnessRole::BustlingPursuit,
            ConsciousnessRole::BustlingPursuit => ConsciousnessRole::SereneUnity,
        }
    }
}

/// The unfolding of the **Category** (`V.8–13`, `[M160–M162]`) from simplex
/// oneness through Kant's uncomprehended table of categories into singular
/// individuality and the role-switching play of pure consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryDialectic {
    pub category: SimpleCategory,
    pub kantian_critique: CategoryDerivationVerdict,
    pub consciousness_role: ConsciousnessRole,
    pub object_role: ConsciousnessRole,
    rational_certainty: Moment<RationalCertainty>,
    forgotten_path: Moment<ForgottenPath>,
}

impl CategoryDialectic {
    fn new(
        rational_certainty: Moment<RationalCertainty>,
        forgotten_path: Moment<ForgottenPath>,
    ) -> Self {
        Self {
            category: SimpleCategory {
                being_in_itself: AnSich::new("Matter-of-fact existence (Sein)"),
                self_consciousness_for_itself: FuerSich::new("Thinking self-consciousness (Ich)"),
                singular_schema: "Singular Individuality (Einzelheit) as pure schema",
            },
            kantian_critique: SimpleCategory::evaluate_derivation(
                CategoryDerivation::EmpiricallyCollectedFromJudgments { asserted_count: 12 },
            ),
            consciousness_role: ConsciousnessRole::SereneUnity,
            object_role: ConsciousnessRole::BustlingPursuit,
            rational_certainty,
            forgotten_path,
        }
    }

    /// Executes one full oscillation of the double role in `V.13` (`[M162]`):
    /// consciousness and object exchange serene unity and bustling pursuit.
    pub fn switch_roles(&mut self) {
        self.consciousness_role = self.consciousness_role.switch();
        self.object_role = self.object_role.switch();
    }

    /// Transitions into the critique of **Vacuous Idealism** (`V.14–16`), which
    /// clings to the abstract `"mine"` of the pure category.
    pub fn into_vacuous_idealism(self, trace: &mut PhenomenologicalTrace) -> VacuousIdealism {
        trace.record(
            Citation::new(BookPart::Ch5Reason, 8, 13, 160, 162),
            TransitionKind::Sublation,
            "Simple Category & Singular Individuality",
            "Self-consciousness and being are one simple Category unfolding into species",
            "Kant merely finds categories empirically (scientifically outrageous); \
             pure category's multiplicity contradicts its oneness, yielding singular individuality",
            "Consciousness appropriates the sequence as 'its own' — exposing Vacuous Idealism (V.14)",
        );
        VacuousIdealism {
            abstract_mine: FuerSich::new("Everything is 'mine' (unity of apperception)"),
            extraneous_other: ExtraneousReality::ExternalStimulus,
            category: Moment::preserve("SimpleCategory", self.category),
            rational_certainty: self.rational_certainty,
            forgotten_path: self.forgotten_path,
        }
    }
}

/// The various names vacuous Idealism gives to the alien other it cannot derive
/// from its empty `"mine"` (`V.14–15`, `[M162–M163]`): conceptually, every one
/// of them reduces to something extraneous to the unity of apperception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraneousReality {
    /// Fichte's *Anstoß* ("external stimulus", `V.14–15`).
    ExternalStimulus,
    /// Empirical entity (`V.15`).
    EmpiricalEntity,
    /// Sense-object / manifold of sensations and representations (`V.14–15`).
    SenseObject,
    /// Kant's *Ding an sich* ("thing in itself", `V.15`).
    ThingInItself,
}

impl ExtraneousReality {
    /// All four labels denote the same conceptual defect (`V.15`, `[M163]`):
    /// something extraneous to the unity of apperception.
    pub const fn conceptual_reduction(self) -> &'static str {
        match self {
            ExtraneousReality::ExternalStimulus
            | ExtraneousReality::EmpiricalEntity
            | ExtraneousReality::SenseObject
            | ExtraneousReality::ThingInItself => {
                "Something extraneous to the unity of apperception"
            }
        }
    }
}

/// The self-contradiction of **Vacuous Idealism** (`V.14–16`, `[M162–M164]`):
/// claiming simultaneously that only the unity of apperception is true
/// knowledge and that filling its empty `"mine"` requires an alien external
/// stimulus / thing-in-itself grasped only by sense-impression and perception
/// (which Idealism itself condemns as pseudoknowledge!).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VacuousIdealismContradiction {
    pub idealism_claim: &'static str,
    pub empirical_dependency: ExtraneousReality,
    pub positive_skepticism_oscillation: &'static str,
}

impl fmt::Display for VacuousIdealismContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Vacuous Idealism asserts '{}' yet requires {:?} ({}); \
             like positive Skepticism it oscillates in spurious sensuous infinity \
             between apperception and the thing",
            self.idealism_claim,
            self.empirical_dependency,
            self.empirical_dependency.conceptual_reduction()
        )
    }
}

/// **Vacuous Idealism** (*leerer Idealismus*, `V.14–16`, `[M162–M164]`):
/// declares everything `"mine"` as sensations or representations, yet must
/// turn into radical empiricism dependent on an external stimulus (*Anstoß*)
/// or thing-in-itself, remaining a troubled seeking that declares satisfaction
/// impossible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VacuousIdealism {
    pub abstract_mine: FuerSich<&'static str>,
    pub extraneous_other: ExtraneousReality,
    category: Moment<SimpleCategory>,
    rational_certainty: Moment<RationalCertainty>,
    forgotten_path: Moment<ForgottenPath>,
}

impl VacuousIdealism {
    /// Tests whether vacuous Idealism succeeds in deriving determinate content
    /// solely from its abstract `"mine"` — it inevitably falls back into
    /// radical empiricism (`V.14–15`).
    pub fn collapses_into_radical_empiricism(&self) -> bool {
        true
    }

    /// Re-labels the alien other (e.g., from Fichtean `ExternalStimulus` to
    /// Kantian `ThingInItself`) to demonstrate that `V.15` reduces all four
    /// labels to the same dualism.
    pub fn with_extraneous_label(mut self, label: ExtraneousReality) -> Self {
        self.extraneous_other = label;
        self
    }
}

impl DeterminateNegation for VacuousIdealism {
    type Negated = ActualReason;

    fn determinate_negate(self) -> Self::Negated {
        let filled_mine = self.abstract_mine.relate_to_other(|mine| {
            format!(
                "Actual Reason: sublating vacuous '{mine}' by driving to raise certainty into truth"
            )
        });
        ActualReason {
            drive_to_fulfill_mine: filled_mine,
            category: self.category,
            rational_certainty: self.rational_certainty,
            forgotten_path: self.forgotten_path,
        }
    }
}

impl ShapeOfConsciousness for VacuousIdealism {
    const NAME: &'static str = "Vacuous Idealism (Abstract 'Mine' & Radical Empiricism)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 14, 16, 162, 164);

    type Certainty = FuerSich<&'static str>;
    type Truth = ActualReason;
    type Contradiction = VacuousIdealismContradiction;
    type Next = ActualReason;

    fn certainty(&self) -> &Self::Certainty {
        &self.abstract_mine
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(VacuousIdealismContradiction {
            idealism_claim: self.abstract_mine.explicit(),
            empirical_dependency: self.extraneous_other,
            positive_skepticism_oscillation: "Spurious sensuous infinity between unity of \
                                              apperception and extraneous thing",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let certainty = *self.abstract_mine.explicit();
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            certainty,
            contradiction,
            "Actual Reason recognizes that as bare certainty 'I' is not yet truth and drives \
             to fill its vacuous 'mine' by observing the actual world (V.16–17)",
        );
        self.determinate_negate()
    }
}

/// **Actual Reason** (*wirkliche Vernunft*, `V.16`, `[M164]`):
/// unlike inconsistent vacuous Idealism, actual reason recognizes that as mere
/// certainty — as bare `"I"` — it is not yet reality in truth, and sets out to
/// raise its certainty to truth by fulfilling its empty `"mine"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActualReason {
    pub drive_to_fulfill_mine: FuerAnderes<String>,
    category: Moment<SimpleCategory>,
    rational_certainty: Moment<RationalCertainty>,
    forgotten_path: Moment<ForgottenPath>,
}

impl Sublate<ObservationalStance> for ActualReason {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ObservationalStance {
        trace.record(
            Citation::new(BookPart::Ch5Reason, 17, 18, 164, 165),
            TransitionKind::Sublation,
            "Actual Reason Turning to Observation",
            "Reason strides forth to appropriate its assured possessions high and low",
            "Superficial 'mine' still encounters the alien other; penetrating the entrails \
             of things cannot satisfy reason until it completes its own internal development",
            "Consciousness initiates Observation, seeking itself as a sensuously present thing",
        );
        ObservationalStance {
            intended_task: "Experience the gist of things purely as sensuous things contrary to the I",
            actual_deed: "Transforms sensuousness into concepts (noetic being — gedachtes Sein)",
            planned_phases: [
                ObservationPhase::Nature,
                ObservationPhase::SelfConsciousnessLogicAndPsychology,
                ObservationPhase::BodyMindPhysiognomyAndPhrenology,
            ],
            category: self.category,
            rational_certainty: self.rational_certainty,
            forgotten_path: self.forgotten_path,
        }
    }
}

/// The three phases of Observational Reason announced in `V.21` (`[M166]`):
/// assimilating nature, then spirit (self-consciousness), and finally the
/// connection of the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationPhase {
    /// V.A.a Observation of Nature (`V.22–104`).
    Nature,
    /// V.A.b Observation of Self-Consciousness: Logical and Psychological Laws (`V.105–118`).
    SelfConsciousnessLogicAndPsychology,
    /// V.A.c Relation of Self-Consciousness to Immediate Reality: Physiognomy and Phrenology (`V.119–185`).
    BodyMindPhysiognomyAndPhrenology,
}

/// Contradiction between what observational consciousness *intends* to do and
/// what it *actually does* (`V.19–20`, `[M165–M166]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationIntentionDeedSplit {
    pub intended: &'static str,
    pub actual: &'static str,
}

impl fmt::Display for ObservationIntentionDeedSplit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Intends '{}' yet actually '{}' — what becomes evident to it is only what things are, \
             while we (*für uns*) see what observational consciousness itself is",
            self.intended, self.actual
        )
    }
}

/// **V.A Observational Reason — General Standpoint** (`V.17–21`, `[M164–M166]`):
/// revisits sensuous meaning and perceiving not passively, but as active
/// initiator, planting the symbol of its sovereignty high and low and seeking
/// itself as a matter-of-factly existent sensuous object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationalStance {
    pub intended_task: &'static str,
    pub actual_deed: &'static str,
    pub planned_phases: [ObservationPhase; 3],
    category: Moment<SimpleCategory>,
    rational_certainty: Moment<RationalCertainty>,
    forgotten_path: Moment<ForgottenPath>,
}

/// Handoff token carrying the preserved moments of Chapter V's Introduction
/// into **V.A.a Observation of Nature** (`V.22`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservingNatureReady {
    pub rational_certainty: Moment<RationalCertainty>,
    pub simple_category: Moment<SimpleCategory>,
    pub forgotten_path: Moment<ForgottenPath>,
    pub observational_aim: FuerSich<&'static str>,
}

impl ShapeOfConsciousness for ObservationalStance {
    const NAME: &'static str = "V.A Observational Reason (General Stance)";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 17, 21, 164, 166);

    type Certainty = &'static str;
    type Truth = &'static str;
    type Contradiction = ObservationIntentionDeedSplit;
    type Next = ObservingNatureReady;

    fn certainty(&self) -> &Self::Certainty {
        &self.intended_task
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(ObservationIntentionDeedSplit {
            intended: self.intended_task,
            actual: self.actual_deed,
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("none"),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Externalization,
            Self::NAME,
            self.intended_task,
            contradiction,
            "Observational reason commences its three-phase assimilation, beginning with \
             Observation of Nature (V.21–22)",
        );
        ObservingNatureReady {
            rational_certainty: self.rational_certainty,
            simple_category: self.category,
            forgotten_path: self.forgotten_path,
            observational_aim: FuerSich::new(
                "Seek itself in thinghood by converting sensuous being into noetic being",
            ),
        }
    }
}

/// Runs Chapter V Introduction (`V.1–16`) and V.A General Orientation (`V.17–21`).
pub fn run(input: RationalCertainty, trace: &mut PhenomenologicalTrace) -> ObservingNatureReady {
    let empty_idealism = EmptyIdealism::from_chapter_four(input);
    let mut category_dialectic = empty_idealism.experience(trace);
    category_dialectic.switch_roles();
    let vacuous = category_dialectic.into_vacuous_idealism(trace);
    let actual_reason = vacuous.experience(trace);
    let stance = actual_reason.sublate(trace);
    stance.experience(trace)
}

/// Paragraph coverage for Chapter V Intro & V.A Orientation (`V.1–21`, `[M158–M166]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "Chapter V Intro: Reason's Certainty of Being All Reality & Critique of Unmediated Idealism",
            rust_module: "observational::idealism_and_category",
            citation: Citation::new(BookPart::Ch5Reason, 1, 7, 158, 160),
            core_concepts: &[
                "Intermediary Syllogism",
                "Positive Relation to Otherness",
                "I am I / All Reality",
                "Forgotten Experiential Path",
                "Sheer Assurance vs. Truth",
            ],
        },
        SectionCoverage {
            heading: "The Simple Category, Kant's Table, and Vacuous Idealism's Collapse into Empiricism",
            rust_module: "observational::idealism_and_category",
            citation: Citation::new(BookPart::Ch5Reason, 8, 16, 160, 164),
            core_concepts: &[
                "Simple Category",
                "Scientifically Outrageous Table of Categories",
                "Singular Individuality (Pure Schema)",
                "Double Role of Pure Consciousness",
                "Vacuous Idealism / External Stimulus (Anstoß)",
                "Actual Reason",
            ],
        },
        SectionCoverage {
            heading: "V.A Observational Reason: Seeking Selfhood in Thinghood",
            rust_module: "observational::idealism_and_category",
            citation: Citation::new(BookPart::Ch5Reason, 17, 21, 164, 166),
            core_concepts: &[
                "Initiator of Observation",
                "Entrails of Things",
                "Sensuous Things vs. Noetic Being",
                "Three Phases of Observation",
            ],
        },
    ]
}

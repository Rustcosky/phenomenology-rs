//! Chapter VII Introduction: Religion as Spirit's Self-Consciousness
//! (`VII.1–21`, `[M444–M450]`).
//!
//! Before Spirit enters the concrete historical sequence of religions
//! (Natural Religion, Art-Religion, Manifest Religion), Hegel surveys how
//! religion already surfaced implicitly across Consciousness, Self-Consciousness,
//! Reason, and Spirit (`VII.1–5`), explains how the linear sequence of earlier
//! shapes breaks open at its retrograde *nodes* (*Knoten*) into four parallel
//! totalities gathered like threads into one garment (`VII.6–16`), and lays out
//! the triadic concept of religion anticipating pure conceptual knowing
//! (`VII.17–21`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerSich, Moment,
    PhenomenologicalTrace, ReconciledSpirit, SectionCoverage, ShapeOfConsciousness, Sublate,
    TransitionKind,
};

/// Earlier experiential shapes in which religion surfaced only implicitly
/// (*für das Bewußtsein*, not yet as Spirit knowing itself as Spirit, `VII.1–5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImplicitReligionPrecursor {
    /// `VII.2 [M444]`: Understanding's supersensible inner world — an eternal,
    /// primitive universal completely bereft of self.
    UnderstandingSupersensible,
    /// `VII.2 [M444]`: Self-consciousness culminating in the anguish of the
    /// Unhappy Consciousness whose immutable essence remains elusively beyond it.
    UnhappyConsciousness,
    /// `VII.2 [M444]`: Immediate Reason — explicitly *non-religious*, since it
    /// knows or seeks itself directly in what is immediately present.
    DirectReason,
    /// `VII.3 [M444]`: Ethical world's religion of the netherworld — fearsome,
    /// unfathomable night of Fate (universal negativity) split from Eumenides
    /// and departed shades (particular negativity not yet turned positive).
    NetherworldReligion,
    /// `VII.4 [M444]`: Belief in heaven (Faith) unfolding content nonconceptually
    /// in pure thought, doomed to Enlightenment's vacant supersensible beyond.
    FaithAndEnlightenment,
    /// `VII.5 [M444]`: Religion of Morality restoring positive absolute content
    /// compounded with Enlightenment negativity, enclosed in the self and
    /// foundering in Conscience.
    MoralityReligion,
}

impl ImplicitReligionPrecursor {
    /// All six preceding standpoints surveyed in `VII.2–5` in exact textual order.
    pub const ALL: [Self; 6] = [
        Self::UnderstandingSupersensible,
        Self::UnhappyConsciousness,
        Self::DirectReason,
        Self::NetherworldReligion,
        Self::FaithAndEnlightenment,
        Self::MoralityReligion,
    ];

    /// Whether this earlier stage contained a religious moment at all (`VII.2`).
    /// Only direct Reason has nothing religious about it because it seeks itself
    /// strictly in immediate presence.
    pub const fn has_religious_aspect(self) -> bool {
        !matches!(self, Self::DirectReason)
    }

    /// None of the precursors is yet Spirit knowing itself explicitly as Spirit
    /// in and for itself (`VII.1`).
    pub const fn is_explicit_self_knowing_spirit(self) -> bool {
        false
    }

    /// The specific deficiency preventing this precursor from being Religion proper.
    pub const fn deficiency(self) -> &'static str {
        match self {
            Self::UnderstandingSupersensible => {
                "Supersensible universal is bereft of self, far from Spirit knowing itself"
            }
            Self::UnhappyConsciousness => {
                "Immutable essence remains an elusive beyond outside the anguished self"
            }
            Self::DirectReason => {
                "Nothing religious: rational self-consciousness seeks itself in immediate presence"
            }
            Self::NetherworldReligion => {
                "Selfless night of Fate split from insubstantial departed shades and Eumenides"
            }
            Self::FaithAndEnlightenment => {
                "Nonconceptual faith collapses into Enlightenment's vacant, unfeared beyond"
            }
            Self::MoralityReligion => {
                "Content enclosed within self, moments negated as soon as posited"
            }
        }
    }
}

/// The four generic experiential moments (*allgemeine Momente*) of Spirit whose
/// earlier serial progression reorganizes in Religion into four parallel axes
/// gathered in one knot (`VII.9–16`, `[M446–M448]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenericMoment {
    /// Consciousness (Sense-Certainty, Perception, Understanding).
    Consciousness,
    /// Self-Consciousness (Mastery/Servitude, Stoicism, Skepticism, Unhappy Consciousness).
    SelfConsciousness,
    /// Reason (Observing, Active, Self-Actualizing Individuality).
    Reason,
    /// Immediate/Worldly Spirit (Pristine Ethical Life, Self-Estranged Culture, Morality).
    Spirit,
}

/// A retrograde node (*Knoten*) where the earlier unitary narrative broke and
/// turned back to begin a richer totality (`VII.14–15`, `[M448]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParallelTotalityAxis {
    pub moment: GenericMoment,
    pub selected_worldly_shape: &'static str,
    /// In reality-oriented spirit these are attributes of substance; in religion
    /// they become predications of a living subject (`VII.16`).
    pub exists_independently_in_time: bool,
}

/// The "knot" (*Knoten*) binding the four parallel totalities of Consciousness,
/// Self-Consciousness, Reason, and Worldly Spirit into one symmetric alignment
/// stamped by a single religious principle (`VII.9–16`, `[M446–M448]`).
///
/// Only Spirit as an *integral whole* exists sequentially in time (`VII.10`);
/// its four constituent moments have no separate temporal subsistence outside
/// the specific religious whole that selects and coordinates them (`VII.11–13`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubstantialKnot {
    pub religious_principle: &'static str,
    pub consciousness_axis: ParallelTotalityAxis,
    pub self_consciousness_axis: ParallelTotalityAxis,
    pub reason_axis: ParallelTotalityAxis,
    pub spirit_axis: ParallelTotalityAxis,
}

impl SubstantialKnot {
    /// Binds a specific religious principle to the four commensurate worldly
    /// determinations it selects across the four parallel totalities (`VII.13–15`).
    pub const fn bind(
        religious_principle: &'static str,
        consciousness_shape: &'static str,
        self_consciousness_shape: &'static str,
        reason_shape: &'static str,
        spirit_shape: &'static str,
    ) -> Self {
        Self {
            religious_principle,
            consciousness_axis: ParallelTotalityAxis {
                moment: GenericMoment::Consciousness,
                selected_worldly_shape: consciousness_shape,
                exists_independently_in_time: false,
            },
            self_consciousness_axis: ParallelTotalityAxis {
                moment: GenericMoment::SelfConsciousness,
                selected_worldly_shape: self_consciousness_shape,
                exists_independently_in_time: false,
            },
            reason_axis: ParallelTotalityAxis {
                moment: GenericMoment::Reason,
                selected_worldly_shape: reason_shape,
                exists_independently_in_time: false,
            },
            spirit_axis: ParallelTotalityAxis {
                moment: GenericMoment::Spirit,
                selected_worldly_shape: spirit_shape,
                exists_independently_in_time: false,
            },
        }
    }

    /// Returns all four coordinated axes in canonical alignment (`VII.15`).
    pub fn axes(&self) -> [&ParallelTotalityAxis; 4] {
        [
            &self.consciousness_axis,
            &self.self_consciousness_axis,
            &self.reason_axis,
            &self.spirit_axis,
        ]
    }

    /// Verifies Hegel's temporal thesis (`VII.10`): none of the four moments
    /// subsists independently in time — only the integral whole exists temporally.
    pub fn only_whole_exists_in_time(&self) -> bool {
        self.axes().iter().all(|a| !a.exists_independently_in_time)
    }
}

/// The triadic architectural progression of Religion established in `VII.20–21` (`[M449–M450]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReligiousStage {
    /// `VII.A`: Spirit in the form of **Consciousness** — immediate natural embodiment.
    NaturalReligion,
    /// `VII.B`: Spirit in the form of **Self-Consciousness** — sublated nature raised
    /// to selfhood through productive artistic labor.
    ArtReligion,
    /// `VII.C`: Spirit in the form of the **unity of Consciousness and Self-Consciousness**
    /// (*an und für sich*) — still clad in representation (*Vorstellung*) until Ch. VIII.
    ManifestReligion,
}

impl ReligiousStage {
    /// Whether this stage still retains the representational (*Vorstellung*) veil
    /// requiring final transition into pure Concept (*Begriff*, `VII.21`).
    pub const fn retains_representation_form(self) -> bool {
        true
    }
}

/// Immanent contradiction at the immediate inception of Religion (`VII.7–8, 17–18`):
/// while Spirit in Conscience and Religion knows itself as "all reality" in
/// transparent self-consciousness, its worldly actuality initially falls outside
/// religion, and its immediate religious embodiment takes the one-sided form of
/// sheer *being* / *representation* (*Vorstellung*) rather than freestanding
/// self-conscious actuality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReligionIntroContradiction {
    /// `VII.7–8, 17–18`: Spirit's self-certainty as all reality clashes with its
    /// immediate objective form as mere being/representation split from worldly life.
    SplitBetweenReligiousRepresentationAndWorldlyActuality {
        representation_treats_reality_as_raiment: bool,
        immediacy_form_is_being: bool,
    },
}

impl fmt::Display for ReligionIntroContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SplitBetweenReligiousRepresentationAndWorldlyActuality { .. } => write!(
                f,
                "In immediate religion Spirit knows itself as all reality only in transparent \
                 thought/representation (raiment), leaving actual worldly existence outside \
                 and giving its first object the inadequate form of immediate being"
            ),
        }
    }
}

/// The initial standpoint of **Chapter VII Introduction** (`VII.1–21`, `[M444–M450]`):
/// reconciled Spirit gathered from Conscience and Forgiveness, holding together
/// the four parallel totalities of earlier experience yet confronting its own
/// immediate religious form as mere *being*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReligionConcept {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub precursors: Vec<ImplicitReligionPrecursor>,
    pub knot: SubstantialKnot,
    pub certainty_claim: String,
    pub planned_stages: [ReligiousStage; 3],
}

impl ReligionConcept {
    /// Enters Religion from the reconciled "Yes!" of Chapter VI (`VII.1–17`).
    pub fn emerge_from(input: ReconciledSpirit) -> Self {
        let knot = SubstantialKnot::bind(
            "Spirit knowing itself immediately as absolute essence",
            "Sense-Certainty -> Perception -> Understanding",
            "Mastery/Servitude -> Stoicism -> Unhappy Consciousness",
            "Observing -> Active -> Self-Actualizing Reason",
            "Pristine Ethical Life -> Culture -> Morality/Conscience",
        );
        Self {
            reconciled_spirit: Moment::preserve("ReconciledSpirit", input),
            precursors: ImplicitReligionPrecursor::ALL.to_vec(),
            knot,
            certainty_claim:
                "Spirit in its pure self-consciousness is all truth and contains all reality"
                    .to_string(),
            planned_stages: [
                ReligiousStage::NaturalReligion,
                ReligiousStage::ArtReligion,
                ReligiousStage::ManifestReligion,
            ],
        }
    }

    /// Confirms that direct Reason is non-religious while the five other
    /// precursors are deficient implicit anticipations (`VII.2–5`).
    pub fn count_implicit_religious_precursors(&self) -> usize {
        self.precursors
            .iter()
            .filter(|p| p.has_religious_aspect())
            .count()
    }
}

/// Result of Chapter VII Introduction (`VII.18–21`): Spirit's immediate
/// self-knowing enters the concrete path of **VII.A Natural Religion** in the
/// form of spirit-suffused *being* (`AnSich`), carrying the knot of all earlier
/// experiential totalities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmediateReligiousSpirit {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub knot: SubstantialKnot,
    pub immediate_being_form: AnSich<String>,
    pub pure_self_certainty: FuerSich<String>,
}

impl DeterminateNegation for ReligionConcept {
    type Negated = ImmediateReligiousSpirit;

    fn determinate_negate(self) -> Self::Negated {
        ImmediateReligiousSpirit {
            reconciled_spirit: self.reconciled_spirit,
            knot: self.knot,
            immediate_being_form: AnSich::new(
                "Spirit-suffused immediate being (Natural Religion's initial form)".to_string(),
            ),
            pure_self_certainty: FuerSich::new(
                "Pure I externalized in objective immediacy without sinking into spiritless thinghood"
                    .to_string(),
            ),
        }
    }
}

impl ShapeOfConsciousness for ReligionConcept {
    const NAME: &'static str = "Concept of Religion (Spirit Gathering Its Four Totalities)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 1, 21, 444, 450);

    type Certainty = String;
    type Truth = ImmediateReligiousSpirit;
    type Contradiction = ReligionIntroContradiction;
    type Next = ImmediateReligiousSpirit;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            ReligionIntroContradiction::SplitBetweenReligiousRepresentationAndWorldlyActuality {
                representation_treats_reality_as_raiment: true,
                immediacy_form_is_being: true,
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Citation::new(BookPart::Ch7Religion, 1, 5, 444, 444),
            TransitionKind::Recollection,
            "Implicit Religion in Prior Shapes",
            "Understanding, Unhappy Consciousness, Netherworld, Faith, and Morality each grasped an absolute aspect",
            "Each precursor lacked explicit Spirit knowing itself as Spirit (and direct Reason was non-religious)",
            "All prior moments converge in Conscience's self-certainty entering Religion proper",
        );

        trace.record(
            Citation::new(BookPart::Ch7Religion, 6, 16, 445, 448),
            TransitionKind::Recollection,
            "Knot of Four Parallel Totalities",
            "Consciousness, Self-Consciousness, Reason, and Spirit appeared as a single linear sequence",
            "None of the four moments subsists independently in time; only the integral whole exists temporally",
            "Linear nodes break open into four coordinated lines bound in one knot stamped by each religion's principle",
        );

        trace.record(
            Citation::new(BookPart::Ch7Religion, 17, 21, 448, 450),
            TransitionKind::Externalization,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Spirit enters its triadic religious actualization (Natural -> Art -> Manifest), beginning as immediate spirit-suffused being",
        );

        self.determinate_negate()
    }
}

impl Sublate<ImmediateReligiousSpirit> for ReligionConcept {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ImmediateReligiousSpirit {
        self.experience(trace)
    }
}

/// Paragraph coverage for Chapter VII Introduction (`VII.1–21`, `[M444–M450]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII Intro: Implicit Religion in Preceding Shapes",
            rust_module: "natural_and_art::religion_intro",
            citation: Citation::new(BookPart::Ch7Religion, 1, 5, 444, 444),
            core_concepts: &[
                "Supersensible Understanding",
                "Unhappy Consciousness",
                "Non-Religious Direct Reason",
                "Netherworld Fate & Eumenides",
                "Faith, Enlightenment & Morality",
            ],
        },
        SectionCoverage {
            heading: "VII Intro: Religion vs Worldly Spirit & Knot of Four Parallel Totalities",
            rust_module: "natural_and_art::religion_intro",
            citation: Citation::new(BookPart::Ch7Religion, 6, 16, 445, 448),
            core_concepts: &[
                "Conscience as Home of Religion",
                "Representation as Raiment vs Freestanding Actuality",
                "Only Integral Whole Exists in Time",
                "Retrograde Nodes & Parallel Lines of Advance",
                "Attributes of Substance vs Predications of Subject",
            ],
        },
        SectionCoverage {
            heading: "VII Intro: Triadic Concept of Religion & Anticipation of Concept",
            rust_module: "natural_and_art::religion_intro",
            citation: Citation::new(BookPart::Ch7Religion, 17, 21, 448, 450),
            core_concepts: &[
                "Spirit-Suffused Immediate Being",
                "Natural Religion (Consciousness)",
                "Art-Religion (Self-Consciousness)",
                "Manifest Religion (Unity in Representation)",
                "Crossing from Representation into Pure Concept",
            ],
        },
    ]
}

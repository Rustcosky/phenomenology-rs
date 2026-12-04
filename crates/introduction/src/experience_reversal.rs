//! # Dialectical Experience, Reversal of Consciousness & Science of Experience (`In.23–28`, `[M66–M69]`)
//!
//! Having shown that the alteration of knowing simultaneously alters the object
//! and tests the criterion itself (`In.22`), Hegel defines **Experience**
//! (*Erfahrung*, `In.23`, `[M66–M67]`): the internal dialectical progression
//! affecting both knowing and object so that a **new, true object** issues from
//! it.
//!
//! This unfolds through four tightly interlinked insights:
//!
//! 1. **The Two Objects of Consciousness (`In.23`, `[M66–M67]`)**:
//!    - First object ([`FirstObject`]): what the object is *in itself*
//!      (*das erste Ansich*).
//!    - Second object ([`SecondObject`]): the *being-for-consciousness* of that
//!      first *in-itself* (*das Für-es-sein dieses Ansich*).
//!
//!    Initially appearing as mere internal reflection on knowing, the second
//!    object turns out to be the **new true object** ([`NewTrueObject`]), which
//!    *"contains the nullity of the first — is what has been experienced of it."*
//! 2. **Reversal of Consciousness (*Umkehrung des Bewußtseins*) & Determinate
//!    Negation (`In.24–25`, `[M67–M68]`)**:
//!    Unlike ordinary experience — which imagines stumbling externally upon an
//!    independent second object — scientific experience sees that the new object
//!    arises through a **turnabout of consciousness itself**, where the former
//!    way of knowing becomes the new object and thereby births a **new shape of
//!    consciousness** (*neue Gestalt*). This insight is **our contribution**
//!    (*unsere Zutat*) and is identical to **determinate negation** (`In.12`).
//! 3. **Behind the Back of Consciousness (*hinter seinem Rücken*, `In.26`, `[M68]`)**:
//!    The necessity of this emergence takes place *behind consciousness's back*:
//!    what has come about is present to consciousness **only as object**
//!    (content), whereas to *us* (*für uns*) it is present as **genesis and
//!    development** (*Bewegung und Werden*) as well.
//! 4. **Science of the Experience of Consciousness & Absolute Knowledge
//!    (`In.27–28`, `[M68–M69]`)**:
//!    Because the progression is necessary, the road to science is **science
//!    already** — the *science of the experience of consciousness*. It traverses
//!    the entire systemic realm of spirit's truth in concrete shapes of
//!    consciousness until consciousness sheds the illusion of alienness,
//!    **appearance and essence become identical**, and it discloses **absolute
//!    knowledge itself** (*das absolute Wissen selbst*).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, MethodOfExperience,
    Moment, PhenomenologicalTrace, PrefaceResult, ShapeOfConsciousness, TransitionKind,
};

use crate::epistemology_critique::EpistemologicalPresupposition;
use crate::immanent_criterion::DoubleAlterationOutcome;
use crate::path_of_despair::SpecificNullity;

/// Citation for dialectical experience, the two objects, reversal, and behind-the-back genesis (`In.23–26`, `[M66–M68]`).
pub const CITATION_EXPERIENCE_AND_REVERSAL: Citation =
    Citation::new(BookPart::Introduction, 23, 26, 66, 68);

/// Citation for the science of experience and the telos of Absolute Knowledge (`In.27–28`, `[M68–M69]`).
pub const CITATION_SCIENCE_OF_EXPERIENCE: Citation =
    Citation::new(BookPart::Introduction, 27, 28, 68, 69);

/// The **first object** of consciousness (`In.23`, `[M66–M67]`):
/// what the object is initially taken to be *in itself* (*das erste Ansich*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstObject<T> {
    in_itself: AnSich<T>,
}

impl<T> FirstObject<T> {
    /// Posits an initial object taken by consciousness to be *in itself*.
    pub const fn new(content: T) -> Self {
        Self {
            in_itself: AnSich::new(content),
        }
    }

    /// Borrows the initial *an sich* determination.
    pub const fn in_itself(&self) -> &AnSich<T> {
        &self.in_itself
    }

    /// Consciousness reflects on its knowing of the first object, producing
    /// the [`SecondObject`] — the being-for-consciousness of this first
    /// *in-itself* (*das Für-es-sein dieses Ansich*, `In.23`, `[M66–M67]`).
    ///
    /// Consumes `FirstObject` by move: the naive immediacy of the first object
    /// is cancelled as an autonomous *in-itself*.
    pub fn reflect_as_for_consciousness(self) -> SecondObject<T> {
        SecondObject {
            in_itself_for_consciousness: FuerAnderes::new(self.in_itself),
            appears_initially_as_mere_reflection: true,
        }
    }
}

/// The **second object** of consciousness (`In.23`, `[M66–M67]`):
/// the being that the first *in-itself* has *for consciousness*
/// (*das Für-es-sein dieses Ansich*). Initially appears as mere internal
/// reflection on knowledge, before revealing itself as the new essence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecondObject<T> {
    in_itself_for_consciousness: FuerAnderes<AnSich<T>>,
    pub appears_initially_as_mere_reflection: bool,
}

impl<T> SecondObject<T> {
    /// Borrows the being-for-consciousness of the first *in-itself*.
    pub const fn in_itself_for_consciousness(&self) -> &FuerAnderes<AnSich<T>> {
        &self.in_itself_for_consciousness
    }

    /// Completes the reversal of `In.23–25` (`[M67–M68]`): because the first
    /// object ceased to exist independently *in itself* and became *in-itself
    /// only for consciousness*, this way of knowing becomes the [`NewTrueObject`],
    /// containing the nullity of the first as what has been experienced of it.
    pub fn become_new_true_object(
        self,
        new_essence: impl FnOnce(&T) -> String,
    ) -> NewTrueObject<T> {
        let former_in_itself = self.in_itself_for_consciousness.into_inner().into_inner();
        let essence_desc = new_essence(&former_in_itself);
        NewTrueObject {
            nullity_of_first: Moment::preserve("ExperiencedNullityOfFirstObject", former_in_itself),
            new_essence: AnSich::new(essence_desc),
            arose_by_turnabout_of_consciousness: true,
        }
    }
}

/// The **new, true object** issuing from dialectical experience (`In.23, 25`, `[M67–M68]`):
/// *"This new object contains the nullity of the first — is what has been
/// experienced of it."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTrueObject<T> {
    /// Preserves the cancelled first object as a negated moment.
    pub nullity_of_first: Moment<T>,
    /// The former way of knowing has now become the new *in-itself* / essence.
    pub new_essence: AnSich<String>,
    /// Confirms genesis via internal reversal rather than external accident.
    pub arose_by_turnabout_of_consciousness: bool,
}

/// Contrasts the ordinary understanding of experience with the scientific
/// reversal of consciousness (`In.24`, `[M67]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExperienceView {
    /// Ordinary view: we discover the untruth of our first concept by
    /// *externally happening upon* some other pre-existing object and
    /// assimilating it (`In.24`).
    OrdinaryExternalEncounter { stumbled_upon_object: String },
    /// Phenomenological / scientific view: the new object comes into being
    /// through a **turnabout / reversal of consciousness itself** (*Umkehrung
    /// des Bewußtseins selbst*), which is **our contribution** (*unsere Zutat*,
    /// `In.24`).
    SpeculativeReversal {
        turnabout: &'static str,
        is_our_contribution: bool,
    },
}

/// A superseded pairing of object and knowing undergoing determinate negation
/// into a new embodiment/shape of consciousness (`In.25`, `[M67–M68]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupersededShapeState {
    pub shape_name: String,
    pub first_object: FirstObject<String>,
    pub retained_truth: String,
}

/// The **new embodiment / shape of consciousness** (*neue Gestalt des
/// Bewußtseins*) born directly from the determinate negation of a superseded
/// knowing and its object (`In.25`, `[M67–M68]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmergentShapeGenesis {
    pub prior_shape: Moment<String>,
    pub new_true_object: NewTrueObject<String>,
    pub new_shape_essence: String,
}

impl DeterminateNegation for SupersededShapeState {
    type Negated = EmergentShapeGenesis;

    /// Connects `In.25` directly back to `In.12`: the dwindling of the first
    /// object into a way of knowing is determinate negation, yielding the new
    /// object and thereby a new shape of consciousness.
    fn determinate_negate(self) -> Self::Negated {
        let second = self.first_object.reflect_as_for_consciousness();
        let retained = self.retained_truth;
        let new_obj = second.become_new_true_object(|former| {
            format!("Truth of '{former}' preserved as: {retained}")
        });
        let essence = new_obj.new_essence.implicit().clone();
        EmergentShapeGenesis {
            prior_shape: Moment::preserve("SupersededShape", self.shape_name),
            new_true_object: new_obj,
            new_shape_essence: essence,
        }
    }
}

/// What is visible **for consciousness** caught up in the experience (`In.26`, `[M68]`):
/// only the substantive content of what has come about — **only as object**,
/// without knowing *how* it arose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForConsciousnessView {
    pub present_only_as_object: String,
    pub knows_how_new_object_arose: bool,
}

/// What is visible **for us** (*für uns*, `In.26`, `[M68]`):
/// both the substantive content AND **how consciousness is taking form** —
/// **genesis and development** (*Bewegung und Werden*) occurring behind
/// consciousness's back (*hinter seinem Rücken*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForUsView {
    pub substantive_content: String,
    pub genesis_and_development: String,
    pub occurs_behind_consciousnesses_back: bool,
    pub necessity_grasped: bool,
}

/// The structural split at every dialectical transition (`In.26`, `[M68]`):
/// the emergence of the new object takes place *behind consciousness's back*
/// (*hinter seinem Rücken*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BehindTheBackTransition {
    pub for_consciousness: ForConsciousnessView,
    pub for_us: ForUsView,
}

impl BehindTheBackTransition {
    /// Splits an [`EmergentShapeGenesis`] into what appears *for consciousness*
    /// (object only) and what is comprehended *for us* (object plus genesis and
    /// necessary development) (`In.26`, `[M68]`).
    pub fn from_genesis(genesis: &EmergentShapeGenesis) -> Self {
        let content = genesis.new_shape_essence.clone();
        let genesis_story = format!(
            "Determinate negation of {} turned its knowing of '{}' into the new object",
            genesis.prior_shape.get(),
            genesis.new_true_object.nullity_of_first.get()
        );
        Self {
            for_consciousness: ForConsciousnessView {
                present_only_as_object: content.clone(),
                knows_how_new_object_arose: false,
            },
            for_us: ForUsView {
                substantive_content: content,
                genesis_and_development: genesis_story,
                occurs_behind_consciousnesses_back: true,
                necessity_grasped: true,
            },
        }
    }
}

/// The culminating programmatic specification of the *Phenomenology* (`In.27–28`, `[M68–M69]`):
/// - **Science of the Experience of Consciousness** (*Wissenschaft der
///   Erfahrung des Bewußtseins*): because the progression is necessary, the
///   road toward science is *science already* (`In.27`).
/// - **Systemic Whole of Spirit's Truth**: moments appear not in abstract pure
///   form, but as concrete **embodiments/shapes of consciousness** until
///   consciousness sheds the illusion of alienness, **appearance equals essence**,
///   and it discloses **Absolute Knowledge** (*das absolute Wissen selbst*, `In.28`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScienceOfExperience {
    /// Because the progression is necessary, the road to science is science already (`In.27`).
    pub road_to_science_is_science_already: bool,
    /// Moments are manifest as concrete embodiments/shapes of consciousness (`In.28`).
    pub moments_as_shapes_of_consciousness: bool,
    /// The implicit telos toward which the whole system presses (`In.28`).
    pub telos: AnSich<AbsoluteKnowledgeTelos>,
}

/// The anticipated culmination of the experiential journey (`In.28`, `[M68–M69]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbsoluteKnowledgeTelos {
    pub alienness_illusion_shed: bool,
    pub appearance_equals_essence: bool,
    pub coincides_with_science_of_spirit_proper: bool,
    pub discloses_absolute_knowledge: bool,
}

impl ScienceOfExperience {
    /// Constructs the programmatic science of the experience of consciousness (`In.27–28`).
    pub const fn establish() -> Self {
        Self {
            road_to_science_is_science_already: true,
            moments_as_shapes_of_consciousness: true,
            telos: AnSich::new(AbsoluteKnowledgeTelos {
                alienness_illusion_shed: true,
                appearance_equals_essence: true,
                coincides_with_science_of_spirit_proper: true,
                discloses_absolute_knowledge: true,
            }),
        }
    }
}

/// Contradiction between the ordinary external view of experience and the
/// scientific reversal of consciousness (`In.23–26`, `[M66–M68]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExperienceContradiction {
    /// Ordinary consciousness mistakes the internal reversal (*Umkehrung*)
    /// occurring behind its back for an accidental external encounter with an
    /// unrelated second object (`In.24, 26`).
    ExternalAccidentMasksInternalReversal,
}

impl fmt::Display for ExperienceContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExternalAccidentMasksInternalReversal => write!(
                f,
                "Ordinary experience thinks it stumbles externally upon a second object; in truth the new true object arises behind consciousness's back through an internal reversal (Umkehrung) of consciousness itself (In.23-26 [M66-M68])"
            ),
        }
    }
}

/// Final methodological shape of the Introduction (`In.23–28`, `[M66–M69]`):
/// sublates the ordinary external picture of experience into the **Science of
/// the Experience of Consciousness**, producing the handoff token
/// [`MethodOfExperience`] that inaugurates Chapter I (Sense-Certainty).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialecticalExperience {
    preface: Moment<PrefaceResult>,
    dissolved_barrier: Moment<EpistemologicalPresupposition>,
    soul_inherent_nature: AnSich<&'static str>,
    determinate_negation: Moment<SpecificNullity>,
    double_alteration: Moment<DoubleAlterationOutcome<String, String>>,
    ordinary_view: ExperienceView,
}

impl DialecticalExperience {
    /// Constructs the final methodological stage carrying forward all preserved
    /// moments from `In.1–22`.
    pub fn new(
        preface: Moment<PrefaceResult>,
        dissolved_barrier: Moment<EpistemologicalPresupposition>,
        soul_inherent_nature: AnSich<&'static str>,
        determinate_negation: Moment<SpecificNullity>,
        double_alteration: Moment<DoubleAlterationOutcome<String, String>>,
    ) -> Self {
        Self {
            preface,
            dissolved_barrier,
            soul_inherent_nature,
            determinate_negation,
            double_alteration,
            ordinary_view: ExperienceView::OrdinaryExternalEncounter {
                stumbled_upon_object: "external unrelated second object passively assimilated"
                    .to_string(),
            },
        }
    }

    /// Borrows the preserved Preface moment.
    pub const fn preface(&self) -> &Moment<PrefaceResult> {
        &self.preface
    }

    /// Borrows the dissolved epistemological barrier moment.
    pub const fn dissolved_barrier(&self) -> &Moment<EpistemologicalPresupposition> {
        &self.dissolved_barrier
    }

    /// Borrows the soul's implicit nature (*an sich*).
    pub const fn soul_inherent_nature(&self) -> &AnSich<&'static str> {
        &self.soul_inherent_nature
    }

    /// Borrows the determinate negation moment.
    pub const fn determinate_negation(&self) -> &Moment<SpecificNullity> {
        &self.determinate_negation
    }

    /// Borrows the double-alteration criterion moment.
    pub const fn double_alteration(&self) -> &Moment<DoubleAlterationOutcome<String, String>> {
        &self.double_alteration
    }
}

impl ShapeOfConsciousness for DialecticalExperience {
    const NAME: &'static str = "Dialectical Experience and Reversal of Consciousness (Umkehrung)";
    const CITATION: Citation = Citation::new(BookPart::Introduction, 23, 28, 66, 69);

    type Certainty = ExperienceView;
    type Truth = ScienceOfExperience;
    type Contradiction = ExperienceContradiction;
    type Next = MethodOfExperience;

    fn certainty(&self) -> &Self::Certainty {
        &self.ordinary_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        match self.ordinary_view {
            ExperienceView::OrdinaryExternalEncounter { .. } => {
                Comparison::Contradiction(ExperienceContradiction::ExternalAccidentMasksInternalReversal)
            }
            ExperienceView::SpeculativeReversal { .. } => Comparison::Corresponds,
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // 1. Enact the Two Objects and Reversal behind consciousness's back (In.23-26).
        let superseded = SupersededShapeState {
            shape_name: "Initial Shape of Appearing Knowing".to_string(),
            first_object: FirstObject::new("First In-Itself (das erste Ansich)".to_string()),
            retained_truth: self.determinate_negation.get().new_form_content.clone(),
        };
        let genesis = superseded.determinate_negate();
        let behind_back = BehindTheBackTransition::from_genesis(&genesis);
        debug_assert!(!behind_back.for_consciousness.knows_how_new_object_arose);
        debug_assert!(behind_back.for_us.occurs_behind_consciousnesses_back);
        debug_assert!(behind_back.for_us.necessity_grasped);

        let speculative_view = ExperienceView::SpeculativeReversal {
            turnabout: "Umkehrung des Bewußtseins selbst",
            is_our_contribution: true,
        };
        debug_assert!(matches!(
            speculative_view,
            ExperienceView::SpeculativeReversal {
                is_our_contribution: true,
                ..
            }
        ));

        trace.record(
            CITATION_EXPERIENCE_AND_REVERSAL,
            TransitionKind::Reversal,
            Self::NAME,
            "Ordinarily we think we experience the untruth of our first concept by externally happening upon some other pre-existing object",
            "Consciousness actually has two objects: the first in-itself and its being-for-consciousness; the latter becomes the new true object containing the nullity of the first through an internal reversal (Umkehrung)",
            format!(
                "For consciousness only the object ('{}') appears; behind its back (hinter seinem Rücken), for us, genesis and development ('{}') unfold by determinate negation",
                behind_back.for_consciousness.present_only_as_object,
                behind_back.for_us.genesis_and_development
            ),
        );

        // 2. Establish the Science of the Experience of Consciousness & Telos (In.27-28).
        let science = ScienceOfExperience::establish();
        debug_assert!(science.road_to_science_is_science_already);
        debug_assert!(science.telos.implicit().appearance_equals_essence);
        debug_assert!(science.telos.implicit().discloses_absolute_knowledge);

        trace.record(
            CITATION_SCIENCE_OF_EXPERIENCE,
            TransitionKind::Sublation,
            "Science of the Experience of Consciousness (Wissenschaft der Erfahrung des Bewußtseins)",
            "The exposition of appearing knowledge initially looked like a mere prelude outside properly scientific form",
            "Because the succession of shapes unfolds of necessity through immanent examination and determinate negation, the road toward science is science already",
            format!(
                "Method of phenomenological experience established (preserving '{}'); consciousness will traverse the systemic realm of spirit's truth as shapes until appearance equals essence in Absolute Knowledge",
                self.soul_inherent_nature.implicit()
            ),
        );

        MethodOfExperience {
            preface: self.preface,
            immanent_criterion_established: self
                .double_alteration
                .get()
                .criterion_itself_tested_and_changed,
            determinate_negation_active: genesis.new_true_object.arose_by_turnabout_of_consciousness,
            path_of_despair_commenced: science.road_to_science_is_science_already,
        }
    }
}

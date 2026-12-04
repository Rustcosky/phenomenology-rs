//! # Immediate Sense-Certainty (`I.1–5`, `[M70]`)
//!
//! Models the opening movement of Chapter I:
//!
//! - **`I.1` `[M70]`**: Receptive apprehending (*Auffassen*) kept separate from
//!   conceptualizing (*Begreifen*), altering nothing in what immediately presents itself.
//! - **`I.2` `[M70]`**: Sense-certainty's apparent status as the *richest* and
//!   *most reliable* knowledge — an infinite spatial-temporal plenum from which
//!   nothing has yet been deleted.
//! - **`I.3` `[M70]`**: Its actual collapse into the *most paltry and abstract truth*
//!   (*abstrakteste und ärmste Wahrheit*): all it says is **"It is"** (*Es ist*),
//!   bare being (*reines Sein*), confronting a sheer `I` with a sheer `Object`
//!   stripped of properties, development, or relational complexity.
//! - **`I.4` `[M70]`**: Observed *für uns*, actual sense-certainty is never pure
//!   immediacy but an **instance / example** (*Beispiel*, literally "playing
//!   alongside" — *beiher spielen*), in which the two *This*es (`I` and `Object`)
//!   prove mutually mediated (`FuerAnderes`).
//! - **`I.5` `[M70]`**: This distinction between **essence** (*Wesen*) and
//!   **instance** (*Beispiel*), immediacy and mediation, arises *inside*
//!   sense-certainty itself: it posits the **Object** as the essential, immediate
//!   *in-itself* (`AnSich`), and the **`I` / Knowing** as the unessential,
//!   mediated moment (`FuerAnderes`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerAnderes, MethodOfExperience, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind,
};

use crate::object_truth::ObjectAsEssence;

/// The initial methodological posture required of us (`I.1`, `[M70]`):
/// purely immediate and receptive (*unmittelbar oder aufnehmend*), altering
/// nothing in what presents itself and keeping apprehending (*Auffassen*) apart
/// from conceptualizing (*Begreifen*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceptiveApproach {
    /// Apprehending (*Auffassen*) what is directly present.
    pub apprehending_only: bool,
    /// Withholding conceptual determination (*Begreifen*).
    pub conceptualizing_withheld: bool,
    /// Changing nothing in how the object presents itself.
    pub alters_nothing: bool,
}

impl ReceptiveApproach {
    /// Adopts the purely receptive posture demanded at the outset of Chapter I (`I.1`).
    pub const fn pure_apprehension() -> Self {
        Self {
            apprehending_only: true,
            conceptualizing_withheld: true,
            alters_nothing: true,
        }
    }
}

/// Sense-certainty's initial appearance as infinite wealth and reliability (`I.2`, `[M70]`):
/// boundless across space and time, endlessly divisible, and holding the object
/// in its entirety without having deleted anything from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApparentWealth {
    /// Boundless concrete plenum across space and time.
    pub infinite_space_time_plenum: bool,
    /// Nothing has yet been abstracted or deleted from the object.
    pub nothing_deleted_from_object: bool,
    /// Description of the claimed richness.
    pub claimed_richness: &'static str,
}

impl ApparentWealth {
    /// Constructs the initial seeming richness of sense-certainty (`I.2`).
    pub const fn boundless_plenum() -> Self {
        Self {
            infinite_space_time_plenum: true,
            nothing_deleted_from_object: true,
            claimed_richness: "Infinite bounty across space and time; object held in its entirety",
        }
    }
}

/// The bare truth that sense-certainty actually utters (`I.3`, `[M70]`):
/// **"It is"** (*Es ist*) — sheer being (*reines Sein*), simple immediacy
/// (*einfache Unmittelbarkeit*), devoid of any conceptual development in the `I`
/// or manifold of properties in the object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheerBeing {
    /// All that sense-certainty tells of what it knows: `"It is"`.
    pub utterance: &'static str,
    /// Degree of complex imagining or thinking attributed to the pure `I` (zero).
    pub i_mediation_complexity: usize,
    /// Number of distinct properties or external relations attributed to the object (zero).
    pub object_property_count: usize,
}

impl SheerBeing {
    /// Constructs the bare immediate assertion `"It is"` (`I.3`).
    pub const fn it_is() -> Self {
        Self {
            utterance: "It is",
            i_mediation_complexity: 0,
            object_property_count: 0,
        }
    }

    /// Returns `true` when claimed infinite richness collapses into the most
    /// paltry and abstract truth: bare `"It is"` with zero complexity on either side (`I.3`).
    pub const fn is_most_paltry_and_abstract(&self) -> bool {
        self.i_mediation_complexity == 0 && self.object_property_count == 0
    }
}

impl fmt::Display for SheerBeing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\" (sheer unmediated being)", self.utterance)
    }
}

/// The subjective pole of the twofold *This*: consciousness as sheer `I`
/// (*dieses als Ich*, `I.3–4`, `[M70]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThisAsI {
    pub label: &'static str,
}

/// The objective pole of the twofold *This*: the matter at hand as sheer `Object`
/// (*dieses als Gegenstand*, `I.3–4`, `[M70]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThisAsObject {
    pub label: &'static str,
}

/// The *Beispiel* ("instance / playing alongside") incongruity observed *für uns*
/// (`I.4`, `[M70]`):
///
/// Actual sense-certainty is never pure immediacy, but an *instance* in which
/// the two *This*es (`I` and `Object`) fall out of sheer being and prove
/// mutually mediated — each exists in sense-certainty only through the other (`FuerAnderes`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleIncongruity {
    /// My certainty exists only via something besides myself — the matter at hand.
    pub i_mediated_by_object: FuerAnderes<ThisAsI>,
    /// The matter at hand is present in sense-certainty only via the `I`.
    pub object_mediated_by_i: FuerAnderes<ThisAsObject>,
}

impl ExampleIncongruity {
    /// Reflects *für uns* on how sheer being immediately splits into two
    /// mutually mediating *This*es (`I.4`, `[M70]`).
    pub fn observe_for_us(sheer_being: AnSich<SheerBeing>) -> Self {
        let _bare = sheer_being.implicit();
        let i_mediated = AnSich::new(ThisAsI {
            label: "This I (certain only via the matter at hand)",
        })
        .externalize(|i| i);
        let obj_mediated = AnSich::new(ThisAsObject {
            label: "This Object (present in sense-certainty only via the I)",
        })
        .externalize(|o| o);

        Self {
            i_mediated_by_object: i_mediated,
            object_mediated_by_i: obj_mediated,
        }
    }

    /// Both *This*es are mediated by each other rather than purely immediate (`I.4`).
    pub const fn both_are_mediated(&self) -> bool {
        true
    }
}

/// The internal distinction found *within sense-certainty itself* (`I.5`, `[M70]`):
///
/// Sense-certainty itself distinguishes between essence (*Wesen*) and instance
/// (*Beispiel*), immediacy and mediation:
/// - The **Object** is posited as the **essential** immediate fact (`AnSich`),
///   existing whether known or not.
/// - The **`I` / Knowing** is posited as **unessential** and mediated (`FuerAnderes`),
///   existing only because the object exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EssenceSplit {
    /// The object as posited essence and truth: exists even if not known.
    pub essential_object: AnSich<ThisAsObject>,
    /// The `I` / knowing as unessential and mediated: without object, no knowing.
    pub unessential_knowing: FuerAnderes<ThisAsI>,
}

impl EssenceSplit {
    /// Constructs sense-certainty's own initial division of essence and non-essence (`I.5`).
    pub fn object_as_essence_knowing_as_unessential() -> Self {
        Self {
            essential_object: AnSich::new(ThisAsObject {
                label: "Object as immediate essence (exists whether known or not)",
            }),
            unessential_knowing: FuerAnderes::new(ThisAsI {
                label: "I / Knowing as mediated non-essence (depends on the object)",
            }),
        }
    }

    /// According to sense-certainty's initial posture, the object continues to
    /// exist even if not known (`I.5`).
    pub const fn object_exists_without_knowing(&self) -> bool {
        true
    }

    /// According to sense-certainty's initial posture, if there is no object,
    /// there is no knowing it (`I.5`).
    pub const fn knowing_exists_without_object(&self) -> bool {
        false
    }
}

/// The immanent contradiction of immediate sense-certainty (`I.2–5`, `[M70]`):
///
/// 1. Claiming to be the richest, most reliable knowledge, it says only bare `"It is"` —
///    the poorest, most abstract truth (`I.2–3`).
/// 2. Claiming pure immediacy, every actual instance (*Beispiel*) splits into two
///    mutually mediating *This*es (`I` and `Object`), forcing sense-certainty itself
///    to posit the Object as essential immediacy over against unessential knowing (`I.4–5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmediacyContradiction {
    pub claimed_wealth: &'static str,
    pub actual_poverty: &'static str,
    pub example_split_detail: &'static str,
}

impl fmt::Display for ImmediacyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Claimed richness ({}) collapses into abstract poverty ({}); {}",
            self.claimed_wealth, self.actual_poverty, self.example_split_detail
        )
    }
}

/// Opening shape of Chapter I: **Immediate Sense-Certainty** (`I.1–5`, `[M70]`).
///
/// Consumes `MethodOfExperience` from the Introduction and holds it as a
/// preserved [`Moment`], adopting the purely receptive approach (`I.1`) while
/// testing whether bare `"It is"` (`I.3`) sustains pure immediacy (`I.4–5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmediateSenseCertainty {
    method: Moment<MethodOfExperience>,
    approach: ReceptiveApproach,
    apparent_wealth: ApparentWealth,
    sheer_being: AnSich<SheerBeing>,
}

impl ImmediateSenseCertainty {
    /// Initiates Chapter I from the Introduction's [`MethodOfExperience`] (`I.1–3`).
    pub fn begin(method: MethodOfExperience) -> Self {
        Self {
            method: Moment::preserve("MethodOfExperience", method),
            approach: ReceptiveApproach::pure_apprehension(),
            apparent_wealth: ApparentWealth::boundless_plenum(),
            sheer_being: AnSich::new(SheerBeing::it_is()),
        }
    }

    /// Returns the receptive, non-conceptualizing posture adopted at `I.1`.
    pub const fn approach(&self) -> &ReceptiveApproach {
        &self.approach
    }

    /// Returns the initial appearance of boundless wealth and reliability (`I.2`).
    pub const fn apparent_wealth(&self) -> &ApparentWealth {
        &self.apparent_wealth
    }

    /// Performs the *für uns* observation of the *Beispiel* incongruity (`I.4`):
    /// neither `This` (`I` nor `Object`) is purely immediate; each is mediated by the other.
    pub fn observe_example_incongruity(&self) -> ExampleIncongruity {
        ExampleIncongruity::observe_for_us(self.sheer_being.clone())
    }

    /// Exhibits the distinction found *within sense-certainty itself* (`I.5`):
    /// Object posited as essential immediacy, `I` / Knowing as unessential mediation.
    pub fn internal_essence_split(&self) -> EssenceSplit {
        EssenceSplit::object_as_essence_knowing_as_unessential()
    }
}

impl ShapeOfConsciousness for ImmediateSenseCertainty {
    const NAME: &'static str = "Immediate Sense-Certainty (Unmittelbare sinnliche Gewißheit)";
    const CITATION: Citation = Citation::new(BookPart::Ch1SenseCertainty, 1, 5, 70, 70);

    type Certainty = SheerBeing;
    type Truth = EssenceSplit;
    type Contradiction = ImmediacyContradiction;
    type Next = ObjectAsEssence;

    fn certainty(&self) -> &Self::Certainty {
        self.sheer_being.implicit()
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let incongruity = self.observe_example_incongruity();
        if self.sheer_being.implicit().is_most_paltry_and_abstract()
            && incongruity.both_are_mediated()
        {
            Comparison::Contradiction(ImmediacyContradiction {
                claimed_wealth: self.apparent_wealth.claimed_richness,
                actual_poverty: "Bare 'It is' (pure being, zero determinations in I or Object)",
                example_split_detail: "Actual sense-certainty is an instance (Beispiel) splitting into two mutually mediating Thises: Object (posited as essential) and I (posited as unessential)",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("No contradiction"),
        };

        let split = self.internal_essence_split();
        let preserved_being = Moment::preserve("SheerBeing", self.sheer_being.into_inner());

        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            "Sense-certainty appears as the richest, most reliable immediate knowledge ('It is').",
            contradiction,
            "Distinction between essence and instance arises inside sense-certainty itself: Object is posited as immediate essence, Knowing (I) as mediated non-essence.",
        );

        ObjectAsEssence::from_essence_split(self.method, preserved_being, split)
    }
}

impl Sublate<ObjectAsEssence> for ImmediateSenseCertainty {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ObjectAsEssence {
        self.experience(trace)
    }
}

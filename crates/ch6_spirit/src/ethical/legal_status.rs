//! **VI.A.c. Legal Status** (*Rechtszustand*, `VI.69–77`, `[M316–M320]`).
//!
//! Out of the ruin of ethical substance emerges the Roman world of abstract,
//! atomic **Persons** (*Personen*, `VI.69–70`, `[M316]`):
//!
//! - The abyssal Destiny (*Schicksal*) that engulfed Human and Divine Law
//!   proves to be none other than the **I of self-consciousness** (`VI.69`).
//! - **Legal Status** actualizes as a real world what **Stoicism** had been
//!   merely in pure thought (`VI.71`), and replicates **Skepticism's** chaotic
//!   dissolution by inscribing the empty abstract universal **"Property"**
//!   (categorical `"mine"`) upon contingent possessions (`VI.72–73`).
//! - Proving its worth, legal consciousness discovers its utter
//!   insubstantiality: calling an individual a **`"person"`** becomes an
//!   **expression of contempt** (*Ausdruck der Verachtung*, `VI.73`, `[M318]`).
//! - The unrestrained power of contingent content congeals into a solitary,
//!   alien point: the **Master / Lord of the World** (*Herr der Welt* — Roman
//!   Caesar), who knows himself as a **god** amidst a chaotic stadium of the
//!   powerless, unleashes **colossal excess** (*ungeheure Ausschweifung*), and
//!   destroys the very personhood whose external continuity he sustains
//!   (`VI.74–76`, `[M318–M319]`).
//! - Driven back into itself, consciousness unveils the real objective truth
//!   of the **Unhappy Consciousness**: the self's comprehensive worth is a
//!   reality **estranged from it**, handing off [`LegalStatusOutcome`] to
//!   **VI.B Self-Estranged Spirit (Culture)** (`VI.77`, `[M319–M320]`).

use std::fmt;

use dialectic::{
    AbstractNegation, AnSich, BookPart, Citation, Comparison, EthicalSubstance, FuerAnderes,
    FuerSich, LegalStatusOutcome, Moment, PhenomenologicalTrace, SectionCoverage,
    ShapeOfConsciousness, SpeculativeProposition, Sublate, TransitionKind,
};

use super::ethical_action::{AbyssalDestiny, CollapseByWarAndFortune, EternalIronyOfTheCommunity};

/// Citation for `VI.A.c Legal Status` (`VI.69–77`, `[M316–M320]`).
pub const CIT_LEGAL_STATUS: Citation = Citation::new(BookPart::Ch6Spirit, 69, 77, 316, 320);

/// Citation for atomic personhood, Stoicism/Skepticism parallels, property, and
/// contempt (`VI.69–73`, `[M316–M318]`).
pub const CIT_ATOMIC_PERSON_AND_CONTEMPT: Citation =
    Citation::new(BookPart::Ch6Spirit, 69, 73, 316, 318);

/// Citation for the Master of the World (Roman Caesar), colossal excess, and
/// transition to Self-Estranged Spirit (`VI.74–77`, `[M318–M320]`).
pub const CIT_MASTER_OF_THE_WORLD: Citation =
    Citation::new(BookPart::Ch6Spirit, 74, 77, 318, 320);

/// Returns paragraph-coverage entries for `VI.A.c` (`VI.69–77`, `[M316–M320]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![SectionCoverage {
        heading: "VI.A.c Legal Status: Atomic Personhood, Property & Contempt, and Master of the World",
        rust_module: "ethical::legal_status",
        citation: CIT_LEGAL_STATUS,
        core_concepts: &[
            "Legal Status (Rechtszustand)",
            "Atomic Person (Person)",
            "Stoicism and Skepticism Parallels",
            "Property and Contempt (Ausdruck der Verachtung)",
            "Master of the World (Herr der Welt)",
            "Colossal Excess (Ungeheure Ausschweifung)",
            "Truth of Unhappy Consciousness: Self-Estrangement",
        ],
    }]
}

/// The pure `I` of self-consciousness revealed behind abyssal ethical Destiny
/// (`VI.69–70`, `[M316]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureIOfSelfConsciousness {
    pub formally_recognized_being: FuerSich<&'static str>,
    pub dissolved_in_ethical_substance: bool,
}

/// An atomic **Legal Person** (*Person*, `VI.69–73`, `[M316–M318]`):
/// formally equal to every other solitary cipher in a spiritless commonality,
/// stripped of living ethical substance yet inscribed with contingent property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalPerson {
    pub identifier: &'static str,
    pub abstract_formal_equality: bool,
    pub contingent_possession: &'static str,
    pub inner_spiritual_wealth_or_poverty: &'static str,
    /// Calling an individual a `"person"` proves to be an expression of
    /// contempt (`VI.73`, `[M318]`).
    pub personhood_is_expression_of_contempt: bool,
}

impl LegalPerson {
    /// Creates an atomic Roman legal person holding contingent property (`VI.70–73`).
    pub const fn new(
        identifier: &'static str,
        contingent_possession: &'static str,
        inner_spiritual_wealth_or_poverty: &'static str,
    ) -> Self {
        Self {
            identifier,
            abstract_formal_equality: true,
            contingent_possession,
            inner_spiritual_wealth_or_poverty,
            personhood_is_expression_of_contempt: true,
        }
    }

    /// Demonstrates Hegel's parallel between Skepticism and Legal Right (`VI.73`):
    /// Skepticism assigns negative worth to contingent possessions (abstract
    /// annihilation), whereas Legal Right inscribes positive categorical
    /// `"mine"` (*Property*) — yet BOTH reduce to the exact same empty abstract
    /// universal indifferent to actual content!
    pub fn evaluate_property_formality(&self) -> PropertyFormalityDiagnosis {
        // Illustrates Skepticism's merely abstract negation contrasted with
        // legal right's equally empty positive universal "mine" (VI.73).
        AbstractNegation::annihilate(self.contingent_possession);

        PropertyFormalityDiagnosis {
            skeptical_negative_worth: "Dismisses contingent possessions as a sham — empty abstract universal",
            legal_positive_worth: "Inscribes categorical 'mine' (Property) — equally empty abstract universal",
            content_governed_by_happenstance_and_whim: true,
            calling_someone_a_person_is_contempt: self.personhood_is_expression_of_contempt,
        }
    }
}

/// Diagnosis showing why formal legal `"Property"` leaves the atomic person
/// insubstantial and contemptible (`VI.72–73`, `[M317–M318]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyFormalityDiagnosis {
    pub skeptical_negative_worth: &'static str,
    pub legal_positive_worth: &'static str,
    pub content_governed_by_happenstance_and_whim: bool,
    pub calling_someone_a_person_is_contempt: bool,
}

/// Structural world-historical parallels explicitly drawn by Hegel between
/// Chapter IV (inner self-consciousness) and Chapter VI.A.c (actual legal
/// world) (`VI.71–72, VI.77`, `[M316–M320]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterFourWorldParallels {
    /// **Stoicism -> Legal Status (`VI.71`)**: formal independence in pure
    /// thought (from Master–Slave) becomes an actual world of spiritless legal
    /// right (from ethical general will).
    pub stoicism_to_legal_status: &'static str,
    /// **Skepticism -> Pandemic Dissolution & Property (`VI.72–73`)**:
    /// nattering negativism becomes chaotic dissolution of ethical content left
    /// at loose ends under formal `"Property"`.
    pub skepticism_to_property_dissolution: &'static str,
    /// **Unhappy Consciousness -> Self-Estranged Spirit (`VI.77`)**: what was
    /// a one-sided subjective misery becomes the objective truth that the
    /// self's comprehensive worth is a reality estranged from it.
    pub unhappy_consciousness_to_self_estrangement: &'static str,
}

impl ChapterFourWorldParallels {
    /// Constructs the exact three-stage correspondence articulated in `VI.71–77`.
    pub const fn articulated() -> Self {
        Self {
            stoicism_to_legal_status: "Stoicism's abstract autonomy in pure thought becomes an actual world: Legal Status, spiritless atomic personhood",
            skepticism_to_property_dissolution: "Skepticism's meandering negativism becomes pandemic confusion where empty 'mine' leaves ethical content at loose ends",
            unhappy_consciousness_to_self_estrangement: "Unhappy Consciousness's inward misery attains objective truth: the self's comprehensive worth is a reality estranged from it",
        }
    }
}

/// The chaotic multitude of atomic persons confronting the Caesar (`VI.74–75`,
/// `[M318–M319]`): unfettered elemental forces running amok in an orgiastic
/// rampage of reciprocal destruction — a `"stadium of the powerless"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StadiumOfThePowerless {
    pub atomic_persons: Vec<LegalPerson>,
    pub unfettered_elemental_chaos: bool,
    pub purely_negative_atomic_relation: bool,
}

impl StadiumOfThePowerless {
    /// Constructs the powerless multitude of Roman legal atoms (`VI.74–76`).
    pub fn roman_multitude() -> Self {
        Self {
            atomic_persons: vec![
                LegalPerson::new("Roman Citizen Atom I", "Latifundium estate", "Inner emptiness"),
                LegalPerson::new("Roman Citizen Atom II", "Mercantile wealth", "Scurrying to no lasting effect"),
                LegalPerson::new("Roman Citizen Atom III", "Bare formal title", "Loss of ethical substance"),
            ],
            unfettered_elemental_chaos: true,
            purely_negative_atomic_relation: true,
        }
    }
}

/// Report of the **Master of the World's** ruinous governance over atomic
/// persons (`VI.75–76`, `[M318–M319]`): even in sustaining the external
/// continuity of their personhood, he destroys it!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevastationReport {
    pub knows_himself_as_a_god: bool,
    pub colossal_excess_unleashed: bool,
    pub sustains_continuity_only_by_destroying_personhood: bool,
    pub self_is_devastation_beside_itself: bool,
    pub summary: String,
}

/// **The Master / Lord of the World** (*Herr der Welt* — Roman Caesar,
/// `VI.74–76`, `[M318–M319]`):
///
/// The unrestrained power of contingent content congeals into a single
/// monolithic person confronting all the rest, alien and devoid of spirit:
/// - He is truly actual **only** amidst the generic multitude; separated from
///   them, even this solitary self is powerless and unreal (`VI.74`).
/// - He is a colossal self-consciousness knowing effectively that he is a
///   **god**, yet being a self in form only and unable to check the unfettered
///   elemental chaos, he unleashes **colossal excess** (*ungeheure
///   Ausschweifung*, `VI.75`).
/// - Because his subjects stand in purely negative atomic intransigency, he
///   is their external nexus — and **even in sustaining the continuity of
///   their personhood, he destroys it** (`VI.76`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasterOfTheWorld {
    pub title: &'static str,
    pub solitary_person_point: FuerSich<&'static str>,
    pub alien_substantive_content: FuerAnderes<&'static str>,
    pub knows_no_higher_spirit: bool,
    pub knows_himself_as_god: bool,
    pub subjects: StadiumOfThePowerless,
}

impl MasterOfTheWorld {
    /// Congeals the dispersed contingent power of the Roman multitude into the
    /// monolithic solitary Caesar (`VI.74–75`).
    pub fn congeal_from_multitude(subjects: StadiumOfThePowerless) -> Self {
        Self {
            title: "Master of the World (Herr der Welt — Roman Caesar)",
            solitary_person_point: FuerSich::new(
                "Solitary monolithic person confronting all other atomic persons and epitomizing all existence within himself",
            ),
            alien_substantive_content: FuerAnderes::new(
                "Unrestrained contingent content alien and inimical to the atomic persons whose external nexus he forms",
            ),
            knows_no_higher_spirit: true,
            knows_himself_as_god: true,
            subjects,
        }
    }

    /// Dependency paradox (`VI.74`, `[M318]`): the Master of the World is an
    /// actual person ONLY amidst the generic multitude; separated from them,
    /// the solitary self is without actual reality or power.
    pub fn has_actual_power_amidst_multitude(&self) -> bool {
        !self.subjects.atomic_persons.is_empty()
    }

    /// Separated from the multitude, even the Caesar is a powerless, unreal
    /// solitary self (`VI.74`).
    pub const fn has_actual_power_in_isolation() -> bool {
        false
    }

    /// Executes the Caesar's ruinous rampage across the stadium of the
    /// powerless (`VI.75–76`, `[M319]`): unable to bridle the unfettered chaos
    /// because he is a self in form only, his self-indulgence manifests
    /// **colossal excess**, destroying the very personhood whose continuity he
    /// sustains!
    pub fn unleash_colossal_excess(&self) -> DevastationReport {
        let count = self.subjects.atomic_persons.len();
        DevastationReport {
            knows_himself_as_a_god: self.knows_himself_as_god,
            colossal_excess_unleashed: true,
            sustains_continuity_only_by_destroying_personhood: true,
            self_is_devastation_beside_itself: true,
            summary: format!(
                "{} knows himself as a god over {count} powerless atomic persons; incapable of checking unfettered elemental chaos, he unleashes colossal excess (ungeheure Ausschweifung) and destroys the very personhood whose external continuity he sustains",
                self.title
            ),
        }
    }
}

/// Certainty of Legal Status (`VI.69–71`, `[M316–M317]`): every individual
/// counts equally in recognized, formally independent legal personhood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalStatusCertainty {
    pub all_count_equally_as_persons: bool,
    pub recognized_independence_claimed: bool,
    pub property_marked_as_mine: bool,
}

/// Truth revealed by Legal Status (`VI.73–77`, `[M318–M320]`): the allegedly
/// comprehensive worth of the legal self is a reality utterly estranged from
/// it, handing Spirit over to `VI.B Self-Estranged Spirit (Culture)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfEstrangementTruth {
    pub personhood_experienced_as_insubstantial_contempt: bool,
    pub comprehensive_worth_is_estranged_reality: bool,
    pub self_secured_at_cost_of_essence: bool,
}

/// Immanent contradiction of Legal Status (`VI.73–77`, `[M318–M320]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalStatusContradiction {
    pub summary: &'static str,
    pub caesar_paradox: &'static str,
    pub alienation_verdict: &'static str,
}

impl fmt::Display for LegalStatusContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}; {}; {}",
            self.summary, self.caesar_paradox, self.alienation_verdict
        )
    }
}

/// **VI.A.c. Legal Status World** (*Rechtszustand*, `VI.69–77`, `[M316–M320]`):
/// the final shape of `VI.A`, where atomic legal personhood and the colossal
/// excess of the Roman Master of the World prove that the self's actual
/// reality has been secured only as **self-estranged Spirit**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalStatusWorld {
    ethical_substance: Moment<EthicalSubstance>,
    abyssal_destiny: Moment<AbyssalDestiny>,
    irony_and_collapse: Moment<(EternalIronyOfTheCommunity, CollapseByWarAndFortune)>,
    pub pure_i: PureIOfSelfConsciousness,
    pub parallels: ChapterFourWorldParallels,
    pub master_of_the_world: MasterOfTheWorld,
    certainty: LegalStatusCertainty,
}

impl LegalStatusWorld {
    /// Emerges out of the collapsed Greek ethos (`VI.68–69`, `[M316]`):
    /// executes the speculative proposition identifying abyssal Destiny with
    /// the pure `I` of self-consciousness, and gathers the dispersed multitude
    /// of legal atoms under the Master of the World.
    pub(crate) fn from_collapsed_ethos(
        ethical_substance: Moment<EthicalSubstance>,
        abyssal_destiny: Moment<AbyssalDestiny>,
        irony_and_collapse: Moment<(EternalIronyOfTheCommunity, CollapseByWarAndFortune)>,
    ) -> Self {
        let speculative_destiny_is_i = SpeculativeProposition::new(
            abyssal_destiny,
            PureIOfSelfConsciousness {
                formally_recognized_being: FuerSich::new(
                    "The I of self-consciousness recognized as an obdurate solitary entity existing in and for itself",
                ),
                dissolved_in_ethical_substance: false,
            },
            "The abyssal destiny engulfing ethical substance is none other than the I of self-consciousness",
        );

        let (pure_i, abyssal_destiny) = speculative_destiny_is_i
            .recoil()
            .comprehend(|i, dest| (i, dest));

        let multitude = StadiumOfThePowerless::roman_multitude();
        let master_of_the_world = MasterOfTheWorld::congeal_from_multitude(multitude);

        Self {
            ethical_substance,
            abyssal_destiny,
            irony_and_collapse,
            pure_i,
            parallels: ChapterFourWorldParallels::articulated(),
            master_of_the_world,
            certainty: LegalStatusCertainty {
                all_count_equally_as_persons: true,
                recognized_independence_claimed: true,
                property_marked_as_mine: true,
            },
        }
    }

    /// Borrows the preserved abyssal Destiny moment from `VI.A.b`.
    pub const fn abyssal_destiny(&self) -> &Moment<AbyssalDestiny> {
        &self.abyssal_destiny
    }

    /// Borrows the preserved irony-and-collapse moment from `VI.A.b`.
    pub const fn irony_and_collapse(
        &self,
    ) -> &Moment<(EternalIronyOfTheCommunity, CollapseByWarAndFortune)> {
        &self.irony_and_collapse
    }
}

impl ShapeOfConsciousness for LegalStatusWorld {
    const NAME: &'static str = "VI.A.c Legal Status (Rechtszustand)";
    const CITATION: Citation = CIT_LEGAL_STATUS;

    type Certainty = LegalStatusCertainty;
    type Truth = SelfEstrangementTruth;
    type Contradiction = LegalStatusContradiction;
    type Next = LegalStatusOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(LegalStatusContradiction {
            summary: "Formal legal personhood ('mine' / Property) is an empty abstract universal indifferent to content, rendering 'person' an expression of contempt",
            caesar_paradox: "Contingent power congeals in the solitary Master of the World (Roman Caesar), whose colossal excess destroys the very personhood he sustains",
            alienation_verdict: "The comprehensive worth of the self turns out to be a reality estranged from it — the loss of the self's very essence (VI.77)",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // 1. Atomic personhood, Stoicism/Skepticism parallels, Property & Contempt (VI.69–73)
        let sample_diagnosis = self
            .master_of_the_world
            .subjects
            .atomic_persons
            .first()
            .map(LegalPerson::evaluate_property_formality);

        let contempt_confirmed = sample_diagnosis
            .as_ref()
            .is_some_and(|d| d.calling_someone_a_person_is_contempt);

        let _implicit_nonentity = AnSich::new(
            "Consciousness driven back into itself to ponder its status as a nonentity",
        );

        trace.record(
            CIT_ATOMIC_PERSON_AND_CONTEMPT,
            TransitionKind::Critique,
            "Legal Status: Atomic Personhood, Stoicism/Skepticism Parallels, and Contempt (VI.69–73)",
            "Each individual counts equally as a recognized formal 'person' holding categorical 'mine' (Property)",
            format!(
                "Actualizing Stoicism and Skepticism as a spiritless world leaves ethical content at loose ends under happenstance and whim (contempt confirmed: {contempt_confirmed})"
            ),
            "Calling an individual a 'person' proves to be an expression of contempt (Ausdruck der Verachtung); unrestrained contingent power congeals outside the multitude",
        );

        // 2. Master of the World (Roman Caesar), Colossal Excess, and Self-Estrangement (VI.74–77)
        let devastation = self.master_of_the_world.unleash_colossal_excess();

        trace.record(
            CIT_MASTER_OF_THE_WORLD,
            TransitionKind::Externalization,
            "Master of the World (Herr der Welt) and Transition to Self-Estranged Spirit (VI.74–77)",
            "The solitary Caesar gathers the powerless multitude into his all-pervasive god-like personhood",
            "Unable to check unfettered elemental chaos, his colossal excess destroys the very personhood whose continuity he sustains, exposing the real truth of Unhappy Consciousness",
            "The actual reality of the self is secured only as a reality estranged from it — Spirit passes into VI.B Self-Estranged Spirit (Culture)",
        );

        LegalStatusOutcome {
            ethical_substance: self.ethical_substance,
            atomic_personhood_alienated: devastation.sustains_continuity_only_by_destroying_personhood,
            lord_of_the_world_excess: devastation.summary,
        }
    }
}

impl Sublate<LegalStatusOutcome> for LegalStatusWorld {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> LegalStatusOutcome {
        self.experience(trace)
    }
}

//! **VI.A.a. The Ethical World: Human and Divine Law, Man and Woman**
//! (`VI.12–41`, `[M292–M304]`).
//!
//! Ethical perception (*sittliche Wahrnehmung*) articulates pristine ethical
//! substance into two coextensive, equally whole powers (`VI.12–16`,
//! `[M292–M294]`):
//!
//! - **Human Law** (*menschliches Gesetz*): the daylight Polis / Nation
//!   (*Volk*) and its Citizens (*Bürger*), individuated in **Governance**
//!   (*Regierung*), periodically preserved from ossification by **War**
//!   confronting individuals with their lord and master, **Death** (`VI.26–27`).
//! - **Divine Law** (*göttliches Gesetz*): the subterranean Family and its
//!   **Penates**, whose pure positive ethical duty is **Burial of the Dead** —
//!   rescuing the kinsman from unconscious nature and feral decay by wedding
//!   him to the bosom of the Earth, an *elementary individuum* (`VI.17–24`).
//!
//! Within the family, the three relationships (Husband–Wife, Parents–Children,
//! **Brother–Sister**) culminate in the sister's unmixed, desire-free
//! recognition of her brother, whose loss is irreparable (`VI.28–32`). Through
//! the sexual apportionment of the two laws and the uniting of the male and
//! female syllogisms in marriage, the ethical world forms a tranquil
//! equilibrium of Justice (*Dike*) — until the first decisive Deed (*Tat*)
//! arrives (`VI.33–41`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, EthicalSubstance, FuerSich, Moment,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate, Syllogism,
    TransitionKind,
};

use super::ethical_action::EthicalActionArena;
use super::spirit_intro::SubstanceActionPolarity;

/// Citation for Human Law (Polis) and Divine Law (Family & Burial) (`VI.12–24`, `[M292–M297]`).
pub const CIT_LAWS_AND_BURIAL: Citation = Citation::new(BookPart::Ch6Spirit, 12, 24, 292, 297);

/// Citation for Governance, War, Three Family Relationships, and Sexual Apportionment
/// (`VI.25–35`, `[M297–M301]`).
pub const CIT_WAR_AND_FAMILY_RELATIONS: Citation =
    Citation::new(BookPart::Ch6Spirit, 25, 35, 297, 301);

/// Citation for Fulfillment of Reason, Justice (*Dike*), and the United Syllogism
/// (`VI.36–41`, `[M302–M304]`).
pub const CIT_JUSTICE_AND_SYLLOGISM: Citation =
    Citation::new(BookPart::Ch6Spirit, 36, 41, 302, 304);

/// Returns paragraph-coverage entries for `VI.A.a` (`VI.12–41`, `[M292–M304]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.A.a The Ethical World: Human Law (Polis) and Divine Law (Family & Burial)",
            rust_module: "ethical::ethical_world",
            citation: CIT_LAWS_AND_BURIAL,
            core_concepts: &[
                "Ethical Perception",
                "Nation (Volk) and Citizens (Bürger)",
                "Human Law (Menschliches Gesetz)",
                "Divine Law (Göttliches Gesetz)",
                "Penates",
                "Burial of the Dead",
                "Elementary Individuum (Earth)",
            ],
        },
        SectionCoverage {
            heading: "VI.A.a Governance, War Preventing Ossification, Family Relationships, and Sexual Apportionment",
            rust_module: "ethical::ethical_world",
            citation: CIT_WAR_AND_FAMILY_RELATIONS,
            core_concepts: &[
                "Governance (Regierung)",
                "War and Lord Death (ihren Herrn, den Tod)",
                "Husband and Wife",
                "Parents and Children",
                "Brother and Sister (Unmixed Recognition)",
                "Irreparable Loss of a Brother",
                "Sexual Apportionment of Ethical Powers",
            ],
        },
        SectionCoverage {
            heading: "VI.A.a Retroactive Fulfillment of Reason, Justice (Dike), and the United Syllogism",
            rust_module: "ethical::ethical_world",
            citation: CIT_JUSTICE_AND_SYLLOGISM,
            core_concepts: &[
                "Reason Fulfilled in Ethical Substance",
                "Justice (Gerechtigkeit / Dike)",
                "Chthonic Fury (Erinnye)",
                "Two Syllogisms United in Marriage",
                "Tranquil Ethical Equilibrium",
            ],
        },
    ]
}

/// The two coextensive, mutually opposed powers into which ethical substance
/// divides (`VI.12–16`, `[M292–M294]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EthicalLaw {
    /// *Menschliches Gesetz*: daylight law of the Polis / Commonwealth,
    /// self-conscious universality, prevailing custom, and open governance.
    HumanLaw,
    /// *Göttliches Gesetz*: subterranean chthonic law of the Family / Penates,
    /// unconscious blood-kinship, and duty toward the singular individual in death.
    DivineLaw,
}

impl EthicalLaw {
    /// Returns the antagonistic ethical power bound by nature to `self` (`VI.15, VI.54`).
    pub const fn opposite(self) -> Self {
        match self {
            Self::HumanLaw => Self::DivineLaw,
            Self::DivineLaw => Self::HumanLaw,
        }
    }

    /// Returns Hegel's German designation for this ethical power.
    pub const fn german_name(self) -> &'static str {
        match self {
            Self::HumanLaw => "menschliches Gesetz",
            Self::DivineLaw => "göttliches Gesetz",
        }
    }

    /// Returns the sphere of actuality in which this law holds sway (`VI.14–16`).
    pub const fn sphere(self) -> &'static str {
        match self {
            Self::HumanLaw => "Upper world openly in the light of day (Polis / Nation)",
            Self::DivineLaw => "Nether realm of the Penates and blood-kinship (Family)",
        }
    }
}

impl fmt::Display for EthicalLaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HumanLaw => write!(f, "Human Law (menschliches Gesetz)"),
            Self::DivineLaw => write!(f, "Divine Law (göttliches Gesetz)"),
        }
    }
}

/// Candidate actions within the family tested by Hegel to isolate the family's
/// pure, positive ethical duty (`VI.17–24`, `[M294–M297]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyActivityCandidate {
    /// Mere sentiment or loving feeling — particular and non-universal (`VI.18`).
    NaturalSentimentOrLove,
    /// Acquiring and preserving wealth/power — turns on need/desire or serves
    /// the polis, which extricates the individual from the family (`VI.18`).
    AcquiringWealthAndPower,
    /// Extending a helping hand or doing a favor — affects only an incidental
    /// particular (`VI.19`).
    IncidentalFavor,
    /// Educative tasks — limited in scope and negatively prepares the youth to
    /// leave the family for civic life (`VI.19`).
    EducativeTasks,
    /// Rescuing a relative in an emergency — wholly contingent upon external
    /// circumstances (`VI.19`).
    ContingentRescueInNeed,
    /// **Burial of the deceased kinsman** — addresses the blood relative in his
    /// completed entirety, rescuing him from unconscious nature into conscious
    /// spiritual universality (`VI.20–24`).
    BurialOfDeceasedKinsman,
}

/// Result of testing a family activity against the criterion of pure positive
/// ethical universality (`VI.17–24`, `[M294–M297]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FamilyDutyVerdict {
    /// Fulfils the positive ethical duty of Divine Law toward the individual
    /// in sum and substance.
    PurePositiveDivineDuty(&'static str),
    /// Fails to constitute the family's distinctively universal positive duty.
    NotPureFamilyDuty { reason: &'static str },
}

impl FamilyActivityCandidate {
    /// Evaluates whether this family relation satisfies Hegel's strict
    /// criterion for the positive ethical duty of Divine Law (`VI.17–24`).
    pub const fn evaluate_as_divine_duty(self) -> FamilyDutyVerdict {
        match self {
            Self::NaturalSentimentOrLove => FamilyDutyVerdict::NotPureFamilyDuty {
                reason: "Ethical bonds are inherently universal, not natural sentiment or loving feeling (VI.18)",
            },
            Self::AcquiringWealthAndPower => FamilyDutyVerdict::NotPureFamilyDuty {
                reason: "Serves desire/need or acts merely as intermediary to civic community, which extricates the individual from the family (VI.18)",
            },
            Self::IncidentalFavor => FamilyDutyVerdict::NotPureFamilyDuty {
                reason: "Affects the individual only in some particular respect, not in his entirety (VI.19)",
            },
            Self::EducativeTasks => FamilyDutyVerdict::NotPureFamilyDuty {
                reason: "Limited in scope and purposely negative toward the family by drawing youth toward the polis (VI.19)",
            },
            Self::ContingentRescueInNeed => FamilyDutyVerdict::NotPureFamilyDuty {
                reason: "Entirely contingent upon commonplace occasions that might or might not occur (VI.19)",
            },
            Self::BurialOfDeceasedKinsman => FamilyDutyVerdict::PurePositiveDivineDuty(
                "Addresses the blood relative in sum and substance once life's episodes form one complete tapestry, converting passive natural decay into conscious spiritual action (VI.20–24)",
            ),
        }
    }
}

/// A living family member considered prior to or outside citizenship (`VI.20`, `[M295]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyMember {
    pub name: &'static str,
    pub is_citizen: bool,
}

impl FamilyMember {
    /// Outside active citizenship in the Polis, the individual belonging merely
    /// to the family is `"an ineffectual, marrowless shade"` (*markloser
    /// Schatten*, `VI.20`, `[M295]`).
    pub const fn is_marrowless_shade(&self) -> bool {
        !self.is_citizen
    }
}

/// Passive, unconscious natural forces that threaten an unburied corpse
/// (`VI.23`, `[M296–M297]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnconsciousNaturalThreat {
    /// Primitive, unreasoning living creatures (worms, dogs, birds) driven by
    /// bestial cravings (`VI.23, VI.63`).
    FeralCreaturesAndLowerLife,
    /// Abstract negative material elements decomposing passive matter (`VI.23`).
    AbstractMaterialElements,
}

/// A deceased blood kinsman whose episodic life has passed into sheer passive
/// being (`AnSich`), awaiting conscious rescue through burial (`VI.20–23`,
/// `[M295–M297]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeceasedKinsman {
    pub name: &'static str,
    pub passive_sheer_being: AnSich<&'static str>,
    pub exposed_threats: [UnconsciousNaturalThreat; 2],
}

impl DeceasedKinsman {
    /// Constructs a newly deceased kinsman exposed to unconscious natural decay.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            passive_sheer_being: AnSich::new(
                "Sheer being of having been — vacant, solitary presence at the mercy of nature",
            ),
            exposed_threats: [
                UnconsciousNaturalThreat::FeralCreaturesAndLowerLife,
                UnconsciousNaturalThreat::AbstractMaterialElements,
            ],
        }
    }
}

/// A kinsman whose remains have been rescued from unconscious nature and
/// elevated to conscious spiritual universality through burial (`VI.23–24`,
/// `[M296–M297]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuriedKinsman {
    pub name: &'static str,
    pub performed_by: &'static str,
    /// Wedded to the bosom of the Earth — an `"elementary imperishable
    /// individual"` (*elementarische unvergängliche Individualität* / Latin
    /// *individuum*, `VI.23–24`, `[M297]`).
    pub wedded_to_earth_individuum: AnUndFuerSich<String>,
    pub rescued_from_nature: bool,
}

/// **Burial** (*Begräbnis*, `VI.21–24`, `[M295–M297]`): the supreme positive
/// fulfillment of Divine Law.
///
/// Consumes [`DeceasedKinsman`] by move so that blood kin interrupt nature's
/// abstractive decay, take the act of destruction upon themselves as conscious
/// spirit, and wed their dead relative to the imperishable Earth.
pub struct BurialRite;

impl BurialRite {
    /// Performs the last ethical duty toward the dead (`VI.21–24`, `[M295–M297]`).
    pub fn inter(deceased: DeceasedKinsman, performed_by: &'static str) -> BuriedKinsman {
        let rescued = deceased
            .passive_sheer_being
            .externalize(|_| {
                format!(
                    "{performed_by} interrupts unconscious decay and takes destruction of {}'s remains upon conscious spirit",
                    deceased.name
                )
            })
            .sublate_into_actuality(|act| {
                format!(
                    "{act}; wedded to the bosom of the Earth (elementary imperishable individuum)"
                )
            });

        BuriedKinsman {
            name: deceased.name,
            performed_by,
            wedded_to_earth_individuum: rescued,
            rescued_from_nature: true,
        }
    }
}

/// A private civic association or estate within the Polis organizing property,
/// personal rights, gain, and enjoyment (`VI.26–27`, `[M298]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivicAssociation {
    pub name: &'static str,
    pub private_property_rights: bool,
    /// Risk of taking root in isolated separateness, threatening to break up
    /// the ethical whole and disperse its spirit (`VI.27`).
    pub ossified_in_separateness: bool,
}

/// Outcome of **Governance** waging **War** (*Krieg*) to shatter the
/// ossification of private civic spheres (`VI.27`, `[M298]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarReintegrationOutcome {
    pub shocked_associations: usize,
    pub orderly_arrangements_disrupted: bool,
    /// Individuals striving for inviolable personal security are given a real
    /// taste of their `"lord and master, death"` (*ihren Herrn, den Tod*, `VI.27`).
    pub lord_and_master_death_tasted: bool,
    pub prevented_natural_degeneration: bool,
    /// Validates the commonwealth's negative power in the essence of divine law
    /// and the nether realm (`VI.27`).
    pub validated_in_nether_realm: bool,
}

/// The articulated Polis (`VI.13–14`, `[M293]`): ethical substance as a
/// **Nation** (*Volk*, `AnSich`) sustaining its **Citizens** (*Bürger*,
/// `FuerSich`) in openly acknowledged law and prevailing custom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolisCommunity {
    pub nation_substance: AnSich<&'static str>,
    pub citizens_self_consciousness: FuerSich<&'static str>,
    pub governance: Governance,
}

impl PolisCommunity {
    /// Constructs the daylight Polis of Human Law (`VI.13–14, VI.26`).
    pub fn new(polis_name: &'static str) -> Self {
        Self {
            nation_substance: AnSich::new(
                "Nation (Volk): actual ethical substance sustaining its citizens within it",
            ),
            citizens_self_consciousness: FuerSich::new(
                "Citizens (Bürger): spirit present to itself in the reflected image of its constituent individuals",
            ),
            governance: Governance::new(polis_name),
        }
    }
}

/// **Governance** (*Regierung*, `VI.14, VI.26–27`, `[M293, M297–M298]`): the
/// simplex self of the entire ethical substance holding sway openly in the
/// light of day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Governance {
    pub polis_name: &'static str,
    pub daylight_law_and_custom: &'static str,
    pub civic_associations: Vec<CivicAssociation>,
}

impl Governance {
    /// Creates a Polis governance permitting articulated civic spheres (`VI.26`).
    pub fn new(polis_name: &'static str) -> Self {
        Self {
            polis_name,
            daylight_law_and_custom: "Commonly acknowledged law and prevailing custom openly in the light of day",
            civic_associations: vec![
                CivicAssociation {
                    name: "Property and personal legal rights sphere",
                    private_property_rights: true,
                    ossified_in_separateness: true,
                },
                CivicAssociation {
                    name: "Private estates pursuing gain and enjoyment",
                    private_property_rights: true,
                    ossified_in_separateness: true,
                },
            ],
        }
    }

    /// Periodically shocks self-segregating associations by resorting to **War**
    /// (`VI.27`, `[M298]`), violating their isolated right to independence and
    /// giving security-seeking individuals a real taste of their lord and
    /// master, **Death**, so ethical life does not degenerate into a merely
    /// natural condition.
    pub fn wage_war_against_ossification(
        &mut self,
        trace: &mut PhenomenologicalTrace,
    ) -> WarReintegrationOutcome {
        let mut shocked = 0usize;
        for assoc in &mut self.civic_associations {
            if assoc.ossified_in_separateness {
                assoc.ossified_in_separateness = false;
                shocked += 1;
            }
        }

        trace.record(
            CIT_WAR_AND_FAMILY_RELATIONS,
            TransitionKind::Inversion,
            "Governance Waging War to Prevent Ossification (VI.26–27)",
            "Private associations and estates claim inviolable self-orientedness, property, and personal security",
            "Taking root in separateness would break up the ethical whole and degenerate Spirit into a merely natural condition",
            "War disrupts private arrangements and gives individuals a real taste of their lord and master, death — validating public power in the negative essence of the nether realm",
        );

        WarReintegrationOutcome {
            shocked_associations: shocked,
            orderly_arrangements_disrupted: shocked > 0,
            lord_and_master_death_tasted: shocked > 0,
            prevented_natural_degeneration: true,
            validated_in_nether_realm: true,
        }
    }
}

/// The three relationships composing the animating dynamic of the Family under
/// Divine Law (`VI.28–32`, `[M298–M300]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyRelationship {
    /// Direct mutual recognition, yet natural and representational (*Vorstellung*):
    /// realized outside itself in offspring, mixed with sentiment and desire,
    /// and asymmetric between husband (citizen free to indulge or forgo desire)
    /// and wife (generic universality, `VI.28–29, VI.31`).
    HusbandAndWife,
    /// Emotionally affected generational asymmetry: parents see their reality
    /// pass uncompensated into independent others; children attain `FuerSich`
    /// only by separating from and spending their source (`VI.29–30`).
    ParentsAndChildren,
    /// **Unmixed ethical recognition** (*unvermischtes Verhältnis*, `VI.30, VI.32`):
    /// same blood in stability and repose, free of concupiscence, autonomous
    /// equals recognizing each other as *this* individual self. For the sister,
    /// the loss of a brother is **irreparable** and her duty toward him is of
    /// the highest order!
    BrotherAndSister,
}

/// Philosophical diagnosis of ethical recognition within a family relationship
/// (`VI.28–32`, `[M298–M300]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyRecognitionDiagnosis {
    pub pure_unmixed_recognition: bool,
    pub free_of_desire_and_concupiscence: bool,
    pub realized_outside_self_in_generations: bool,
    pub loss_is_irreparable: bool,
    pub highest_duty_for_sister: bool,
    pub summary: &'static str,
}

impl FamilyRelationship {
    /// Evaluates the purity of ethical recognition in this family bond (`VI.28–32`).
    pub const fn diagnose_recognition(self) -> FamilyRecognitionDiagnosis {
        match self {
            Self::HusbandAndWife => FamilyRecognitionDiagnosis {
                pure_unmixed_recognition: false,
                free_of_desire_and_concupiscence: false,
                realized_outside_self_in_generations: true,
                loss_is_irreparable: false,
                highest_duty_for_sister: false,
                summary: "Natural representational depiction of spirit realized in offspring; mixed with sentiment, desire, and generic interchangeability for the wife (VI.28–29, VI.31)",
            },
            Self::ParentsAndChildren => FamilyRecognitionDiagnosis {
                pure_unmixed_recognition: false,
                free_of_desire_and_concupiscence: true,
                realized_outside_self_in_generations: true,
                loss_is_irreparable: false,
                highest_duty_for_sister: false,
                summary: "Emotionally marked generational asymmetry: parents pass uncompensated into children who attain self-consciousness by spending their source (VI.29–30)",
            },
            Self::BrotherAndSister => FamilyRecognitionDiagnosis {
                pure_unmixed_recognition: true,
                free_of_desire_and_concupiscence: true,
                realized_outside_self_in_generations: false,
                loss_is_irreparable: true,
                highest_duty_for_sister: true,
                summary: "Balanced consanguinity sans concupiscence: pure mutual recognition of autonomous individual selves; for the sister, loss of a brother is irreparable and her duty highest (VI.30, VI.32)",
            },
        }
    }
}

/// Natural sexual difference raised to ethical significance as the apportionment
/// of the two laws (`VI.33–35`, `[M300–M301]`), superseding Chapter V's vague
/// *"original determinative nature"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SexualLawApportionment {
    /// The brother crosses the threshold from family (Divine Law) into public
    /// civic reality (Human Law, `VI.33–34`).
    pub masculine_law: EthicalLaw,
    /// The sister becomes (or wife remains) head of household and warder of
    /// Divine Law (`VI.34`).
    pub feminine_law: EthicalLaw,
    /// Replaces Ch. V.C.a's indeterminate array of aptitudes with binary sexual
    /// ethical differentiation (`VI.34`).
    pub supersedes_original_determinative_nature: bool,
    /// Human law emerges from divine (conscious from unconscious) and returns to
    /// it; nether world gains daylight reality through conscious action (`VI.35`).
    pub reciprocal_interdependence: bool,
}

impl SexualLawApportionment {
    /// Constructs the ethical apportionment of Man (Human Law) and Woman
    /// (Divine Law) (`VI.33–35`).
    pub const fn ethical_apportionment() -> Self {
        Self {
            masculine_law: EthicalLaw::HumanLaw,
            feminine_law: EthicalLaw::DivineLaw,
            supersedes_original_determinative_nature: true,
            reciprocal_interdependence: true,
        }
    }
}

/// Retroactive fulfillment of all preceding Chapter V shapes of Reason inside
/// actual ethical substance (`VI.36–37`, `[M302]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasonFulfilledInEthos {
    pub observational_reason: &'static str,
    pub pleasure_and_necessity: &'static str,
    pub law_of_the_heart: &'static str,
    pub virtue_and_public_service: &'static str,
    pub abiding_concern_and_law_testing: &'static str,
}

impl ReasonFulfilledInEthos {
    /// Recollects how every shape of Chapter V reaches its concrete truth in
    /// the ethical world (`VI.37`, `[M302]`).
    pub const fn actualized() -> Self {
        Self {
            observational_reason: "Ethos already found present is simultaneously the act and achievement of the one finding it",
            pleasure_and_necessity: "Individual enjoys pleasure in the family and meets necessity as citizen of his nation",
            law_of_the_heart: "Law of the heart is realized as the law of all hearts — the order common to everyone",
            virtue_and_public_service: "Virtue enjoys the fruits of its sacrifice and finds gratification in public service",
            abiding_concern_and_law_testing: "Authentic ethical powers provide a substantive standard for testing not laws, but what is done",
        }
    }
}

/// **Justice** (*Gerechtigkeit* / *Dike*, `VI.38–39`, `[M302–M303]`) maintaining
/// the living equilibrium of the ethical whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalJustice {
    /// Human right bringing imbalanced self-oriented classes and individuals
    /// back into the common weal (`VI.38`).
    pub human_justice: &'static str,
    /// Chthonic force / Fury (*Erinnye*) of the wronged individual whose blood
    /// lives on in the patriarchal house, righting nature's sheer happening
    /// through deliberate burial (`VI.39`).
    pub chthonic_fury_justice: &'static str,
}

impl EthicalJustice {
    /// Constructs the dual yet unified Justice of the tranquil ethical world (`VI.38–39`).
    pub const fn living_equilibrium() -> Self {
        Self {
            human_justice: "Just governance restoring imbalanced classes and individuals to the common weal",
            chthonic_fury_justice: "Chthonic Fury (Erinnye) and blood kin turning nature's mere happening (death) into deliberate ethical achievement",
        }
    }
}

/// The two opposite syllogisms of Man and Woman united into one single
/// syllogism through the conjoining of husband and wife (`VI.40–41`,
/// `[M303–M304]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitedEthicalSyllogism {
    /// **Male syllogism (Descent)**: from daylight Human Law via male
    /// individuality down into nonactual mortal danger and death (`VI.40–41`).
    pub male_descent: Syllogism<EthicalLaw, &'static str, &'static str>,
    /// **Female syllogism (Ascent)**: from unconscious subterranean Divine Law
    /// via female individuality up into conscious daylight actuality (`VI.41`).
    pub female_ascent: Syllogism<EthicalLaw, &'static str, &'static str>,
    /// Conjoining of husband and wife uniting both dynamics into one tranquil
    /// ethical whole (`VI.41`).
    pub unified_equilibrium: AnUndFuerSich<String>,
}

impl UnitedEthicalSyllogism {
    /// Builds and unifies the two ethical syllogisms (`VI.40–41`, `[M303–M304]`).
    pub fn unify_in_marriage() -> Self {
        let male_descent = Syllogism::new(
            EthicalLaw::HumanLaw,
            "Male individuality (citizen / husband)",
            "Descent into mortal danger and proving himself by going to his death",
        );
        let female_ascent = Syllogism::new(
            EthicalLaw::DivineLaw,
            "Female individuality (warder of Penates / wife)",
            "Ascent from the unknown nether realm into conscious daylight presence",
        );

        let male_summary = male_descent
            .clone()
            .mediate(|u, p, s| format!("{u} --[{p}]--> {s}"));
        let female_summary = female_ascent
            .clone()
            .mediate(|u, p, s| format!("{u} --[{p}]--> {s}"));

        let unified_equilibrium = AnUndFuerSich::new(format!(
            "Conjoining of husband and wife unites ({male_summary}) and ({female_summary}) into unblemished equilibrium"
        ));

        Self {
            male_descent,
            female_ascent,
            unified_equilibrium,
        }
    }
}

/// Certainty of the tranquil Ethical World (`VI.40–41`, `[M303–M304]`): an
/// unblemished world untainted by internal dissension where Human and Divine
/// Law harmoniously validate each other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalWorldCertainty {
    pub unblemished_equilibrium: bool,
    pub human_and_divine_mutually_confirming: bool,
    pub deed_has_been_performed: bool,
}

/// Truth exposed when action enters the tranquil ethical world (`VI.42`,
/// `[M304–M305]`): individual self-consciousness was only a shadow prior to
/// acting; the first decisive Deed turns harmonious complementarity into
/// escalating tragic antagonism.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShatteredEquilibriumTruth {
    pub prior_individual_was_bare_shadow: bool,
    pub deed_triggers_tragic_collision: bool,
}

/// Immanent contradiction of the tranquil Ethical World (`VI.41–42`,
/// `[M304–M305]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalWorldContradiction {
    pub description: &'static str,
    pub missing_moment: &'static str,
}

impl fmt::Display for EthicalWorldContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (missing: {})", self.description, self.missing_moment)
    }
}

/// **VI.A.a. The Ethical World** (`VI.12–41`, `[M292–M304]`):
/// holds the articulated Polis (`HumanLaw`), Family (`DivineLaw`), Burial duty,
/// War against ossification, Brother–Sister recognition, Justice (*Dike*), and
/// the united syllogism of Man and Woman in tranquil equilibrium — poised for
/// the Deed (*Tat*) that shatters it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalWorld {
    ethical_substance: Moment<EthicalSubstance>,
    polarity: SubstanceActionPolarity,
    pub polis: PolisCommunity,
    pub burial_paradigm: BuriedKinsman,
    pub brother_sister_recognition: FamilyRecognitionDiagnosis,
    pub sexual_apportionment: SexualLawApportionment,
    pub fulfilled_reason: ReasonFulfilledInEthos,
    pub justice: EthicalJustice,
    pub united_syllogism: UnitedEthicalSyllogism,
    certainty: EthicalWorldCertainty,
}

impl EthicalWorld {
    /// Constructs the articulated Ethical World from pristine Spirit's
    /// self-sundering (`VI.12–41`).
    pub(crate) fn from_pristine_spirit(
        ethical_substance: Moment<EthicalSubstance>,
        polarity: SubstanceActionPolarity,
    ) -> Self {
        let polis = PolisCommunity::new("Thebes / Greek Polis");
        let deceased = DeceasedKinsman::new("Blood Kinsman");
        let burial_paradigm = BurialRite::inter(deceased, "Blood Kin (Family)");
        let brother_sister_recognition = FamilyRelationship::BrotherAndSister.diagnose_recognition();
        let sexual_apportionment = SexualLawApportionment::ethical_apportionment();
        let fulfilled_reason = ReasonFulfilledInEthos::actualized();
        let justice = EthicalJustice::living_equilibrium();
        let united_syllogism = UnitedEthicalSyllogism::unify_in_marriage();

        Self {
            ethical_substance,
            polarity,
            polis,
            burial_paradigm,
            brother_sister_recognition,
            sexual_apportionment,
            fulfilled_reason,
            justice,
            united_syllogism,
            certainty: EthicalWorldCertainty {
                unblemished_equilibrium: true,
                human_and_divine_mutually_confirming: true,
                deed_has_been_performed: false,
            },
        }
    }

    /// Borrows the preserved substance-action polarity from `VI.3–4`.
    pub const fn polarity(&self) -> &SubstanceActionPolarity {
        &self.polarity
    }
}

impl ShapeOfConsciousness for EthicalWorld {
    const NAME: &'static str = "VI.A.a The Ethical World: Human and Divine Law, Man and Woman";
    const CITATION: Citation = CIT_JUSTICE_AND_SYLLOGISM;

    type Certainty = EthicalWorldCertainty;
    type Truth = ShatteredEquilibriumTruth;
    type Contradiction = EthicalWorldContradiction;
    type Next = EthicalActionArena;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        // Prior to action, the individual counts only as a bare shadow of
        // universal will or bloodline; yet the effectual self consists in its
        // act (VI.42).
        Comparison::Contradiction(EthicalWorldContradiction {
            description: "The tranquil equilibrium of Human and Divine Law holds only because no decisive individual Deed (Tat) has yet been taken",
            missing_moment: "Actual singular self-consciousness acting decisively upon its natural allegiance to one law",
        })
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // Record VI.12–24: Human Law vs Divine Law & Burial
        trace.record(
            CIT_LAWS_AND_BURIAL,
            TransitionKind::DeterminateNegation,
            "Ethical Perception: Human Law (Polis) vs Divine Law (Family & Burial)",
            "Ethical substance stands immediately articulated into daylight civic law and subterranean family piety",
            "Natural family sentiment, wealth, education, and contingent aid fail universality; only death completes the kinsman's individual totality while exposing his remains to unconscious nature",
            format!(
                "Burial fulfills Divine Law positively: {} — rescuing the deceased from feral creatures and elements into the imperishable Earth (elementary individuum)",
                self.burial_paradigm.wedded_to_earth_individuum.actual()
            ),
        );

        // Execute and record VI.25–27: Governance waging War against ossification
        let _war_outcome = self.polis.governance.wage_war_against_ossification(trace);

        // Record VI.28–41: Family relationships, Brother–Sister, Justice, United Syllogism
        trace.record(
            CIT_JUSTICE_AND_SYLLOGISM,
            TransitionKind::Reconciliation,
            "Brother–Sister Recognition, Sexual Apportionment, Justice (Dike), and United Syllogism",
            "Tranquil ethical equilibrium: Brother–Sister yields pure desire-free recognition; Justice and Marriage unite male descent and female ascent",
            "Because no decisive Deed (Tat) has yet occurred, the singular individual remains a bare shadow and the natural split between the two laws remains latent and untested",
            "Equilibrium passes into VI.A.b Ethical Action: the Deed shatters harmony into tragic collision, Guilt, and Fate",
        );

        EthicalActionArena::from_ethical_world(
            self.ethical_substance,
            Moment::preserve("EthicalWorldEquilibrium", self.united_syllogism),
        )
    }
}

impl Sublate<EthicalActionArena> for EthicalWorld {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> EthicalActionArena {
        self.experience(trace)
    }
}

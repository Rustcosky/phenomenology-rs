//! **VI.A.b. Ethical Action: Knowledge Human and Divine, Guilt and Destiny**
//! (`VI.42–68`, `[M304–M316]`).
//!
//! No action had yet been taken in the tranquil equilibrium of `VI.A.a`. The
//! decisive **Deed** (*Tat*) shatters that harmony (`VI.42`, `[M304–M305]`):
//!
//! - Ethical **Character** (*Charakter*) commits single-mindedly to ONE law
//!   alone (Creon to Human Law, Antigone to Divine Law), quaffing oblivion from
//!   the Stygian chalice and viewing the opposing law as lawless brutality or
//!   stubborn outrage (`VI.43–49`).
//! - Because the ethos is dualized while character is undivided, **every act
//!   incurs Guilt (*Schuld*) and Transgression (*Verbrechen*)**: guiltlessness
//!   belongs only to the inaction of a stone (`VI.50–54`).
//! - **Unwitting crime (Oedipus)** (`VI.55`): hidden reality ambushes the doer
//!   once the deed ventures into sunlight.
//! - **Conscious crime (Antigone)** (`VI.56–57`): knowingly defying Creon's
//!   edict, Antigone proves both laws equally actual and confesses:
//!   *"Because of what we suffer, we acknowledge that we have erred."*
//! - **Destiny / Fate (*Schicksal*)** (`VI.58`): only the equal downfall of
//!   both powers achieves unqualified right.
//! - **Eteocles & Polyneices** (`VI.59–63`): denying burial undermines the
//!   netherworldly root of the civic oath and turns supreme right into
//!   egregious wrong as other communities avenge their defiled altars.
//! - **The Eternal Irony of the Community & War's Roll of the Dice**
//!   (`VI.64–68`): suppressed femininity subverts public aims toward valiant
//!   youth; war hands the ethos over to natural strength and fortune, bursting
//!   Greek solidarity apart into myriad atomic points (`[M316]`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, EthicalSubstance,
    FuerSich, Moment, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate,
    TransitionKind,
};

use super::ethical_world::{BurialRite, BuriedKinsman, DeceasedKinsman, EthicalLaw, UnitedEthicalSyllogism};
use super::legal_status::LegalStatusWorld;

/// Exact Fuss & Dobbins rendering of Sophocles, *Antigone* l. 926 (`VI.56`, `[M310]`).
pub const SOPHOCLES_ANTIGONE_CONFESSION: &str =
    "Because of what we suffer, we acknowledge that we have erred.";

/// Citation for Deed, Character, Guilt, Oedipus, Antigone, and Fate (`VI.42–58`, `[M304–M311]`).
pub const CIT_GUILT_OEDIPUS_ANTIGONE_FATE: Citation =
    Citation::new(BookPart::Ch6Spirit, 42, 58, 304, 311);

/// Citation for the Two Brothers, Eternal Irony of the Community, War, and Collapse
/// (`VI.59–68`, `[M311–M316]`).
pub const CIT_BROTHERS_IRONY_COLLAPSE: Citation =
    Citation::new(BookPart::Ch6Spirit, 59, 68, 311, 316);

/// Returns paragraph-coverage entries for `VI.A.b` (`VI.42–68`, `[M304–M316]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.A.b Ethical Action: Character, Guilt, Oedipus, Antigone, and Destiny (Fate)",
            rust_module: "ethical::ethical_action",
            citation: CIT_GUILT_OEDIPUS_ANTIGONE_FATE,
            core_concepts: &[
                "The Deed (Tat)",
                "Ethical Character and Pathos",
                "Guilt (Schuld) and Inaction of a Stone",
                "Oedipus (Unwitting Crime)",
                "Antigone (Conscious Crime and Confession)",
                "Destiny / Fate (Schicksal)",
            ],
        },
        SectionCoverage {
            heading: "VI.A.b The Two Brothers, Eternal Irony of the Community, War, and Collapse into Atomic Points",
            rust_module: "ethical::ethical_action",
            citation: CIT_BROTHERS_IRONY_COLLAPSE,
            core_concepts: &[
                "Eteocles and Polyneices",
                "Vengeance of Other Communities",
                "Eternal Irony of the Community (die ewige Ironie des Gemeinwesens)",
                "Valiant Youth and Roll of the Dice",
                "Collapse of Immediate Ethos into Myriad Points",
            ],
        },
    ]
}

/// Hegel's critique of defective depictions of moral conflict contrasted with
/// genuine tragic collision (`VI.43`, `[M305]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionTypology {
    /// "Sorry spectacle": passion colliding with duty — spurious because
    /// passionate devotion to duty is itself duty, while stepping outside
    /// substantial duty turns duty into empty formalism (`VI.43`).
    PassionVsDuty,
    /// "Comical spectacle": formal duty colliding with formal duty — reveals
    /// the contradiction of two self-canceling abstract absolutes (`VI.43`).
    DutyVsDuty,
    /// **Authentic tragic collision**: single-minded ethical characters aligned
    /// with the two equally essential substantive powers (`VI.44–45`).
    SubstantivePowersInAction,
}

impl CollisionTypology {
    /// Returns Hegel's verdict on whether this represents authentic tragic
    /// ethical collision (`VI.43–45`).
    pub const fn is_authentic_tragedy(self) -> bool {
        matches!(self, Self::SubstantivePowersInAction)
    }

    /// Explains Hegel's critique (`VI.43`).
    pub const fn hegelian_verdict(self) -> &'static str {
        match self {
            Self::PassionVsDuty => {
                "Sorry spectacle: passion in duty is itself dutiful, and abstract withdrawal reduces duty to empty formalism"
            }
            Self::DutyVsDuty => {
                "Comical spectacle: opposing formal absolutes render each other null and void on the spot"
            }
            Self::SubstantivePowersInAction => {
                "Authentic tragedy: undivided ethical character commits wholly to one substantive law while violating the equally essential opposing law"
            }
        }
    }
}

/// An ethical **Character** (*Charakter*, `VI.44–49`, `[M305–M307]`):
/// decisively committed to ONE ethical law alone, having quaffed oblivion from
/// the Stygian chalice of absolute substance (`VI.48`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalCharacter {
    pub name: &'static str,
    pub allegiance: EthicalLaw,
    pub pathos: &'static str,
    pub quaffed_stygian_oblivion: bool,
}

impl EthicalCharacter {
    /// Constructs Creon as the paradigmatic character of Human Law (`VI.45, VI.61`).
    pub const fn creon() -> Self {
        Self {
            name: "Creon",
            allegiance: EthicalLaw::HumanLaw,
            pathos: "Unconditional defense of the daylight Polis and unitary governance",
            quaffed_stygian_oblivion: true,
        }
    }

    /// Constructs Antigone as the paradigmatic character of Divine Law (`VI.45, VI.56`).
    pub const fn antigone() -> Self {
        Self {
            name: "Antigone",
            allegiance: EthicalLaw::DivineLaw,
            pathos: "Irreparable sisterly devotion to the unwritten divine law of blood-kinship",
            quaffed_stygian_oblivion: true,
        }
    }

    /// Constructs Oedipus as the ethical character acting amidst hidden reality (`VI.55`).
    pub const fn oedipus() -> Self {
        Self {
            name: "Oedipus",
            allegiance: EthicalLaw::HumanLaw,
            pathos: "Decisive daylight action oblivious to the hidden blood-ties ambushing him",
            quaffed_stygian_oblivion: true,
        }
    }

    /// How the opposing ethical power appears to this single-minded character
    /// prior to tragic reversal (`VI.45`, `[M306]`).
    pub const fn view_of_opposing_law(&self) -> &'static str {
        match self.allegiance {
            EthicalLaw::DivineLaw => {
                "Sheer arbitrarily imposed human brutality (menschliche zufällige Gewalttätigkeit)"
            }
            EthicalLaw::HumanLaw => {
                "Stubbornness and intractability of self-impacted existence-for-self — something outrageous"
            }
        }
    }
}

/// Whether ethical consciousness has taken action or remained inert (`VI.50–51`,
/// `[M307–M308]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EthicalStance {
    /// Complete inaction — the only way to avoid incurring guilt (`VI.51`).
    InactionLikeAStone,
    /// Decisive ethical action fulfilling one law while violating the other (`VI.50–52`).
    DecisiveAction {
        character: EthicalCharacter,
        deed_description: &'static str,
    },
}

impl EthicalStance {
    /// `"Guiltlessness is thus but inaction, a state of being not so much like
    /// that of a child as that of a stone."` (`VI.51`, `[M308]`).
    pub const fn is_guiltless(&self) -> bool {
        matches!(self, Self::InactionLikeAStone)
    }
}

/// Cognitive modality of tragic transgression (`VI.55–56`, `[M309–M310]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrimeMode {
    /// **Oedipus (`VI.55`)**: opposing ethical right lies hidden in darkness
    /// and ambushes the doer only once the deed enters the sunlight.
    UnwittingAmbush,
    /// **Antigone (`VI.56`)**: ethical consciousness knows the opposing law in
    /// advance, deems it coercive, and knowingly commits the crime — making
    /// its ethical consciousness more complete and its guilt clearer.
    ConsciousDefiance,
}

/// **Guilt** (*Schuld*, `VI.50–56`, `[M307–M310]`): not an accidental or
/// exculpable mishap, but the intrinsic divisiveness of ethical action itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TragicGuilt {
    pub actor: &'static str,
    pub fulfilled_law: EthicalLaw,
    pub violated_law: EthicalLaw,
    pub mode: CrimeMode,
    pub aroused_hostile_vengeance: bool,
    pub exculpation_possible: bool,
    pub revealed_truth: String,
}

/// **Oedipus's Unwitting Crime** (`VI.55`, `[M309]`): strikes down the man
/// giving insult and weds a queen, unaware that actual reality conceals his
/// father and mother until the deed ventures into sunlight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OedipusDeed {
    pub character: EthicalCharacter,
    pub known_action: FuerSich<&'static str>,
    pub hidden_reality: AnSich<&'static str>,
}

impl OedipusDeed {
    /// Constructs Oedipus's deed prior to the revelation of hidden reality (`VI.55`).
    pub fn new() -> Self {
        Self {
            character: EthicalCharacter::oedipus(),
            known_action: FuerSich::new(
                "Strikes down the stranger giving insult at the crossroads and takes to wife the widowed queen",
            ),
            hidden_reality: AnSich::new(
                "The slain man is his own father (Laius) and the queen is his own mother (Jocasta)",
            ),
        }
    }

    /// Ventures into the sunlight (`VI.55`, `[M309]`): consumes the deed by
    /// move as the hidden power bursts from ambush, binding conscious to
    /// unconscious and self to alien so Oedipus can disclaim neither crime nor
    /// guilt.
    pub fn venture_into_sunlight(self) -> TragicGuilt {
        let unified = self.known_action.reconcile_with_in_itself(
            self.hidden_reality,
            |known, hidden| {
                format!(
                    "Deed ventures into sunlight binding conscious ({known}) to hidden unconscious reality ({hidden})"
                )
            },
        );

        TragicGuilt {
            actor: self.character.name,
            fulfilled_law: self.character.allegiance,
            violated_law: self.character.allegiance.opposite(),
            mode: CrimeMode::UnwittingAmbush,
            aroused_hostile_vengeance: true,
            exculpation_possible: false,
            revealed_truth: unified.into_inner(),
        }
    }
}

impl Default for OedipusDeed {
    fn default() -> Self {
        Self::new()
    }
}

/// Downfall of an ethical character upon acknowledging the opposing law's
/// equal actuality (`VI.56–58`, `[M310–M311]`): because character is directly
/// one with its *pathos*, it cannot survive its law turning into mere opinion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterDownfall {
    pub character: EthicalCharacter,
    pub guilt: TragicGuilt,
    pub confession: &'static str,
    pub rift_between_purpose_and_reality_closed: bool,
    pub pathos_destroyed: bool,
}

/// **Antigone's Conscious Crime** (`VI.56–57`, `[M309–M311]`): knowing Creon's
/// edict in advance and deeming it coercive and unjust, she knowingly buries
/// her brother Polyneices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AntigoneDeed {
    pub character: EthicalCharacter,
    pub prior_knowledge_of_human_edict: bool,
    pub buried_brother: BuriedKinsman,
}

impl AntigoneDeed {
    /// Antigone knowingly defies Creon's edict and performs the burial rite
    /// for Polyneices (`VI.56`).
    pub fn bury_polyneices_in_defiance() -> Self {
        let polyneices = DeceasedKinsman::new("Polyneices");
        let buried_brother = BurialRite::inter(polyneices, "Antigone");
        Self {
            character: EthicalCharacter::antigone(),
            prior_knowledge_of_human_edict: true,
            buried_brother,
        }
    }

    /// Performing the deed asserts that the ethical must be actual, forcing
    /// acknowledgment of the opposing power and sealing Antigone's tragic
    /// confession and downfall (`VI.56–57`, `[M310–M311]`).
    pub fn suffer_and_acknowledge(self) -> CharacterDownfall {
        let guilt = TragicGuilt {
            actor: self.character.name,
            fulfilled_law: EthicalLaw::DivineLaw,
            violated_law: EthicalLaw::HumanLaw,
            mode: CrimeMode::ConsciousDefiance,
            aroused_hostile_vengeance: true,
            exculpation_possible: false,
            revealed_truth: format!(
                "Knowingly defied Creon's edict to bury {}; asserting ethical actuality forces recognition of the opposing power",
                self.buried_brother.name
            ),
        };

        CharacterDownfall {
            character: self.character,
            guilt,
            confession: SOPHOCLES_ANTIGONE_CONFESSION,
            rift_between_purpose_and_reality_closed: true,
            pathos_destroyed: true,
        }
    }
}

/// **Creon's Human-Law Enforcement** (`VI.45, VI.58, VI.61–63`): defends the
/// Polis by outlawing Polyneices's burial, thereby outraging Divine Law and
/// inviting reciprocal downfall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreonDeed {
    pub character: EthicalCharacter,
    pub edict_forbidding_burial: &'static str,
}

impl CreonDeed {
    /// Constructs Creon's public edict denying burial to Polyneices (`VI.61`).
    pub const fn forbid_polyneices_burial() -> Self {
        Self {
            character: EthicalCharacter::creon(),
            edict_forbidding_burial: "Honor defender Eteocles; deny last honor of burial to attacker Polyneices",
        }
    }

    /// Creon suffers reciprocal downfall for violating the equally essential
    /// Divine Law (`VI.58, VI.62–63`).
    pub fn suffer_reciprocal_downfall(self) -> CharacterDownfall {
        let guilt = TragicGuilt {
            actor: self.character.name,
            fulfilled_law: EthicalLaw::HumanLaw,
            violated_law: EthicalLaw::DivineLaw,
            mode: CrimeMode::ConsciousDefiance,
            aroused_hostile_vengeance: true,
            exculpation_possible: false,
            revealed_truth:
                "Enforcing human law by denying burial outraged the chthonic foundation of the Polis itself"
                    .to_string(),
        };

        CharacterDownfall {
            character: self.character,
            guilt,
            confession: "Supreme civic right inverted into egregious wrong through violation of Divine Law",
            rift_between_purpose_and_reality_closed: true,
            pathos_destroyed: true,
        }
    }
}

/// **Abyssal Destiny / Fate** (*Schicksal*, `VI.42, VI.58`, `[M304–M305, M310–M311]`):
/// only in the **equal subjection of both sides** is unqualified right achieved,
/// as ethical substance rises up as an all-powerful, evenhanded negative power
/// consuming both Human and Divine Law along with their characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbyssalDestiny {
    pub creon_downfall: CharacterDownfall,
    pub antigone_downfall: CharacterDownfall,
    pub single_sided_victory_illegitimate: bool,
    pub equal_subjection_achieves_unqualified_right: bool,
    pub fate_essence: AnUndFuerSich<&'static str>,
}

impl AbyssalDestiny {
    /// Resolves the collision of Creon (Human Law) and Antigone (Divine Law)
    /// into their equal downfall (`VI.58`, `[M310–M311]`).
    pub fn consume_both(creon: CreonDeed, antigone: AntigoneDeed) -> Self {
        let creon_downfall = creon.suffer_reciprocal_downfall();
        let antigone_downfall = antigone.suffer_and_acknowledge();

        Self {
            creon_downfall,
            antigone_downfall,
            single_sided_victory_illegitimate: true,
            equal_subjection_achieves_unqualified_right: true,
            fate_essence: AnUndFuerSich::new(
                "All-powerful, evenhanded Fate (Schicksal) swallowing up both Human and Divine Law in equal downfall",
            ),
        }
    }
}

/// **The Two Brothers (Eteocles and Polyneices)** (`VI.59–61`, `[M311–M312]`):
/// brute nature encroaches upon unitary governance via the fortuitous
/// plurality of two brothers with equal claim to rule (birth-order being a
/// mere natural disparity); both destroy each other and are equally in the wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrothersContention {
    pub ruling_brother: &'static str,
    pub exiled_brother: &'static str,
    pub birth_order_ethically_irrelevant: bool,
    pub governance_requires_singularity: bool,
    pub mutual_fratricide_equally_wrong: bool,
}

impl BrothersContention {
    /// Models the fratricidal collision of Eteocles and Polyneices (`VI.60–61`).
    pub const fn eteocles_and_polyneices() -> Self {
        Self {
            ruling_brother: "Eteocles (seized power and drove brother off as isolated individual)",
            exiled_brother: "Polyneices (assaulted the walls of the community from outside)",
            birth_order_ethically_irrelevant: true,
            governance_requires_singularity: true,
            mutual_fratricide_equally_wrong: true,
        }
    }
}

/// **Reversal of Public Spirit & Vengeance of Other Communities** (`VI.62–63`,
/// `[M312–M313]`): leaving Polyneices unburied undermines the chthonic waters
/// of forgetfulness validating the civic oath, and dogs/birds carry his
/// exposed remains to defile the altars of other cities, which rise to destroy
/// the offending Polis!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolisReversalByOtherCommunities {
    pub unburied_victim: DeceasedKinsman,
    pub chthonic_oath_root_undermined: bool,
    pub altars_defiled_by_dogs_and_birds: bool,
    pub supreme_right_inverted_into_egregious_wrong: bool,
    pub avenging_communities_destroy_polis: &'static str,
}

impl PolisReversalByOtherCommunities {
    /// Executes the structural reversal of `VI.62–63` (`[M312–M313]`).
    pub fn avenge_unburied_brother(unburied_victim: DeceasedKinsman) -> Self {
        Self {
            unburied_victim,
            chthonic_oath_root_undermined: true,
            altars_defiled_by_dogs_and_birds: true,
            supreme_right_inverted_into_egregious_wrong: true,
            avenging_communities_destroy_polis:
                "Other communities whose altars were defiled by dogs and birds rise in actual self-conscious universality to destroy the city that dishonored familial piety",
        }
    }
}

/// The specific ironic subversions practiced by femininity when suppressed by
/// the masculine Polis (`VI.65`, `[M314]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IronicSubversion {
    /// Conspires to divert governance from a public to a private aim.
    DivertsGovernanceToPrivateAim,
    /// Transforms public business into the dealings of a particular individual.
    TransformsPublicBusinessIntoPersonalDealings,
    /// Turns public property into a possession and ornament of the family.
    TurnsPublicPropertyIntoFamilyOrnament,
    /// Ridicules the somber wisdom of the elders (deadened to pleasure and
    /// individuality), making it wanton derision for callow youths.
    RidiculesSomberWisdomOfElders,
    /// Exalts the natural strength of youth over civic maturity: son as lord
    /// of his mother, brother as sister's peer, youth delivering daughter into
    /// the dignity of womanhood.
    ExaltsStrengthOfYouth {
        son_role: &'static str,
        brother_role: &'static str,
        daughter_suitor_role: &'static str,
    },
}

/// **Womankind as "the Eternal Irony of the Community"** (*die ewige Ironie des
/// Gemeinwesens*, `VI.64–66`, `[M313–M314]`): by sustaining itself only through
/// suppressing the Penates, the Polis turns indispensable femininity into an
/// **enemy within** (*innerer Feind*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EternalIronyOfTheCommunity {
    pub designation: &'static str,
    pub suppressed_yet_indispensable: bool,
    pub turned_into_enemy_within: bool,
    pub subversions: Vec<IronicSubversion>,
    /// Suppression paradoxically regenerates this individualistic principle as
    /// hostile to the community (`VI.66`).
    pub suppression_regenerates_hostile_individualism: bool,
}

impl EternalIronyOfTheCommunity {
    /// Models the structural irony inside the Greek Polis (`VI.65–66`).
    pub fn emerge_within_polis() -> Self {
        Self {
            designation: "The female — the eternal irony of the community (die ewige Ironie des Gemeinwesens)",
            suppressed_yet_indispensable: true,
            turned_into_enemy_within: true,
            subversions: vec![
                IronicSubversion::DivertsGovernanceToPrivateAim,
                IronicSubversion::TransformsPublicBusinessIntoPersonalDealings,
                IronicSubversion::TurnsPublicPropertyIntoFamilyOrnament,
                IronicSubversion::RidiculesSomberWisdomOfElders,
                IronicSubversion::ExaltsStrengthOfYouth {
                    son_role: "Lord of the one who bore him",
                    brother_role: "Man who is his sister's peer",
                    daughter_suitor_role: "Youth delivering daughter into the satisfaction and dignity of womanhood",
                },
            ],
            suppression_regenerates_hostile_individualism: true,
        }
    }
}

/// **War, Valiant Youth, and the Roll of the Dice** (`VI.66–68`,
/// `[M314–M316]`): because a nation is an individual confronting other nations,
/// war elevates the valiant youth — this pent-up principle of destruction — so
/// that the ethos now depends on natural strength and fortune, ensuring its
/// collapse into an all-encompassing, spiritless, lifeless commonwealth!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapseByWarAndFortune {
    pub community_depends_on_valiant_youth_in_war: bool,
    pub decided_by_natural_strength_and_roll_of_dice: bool,
    pub demise_of_ethos_foregone_conclusion: bool,
    pub immediate_immediacy_lets_nature_enter: bool,
    pub solidarity_burst_into_myriad_points: bool,
}

impl CollapseByWarAndFortune {
    /// Executes the historical collapse of the immediate Greek ethos into
    /// myriad atomic points (`VI.66–68`, `[M314–M316]`).
    pub const fn seal_collapse() -> Self {
        Self {
            community_depends_on_valiant_youth_in_war: true,
            decided_by_natural_strength_and_roll_of_dice: true,
            demise_of_ethos_foregone_conclusion: true,
            immediate_immediacy_lets_nature_enter: true,
            solidarity_burst_into_myriad_points: true,
        }
    }
}

/// Certainty of ethical acting consciousness (`VI.45, VI.48–49`, `[M306–M307]`):
/// single-minded devotion to one's own law expects its deed to manifest nothing
/// save doing what is ethical.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalActionCertainty {
    pub single_minded_law_allegiance: bool,
    pub expects_deed_to_match_knowledge: bool,
    pub oblivious_to_opposing_law_right: bool,
}

/// Truth revealed through ethical action (`VI.58, VI.68`, `[M311, M316]`):
/// both powers perish in equal downfall under Fate, and living ethical
/// solidarity bursts apart into myriad atomic legal points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapsedEthosTruth {
    pub destiny_consumed_both_laws: bool,
    pub solidarity_atomized_into_points: bool,
}

/// Immanent contradiction of ethical action (`VI.50–68`, `[M307–M316]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalActionContradiction {
    pub summary: &'static str,
    pub tragic_proof: &'static str,
}

impl fmt::Display for EthicalActionContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} — {}", self.summary, self.tragic_proof)
    }
}

/// **VI.A.b. Ethical Action Arena** (`VI.42–68`, `[M304–M316]`):
/// executes the full tragic movement of ethical action — Oedipus's unwitting
/// crime, Antigone's conscious defiance and confession, Fate consuming both
/// Creon and Antigone, Eteocles & Polyneices's fratricide and the vengeance of
/// other communities, womankind as the eternal irony of the community, and
/// war's roll of the dice bursting the Greek ethos into myriad atomic points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalActionArena {
    ethical_substance: Moment<EthicalSubstance>,
    shattered_equilibrium: Moment<UnitedEthicalSyllogism>,
    certainty: EthicalActionCertainty,
}

impl EthicalActionArena {
    /// Constructs the arena of ethical action from the shattered equilibrium
    /// of `VI.A.a`.
    pub(crate) fn from_ethical_world(
        ethical_substance: Moment<EthicalSubstance>,
        shattered_equilibrium: Moment<UnitedEthicalSyllogism>,
    ) -> Self {
        Self {
            ethical_substance,
            shattered_equilibrium,
            certainty: EthicalActionCertainty {
                single_minded_law_allegiance: true,
                expects_deed_to_match_knowledge: true,
                oblivious_to_opposing_law_right: true,
            },
        }
    }

    /// Borrows the preserved equilibrium moment from `VI.A.a`.
    pub const fn shattered_equilibrium(&self) -> &Moment<UnitedEthicalSyllogism> {
        &self.shattered_equilibrium
    }
}

impl ShapeOfConsciousness for EthicalActionArena {
    const NAME: &'static str =
        "VI.A.b Ethical Action: Knowledge Human and Divine, Guilt and Destiny";
    const CITATION: Citation = CIT_GUILT_OEDIPUS_ANTIGONE_FATE;

    type Certainty = EthicalActionCertainty;
    type Truth = CollapsedEthosTruth;
    type Contradiction = EthicalActionContradiction;
    type Next = LegalStatusWorld;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(EthicalActionContradiction {
            summary: "Undivided ethical character acts upon one law inside a dualized ethos, necessarily incurring guilt and arousing the violated law to equal destruction",
            tragic_proof: "Both Oedipus (unwittingly) and Antigone (knowingly) prove that only inaction like a stone is guiltless; Fate consumes both laws and bursts immediate ethical solidarity into myriad atomic points",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // 1. Oedipus — unwitting crime (VI.42–55)
        let oedipus_guilt = OedipusDeed::new().venture_into_sunlight();
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 42, 55, 304, 309),
            TransitionKind::Reversal,
            "Ethical Action, Guilt, and Oedipus's Unwitting Crime (VI.42–55)",
            "Ethical character expects its decisive act to manifest nothing save the single law it knows",
            "Guiltlessness belongs only to the inaction of a stone; fulfilling one law rouses the naturally linked opposing law — hidden reality ambushes Oedipus in the sunlight",
            oedipus_guilt.revealed_truth,
        );

        // 2. Antigone & Creon — conscious crime, confession, and Fate (VI.56–58)
        let destiny = AbyssalDestiny::consume_both(
            CreonDeed::forbid_polyneices_burial(),
            AntigoneDeed::bury_polyneices_in_defiance(),
        );
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 56, 58, 309, 311),
            TransitionKind::DeterminateNegation,
            "Antigone's Conscious Crime and Abyssal Fate (VI.56–58)",
            "Antigone knowingly defies Creon's edict as arbitrary human brutality; Creon enforces human law against stubborn defiance",
            format!(
                "Performing the deed declares ethical actuality and forces mutual acknowledgment: \"{}\"; neither law can triumph alone",
                destiny.antigone_downfall.confession
            ),
            destiny.fate_essence.actual().to_string(),
        );

        // 3. Eteocles & Polyneices — burial denial and vengeance of other communities (VI.59–63)
        let _brothers = BrothersContention::eteocles_and_polyneices();
        let polis_reversal = PolisReversalByOtherCommunities::avenge_unburied_brother(
            DeceasedKinsman::new("Polyneices"),
        );
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 59, 63, 311, 313),
            TransitionKind::Inversion,
            "Eteocles & Polyneices and the Vengeance of Other Communities (VI.59–63)",
            "Unitary governance honors its defender Eteocles and strips attacker Polyneices of burial",
            "Outraging Divine Law undermines the chthonic waters of forgetfulness validating the civic oath; supreme right inverts into most egregious wrong",
            polis_reversal.avenging_communities_destroy_polis,
        );

        // 4. Eternal Irony of the Community, War's Roll of the Dice, and Atomization (VI.64–68)
        let irony = EternalIronyOfTheCommunity::emerge_within_polis();
        let collapse = CollapseByWarAndFortune::seal_collapse();
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 64, 68, 313, 316),
            TransitionKind::Reversal,
            "Eternal Irony of the Community, War's Roll of the Dice, and Immediacy Collapse (VI.64–68)",
            "The masculine Polis sustains itself by suppressing matriarchal Penates and individual self-orientedness",
            format!(
                "Suppression generates an enemy within ({}), diverting public aims toward valiant youth; war surrenders the ethos to natural strength and fortune (a roll of the dice)",
                irony.designation
            ),
            "Immediate ethical solidarity bursts apart into myriad atomic points inside an all-encompassing, spiritless, lifeless commonwealth (VI.A.c Legal Status)",
        );

        LegalStatusWorld::from_collapsed_ethos(
            self.ethical_substance,
            Moment::preserve("AbyssalDestiny", destiny),
            Moment::preserve("EternalIronyAndCollapse", (irony, collapse)),
        )
    }
}

impl DeterminateNegation for EthicalActionArena {
    type Negated = LegalStatusWorld;

    fn determinate_negate(self) -> Self::Negated {
        let mut internal_trace = PhenomenologicalTrace::new();
        self.experience(&mut internal_trace)
    }
}

impl Sublate<LegalStatusWorld> for EthicalActionArena {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> LegalStatusWorld {
        self.experience(trace)
    }
}

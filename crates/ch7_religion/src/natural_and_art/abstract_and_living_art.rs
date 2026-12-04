//! VII.B Introduction, VII.B.a Abstract Artwork & VII.B.b Living Artwork
//! (`VII.43–84`, `[M458–M474]`).
//!
//! Having purged the Artificer's instinctive natural monsters, Spirit stands as
//! self-conscious **Artist** within the free ethical people:
//!
//! - **VII.B Introduction (`VII.43–49`, `[M458–M461]`)**: the free ethical
//!   nation whose substance collapses into emancipated individuality; *"the
//!   night in which substance was betrayed and made itself into subject"*; and
//!   the artist as vessel of Spirit's anguish mastering universal *pathos*.
//! - **VII.B.a. Abstract Artwork (`VII.50–73`, `[M461–M470]`)**:
//!   1. **Statue and Temple** (`VII.50–56`): architectural temple purifying
//!      plant-curves into incommensurable relations, Olympian statue shedding
//!      animality to a bare sign and banishing the Titans, yet split between
//!      serene dead stone and the artist's restless toil.
//!   2. **Hymn and Oracle** (`VII.57–63`): speech as immediate spiritual
//!      contagion (*Hymn*) contrasted with alien contingent utterances
//!      (*Oracle*, Antigone's unwritten law, Socrates' *daimon*, birds/trees/
//!      vapors/dice, and personal deliberation) — yet vanishing immediately in
//!      time.
//!   3. **Cult and Sacrifice** (`VII.64–73`): uniting hymnic inwardness and
//!      statuary objectivity through purification, sacrifice (the deity's prior
//!      implicit self-relinquishment actualized in animal/fruit offerings turned
//!      into a joyous feast), and communal temple-building whose splendor
//!      redounds to the people themselves.
//! - **VII.B.b. Living Artwork (`VII.74–84`, `[M470–M474]`)**:
//!   1. **Mysteries of Ceres and Bacchus** (`VII.74–80`): the god enters the
//!      living body as bread (feminine nurturing) and wine (masculine ferment
//!      culminating in Bacchic frenzy), yet *"the mystery of bread and wine
//!      isn't yet the mystery of flesh and blood."*
//!   2. **The Olympic Athlete / Resplendent Warrior** (`VII.81–84`): moderating
//!      Bacchic frenzy into a living statue of physical beauty and strength
//!      awarded the garland — clear yet mute exteriority that strips away local
//!      particularity and demands clear, universal **Speech** (VII.B.c).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, Moment, NaturalReligionOutcome, PhenomenologicalTrace, SectionCoverage,
    ShapeOfConsciousness, Sublate, TransitionKind,
};

// ---------------------------------------------------------------------------
// VII.B Introduction (VII.43–49 [M458–M461])
// ---------------------------------------------------------------------------

/// Forms of actual communal spirit contrasted in `VII.44 [M459]` to identify
/// the sole soil of Art-Religion: the free ethos-based people (*freies Volk*).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommunalSpiritType {
    /// Monolithic divine light accommodating self-consciousness only negatively (`VII.44`).
    DespoticDivineLight,
    /// Relentless devastation wrought by hostile animal-totem peoples (`VII.44`).
    HostileDevastatingPeoples,
    /// Caste-bound peoples seeming integrated yet lacking individual freedom (`VII.44`).
    CasteBoundPeoples,
    /// Free ethical people whose ethos each individual knows as his own will and deed (`VII.44`).
    FreeEthicalPeople,
}

impl CommunalSpiritType {
    /// Only the free ethos-based people sustains Art-Religion (`VII.44`).
    pub const fn sustains_art_religion(self) -> bool {
        matches!(self, Self::FreeEthicalPeople)
    }
}

/// The artist's creative night and struggle with universal *pathos* (`VII.48–49`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtistPathos {
    /// `VII.48 [M461]`: "the night in which substance was betrayed and made itself into subject."
    pub night_of_betrayed_substance: &'static str,
    /// `VII.49`: Universal spirit initially does violence to the chosen individual as his *pathos*.
    pub universal_pathos_violence: AnSich<&'static str>,
    /// `VII.49`: Pure negative efficacy of the individual self wrestles with and masters pathos
    /// into substantive content.
    pub mastered_by_negative_self: bool,
}

/// Immanent contradiction at the birth of Art-Religion (`VII.45–49`):
/// ethical substance reaches artistic expression precisely as tranquil custom
/// breaks into emancipated individuality mourning its lost world, forcing the
/// artist to externalize his mastered *pathos* first into an immediate, abstract
/// thing-like work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtReligionBirthContradiction {
    /// `VII.45–49`: Ethical trust dissolves into self-certain individuality
    /// mourning its world; mastering pathos yields an abstract external work.
    EthicalTrustDissolvedIntoAbstractArtisticExternalization,
}

impl fmt::Display for ArtReligionBirthContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Tranquil ethical trust breaks into emancipated individuality mourning its lost world; \
             emerging from the night in which substance became subject, the artist masters pathos \
             only by first setting it forth in abstract, piecemeal objectivity"
        )
    }
}

/// **VII.B Art-Religion Introduction** (`VII.43–49`, `[M458–M461]`):
/// the free ethical people's transition from custom through betrayed substance
/// to the artist mastering universal *pathos*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtReligionBirth {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub communal_spirit: CommunalSpiritType,
    pub ethical_trust_broken: bool,
    pub pathos: ArtistPathos,
    pub certainty_claim: String,
}

impl ArtReligionBirth {
    /// Enters Art-Religion from the Artificer's attainment of self-conscious
    /// artistry (`VII.42–49`).
    pub fn emerge_from(input: NaturalReligionOutcome) -> Self {
        Self {
            natural_religion: Moment::preserve("NaturalReligionOutcome", input),
            communal_spirit: CommunalSpiritType::FreeEthicalPeople,
            ethical_trust_broken: true,
            pathos: ArtistPathos {
                night_of_betrayed_substance:
                    "The night in which substance was betrayed and made itself into subject",
                universal_pathos_violence: AnSich::new(
                    "Universal ethical substance as unformed pathos gripping the chosen artist",
                ),
                mastered_by_negative_self: true,
            },
            certainty_claim:
                "The free artist masters universal pathos from within pure self-certainty to bring forth the god"
                    .to_string(),
        }
    }
}

impl DeterminateNegation for ArtReligionBirth {
    type Negated = StatueAndTemple;

    fn determinate_negate(self) -> Self::Negated {
        StatueAndTemple {
            natural_religion: self.natural_religion,
            temple: ArchitecturalTemple {
                roots_branches_leaves_stripped: true,
                incommensurable_relations_preserved: true,
            },
            statue: OlympianStatue {
                drawn_from_black_stone: true,
                animality_reduced_to_bare_sign: true,
                vanquished_titans: vec![
                    TitanElement::Heaven,
                    TitanElement::Earth,
                    TitanElement::Ocean,
                    TitanElement::Sun,
                    TitanElement::TyphonicEarthlyFire,
                ],
                serene_individuality: AnSich::new(
                    "Serene Olympian god embodying a particular ethical people",
                ),
            },
            artist_split: ArtistAudienceSplit {
                artist_abnegated_particularity: true,
                crowd_offers_mere_admiration: true,
                artist_knows_mastery_over_statue: true,
            },
            certainty_claim:
                "The god stands forth in pure human-shaped stone within a temple of free architecture"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for ArtReligionBirth {
    const NAME: &'static str = "VII.B Birth of Art-Religion (Night of Betrayed Substance)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 43, 49, 458, 461);

    type Certainty = String;
    type Truth = StatueAndTemple;
    type Contradiction = ArtReligionBirthContradiction;
    type Next = StatueAndTemple;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            ArtReligionBirthContradiction::EthicalTrustDissolvedIntoAbstractArtisticExternalization,
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Artist's pure negative energy turns universal pathos into the first Abstract Artwork: Statue and Temple",
        );

        self.determinate_negate()
    }
}

impl Sublate<StatueAndTemple> for ArtReligionBirth {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> StatueAndTemple {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.a Abstract Artwork — 1. Statue and Temple (VII.50–56 [M461–M464])
// ---------------------------------------------------------------------------

/// Chaotic, unethical natural powers (*Titans*) begotten by Light and Darkness,
/// vanquished and banished to the obscure outer edge of the luminous Olympian
/// ethical world (`VII.53 [M462–M463]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TitanElement {
    Heaven,
    Earth,
    Ocean,
    Sun,
    TyphonicEarthlyFire,
}

/// The inorganic habitation of the god (`VII.51 [M462]`): strips literal roots,
/// branches, and leaves from the Artificer's plant-columns and elevates crystal
/// straight lines into incommensurable proportions preserving organic animateness
/// for the understanding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchitecturalTemple {
    pub roots_branches_leaves_stripped: bool,
    pub incommensurable_relations_preserved: bool,
}

/// The humanized Olympian statue (`VII.52–54 [M462–M463]`): drawn forth from
/// the black stone, shedding mixed animal limbs (animality reduced to a bare
/// extrinsic *sign*), banishing the Titans, and embodying serene individuality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlympianStatue {
    pub drawn_from_black_stone: bool,
    pub animality_reduced_to_bare_sign: bool,
    pub vanquished_titans: Vec<TitanElement>,
    pub serene_individuality: AnSich<&'static str>,
}

/// The unresolved split between the serene finished statue, the restless artist
/// who abnegated his particularity to carve it, and the admiring crowd (`VII.54–56`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtistAudienceSplit {
    pub artist_abnegated_particularity: bool,
    pub crowd_offers_mere_admiration: bool,
    /// When critics set themselves above the statue he knows his creation transcends them;
    /// when worshippers fall at its feet he realizes he is its master (`VII.56`).
    pub artist_knows_mastery_over_statue: bool,
}

/// Immanent contradiction of **Statue and Temple** (`VII.54–57`):
/// the statue is serene lifeless thinghood standing opposite restless creative
/// self-consciousness; art demands a higher element where self-consciousness
/// remains directly present in its objectification — **Speech** (*Hymn*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatueContradiction {
    /// `VII.55–57`: Doing vs being-a-thing remain abstractly opposed; the artist
    /// finds an entity unlike himself and requires the higher element of speech.
    LifelessThinghoodSplitFromArtistActivity,
}

impl fmt::Display for StatueContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "The finished statue is a serene, self-oblivious thing opposed to the artist's \
             restless toil and the crowd's mere admiration; artwork demands a higher spiritual \
             element in which self-consciousness abides with itself: Speech (the Hymn)"
        )
    }
}

/// **VII.B.a (1) Statue and Temple** (`VII.50–56`, `[M461–M464]`):
/// first mode of Abstract Artwork, where embodiment and active consciousness
/// are furthest apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatueAndTemple {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub temple: ArchitecturalTemple,
    pub statue: OlympianStatue,
    pub artist_split: ArtistAudienceSplit,
    pub certainty_claim: String,
}

impl DeterminateNegation for StatueAndTemple {
    type Negated = HymnAndOracle;

    fn determinate_negate(self) -> Self::Negated {
        HymnAndOracle {
            natural_religion: self.natural_religion,
            preserved_statue: Moment::preserve("StatueAndTemple", self.statue),
            hymn: HymnicSpeech {
                general_contagion_of_selves: true,
                soul_existing_as_soul: FuerSich::new(
                    "Psychic current of communal reverence uniting inwardness and outer presence",
                ),
                vanishes_like_time: true,
            },
            oracle: OracleUtterance {
                alien_singular_voice: true,
                unwritten_law_known_by_cultivated_self: true,
                contingent_sources: vec![
                    OracleSource::SocratesDaimon,
                    OracleSource::BirdsTreesAndVapors,
                    OracleSource::ThrowOfDice,
                    OracleSource::ConsciousPersonalDeliberation,
                ],
            },
            certainty_claim:
                "In hymnic speech the god is an inspired artwork where soul directly exists as soul"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for StatueAndTemple {
    const NAME: &'static str = "VII.B.a (1) Abstract Artwork: Statue and Temple";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 50, 56, 461, 464);

    type Certainty = String;
    type Truth = HymnAndOracle;
    type Contradiction = StatueContradiction;
    type Next = HymnAndOracle;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(StatueContradiction::LifelessThinghoodSplitFromArtistActivity)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Externalization,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Dead stone yields to the higher element of immediate self-conscious existence: Speech (Hymn & Oracle)",
        );

        self.determinate_negate()
    }
}

impl Sublate<HymnAndOracle> for StatueAndTemple {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> HymnAndOracle {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.a Abstract Artwork — 2. Hymn and Oracle (VII.57–63 [M464–M466])
// ---------------------------------------------------------------------------

/// The communal **Hymn** (`VII.57–58 [M464–M465]`): speech as "general
/// contagion" (*allgemeine Ansteckung*), a flux of many selves forming one
/// psychic current of thoughtful reverence — yet ephemeral like time (`VII.63`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HymnicSpeech {
    pub general_contagion_of_selves: bool,
    pub soul_existing_as_soul: FuerSich<&'static str>,
    pub vanishes_like_time: bool,
}

/// Sources consulted for contingent, non-ethical decisions in antiquity (`VII.61–62`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OracleSource {
    /// `VII.61 [M466]`: Socrates searched within thought for the Good and Beautiful,
    /// leaving plainly contingent associations/journeys to his *daimon*.
    SocratesDaimon,
    /// `VII.61 [M466]`: Birds, trees, or volatile intoxicating vapors depriving
    /// self-consciousness of self-possession.
    BirdsTreesAndVapors,
    /// `VII.61 [M466]`: Settling mindless contingency by a throw of the dice,
    /// expressing ethical indifference to happenstance.
    ThrowOfDice,
    /// `VII.62 [M466]`: Making deliberation itself the oracle of contingent action,
    /// while realizing that personal advantage remains itself contingent — superior
    /// to external lots and naive self-interest alike.
    ConsciousPersonalDeliberation,
}

impl OracleSource {
    /// Evaluates whether this mode represents Hegel's highest stance toward
    /// contingent practical choices (`VII.62`).
    pub const fn is_superior_deliberative_oracle(self) -> bool {
        matches!(self, Self::ConsciousPersonalDeliberation)
    }
}

/// The **Oracle** (`VII.59–62 [M465–M466]`): primitive divine utterance of an
/// alien singular self-consciousness; universal truth ("the sure and unwritten
/// law of the gods, which lives forever" — Antigone paraphrase, `VII.60`) is
/// claimed by cultivated thought, leaving external oracles only trivial
/// contingency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleUtterance {
    pub alien_singular_voice: bool,
    pub unwritten_law_known_by_cultivated_self: bool,
    pub contingent_sources: Vec<OracleSource>,
}

/// Immanent contradiction of **Hymn and Oracle** (`VII.63`):
/// while statuary had static objectivity devoid of a living self, speech keeps
/// objectivity too bottled up inside the self and vanishes immediately like time;
/// both one-sided elements must fuse into the active **Cult** (*Kultus*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechContradiction {
    /// `VII.63`: Ephemeral hymnic time-boundness vs static statuary thinghood;
    /// neither alone unites living self-consciousness with objective subsistence.
    EphemeralTimeBoundVanishing,
}

impl fmt::Display for SpeechContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Whereas statuary has static thinghood bereft of self, hymnic speech stays bottled \
             inside the self and — like time — is no sooner present than gone; both sides must \
             depart their separate roles in the active Cult"
        )
    }
}

/// **VII.B.a (2) Hymn and Oracle** (`VII.57–63`, `[M464–M466]`):
/// speech as the first spiritual element of Abstract Artwork.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HymnAndOracle {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_statue: Moment<OlympianStatue>,
    pub hymn: HymnicSpeech,
    pub oracle: OracleUtterance,
    pub certainty_claim: String,
}

impl DeterminateNegation for HymnAndOracle {
    type Negated = CultAndSacrifice;

    fn determinate_negate(self) -> Self::Negated {
        CultAndSacrifice {
            natural_religion: self.natural_religion,
            preserved_statue: self.preserved_statue,
            preserved_hymn: Moment::preserve("HymnicSpeech", self.hymn),
            purification: AbstractCultPurification {
                exterior_washing_and_white_garments: true,
                self_knows_itself_as_evil: false,
                moves_from_occult_to_real_efficacy: true,
            },
            sacrifices: vec![
                SacrificeOffering {
                    kind: SacrificeKind::NetherworldTotalRelinquishment,
                    deity_already_implicitly_sacrificed_self: true,
                    converted_into_joyous_feast: false,
                },
                SacrificeOffering {
                    kind: SacrificeKind::OlympicAnimalOffering,
                    deity_already_implicitly_sacrificed_self: true,
                    converted_into_joyous_feast: true,
                },
                SacrificeOffering {
                    kind: SacrificeKind::ChthonianFruitOffering,
                    deity_already_implicitly_sacrificed_self: true,
                    converted_into_joyous_feast: true,
                },
            ],
            temple_building: CommunalTempleBuilding {
                communal_effort_replaces_solitary_artist: true,
                halls_and_treasures_for_human_use: true,
                immediate_delight_in_own_wealth_and_finery: true,
            },
            certainty_claim:
                "In the Cult, divinity descends from on high while self-consciousness unites with it through sacrifice, feast, and communal building"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for HymnAndOracle {
    const NAME: &'static str = "VII.B.a (2) Abstract Artwork: Hymn and Oracle";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 57, 63, 464, 466);

    type Certainty = String;
    type Truth = CultAndSacrifice;
    type Contradiction = SpeechContradiction;
    type Next = CultAndSacrifice;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(SpeechContradiction::EphemeralTimeBoundVanishing)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Static statuary and ephemeral hymnic speech sublate into the real spiritual dynamic of the Cult (Kultus)",
        );

        self.determinate_negate()
    }
}

impl Sublate<CultAndSacrifice> for HymnAndOracle {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> CultAndSacrifice {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.a Abstract Artwork — 3. Cult and Sacrifice (VII.64–73 [M466–M470])
// ---------------------------------------------------------------------------

/// First, abstract stage of the Cult (`VII.65–66 [M467–M468]`):
/// soul not yet knowing itself as evil washes its exterior, dresses in white,
/// and follows a disciplined regimen before proving that action cannot remain
/// merely occult/imagined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbstractCultPurification {
    pub exterior_washing_and_white_garments: bool,
    pub self_knows_itself_as_evil: bool,
    pub moves_from_occult_to_real_efficacy: bool,
}

/// Distinct kinds of cultic sacrifice analyzed in `VII.68–71 [M468–M469]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SacrificeKind {
    /// `VII.71`: Offering given up altogether (only a small portion) to an
    /// abstract netherworldly being.
    NetherworldTotalRelinquishment,
    /// `VII.69`: Sacrificial animal coursing with blood and actual life — powers
    /// of the higher law perish.
    OlympicAnimalOffering,
    /// `VII.69`: Bloodless fruits of the earth (living Ceres and Bacchus) —
    /// powers of the lower law perish.
    ChthonianFruitOffering,
}

/// One concrete sacrificial transaction in the Cult (`VII.68–71`).
///
/// Hegel's speculative pivot (`VII.70`): human sacrifice is possible only
/// because the deity has *already in principle sacrificed itself* by entering
/// immediate existence as animal and earth-fruit; feasting on the usable
/// portion "cheats sacrifice out of its negative import" while transforming
/// objective divinity into living self-conscious enjoyment (`VII.71`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SacrificeOffering {
    pub kind: SacrificeKind,
    pub deity_already_implicitly_sacrificed_self: bool,
    pub converted_into_joyous_feast: bool,
}

/// Final stage of the Cult (`VII.72–73 [M469–M470]`):
/// compensating for devotion's lack of sustained objectivity by communal
/// construction of temples, halls, and treasures — which redound to humanity's
/// own use and immediate delight in its own wealth and festival finery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunalTempleBuilding {
    pub communal_effort_replaces_solitary_artist: bool,
    pub halls_and_treasures_for_human_use: bool,
    pub immediate_delight_in_own_wealth_and_finery: bool,
}

/// Immanent contradiction of **Cult and Sacrifice** (`VII.72–76`):
/// in feasting on the sacrificed god and dwelling amid temples built for human
/// glory, the objective god has already turned inward into the living self as
/// its dwelling place — sublating Abstract Artwork into **Living Artwork**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CultContradiction {
    /// `VII.71–76`: External sacrifice and temple decor turn back into immediate
    /// corporeal enjoyment of the god inside the living human self.
    ObjectiveWorshipTurnsIntoLivingSelfDwelling,
}

impl fmt::Display for CultContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Sacrificial feasting cheats bare negation and temple splendor redounds to the people \
             themselves: divinity no longer confronts consciousness as an external object, but \
             enters the satisfied living self as its dwelling place (Living Artwork)"
        )
    }
}

/// **VII.B.a (3) Cult and Sacrifice** (*Kultus*, `VII.64–73`, `[M466–M470]`):
/// reconciles objective statuary and subjective hymnic devotion through
/// purification, sacrifice, feast, and communal temple-building.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CultAndSacrifice {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_statue: Moment<OlympianStatue>,
    pub preserved_hymn: Moment<HymnicSpeech>,
    pub purification: AbstractCultPurification,
    pub sacrifices: Vec<SacrificeOffering>,
    pub temple_building: CommunalTempleBuilding,
    pub certainty_claim: String,
}

impl CultAndSacrifice {
    /// Confirms that every sacrificial act presupposes the deity's own prior
    /// implicit self-relinquishment into natural existence (`VII.70`).
    pub fn presupposes_divine_self_sacrifice(&self) -> bool {
        !self.sacrifices.is_empty()
            && self
                .sacrifices
                .iter()
                .all(|s| s.deity_already_implicitly_sacrificed_self)
    }
}

impl DeterminateNegation for CultAndSacrifice {
    type Negated = MysteriesOfCeresAndBacchus;

    fn determinate_negate(self) -> Self::Negated {
        MysteriesOfCeresAndBacchus {
            natural_religion: self.natural_religion,
            preserved_cult: Moment::preserve(
                "CultAndSacrifice",
                AnUndFuerSich::new(
                    "Cultic reconciliation of free ethical people with its recognized god",
                ),
            ),
            earth_spirit: EarthSpiritMetamorphosis {
                ceres_bread_feminine_nurturing: AnSich::new(
                    "Quietly efficacious nurturing substance — Ceres' bread and maternal yearning",
                ),
                bacchus_wine_masculine_ferment: FuerSich::new(
                    "Spirited ferment, self-driving force of self-conscious being — Bacchus' wine",
                ),
                bacchic_frenzy_roaming_females: true,
            },
            mystery_is_open_enjoyment: true,
            is_mystery_of_flesh_and_blood: false,
            certainty_claim:
                "The god is immediately disclosed in the living enjoyment of bread and wine and Bacchic enthusiasm"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for CultAndSacrifice {
    const NAME: &'static str = "VII.B.a (3) Abstract Artwork: Cult, Sacrifice & Temple-Building";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 64, 73, 466, 470);

    type Certainty = String;
    type Truth = MysteriesOfCeresAndBacchus;
    type Contradiction = CultContradiction;
    type Next = MysteriesOfCeresAndBacchus;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(CultContradiction::ObjectiveWorshipTurnsIntoLivingSelfDwelling)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Reconciliation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Abstract Artwork sublates into VII.B.b Living Artwork: the god enters the living body in the Mysteries of Ceres and Bacchus",
        );

        self.determinate_negate()
    }
}

impl Sublate<MysteriesOfCeresAndBacchus> for CultAndSacrifice {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> MysteriesOfCeresAndBacchus {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.b Living Artwork — 1. Mysteries of Ceres & Bacchus (VII.74–80 [M470–M472])
// ---------------------------------------------------------------------------

/// Metamorphosis of the earth-spirit into food and drink (`VII.77–79 [M471–M472]`):
/// - **Ceres (Bread)**: quietly efficacious feminine principle of nurturing and
///   silent maternal yearning in the world above.
/// - **Bacchus (Wine)**: masculine spirited ferment, self-driving force of
///   self-conscious being erupting into the unrestrained Bacchic frenzy of
///   roaming reveling females.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarthSpiritMetamorphosis {
    pub ceres_bread_feminine_nurturing: AnSich<&'static str>,
    pub bacchus_wine_masculine_ferment: FuerSich<&'static str>,
    pub bacchic_frenzy_roaming_females: bool,
}

/// Immanent contradiction of **Mysteries of Ceres and Bacchus** (`VII.79–81, 83`):
/// 1. Only immediate nature-spirit is disclosed — *"the mystery of bread and
///    wine isn't yet the mystery of flesh and blood"* (`VII.80`).
/// 2. In Bacchic enthusiasm/frenzy the self is utterly *beside itself*,
///    muzzy-headed and erratic, requiring moderation into clear living form
///    (the Olympic Athlete, `VII.81`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BacchicContradiction {
    /// `VII.80–81, 83`: Bread/wine discloses only nature-spirit, not flesh/blood,
    /// and Bacchic frenzy leaves the self utterly beside itself without stable form.
    FormlessIntoxicationBesideItself {
        only_nature_spirit_not_flesh_and_blood: bool,
    },
}

impl fmt::Display for BacchicContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "The mystery of bread and wine isn't yet the mystery of flesh and blood: Bacchic \
             enthusiasm leaves self-consciousness muzzy-headed and beside itself, requiring \
             moderation into a clear, fully formed living corporeality (the Olympic Athlete)"
        )
    }
}

/// **VII.B.b (1) Mysteries of Ceres and Bacchus** (`VII.74–80`, `[M470–M472]`):
/// the satisfied nocturnal self openly enjoying unity with nature-spirit in
/// bread, wine, and Bacchic frenzy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MysteriesOfCeresAndBacchus {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_cult: Moment<AnUndFuerSich<&'static str>>,
    pub earth_spirit: EarthSpiritMetamorphosis,
    /// `VII.78 [M471–M472]`: "the mystical consists neither in the concealing of
    /// a secret nor in ignorance, but rather in the self's knowing itself to be
    /// one with divinity, which is thus manifest."
    pub mystery_is_open_enjoyment: bool,
    /// `VII.80 [M472]`: Explicitly `false` — bread & wine is not yet flesh & blood!
    pub is_mystery_of_flesh_and_blood: bool,
    pub certainty_claim: String,
}

impl DeterminateNegation for MysteriesOfCeresAndBacchus {
    type Negated = OlympicAthlete;

    fn determinate_negate(self) -> Self::Negated {
        OlympicAthlete {
            natural_religion: self.natural_religion,
            preserved_bacchic_inwardness: Moment::preserve(
                "BacchicEnthusiasm",
                self.earth_spirit.bacchus_wine_masculine_ferment,
            ),
            festival_in_humankinds_own_honor: true,
            torch_bearer_present: true,
            resplendent_warrior_awarded_garland: true,
            living_statue_exteriority: FuerAnderes::new(
                "Animated living sculpture uniting physical strength and beauty — clear yet mute",
            ),
            local_national_accents_shed: true,
            certainty_claim:
                "The Olympic athlete replaces stone statuary as the living corporeal pinnacle of human perfection"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for MysteriesOfCeresAndBacchus {
    const NAME: &'static str = "VII.B.b (1) Living Artwork: Mysteries of Ceres and Bacchus";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 74, 80, 470, 472);

    type Certainty = String;
    type Truth = OlympicAthlete;
    type Contradiction = BacchicContradiction;
    type Next = OlympicAthlete;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(BacchicContradiction::FormlessIntoxicationBesideItself {
            only_nature_spirit_not_flesh_and_blood: !self.is_mystery_of_flesh_and_blood,
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Unrestrained Bacchic frenzy moderates into clear, living corporeal beauty: the Olympic Athlete",
        );

        self.determinate_negate()
    }
}

impl Sublate<OlympicAthlete> for MysteriesOfCeresAndBacchus {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> OlympicAthlete {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.b Living Artwork — 2. Olympic Athlete (VII.81–84 [M472–M474])
// ---------------------------------------------------------------------------

/// Immanent contradiction of **The Olympic Athlete / Resplendent Warrior**
/// (`VII.83–84 [M473–M474]`):
/// Bacchic enthusiasm is inwardness utterly beside itself (erratic verbal
/// stumbles), while athletic beauty is clear-headed presence *all on the
/// outside* (mute exteriority). Integrating Bacchic inwardness with athletic
/// clarity requires clear, universal **Speech** — **VII.B.c Spiritual Artwork**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AthleteContradiction {
    /// `VII.83–84`: Corporeal beauty puts spiritual being all on the outside
    /// and remains mute; only universal shared speech balances inwardness and clarity.
    MuteCorporealExteriorityNeedsUniversalSpeech,
}

impl fmt::Display for AthleteContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "In Bacchic frenzy the self is beside itself, while in the Olympic athlete spiritual \
             being is all on the outside and mute; shedding local particularity, Living Artwork \
             demands clear, universal Speech uniting inwardness and outer presence (Spiritual Artwork)"
        )
    }
}

/// **VII.B.b (2) The Olympic Athlete / Resplendent Warrior** (*schöner Krieger*,
/// `VII.81–84`, `[M472–M474]`):
/// humankind celebrates a festival in its own honor, rising from torch-bearers
/// to an animated living statue of strength and beauty crowned with the garland,
/// putting aside local national accents in favor of common human universality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlympicAthlete {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_bacchic_inwardness: Moment<FuerSich<&'static str>>,
    pub festival_in_humankinds_own_honor: bool,
    pub torch_bearer_present: bool,
    pub resplendent_warrior_awarded_garland: bool,
    pub living_statue_exteriority: FuerAnderes<&'static str>,
    /// `VII.84 [M474]`: Puts aside particular local accents of nature in favor of
    /// what human existence has in common.
    pub local_national_accents_shed: bool,
    pub certainty_claim: String,
}

/// Internal handoff token from **VII.B.b Living Artwork** (`VII.84`) into
/// **VII.B.c Spiritual Artwork** (`VII.85`), uniting Bacchic inwardness and
/// athletic pan-Hellenic clarity in the element of universal **Speech**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivingArtOutcome {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub bacchic_inwardness: Moment<FuerSich<&'static str>>,
    pub athletic_universality: Moment<FuerAnderes<&'static str>>,
    pub universal_speech_element: AnUndFuerSich<String>,
}

impl DeterminateNegation for OlympicAthlete {
    type Negated = LivingArtOutcome;

    fn determinate_negate(self) -> Self::Negated {
        LivingArtOutcome {
            natural_religion: self.natural_religion,
            bacchic_inwardness: self.preserved_bacchic_inwardness,
            athletic_universality: Moment::preserve(
                "OlympicAthlete",
                self.living_statue_exteriority,
            ),
            universal_speech_element: AnUndFuerSich::new(
                "Clear, universal speech uniting Bacchic inwardness with athletic clarity across all peoples"
                    .to_string(),
            ),
        }
    }
}

impl ShapeOfConsciousness for OlympicAthlete {
    const NAME: &'static str = "VII.B.b (2) Living Artwork: Olympic Athlete (Resplendent Warrior)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 81, 84, 472, 474);

    type Certainty = String;
    type Truth = LivingArtOutcome;
    type Contradiction = AthleteContradiction;
    type Next = LivingArtOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(AthleteContradiction::MuteCorporealExteriorityNeedsUniversalSpeech)
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Pan-Hellenic festival sheds local particularity and ascends into clear, universal Speech -> VII.B.c Spiritual Artwork",
        );

        self.determinate_negate()
    }
}

impl Sublate<LivingArtOutcome> for OlympicAthlete {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> LivingArtOutcome {
        self.experience(trace)
    }
}

/// Runs the complete dialectical movement of **VII.B Intro, VII.B.a Abstract
/// Artwork, and VII.B.b Living Artwork** (`VII.43–84`, `[M458–M474]`).
pub fn run(
    input: NaturalReligionOutcome,
    trace: &mut PhenomenologicalTrace,
) -> LivingArtOutcome {
    let birth = ArtReligionBirth::emerge_from(input);
    let statue = birth.sublate(trace);
    let hymn_oracle = statue.sublate(trace);
    let cult = hymn_oracle.sublate(trace);
    let mysteries = cult.sublate(trace);
    let athlete = mysteries.sublate(trace);
    athlete.sublate(trace)
}

/// Paragraph coverage for **VII.B Intro, VII.B.a Abstract Artwork & VII.B.b
/// Living Artwork** (`VII.43–84`, `[M458–M474]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.B Art-Religion Intro: Free Ethical People & Night of Betrayed Substance",
            rust_module: "natural_and_art::abstract_and_living_art",
            citation: Citation::new(BookPart::Ch7Religion, 43, 49, 458, 461),
            core_concepts: &[
                "Free Ethos-Based People",
                "Collapse of Ethical Trust into Emancipated Individuality",
                "Night in Which Substance Was Betrayed into Subject",
                "Artist as Vessel of Anguish Mastering Pathos",
            ],
        },
        SectionCoverage {
            heading: "VII.B.a Abstract Artwork: Statue, Temple & Vanquished Titans",
            rust_module: "natural_and_art::abstract_and_living_art",
            citation: Citation::new(BookPart::Ch7Religion, 50, 56, 461, 464),
            core_concepts: &[
                "Temple Architecture with Incommensurable Curves",
                "Olympian Statue Purged of Animality",
                "Vanquished Titans Banished to Outer Boundaries",
                "Artist's Restless Toil vs Lifeless Stone & Admiring Crowd",
            ],
        },
        SectionCoverage {
            heading: "VII.B.a Abstract Artwork: Speech as Higher Element — Hymn and Oracle",
            rust_module: "natural_and_art::abstract_and_living_art",
            citation: Citation::new(BookPart::Ch7Religion, 57, 63, 464, 466),
            core_concepts: &[
                "Hymn as General Contagion & Soul Existing as Soul",
                "Alien Utterance of the Oracle",
                "Antigone's Unwritten Eternal Laws",
                "Socrates' Daimon, Birds/Trees/Vapors, Dice & Deliberation",
                "Ephemeral Time-Bound Speech vs Static Statuary",
            ],
        },
        SectionCoverage {
            heading: "VII.B.a Abstract Artwork: The Cult (Kultus), Sacrifice & Temple-Building",
            rust_module: "natural_and_art::abstract_and_living_art",
            citation: Citation::new(BookPart::Ch7Religion, 64, 73, 466, 470),
            core_concepts: &[
                "Abstract Cult Purification (Washing & White Garments)",
                "Animal (Higher Law) & Fruit (Lower Law) Sacrifice",
                "Deity's Prior Implicit Self-Sacrifice",
                "Joyous Feast Cheating Bare Negation",
                "Communal Temple-Building Redounding to Human Splendor",
            ],
        },
        SectionCoverage {
            heading: "VII.B.b Living Artwork: Mysteries of Ceres & Bacchus and Bacchic Frenzy",
            rust_module: "natural_and_art::abstract_and_living_art",
            citation: Citation::new(BookPart::Ch7Religion, 74, 80, 470, 472),
            core_concepts: &[
                "Cultic Art-Religion vs Despotic Abyssal Light",
                "Ceres (Bread, Feminine Nurturing) & Bacchus (Wine, Masculine Ferment)",
                "Mystical as Open Enjoyment of Unity with Divinity",
                "Bacchic Frenzy of Roaming Reveling Females",
                "Bread and Wine Not Yet Flesh and Blood",
            ],
        },
        SectionCoverage {
            heading: "VII.B.b Living Artwork: Olympic Athlete (Resplendent Warrior) & Universal Speech",
            rust_module: "natural_and_art::abstract_and_living_art",
            citation: Citation::new(BookPart::Ch7Religion, 81, 84, 472, 474),
            core_concepts: &[
                "Festival Humankind Celebrates in Its Own Honor",
                "Torch-Bearer & Animated Living Statue Awarded Garland",
                "Imbalance of Bacchic Ecstasy vs Mute Corporeal Clarity",
                "Shedding Local Accents for Universal Speech",
            ],
        },
    ]
}

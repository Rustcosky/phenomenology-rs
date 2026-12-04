//! **VI.B. Self-Estranged Spirit: Culture** (Intro `VI.78–85`, `[M321–M323]`),
//! **VI.B.1. The World of Self-Estranged Spirit** (`VI.86`, `[M323]`), and
//! **VI.B.1.a. Culture and Its Realm of Actuality** (`VI.87–147`, `[M324–M348]`).
//!
//! Having collapsed in Roman Legal Status (*Rechtszustand*, `VI.69–77`) into
//! myriad alienated atomic persons ruled by an unbridled Master of the World,
//! Spirit discovers that this alien world is its own negative creation: it
//! comes to exist only through self-consciousness externalizing (*Entäußerung*)
//! its natural immediacy (`VI.79–80`).
//!
//! Unlike immediate Ethical Substance, Self-Estranged Spirit splits into a
//! **dualized world** (`VI.81–86`):
//! 1. The **world of actuality** (*Welt der Wirklichkeit* — Culture / *Bildung*),
//!    where individuality gains reality and status solely by self-abnegation into
//!    universal powers (**State Power** and **Wealth**).
//! 2. The **world of pure consciousness** (*Welt des reinen Bewußtseins*),
//!    a "beyond" constructed in flight from the actual world, which bifurcates
//!    into **Faith** (*Glauben*) and **Pure Insight** (*reine Einsicht*).
//!
//! Within Culture's realm of actuality (`VI.87–147`), consciousness traverses:
//! - Acculturation (*Bildung*) out of natural immediacy and Diderot's critique
//!   of uncultivated *"sort of"* mediocrity (*espèce*, `VI.87–94`);
//! - Elemental articulation (Air, Water, Fire, Earth), Good vs. Bad, State Power
//!   vs. Wealth, twofold judgment, and **Noble** (*edelmütig*) vs. **Base**
//!   (*niederträchtig*) consciousness (`VI.95–109`);
//! - The **Heroism of Service**, the proud vassal's **Counsel**, and the
//!   breakthrough of **Speech** (*Sprache*) as the pure `I` existing as `I`
//!   (`VI.110–115`);
//! - The **Heroism of Flattery** (*Heroismus der Schmeichelei*), raising the
//!   **Monarch** via his exclusive **Name** to absolute sovereignty — only to
//!   invert State Power into **Wealth** and Noble into Base (`VI.116–125`);
//! - The dialectic of **Wealth** — client abjectness and indignation (*Empörung*)
//!   confronting benefactor arrogance (*Übermut*) poised on the abyss (`VI.126–136`);
//! - The **Language of Disruption / Torn Consciousness** (*Sprache der
//!   Zerrissenheit* — Diderot's *Rameau's Nephew*), performing the total
//!   inversion (*Verkehrung*) of every fixed predicate, outshining the staid
//!   monosyllabic ingenuous mind (*ehrliches Bewußtsein*), and discovering in
//!   the vanity of all things the pure `I` rising above its own disruption
//!   (`VI.137–147`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, FuerSich,
    LegalStatusOutcome, Moment, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness,
    Syllogism, TransitionKind,
};

/// Diderot's epithet for uncultivated, merely "intended" particularity (`VI.90` `[M325]`).
pub const ESPECE_EPITHET: &str =
    "espèce: the most appalling of epithets, connotes mediocrity and the highest degree of contempt";

/// Diderot's portrait of the Torn Consciousness's polyphonic discourse in *Rameau's Nephew*
/// (`VI.141` `[M345]`).
pub const RAMEAU_THIRTY_ARIAS: &str =
    "thirty intermingled arias (Italian, French, tragic, comic), sounding the pits of hell in deep bass and rising into piping falsetto";

// ---------------------------------------------------------------------------
// VI.B Intro & VI.B.1 Intro: The Dualized World of Self-Estranged Spirit (VI.78–86)
// ---------------------------------------------------------------------------

/// The two opposed yet mutually dependent realms of Self-Estranged Spirit
/// (`VI.81–86`, `[M321–M323]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstrangedRealm {
    /// Actual reality (*Welt der Wirklichkeit*): the world of Culture (*Bildung*)
    /// where self-consciousness is actual and its own object in alienated form.
    ActualityOfCulture,
    /// Pure consciousness (*Welt des reinen Bewußtseins*): the "beyond" erected
    /// in flight from actuality, splitting internally into Faith and Pure Insight.
    PureConsciousnessBeyond,
}

/// Structural comparison showing why Self-Estranged Spirit differs from the
/// immediate equilibrium of Ethical Substance (`VI.78–82`, `[M321–M322]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoubleWorldOfEstrangement {
    /// Preserved outcome of Roman Legal Status (`VI.69–77`).
    pub legal_status: Moment<LegalStatusOutcome>,
    /// True in Ethical Life, false here: nothing has an indwelling spirit grounded
    /// directly within itself (`VI.82`).
    pub indwelling_spirit_present: bool,
    /// Equilibrium is sustained only through mutual estrangement between the two worlds.
    pub equilibrium_through_estrangement: bool,
    /// Faith here is *flight* from actuality rather than true Religion in and for itself (`VI.86`).
    pub pure_consciousness_is_flight_not_religion: bool,
    /// Both moments of pure consciousness — Faith and Conception (Pure Insight) —
    /// enter upon the scene concomitantly (`VI.86`).
    pub faith_and_conception_concomitant: bool,
}

impl DoubleWorldOfEstrangement {
    /// Enters VI.B from VI.A's [`LegalStatusOutcome`], witnessing how the
    /// self's own negative alienation organizes the raging elements of abstract
    /// legal right into a dualized spiritual world (`VI.78–86`, `[M321–M323]`).
    pub fn arise_from_legal_status(
        legal: LegalStatusOutcome,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let excess = legal.lord_of_the_world_excess.clone();
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 78, 86, 321, 323),
            TransitionKind::Externalization,
            "VI.B Self-Estranged Spirit (Double World)",
            format!(
                "Atomic personhood confronts an alien external world forged in legal-right havoc ({excess})"
            ),
            "Nothing here has an indwelling spirit; each moment receives its reality from an alien other, splitting into Actuality (Culture) and Pure Consciousness (Faith & Conception)",
            "Self-abnegation becomes the negative soul organizing a dualized spiritual world whose actuality is Culture (Bildung)",
        );

        Self {
            legal_status: Moment::preserve("LegalStatusOutcome", legal),
            indwelling_spirit_present: false,
            equilibrium_through_estrangement: true,
            pure_consciousness_is_flight_not_religion: true,
            faith_and_conception_concomitant: true,
        }
    }

    /// Identifies the opposite realm into which every moment of either world
    /// immediately refers (`VI.81–82`).
    pub const fn estranged_counterpart(realm: EstrangedRealm) -> EstrangedRealm {
        match realm {
            EstrangedRealm::ActualityOfCulture => EstrangedRealm::PureConsciousnessBeyond,
            EstrangedRealm::PureConsciousnessBeyond => EstrangedRealm::ActualityOfCulture,
        }
    }
}

// ---------------------------------------------------------------------------
// Acculturation (Bildung) vs. Natural Immediacy & Espèce (VI.87–94)
// ---------------------------------------------------------------------------

/// Raw natural individuality prior to acculturation (`AnSich`, `VI.88–90`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalCharacter {
    /// Idiosyncratic natural temperament or innate inclination.
    pub natural_quirk: String,
    /// Quantitative force of will (which reduces to insignificance in Culture, `VI.89`).
    pub native_will_intensity: u8,
}

/// Evaluation of an individual who refuses self-abnegation and clings to
/// natural particularity as his purpose (`VI.89–90`, `[M324–M325]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndividualityStatus {
    /// Merely "intended" particularity — interchangeably mediocre (`espèce`, `VI.90`).
    IntendedEspece {
        epithet: &'static str,
        has_staying_power: bool,
    },
    /// Cultivated universality achieved by abnegating natural immediacy (`VI.88–89`).
    CultivatedUniversal {
        degree_of_cultivation: u8,
        equals_reality_and_power: bool,
    },
}

/// The process of **Acculturation** (*Bildung*, `VI.87–94`, `[M324–M326]`):
/// individuality counts for something and acquires actuality *only* insofar as
/// it alienates its natural self and conforms to universal substance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acculturation;

impl Acculturation {
    /// Evaluates raw natural immediacy without self-abnegation: yields merely
    /// an interchangeable `"sort of"` individuality — Diderot's *espèce* (`VI.90`).
    pub fn evaluate_uncultivated(natural: &AnSich<NaturalCharacter>) -> IndividualityStatus {
        let _ = natural.implicit();
        IndividualityStatus::IntendedEspece {
            epithet: ESPECE_EPITHET,
            has_staying_power: false,
        }
    }

    /// Performs move-enforced *Entäußerung* (self-abnegation of natural being):
    /// consumes [`AnSich<NaturalCharacter>`] and produces universalized,
    /// actually cultivated selfhood (`FuerAnderes`, `VI.88–92`).
    ///
    /// Notice Hegel's paradox (`VI.92`): what appears as the individual's power
    /// to master the alien world is the very self-abnegation that makes culture's
    /// substance itself real!
    pub fn cultivate(
        natural: AnSich<NaturalCharacter>,
        degree_of_cultivation: u8,
    ) -> FuerAnderes<IndividualityStatus> {
        natural.externalize(move |_raw| IndividualityStatus::CultivatedUniversal {
            degree_of_cultivation: degree_of_cultivation.max(1),
            equals_reality_and_power: true,
        })
    }
}

// ---------------------------------------------------------------------------
// Elemental Substance, Good/Bad, State Power/Wealth, Noble vs. Base (VI.95–109)
// ---------------------------------------------------------------------------

/// Nature's four universal elements mapped onto Spirit's articulated cultural
/// world (`VI.95`, `[M326–M327]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementalSpiritualApportionment {
    /// **Air**: permanent, pervasive, transparent — self-inhering universal
    /// substance (State Power / Good).
    AirEnduringSubstance,
    /// **Water**: ever offered up and self-sacrificing — self-oriented mode
    /// placed at the disposal of individuals (Wealth / Bad).
    WaterSelfSacrificing,
    /// **Fire**: animating unity, ever dissolving oppositeness even as simplicity
    /// bifurcates within it — self-conscious subject.
    FireAnimatingSubject,
    /// **Earth**: tight nexus, subject of departure and return — the total
    /// reintegrated world of Spirit.
    EarthTotalNexus,
}

/// The two pure-consciousness thoughts into which culture's substance initially
/// polarizes (`VI.97`, `[M327]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PureThoughtValue {
    /// **The Good** (*das Gute*): self-consistent, immutable, universal essence.
    Good,
    /// **The Bad** (*das Schlechte*): passive, self-sacrificing dissolution
    /// serving singular self-orientedness.
    Bad,
}

impl PureThoughtValue {
    /// Direct inversion (*Verkehrung*) of fixed evaluative labels (`VI.93`, `VI.139`).
    pub const fn invert(self) -> Self {
        match self {
            Self::Good => Self::Bad,
            Self::Bad => Self::Good,
        }
    }
}

/// The two objective spiritual powers in reality-oriented consciousness
/// (`VI.98–100`, `[M327–M328]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActualSpiritualPower {
    /// **State Power** (*Staatsmacht*): public achievement, bedrock of common life.
    StatePower,
    /// **Wealth** (*Reichtum*): "thousand-handed provider" (`VI.104`) — passive in
    /// itself, yet universally produced by the labor of all and dispersed for the
    /// enjoyment of all (`VI.100`).
    Wealth,
}

impl ActualSpiritualPower {
    /// Shows how each objective power implicitly turns into its opposite
    /// (`VI.99–100`, `VI.124`, `VI.139`).
    pub const fn implicit_opposite(self) -> Self {
        match self {
            Self::StatePower => Self::Wealth,
            Self::Wealth => Self::StatePower,
        }
    }

    /// Demonstrates Hegel's Adam-Smithian / dialectical insight on Wealth (`VI.100`):
    /// even when an individual supposes he acts purely from "self-interest",
    /// in laboring and enjoying he works for all and all work for him; private
    /// self-interest is incapable of acting solely for itself.
    pub const fn is_inherently_universal(self) -> bool {
        match self {
            Self::StatePower | Self::Wealth => true,
        }
    }
}

/// The two one-sided standards used by judging consciousness (`VI.102–106`, `[M329–M331]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JudgmentCriterion {
    /// Judging solely by **Being-for-self** (*Fürsichsein*, `VI.104`):
    /// State Power represses individuality (Bad); Wealth provides enjoyment (Good).
    BeingForSelf,
    /// Judging solely by **Being-in-itself** (*Ansichsein*, `VI.105`):
    /// State Power embodies law and vital structure (Good); Wealth gives only
    /// fleeting solitary pleasure (Bad).
    BeingInItself,
}

/// Result of comparing an objective power against consciousness's criterion (`VI.103–106`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PowerJudgment {
    pub power: ActualSpiritualPower,
    pub criterion: JudgmentCriterion,
    pub compatible: bool,
    pub verdict: PureThoughtValue,
}

impl PowerJudgment {
    /// Executes the twofold judgment of `VI.104–105`, showing how the meanings of
    /// `Good` and `Bad` completely reverse depending on which criterion is applied.
    pub const fn judge(power: ActualSpiritualPower, criterion: JudgmentCriterion) -> Self {
        let compatible = matches!(
            (power, criterion),
            (ActualSpiritualPower::Wealth, JudgmentCriterion::BeingForSelf)
                | (
                    ActualSpiritualPower::StatePower,
                    JudgmentCriterion::BeingInItself
                )
        );
        let verdict = if compatible {
            PureThoughtValue::Good
        } else {
            PureThoughtValue::Bad
        };
        Self {
            power,
            criterion,
            compatible,
            verdict,
        }
    }
}

/// The two realistic orientations of consciousness that internalize both
/// standards of judgment (`VI.106–108`, `[M331–M332]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsciousnessOrientation {
    /// **Noble Consciousness** (*edelmütiges Bewußtsein*, `VI.107`): relates
    /// *consonantly* to both State Power (obedience & inner respect) and Wealth
    /// (gratitude to a benefactor).
    Noble,
    /// **Base / Ignoble Consciousness** (*niederträchtiges Bewußtsein*, `VI.108`):
    /// relates *incompatibly* to both — detests sovereign power (two-faced
    /// compliance, ever primed for revolt) and despises fleeting wealth even
    /// while loving its enjoyment.
    Base,
}

impl ConsciousnessOrientation {
    /// Inversion of Noble and Base revealed through flattery, wealth, and
    /// disruption (`VI.125`, `VI.131`, `VI.139`).
    pub const fn invert(self) -> Self {
        match self {
            Self::Noble => Self::Base,
            Self::Base => Self::Noble,
        }
    }

    /// Evaluates whether this orientation views `power` with inner consonance.
    pub const fn views_consonantly(self, _power: ActualSpiritualPower) -> bool {
        match self {
            Self::Noble => true,
            Self::Base => false,
        }
    }
}

// ---------------------------------------------------------------------------
// Heroism of Service, Counsel, and Speech as Pure Self (VI.110–115)
// ---------------------------------------------------------------------------

/// Contradiction of the **Heroism of Service** (*Heroismus des Dienstes*, `VI.110–114`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceContradiction {
    pub state_power_lacks_will: bool,
    pub vassal_retains_private_will: bool,
    pub counsel_suspect_and_ambiguous: bool,
    pub summary: &'static str,
}

impl fmt::Display for ServiceContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **Heroism of Service** (*Heroismus des Dienstes*, `VI.110–114`, `[M332–M335]`):
/// the proud vassal voluntarily sacrifices property and factual existence for
/// the common weal, yet survives mortal peril with his private self-will intact,
/// imparting ambiguous **Counsel** (*Rat*) while hovering on the edge of
/// ignoble rebellion (`VI.113`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroismOfService {
    pub double_world: Moment<DoubleWorldOfEstrangement>,
    pub orientation: ConsciousnessOrientation,
    pub certainty_claim: String,
    pub factual_existence_sacrificed: bool,
    pub pure_self_will_sacrificed: bool,
    pub state_has_deciding_will: bool,
}

impl HeroismOfService {
    /// Enters the Heroism of Service after twofold judging passes over into
    /// syllogistic mediation (`VI.109–112`).
    pub fn enter(double_world: DoubleWorldOfEstrangement) -> Self {
        Self {
            double_world: Moment::preserve("DoubleWorldOfEstrangement", double_world),
            orientation: ConsciousnessOrientation::Noble,
            certainty_claim: "Civic virtue sacrifices property and existence in proud service and counsel for the common weal".to_string(),
            factual_existence_sacrificed: true,
            pure_self_will_sacrificed: false,
            state_has_deciding_will: false,
        }
    }

    /// Offers the proud vassal's **Counsel** (*Rat*, `VI.112–113`): because the
    /// vassal has survived mortal peril and retained his inner estate-will, his
    /// counsel about "what's best for all" remains equivocal and suspect.
    pub fn offer_counsel(&self, advice: &str) -> (&'static str, String) {
        (
            "Ambiguous estate-counsel masking retained private will",
            format!("Vassal counsel ('{advice}') preserves standoffish reserve"),
        )
    }
}

/// Medium of externalization contrasted in Hegel's philosophy of **Speech**
/// (`VI.115`, `[M335–M336]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExternalizationMedium {
    /// Action or physiognomic expression: inarticulate, conveys too much and
    /// too little, leaving a soulless residue from which the `I` withdraws.
    ActionOrPhysiognomy,
    /// **Speech / Language** (*Sprache*): pure `I` existentially present as `I`,
    /// evanescing as soon as heard — contagion uniting speaker and listener as
    /// universal self-consciousness.
    Speech,
}

/// **Speech** (*Sprache*) as the living middle term (*Mitte*) where the pure
/// `I` externalizes itself completely yet sustains itself precisely in vanishing
/// (`VI.115`, `[M335–M336]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechAsPureSelf {
    pub utterance: String,
    pub heard_as_contagion: bool,
    pub persists_by_vanishing: bool,
}

impl SpeechAsPureSelf {
    /// Utters the pure `I` into the universal element of language (`VI.115`).
    pub fn utter(utterance: impl Into<String>) -> Self {
        Self {
            utterance: utterance.into(),
            heard_as_contagion: true,
            persists_by_vanishing: true,
        }
    }

    /// Tests whether a given externalization medium captures the pure `I`
    /// without allowing hidden private reservation (`VI.115`).
    pub const fn captures_pure_i(medium: ExternalizationMedium) -> bool {
        matches!(medium, ExternalizationMedium::Speech)
    }
}

impl ShapeOfConsciousness for HeroismOfService {
    const NAME: &'static str = "Heroism of Service (Proud Vassal & Counsel)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 110, 115, 332, 336);

    type Certainty = String;
    type Truth = SpeechAsPureSelf;
    type Contradiction = ServiceContradiction;
    type Next = HeroismOfFlattery;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.pure_self_will_sacrificed || !self.state_has_deciding_will {
            Comparison::Contradiction(ServiceContradiction {
                state_power_lacks_will: !self.state_has_deciding_will,
                vassal_retains_private_will: !self.pure_self_will_sacrificed,
                counsel_suspect_and_ambiguous: true,
                summary: "Surviving mortal peril leaves the proud vassal's private will unsacrificed and state power without a deciding self; only Speech alienates the pure I while sustaining it",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "Silent service and equivocal counsel sublate into Speech as pure self present as self, transforming the Heroism of Service into the Heroism of Flattery",
        );

        HeroismOfFlattery::from_service(self)
    }
}

// ---------------------------------------------------------------------------
// Heroism of Flattery, Monarch's Exclusive Name, Reversal into Wealth (VI.116–125)
// ---------------------------------------------------------------------------

/// The exclusive **Name** (*Name*) bestowed by noble flattery upon the Monarch
/// (`VI.120–122`, `[M337–M338]`), elevating singular individuality to an
/// exclusive, peerless atom (*"L'état c'est moi"*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonarchName {
    pub title: String,
    pub exclusive_peerless_atom: bool,
    pub throne_ringed_by_nobles_as_diadem: bool,
}

/// Contradiction of the **Heroism of Flattery** (`VI.123–125`, `[M338–M339]`):
/// absolute monarchy turns out to be a self-alienated autonomy whose actual
/// substance passes into the nobility's hands as **Wealth**, leaving the
/// monarch an empty title and collapsing Noble into Base!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatteryReversalContradiction {
    pub monarch_reduced_to_empty_title: bool,
    pub state_power_inverted_into_wealth: bool,
    pub noble_collapsed_into_base: bool,
    pub summary: &'static str,
}

impl fmt::Display for FlatteryReversalContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **Heroism of Flattery** (*Heroismus der Schmeichelei*, `VI.116–125`, `[M336–M339]`):
/// the syllogistic mediation in which nobles' praise-filled speech infuses
/// abstract State Power with a singular deciding self (the absolute Monarch),
/// only to invert State Power into Wealth and Noble into Base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroismOfFlattery {
    pub service: Moment<HeroismOfService>,
    pub syllogism: Syllogism<ActualSpiritualPower, SpeechAsPureSelf, ConsciousnessOrientation>,
    pub monarch: MonarchName,
    pub certainty_claim: String,
}

impl HeroismOfFlattery {
    /// Constructs the Heroism of Flattery via the syllogism uniting State Power
    /// and Noble Consciousness through the middle term of Flattery-Speech (`VI.116–122`).
    pub fn from_service(service: HeroismOfService) -> Self {
        let speech = SpeechAsPureSelf::utter(
            "Sire, Your exclusive Name is the sole omnipotent will of the State",
        );
        let monarch = MonarchName {
            title: "Louis XIV / Sovereign Monarch (Exclusive Singular Name)".to_string(),
            exclusive_peerless_atom: true,
            throne_ringed_by_nobles_as_diadem: true,
        };
        Self {
            service: Moment::preserve("HeroismOfService", service),
            syllogism: Syllogism::new(
                ActualSpiritualPower::StatePower,
                speech,
                ConsciousnessOrientation::Noble,
            ),
            monarch,
            certainty_claim: "Flattery elevates State Power into the absolute Monarch while securing noble honor in quid-pro-quo service".to_string(),
        }
    }

    /// Executes the syllogism of `VI.122–125`, revealing the inversion behind
    /// absolute monarchy: the monarch becomes an adventitious empty title at the
    /// mercy of stronger wills, State Power passes into Wealth, and Noble
    /// consciousness becomes indistinguishable from Base consciousness.
    pub fn enact_power_to_wealth_inversion(&self) -> (ActualSpiritualPower, ConsciousnessOrientation) {
        (
            self.syllogism.universal.implicit_opposite(),
            self.syllogism.singular.invert(),
        )
    }
}

impl ShapeOfConsciousness for HeroismOfFlattery {
    const NAME: &'static str = "Heroism of Flattery (Absolute Monarchy -> Wealth)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 116, 125, 336, 339);

    type Certainty = String;
    type Truth = (ActualSpiritualPower, ConsciousnessOrientation);
    type Contradiction = FlatteryReversalContradiction;
    type Next = WealthDependencyDialectic;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let (inverted_power, inverted_orientation) = self.enact_power_to_wealth_inversion();
        if inverted_power == ActualSpiritualPower::Wealth
            && inverted_orientation == ConsciousnessOrientation::Base
        {
            Comparison::Contradiction(FlatteryReversalContradiction {
                monarch_reduced_to_empty_title: true,
                state_power_inverted_into_wealth: true,
                noble_collapsed_into_base: true,
                summary: "Flattery transfers actual state power into noble self-interest as Wealth, reducing the Monarch to an empty title and dissolving the distinction between Noble and Base",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        let (power, orientation) = self.enact_power_to_wealth_inversion();
        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            format!(
                "State Power inverts into {power:?} and Noble consciousness merges with {orientation:?}, inaugurating the alienated dialectic of Wealth"
            ),
        );

        WealthDependencyDialectic::from_flattery(self)
    }
}

// ---------------------------------------------------------------------------
// Dialectic of Wealth: Arrogance vs. Indignation & Ignoble Flattery (VI.126–136)
// ---------------------------------------------------------------------------

/// Contradiction of the **Dialectic of Wealth** (`VI.128–136`, `[M340–M343]`):
/// the client's pure `I` is degraded into a nonperson contingent on whim,
/// breeding deep indignation, while arrogant Wealth stands blind on the brink
/// of a bottomless abyss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WealthAlienationContradiction {
    pub pure_person_is_nonperson: bool,
    pub benefactor_arrogance_buys_self_for_a_meal: bool,
    pub client_indignation_rebounds_elastically: bool,
    pub summary: &'static str,
}

impl fmt::Display for WealthAlienationContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **Dialectic of Wealth** (`VI.126–136`, `[M339–M343]`):
/// models the split between the humiliated client (abjectness + indignation,
/// finding its tongue in ignoble flattery) and the arrogant benefactor
/// imagining that *"for the price of a meal"* he has subjugated another's
/// innermost self.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WealthDependencyDialectic {
    pub flattery: Moment<HeroismOfFlattery>,
    pub client_sees_own_i_as_alien_thing: bool,
    pub benefactor_arrogance: String,
    pub client_indignation_speech: SpeechAsPureSelf,
    pub certainty_claim: String,
}

impl WealthDependencyDialectic {
    /// Arises once State Power has inverted into Wealth (`VI.126–136`).
    pub fn from_flattery(flattery: HeroismOfFlattery) -> Self {
        Self {
            flattery: Moment::preserve("HeroismOfFlattery", flattery),
            client_sees_own_i_as_alien_thing: true,
            benefactor_arrogance: "Imagines that for the price of a meal it has gained possession of another's innermost personal identity, oblivious to the bottomless abyss beneath it".to_string(),
            client_indignation_speech: SpeechAsPureSelf::utter(
                "Ignoble flattery praising an inessential benefactor while tearing its authority to shreds in sarcasm",
            ),
            certainty_claim: "Wealth dispenses universal beneficence to grateful clients in reciprocal recognition".to_string(),
        }
    }

    /// The pure `I`'s elastic rebound (`VI.130`): even while aghast at seeing
    /// itself degraded into a contingent nonperson, the self nullifies its own
    /// nullification and asserts itself in sarcastic indignation.
    pub fn elastic_rebound(&self) -> FuerSich<String> {
        FuerSich::new(
            "Pure I nullifies its degradation as nonperson, shattering Noble/Base distinctions in total conflictedness".to_string(),
        )
    }
}

impl ShapeOfConsciousness for WealthDependencyDialectic {
    const NAME: &'static str = "Dialectic of Wealth (Arrogance vs. Indignation)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 126, 136, 339, 343);

    type Certainty = String;
    type Truth = FuerSich<String>;
    type Contradiction = WealthAlienationContradiction;
    type Next = TornConsciousness;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.client_sees_own_i_as_alien_thing {
            Comparison::Contradiction(WealthAlienationContradiction {
                pure_person_is_nonperson: true,
                benefactor_arrogance_buys_self_for_a_meal: true,
                client_indignation_rebounds_elastically: true,
                summary: "In Wealth, to be a pure person is to be a total nonperson dependent on whim; client indignation meets benefactor arrogance with ignoble flattery and sarcasm",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        let rebound = self.elastic_rebound();
        trace.record(
            Self::CITATION,
            TransitionKind::Inversion,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            format!(
                "{} -> Sarcasm and the Language of Disruption (Rameau's Nephew)",
                rebound.explicit()
            ),
        );

        TornConsciousness::from_wealth_indignation(self, rebound)
    }
}

// ---------------------------------------------------------------------------
// Language of Disruption / Torn Consciousness (Rameau's Nephew, VI.137–147)
// ---------------------------------------------------------------------------

/// The four defensive moves tried by the staid, ingenuous / honest
/// consciousness (*ehrliches Bewußtsein*) against the witty Torn Consciousness
/// (`VI.141–143`, `[M345–M347]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IngenuousDefenseMove {
    /// Monosyllabic moral outrage (`"outrageous!"`, `"vulgar!"`, `VI.142`).
    MonosyllabicEpithets,
    /// Apologetic claim that the bad is merely the necessary condition of the
    /// good (`VI.142`).
    BadAsNecessaryConditionOfGood,
    /// Citing a single factual or fictional anecdote of goodness (`VI.143`).
    AnecdotalCounterexample,
    /// Demanding withdrawal from the perverted world (Diogenes in his tub or
    /// regression to a savage "state of nature and innocence", `VI.143`).
    RetreatToDiogenesOrStateOfNature,
}

/// The immanent collapse of each ingenuous defense when confronted by the
/// Torn Consciousness (`VI.142–143`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngenuousRefutation {
    pub attempted_move: IngenuousDefenseMove,
    pub outshone_by_torn_consciousness: bool,
    pub diagnosis: &'static str,
}

/// Snapshot of total cultural inversion (*Verkehrung*) performed by the
/// Torn Consciousness (`VI.138–140`, `[M343–M344]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalCulturalInversion {
    pub power_becomes: ActualSpiritualPower,
    pub wealth_becomes: ActualSpiritualPower,
    pub good_becomes: PureThoughtValue,
    pub bad_becomes: PureThoughtValue,
    pub noble_becomes: ConsciousnessOrientation,
    pub base_becomes: ConsciousnessOrientation,
    pub self_orientedness_is_self_dereliction: bool,
    pub self_alienation_is_self_preservation: bool,
}

impl TotalCulturalInversion {
    /// Executes the all-pervasive inversion of every fixed determination in pure
    /// culture (`VI.138–140`).
    pub const fn perform() -> Self {
        Self {
            power_becomes: ActualSpiritualPower::StatePower.implicit_opposite(),
            wealth_becomes: ActualSpiritualPower::Wealth.implicit_opposite(),
            good_becomes: PureThoughtValue::Good.invert(),
            bad_becomes: PureThoughtValue::Bad.invert(),
            noble_becomes: ConsciousnessOrientation::Noble.invert(),
            base_becomes: ConsciousnessOrientation::Base.invert(),
            self_orientedness_is_self_dereliction: true,
            self_alienation_is_self_preservation: true,
        }
    }
}

/// Contradiction of **Torn Consciousness / Self-Conscious Vanity** (`VI.144–147`, `[M347–M348]`):
/// knowing how to pass brilliant sarcastic judgment on every disjoint element
/// while losing comprehension of unity — yet in knowing its own vanity and
/// conflictedness, rising above it to the pure self-identical `I`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VanityOfAllThingsContradiction {
    pub judges_disjoint_elements_without_comprehension: bool,
    pub vanity_needs_vanity_of_things: bool,
    pub only_positive_object_is_pure_i: bool,
    pub summary: &'static str,
}

impl fmt::Display for VanityOfAllThingsContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// Output of **VI.B.1.a Culture and Its Realm of Actuality** (`VI.78–147`),
/// handed by move into **VI.B.1.b Faith and Pure Insight** (`VI.148–169`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CultureActualityOutcome {
    pub legal_status: Moment<LegalStatusOutcome>,
    pub torn_consciousness: Moment<TornConsciousness>,
    /// The pure self-identical `I` implicitly attained when conflicted
    /// consciousness rises above its own vanity (`VI.147`).
    pub pure_i_risen_above_disruption: FuerSich<String>,
    /// Double reflection of the vain world into pure consciousness (`VI.144`):
    /// away toward heaven (Faith) and inward in negative self-relation (Pure Insight).
    pub pure_consciousness_opened: bool,
}

/// **Torn / Conflicted Consciousness** (*zerrissenes Bewußtsein* — Diderot's
/// *Rameau's Nephew*, `VI.137–147`, `[M343–M348]`):
/// speaks the **Language of Disruption** (*Sprache der Zerrissenheit* / sarcasm),
/// inverting every fixed predicate of culture, reducing the staid honest mind
/// to monosyllables, and laughing at the vanity of all things — itself included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TornConsciousness {
    pub wealth_dialectic: Moment<WealthDependencyDialectic>,
    pub elastic_i: FuerSich<String>,
    pub inversion: TotalCulturalInversion,
    pub polyphonic_arias: &'static str,
    pub certainty_claim: String,
}

impl TornConsciousness {
    /// Arises from the indignation and elastic rebound of the Wealth dialectic (`VI.137`).
    pub fn from_wealth_indignation(
        wealth_dialectic: WealthDependencyDialectic,
        elastic_i: FuerSich<String>,
    ) -> Self {
        Self {
            wealth_dialectic: Moment::preserve("WealthDependencyDialectic", wealth_dialectic),
            elastic_i,
            inversion: TotalCulturalInversion::perform(),
            polyphonic_arias: RAMEAU_THIRTY_ARIAS,
            certainty_claim: "Spirited sarcastic wit exposes the universal humbug and inversion of all fixed cultural concepts and realities".to_string(),
        }
    }

    /// Evaluates any attempt by the staid **Ingenuous / Honest Consciousness**
    /// (*ehrliches Bewußtsein*) to resist Torn Consciousness's wit (`VI.142–143`).
    pub fn refute_ingenuous_consciousness(
        &self,
        attempt: IngenuousDefenseMove,
    ) -> IngenuousRefutation {
        let diagnosis = match attempt {
            IngenuousDefenseMove::MonosyllabicEpithets => {
                "Reduced to monosyllables ('outrageous!', 'vulgar!') that the cultured spirit already directs shamelessly at itself"
            }
            IngenuousDefenseMove::BadAsNecessaryConditionOfGood => {
                "Calling the opposite the necessary condition of the good inadvertently admits that the good is in essence its reverse and the bad is excellent"
            }
            IngenuousDefenseMove::AnecdotalCounterexample => {
                "Citing a factual or fictional anecdote reduces goodness to an isolated freakish espèce — the most caustic verdict possible"
            }
            IngenuousDefenseMove::RetreatToDiogenesOrStateOfNature => {
                "Even Diogenes in his tub depends on the world, and Spirit cannot regress from cultivated wealth to the brutish one-dimensionality of a putative 'state of nature'"
            }
        };

        IngenuousRefutation {
            attempted_move: attempt,
            outshone_by_torn_consciousness: true,
            diagnosis,
        }
    }
}

impl DeterminateNegation for TornConsciousness {
    type Negated = CultureActualityOutcome;

    /// Determinately negates self-conscious vanity (`VI.147`): when conflicted
    /// consciousness knows its own conflictedness in indignation, it has already
    /// risen above it; all substantive content becomes negative and the pure
    /// self-identical `I` opens into the realm of Pure Consciousness (Faith and
    /// Pure Insight).
    fn determinate_negate(self) -> Self::Negated {
        let legal_status = self
            .wealth_dialectic
            .get()
            .flattery
            .get()
            .service
            .get()
            .double_world
            .get()
            .legal_status
            .clone();

        CultureActualityOutcome {
            legal_status,
            torn_consciousness: Moment::preserve("TornConsciousness", self),
            pure_i_risen_above_disruption: FuerSich::new(
                "Pure self-identity of the I risen above the vanity of all cultural determinations into Pure Consciousness".to_string(),
            ),
            pure_consciousness_opened: true,
        }
    }
}

impl ShapeOfConsciousness for TornConsciousness {
    const NAME: &'static str = "Torn Consciousness (Language of Disruption / Rameau's Nephew)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 137, 147, 343, 348);

    type Certainty = String;
    type Truth = FuerSich<String>;
    type Contradiction = VanityOfAllThingsContradiction;
    type Next = CultureActualityOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(VanityOfAllThingsContradiction {
            judges_disjoint_elements_without_comprehension: true,
            vanity_needs_vanity_of_things: true,
            only_positive_object_is_pure_i: true,
            summary: "Witty vanity knows how to pass judgment on every inverted element but cannot comprehend their unity; yet knowing its own conflictedness raises the pure I above the entire actual world into Pure Consciousness",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "Self-conscious vanity laughs at the chaos of all things including itself, elevating the pure I into the nonactual realm of Pure Consciousness (Faith and Pure Insight)",
        );

        self.determinate_negate()
    }
}

/// Executes the complete dialectical arc of `VI.78–147` (`[M321–M348]`):
/// Legal Status -> Double World of Culture -> Acculturation -> Twofold Judgment
/// -> Heroism of Service -> Heroism of Flattery -> Dialectic of Wealth ->
/// Torn Consciousness (*Rameau's Nephew*) -> Pure Consciousness.
pub fn run(
    input: LegalStatusOutcome,
    trace: &mut PhenomenologicalTrace,
) -> CultureActualityOutcome {
    let double_world = DoubleWorldOfEstrangement::arise_from_legal_status(input, trace);

    // Record the acculturation & twofold-judgment movements (VI.87–109).
    let raw = AnSich::new(NaturalCharacter {
        natural_quirk: "raw idiosyncratic temperament".to_string(),
        native_will_intensity: 5,
    });
    let uncultivated = Acculturation::evaluate_uncultivated(&raw);
    let cultivated = Acculturation::cultivate(raw, 8);
    trace.record(
        Citation::new(BookPart::Ch6Spirit, 87, 94, 324, 326),
        TransitionKind::Externalization,
        "Acculturation (Bildung) and Espèce",
        format!("Uncultivated natural particularity ({uncultivated:?}) claims real individuality"),
        "Clinging to natural particularity yields only interchangeable mediocrity (espèce); individuality counts only via self-abnegation",
        format!(
            "Self-abnegation generates cultivated universality ({:?}) and the actual world of culture",
            cultivated.mediated()
        ),
    );

    let power_for_self =
        PowerJudgment::judge(ActualSpiritualPower::StatePower, JudgmentCriterion::BeingForSelf);
    let power_in_itself = PowerJudgment::judge(
        ActualSpiritualPower::StatePower,
        JudgmentCriterion::BeingInItself,
    );
    trace.record(
        Citation::new(BookPart::Ch6Spirit, 95, 109, 326, 332),
        TransitionKind::Inversion,
        "State Power, Wealth, and Noble vs. Base Judgment",
        "Pure thought fixes Good vs. Bad while judging consciousness evaluates State Power and Wealth",
        format!(
            "State Power is judged {:?} by Being-for-self yet {:?} by Being-in-itself; Noble and Base orientations leave powers as unmediated predicates",
            power_for_self.verdict, power_in_itself.verdict
        ),
        "External judging must pass over into syllogistic mediation via Heroism of Service",
    );

    let service = HeroismOfService::enter(double_world);
    let flattery = service.experience(trace);
    let wealth = flattery.experience(trace);
    let torn = wealth.experience(trace);
    torn.experience(trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.78–147` (`[M321–M348]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.B. Self-Estranged Spirit: Culture — Introduction (Dualized World)",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 78, 85, 321, 323),
            core_concepts: &[
                "Self-estranged Spirit",
                "Dualized world (Actuality vs. Pure Consciousness)",
                "Personal alienation as negative soul",
                "Preview of Pure Insight, Enlightenment, and Total Freedom",
            ],
        },
        SectionCoverage {
            heading: "VI.B.1 & VI.B.1.a. Acculturation (Bildung) as Self-Abnegation and Espèce",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 86, 94, 323, 326),
            core_concepts: &[
                "Faith as flight vs. Conception",
                "Bildung (acculturation)",
                "Self-abnegation of natural immediacy",
                "Diderot's espèce (mediocrity of intended particularity)",
            ],
        },
        SectionCoverage {
            heading: "Elemental Substance, Good/Bad, State Power/Wealth, and Noble vs. Base Judgment",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 95, 109, 326, 332),
            core_concepts: &[
                "Air, Water, Fire, Earth analogy",
                "Good vs. Bad in pure consciousness",
                "State Power vs. Wealth (thousand-handed provider)",
                "Twofold judgment (Being-for-self vs. Being-in-itself)",
                "Noble vs. Base consciousness",
                "Transition from judgment to syllogism",
            ],
        },
        SectionCoverage {
            heading: "Heroism of Service, Counsel, and Speech as Pure Self Present as Self",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 110, 115, 332, 336),
            core_concepts: &[
                "Heroism of Service (Heroismus des Dienstes)",
                "Proud vassal and estate Counsel (Rat)",
                "Mortal peril and unsacrificed private will",
                "Speech (Sprache) as pure I existing by vanishing",
            ],
        },
        SectionCoverage {
            heading: "Heroism of Flattery, the Monarch's Name, and Reversal of Power into Wealth",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 116, 125, 336, 339),
            core_concepts: &[
                "Syllogistic mediation through Speech",
                "Heroism of Flattery (Heroismus der Schmeichelei)",
                "Monarch's exclusive Name and diadem of nobles",
                "Inversion of State Power into Wealth and Noble into Base",
            ],
        },
        SectionCoverage {
            heading: "Dialectic of Wealth: Benefactor Arrogance, Client Indignation, and Ignoble Flattery",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 126, 136, 339, 343),
            core_concepts: &[
                "Pure person as total nonperson",
                "Elastic rebound of the pure I",
                "Benefactor arrogance (for the price of a meal)",
                "Client indignation (Empörung) and ignoble flattery",
            ],
        },
        SectionCoverage {
            heading: "Language of Disruption (Rameau's Nephew), Total Inversion, and Vanity of All Things",
            rust_module: "culture::actuality_and_culture",
            citation: Citation::new(BookPart::Ch6Spirit, 137, 147, 343, 348),
            core_concepts: &[
                "Language of Disruption (Sprache der Zerrissenheit) / Sarcasm",
                "Total inversion (Verkehrung) of all cultural predicates",
                "Diderot's Rameau's Nephew (thirty intermingled arias)",
                "Ingenuous consciousness reduced to monosyllables and Diogenes",
                "Vanity of all things opening into Pure Consciousness",
            ],
        },
    ]
}

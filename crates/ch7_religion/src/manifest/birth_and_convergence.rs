//! VII.C (1) The Birth of Manifest Religion from Comedy, Unhappy Consciousness,
//! and the Double Convergence of Substance & Self-Consciousness
//! (`VII.120–131`, `[M489–M494]`).
//!
//! Art-religion culminated in **Comedy**'s fearless self-certainty: *"The self
//! is a being that is absolute"* (`VII.120`), lowering divine substance to a
//! mere predicate of the individual self. Yet this very triumph empties heaven
//! and finds its tragic counterpart in the **Unhappy Consciousness** at the
//! level of Spirit (`VII.122–124`), born out of Legal Status's abstract person,
//! Stoic thought, and Skeptical restlessness: *"God is dead"* (*Gott ist
//! gestorben*).
//!
//! The bereaved works of ancient art — corpses of statues, unbelieved hymns,
//! bare altars — are offered to us like **plucked fruits presented by a maiden**
//! (`VII.125–126`). Yet the gleam of the maiden's self-conscious eye gathers
//! those scattered natural conditions at a *higher* plane through **inwardizing
//! recollection** (*Er-Innerung*). Around the central birth pang of Unhappy
//! Consciousness gather all forms of art-religion and Roman legalism (`VII.127`),
//! until two converse movements meet halfway (`VII.128–131`):
//!
//! 1. **Substance -> Self-Consciousness** (unconscious necessary emergence =
//!    Spirit's *"implicit father"*), and
//! 2. **Self-Consciousness -> Substance/Thinghood** (conscious self-sacrifice /
//!    *Entäußerung* = Spirit's *"actual mother"*),
//!
//! converging in **Incarnation**: absolute Spirit immediately present as an
//! actual human being seen, felt, and heard by faith (`VII.131`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, ArtReligionOutcome, BookPart, Citation, Comparison, DeterminateNegation,
    FuerAnderes, FuerSich, Moment, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage,
    ShapeOfConsciousness, SpeculativeProposition, Sublate, TransitionKind,
};

// ---------------------------------------------------------------------------
// Converse Propositions of Substance and Subject (VII.120–121 [M489])
// ---------------------------------------------------------------------------

/// The polar terms exchanged across the two converse speculative propositions
/// at the threshold of Manifest Religion (`VII.120–121 [M489]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbsoluteTerm {
    /// The actual individual self (*das Selbst*).
    IndividualSelf,
    /// Absolute divine being / substance (*das absolute Wesen* / *Substanz*).
    AbsoluteSubstance,
}

impl fmt::Display for AbsoluteTerm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbsoluteTerm::IndividualSelf => f.write_str("The Self (Subject)"),
            AbsoluteTerm::AbsoluteSubstance => f.write_str("Absolute Being (Substance)"),
        }
    }
}

/// The pair of converse speculative propositions setting the stage for the
/// interpenetration of Substance and Subject (`VII.120–121 [M489]`):
///
/// 1. **Comic proposition**: *"The self is a being that is absolute"* — lowers
///    substance to a predicate of the irreligious, actuality-oriented self.
/// 2. **Converse self-sacrificial proposition**: *"Absolute being is the self /
///    subject"* — brought about NOT merely implicitly (*an sich*) as a relapse
///    into Natural Religion, but consciously *by* self-consciousness sacrificing
///    and externalizing itself (*Entäußerung*) so that it remains aware of
///    being the very substance it brings forth as subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConverseAbsolutePropositions {
    /// `VII.120`: `"The self is a being that is absolute."`
    pub comic_proposition: SpeculativeProposition<AbsoluteTerm, AbsoluteTerm>,
    /// `VII.121`: Converse proposition formed via conscious self-sacrifice.
    pub sacrificial_converse: SpeculativeProposition<AbsoluteTerm, AbsoluteTerm>,
    /// `VII.121`: True because the converse is effected *for and by*
    /// self-consciousness, not merely implicitly (*an sich*) reverting to
    /// Natural Religion.
    pub effected_by_self_consciousness: bool,
    /// `VII.121`: Both Substance and Subject are tensively present and ready to
    /// interpenetrate as equal moments.
    pub moments_ready_to_interpenetrate: bool,
}

impl ConverseAbsolutePropositions {
    /// Forms the pair of converse propositions from Comedy's closing verdict
    /// (`VII.120–121 [M489]`).
    pub fn from_comedy(comic_sentence: &'static str) -> Self {
        let comic = SpeculativeProposition::new(
            AbsoluteTerm::IndividualSelf,
            AbsoluteTerm::AbsoluteSubstance,
            comic_sentence,
        );
        // Conscious self-sacrifice recoils the comic proposition so that
        // Substance rises to Subject while self-consciousness stays self-possessed.
        let converse = comic.clone().recoil();
        Self {
            comic_proposition: comic,
            sacrificial_converse: converse,
            effected_by_self_consciousness: true,
            moments_ready_to_interpenetrate: true,
        }
    }

    /// Comprehends both converse propositions into Spirit's balanced unity:
    /// consciousness of itself as objectively substantial AND simplex
    /// self-consciousness abiding unto itself (`VII.121 [M489]`).
    pub fn interpenetrate(self) -> AnUndFuerSich<String> {
        let first = self
            .comic_proposition
            .comprehend(|s, p| format!("{s} sublates {p} as predicate"));
        let second = self
            .sacrificial_converse
            .comprehend(|s, p| format!("{s} becomes {p} via self-sacrifice"));
        AnUndFuerSich::new(format!(
            "Interpenetration of Substance and Subject: [{first}] <-> [{second}]"
        ))
    }
}

// ---------------------------------------------------------------------------
// Legal Status -> Stoicism -> Skepticism -> Unhappy Consciousness (VII.122–124)
// ---------------------------------------------------------------------------

/// The worldly dissolution of Ethical Spirit mirroring Art-Religion's comic
/// dissolution (`VII.122–124 [M489–M490]`): ethical life founders in Roman
/// **Legal Status** (*Rechtszustand*), reducing the self to an abstract
/// "person" in an abstract universal pantheon, whose vacuity passes through
/// **Stoicism** and **Skepticism** into the **Unhappy Consciousness**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldlyDissolutionStage {
    /// `VII.122`: Ethical substance reduced to the empty commonplace "person"
    /// inside an abstract universal pantheon of pure thought.
    LegalStatusAbstractPerson,
    /// `VII.123`: The vacuous person possesses only a way of thinking about
    /// itself — Stoic "self-sufficiency of thought".
    StoicThoughtSelfSufficiency,
    /// `VII.123`: Restless skeptical mentations dissolving all fixed content.
    SkepticalRestlessness,
    /// `VII.124`: Conscious loss of both substance AND self-knowledge —
    /// tragic counterpart and complement of happy Comedy.
    SpiritualUnhappyConsciousness,
}

impl WorldlyDissolutionStage {
    /// Canonical sequence culminating in the Unhappy Consciousness (`VII.122–124`).
    pub const PROGRESSION: [WorldlyDissolutionStage; 4] = [
        WorldlyDissolutionStage::LegalStatusAbstractPerson,
        WorldlyDissolutionStage::StoicThoughtSelfSufficiency,
        WorldlyDissolutionStage::SkepticalRestlessness,
        WorldlyDissolutionStage::SpiritualUnhappyConsciousness,
    ];
}

/// The **Unhappy Consciousness** at the level of Spirit (`VII.124 [M490]`):
/// counterpart and complement of Comedy's happy self-certainty. Having lost
/// both substantive essentialness AND self-knowledge (both immediate and
/// mediated personhood), its anguish breaks forth in the hard words
/// **"God is dead"** (*Gott ist gestorben*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritualUnhappyConsciousness {
    pub progression_traversed: [WorldlyDissolutionStage; 4],
    pub counterpart_of_happy_comedy: bool,
    pub substance_lost: bool,
    pub self_knowledge_lost: bool,
    /// `VII.124 [M490]`: *"God is dead"* (*Gott ist gestorben*).
    pub hard_words: &'static str,
}

impl SpiritualUnhappyConsciousness {
    /// Arises as the tragic complement to Comedy's divestiture of divine substance.
    pub const fn arise_as_comedy_complement() -> Self {
        Self {
            progression_traversed: WorldlyDissolutionStage::PROGRESSION,
            counterpart_of_happy_comedy: true,
            substance_lost: true,
            self_knowledge_lost: true,
            hard_words: "God is dead",
        }
    }
}

// ---------------------------------------------------------------------------
// Elegy of Bereaved Art & The Maiden with Plucked Fruit (VII.125–126 [M490–M491])
// ---------------------------------------------------------------------------

/// The bereaved relics of ancient ethical and artistic religion once "God is
/// dead" (`VII.125 [M490–M491]`): every living medium of VII.B Art-Religion
/// has lost its quickening soul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BereavedArtRelics {
    /// `VII.125`: Trust in the eternal laws of the gods is lost.
    pub eternal_laws_distrusted: bool,
    /// `VII.125`: Oracles instructing particular conduct have grown mute.
    pub oracles_grown_mute: bool,
    /// `VII.125`: Statues are now corpses (*Leichname*) whose quickening soul has fled.
    pub statues_are_corpses: bool,
    /// `VII.125`: Hymns are bare words conveying something no longer believable.
    pub hymns_are_unbelieved_words: bool,
    /// `VII.125`: Altars/tables of the gods are bare of spiritual food and drink.
    pub altars_bare_of_spiritual_food: bool,
    /// `VII.125`: Games and festivals yield no joyous sense of oneness with the divine.
    pub festivals_yield_no_divine_oneness: bool,
    /// `VII.125`: Works of the muse lack the might of spirit that ground men and gods under.
    pub muse_works_lack_tragic_might: bool,
}

impl BereavedArtRelics {
    /// All ancient ethical-religious vessels emptied in `VII.125`.
    pub const fn emptied_by_god_is_dead() -> Self {
        Self {
            eternal_laws_distrusted: true,
            oracles_grown_mute: true,
            statues_are_corpses: true,
            hymns_are_unbelieved_words: true,
            altars_bare_of_spiritual_food: true,
            festivals_yield_no_divine_oneness: true,
            muse_works_lack_tragic_might: true,
        }
    }

    /// Returns `true` if every single ancient vessel has been emptied of living faith.
    pub const fn all_ancient_vessels_emptied(&self) -> bool {
        self.eternal_laws_distrusted
            && self.oracles_grown_mute
            && self.statues_are_corpses
            && self.hymns_are_unbelieved_words
            && self.altars_bare_of_spiritual_food
            && self.festivals_yield_no_divine_oneness
            && self.muse_works_lack_tragic_might
    }
}

/// How we relate to the preserved works of ancient art (`VII.125–126 [M490–M491]`):
/// contrasting external antiquarian scholarship against the higher inwardizing
/// spirit symbolized by the **Maiden presenting plucked fruit**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelationToPluckedFruit {
    /// `VII.126`: External historical reconstruction — wiping dust and rain
    /// splotches off plucked fruits and building an elaborate scaffold of
    /// language and historical facts merely to *imagine* ancient life, not to
    /// worship or live within it.
    ExternalHistoricalScaffold {
        wipes_rain_and_dust: bool,
        imagines_rather_than_lives: bool,
    },
    /// `VII.126`: **Inwardizing Recollection (*Er-Innerung*)** — like the
    /// maiden whose self-conscious eye and offering gesture integrate tree,
    /// earth, air, light, climate, and seasons in a *higher* way, the spirit
    /// of tragic fate / good fortune stands HIGHER than ancient ethical life
    /// itself, gathering all individual gods into one pantheon of self-conscious
    /// Spirit!
    MaidenRecollectiveInternalization {
        gleam_of_self_conscious_eye: bool,
        higher_than_ancient_ethical_life: bool,
        gathers_gods_into_one_self_conscious_pantheon: bool,
    },
}

/// **The Maiden Offering Plucked Fruit** (`VII.125–126 [M490–M491]`):
/// fate hands us the artworks of Greece torn from their living tree, soil,
/// climate, and changing seasons — leaving only shrouded recollection
/// (*eingehüllte Erinnerung*) until the maiden's self-conscious eye raises
/// externalized ethical life into inwardized self-knowing Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaidenWithPluckedFruit {
    pub bereaved_relics: BereavedArtRelics,
    /// `VII.125`: What fate does NOT bequeath: tree, earth/elements, climate,
    /// and changing seasons (spring and summer of ancient ethical life).
    pub vanished_living_conditions: [&'static str; 4],
    pub relation: RelationToPluckedFruit,
}

impl MaidenWithPluckedFruit {
    /// Initially stands in external antiquarian relation to the plucked fruits
    /// (`VII.125–126`).
    pub const fn plucked_by_fate() -> Self {
        Self {
            bereaved_relics: BereavedArtRelics::emptied_by_god_is_dead(),
            vanished_living_conditions: [
                "Tree that bore the fruit",
                "Earth and elements giving substance",
                "Climate imparting distinctive flavor",
                "Changing seasons (spring and summer of ethical life)",
            ],
            relation: RelationToPluckedFruit::ExternalHistoricalScaffold {
                wipes_rain_and_dust: true,
                imagines_rather_than_lives: true,
            },
        }
    }

    /// Raises external antiquarian preservation into **inwardizing recollection**
    /// (*Er-Innerung*) through the gleam of the maiden's self-conscious eye
    /// (`VII.126 [M491]`).
    pub fn elevate_via_self_conscious_eye(&mut self) {
        self.relation = RelationToPluckedFruit::MaidenRecollectiveInternalization {
            gleam_of_self_conscious_eye: true,
            higher_than_ancient_ethical_life: true,
            gathers_gods_into_one_self_conscious_pantheon: true,
        };
    }

    /// Returns `true` when the maiden's recollective internalization surpasses
    /// mere antiquarian reconstruction (`VII.126`).
    pub const fn is_recollectively_internalized(&self) -> bool {
        matches!(
            self.relation,
            RelationToPluckedFruit::MaidenRecollectiveInternalization {
                gleam_of_self_conscious_eye: true,
                higher_than_ancient_ethical_life: true,
                gathers_gods_into_one_self_conscious_pantheon: true,
            }
        )
    }
}

// ---------------------------------------------------------------------------
// Birthplace Tableau & Double Convergence (VII.127–131 [M491–M494])
// ---------------------------------------------------------------------------

/// The historical and spiritual figures gathering anxiously around the
/// **birthplace of self-conscious Spirit** (`VII.127 [M491–M492]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BirthplaceOfSpirit {
    /// The five completed forms of Art-Religion's externalization (`VII.127`):
    /// (1) thing/statue, (2) pure evanescent language/hymn, (3) enthusiasm & cult,
    /// (4) resplendent physical specimen/athlete, (5) epic/tragedy/comedy world.
    pub art_externalizations: [&'static str; 5],
    /// The legal-philosophical chaos: abstract legal personhood, Stoicism, and
    /// Skepticism (`VII.127`).
    pub legal_and_skeptical_chaos: [&'static str; 3],
    /// At their center: the piercing anguish and longing of the Unhappy
    /// Consciousness — the communal birth pang (*gemeinsamer Geburtsschmerz*).
    pub central_birth_pang: &'static str,
}

impl BirthplaceOfSpirit {
    /// Assembles all conditions converging at the nativity of Manifest Spirit (`VII.127`).
    pub const fn assemble_conditions() -> Self {
        Self {
            art_externalizations: [
                "Individual thing of sense-consciousness (Statue)",
                "Pure evanescent language (Hymn)",
                "Direct enthusiasm and indirect cult action (Mysteries & Cult)",
                "Magnificent self-admiring physical specimen (Olympic Athlete)",
                "Way of life expanded into representation, commonality & self-certainty (Epic, Tragedy, Comedy)",
            ],
            legal_and_skeptical_chaos: [
                "Abstract personhood and legalism (Roman Legal Status)",
                "Stoicism's personhood in thought",
                "Incessant restlessness of Skeptical consciousness",
            ],
            central_birth_pang: "Piercing anguish and longing of Unhappy Consciousness (communal birth pang)",
        }
    }
}

/// Natural-generation metaphor for Incarnation (`VII.128 [M492–M493]`),
/// echoed and inverted for the Community in `VII.188 [M514]`:
///
/// - **Actual mother** (*wirkliche Mutter*): actual self-consciousness
///   externalizing itself into substance/thinghood.
/// - **Implicit father** (*ansichseiender Vater*): latent substance emerging
///   from itself by unconscious necessity into self-consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncarnationParentage {
    pub actual_mother: FuerSich<&'static str>,
    pub implicit_father: AnSich<&'static str>,
}

/// Critique of one-sided allegorical reverie (`VII.129 [M493]`): reading an
/// alien "spiritual meaning" into nature, history, and ancient myths without
/// substance itself emerging into self-consciousness yields mere private
/// imagination (*Einbildung*) — "turbid night and private rapture".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllegoricalReverieCritique {
    pub reads_loaned_meaning_into_past_myths: bool,
    pub substance_has_emerged_on_its_own: bool,
}

impl AllegoricalReverieCritique {
    /// One-sided reverie lacks objective necessity (`VII.129`).
    pub const fn turbid_night_reverie() -> Self {
        Self {
            reads_loaned_meaning_into_past_myths: true,
            substance_has_emerged_on_its_own: false,
        }
    }

    /// Genuine conceptual manifestation requires substance itself to emerge into
    /// self-consciousness (`VII.129–130`).
    pub const fn is_genuine_manifestation(&self) -> bool {
        self.substance_has_emerged_on_its_own && !self.reads_loaned_meaning_into_past_myths
    }
}

/// The **Double Convergence** of Substance and Self-Consciousness (`VII.128–131`,
/// `[M492–M494]`): two converse movements meeting halfway so that factually
/// existent necessity and noetic necessity unite in the **Incarnation**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoubleConvergence {
    /// Movement 1 (`VII.128`): Substance (`AnSich`) emerges from itself by
    /// unconscious necessity into self-consciousness (`FuerSich`), proving
    /// substance is latent self-consciousness.
    pub substance_emerged_as_self: FuerSich<String>,
    /// Movement 2 (`VII.128`): Self-consciousness (`FuerSich`) externalizes
    /// itself (*Entäußerung*) into thinghood / commonplace self (`FuerAnderes`),
    /// remaining self-possessed in its opposite.
    pub self_externalized_as_substance: FuerAnderes<String>,
    /// `VII.128`: Actual mother (self-consciousness) & implicit father (substance).
    pub parentage: IncarnationParentage,
    /// `VII.130`: Unity of factually existent necessity and noetic necessity.
    pub factual_and_noetic_necessity_united: bool,
    /// `VII.131`: Believing consciousness proceeds from an immediately present
    /// human being (seen, felt, heard) rather than stitching an inner idea onto
    /// an external thing.
    pub proceeds_from_directly_present_human: bool,
}

impl DoubleConvergence {
    /// Executes the two converse movements via `dialectic::being` move
    /// transitions (`AnSich -> FuerSich` and `FuerSich -> FuerAnderes`),
    /// uniting them at the Incarnation (`VII.128–131`).
    pub fn converge() -> Self {
        let latent_substance = AnSich::new("Absolute Substance (latent self-consciousness)");
        let substance_emerged_as_self = latent_substance
            .actualize(|s| format!("{s} emerges by necessity into self-consciousness"));

        let active_self = FuerSich::new("Actual Self-Consciousness");
        let self_externalized_as_substance = active_self.relate_to_other(|s| {
            format!("{s} externalizes into thinghood/substance while remaining self-possessed")
        });

        Self {
            substance_emerged_as_self,
            self_externalized_as_substance,
            parentage: IncarnationParentage {
                actual_mother: FuerSich::new("Actual self-consciousness"),
                implicit_father: AnSich::new("Implicit latent substance"),
            },
            factual_and_noetic_necessity_united: true,
            proceeds_from_directly_present_human: true,
        }
    }
}

// ---------------------------------------------------------------------------
// ShapeOfConsciousness: BereavedArtToIncarnation (VII.120–131 [M489–M494])
// ---------------------------------------------------------------------------

/// Immanent contradiction driving the threshold of Manifest Religion
/// (`VII.120–131 [M489–M494]`): Comedy's bare subjective certainty (*"The self
/// is a being that is absolute"*) and Unhappy Consciousness's bereaved cry
/// (*"God is dead"*) hold Substance and Subject apart as one-sided extremes
/// until their double convergence brings Spirit forth as an immediately actual
/// human being.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BirthOfManifestReligionContradiction {
    /// `VII.120–126`: Comedy's emptying of heaven and Unhappy Consciousness's
    /// bereavement ("God is dead") cannot rest in external antiquarian
    /// recollection; Substance and Self-Consciousness must converge in actual
    /// human Incarnation.
    EmptyHeavenAndBereavedSelfMustConverge {
        god_is_dead_cried: bool,
        ancient_vessels_emptied: bool,
        maiden_recollection_achieved: bool,
    },
}

impl fmt::Display for BirthOfManifestReligionContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BirthOfManifestReligionContradiction::EmptyHeavenAndBereavedSelfMustConverge {
                god_is_dead_cried,
                ancient_vessels_emptied,
                maiden_recollection_achieved,
            } => write!(
                f,
                "Comedy reduces substance to a predicate while Unhappy Consciousness cries 'God is dead' \
                 (cried={god_is_dead_cried}, vessels_emptied={ancient_vessels_emptied}, \
                 maiden_erinnerung={maiden_recollection_achieved}); substance and self-consciousness \
                 must meet halfway in actual human Incarnation"
            ),
        }
    }
}

/// Output token passed from **VII.C (1) Birth & Double Convergence**
/// (`VII.120–131`) to **VII.C (2) Incarnation & Three Elements** (`VII.132–155`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncarnationEmergence {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub preserved_art_religion: Moment<&'static str>,
    pub preserved_interpenetration: Moment<AnUndFuerSich<String>>,
    pub convergence: DoubleConvergence,
    pub maiden_recollection: Moment<MaidenWithPluckedFruit>,
}

/// **Shape 1 of VII.C**: The transition from Comedy's emptied heaven and
/// Unhappy Consciousness's bereavement (*"God is dead"*) through the Maiden's
/// inwardizing recollection (*Er-Innerung*) to the Double Convergence of
/// Incarnation (`VII.120–131`, `[M489–M494]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BirthOfManifestReligion {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub comic_mask_dropped: bool,
    pub converse_propositions: ConverseAbsolutePropositions,
    pub unhappy_consciousness: SpiritualUnhappyConsciousness,
    pub maiden_fruit: MaidenWithPluckedFruit,
    pub birthplace: BirthplaceOfSpirit,
    pub reverie_critique: AllegoricalReverieCritique,
    pub convergence: DoubleConvergence,
}

impl BirthOfManifestReligion {
    /// Arises directly from VII.B Comedy's [`ArtReligionOutcome`] (`VII.120`).
    pub fn emerge_from(input: ArtReligionOutcome) -> Self {
        let nat = input.natural_religion.into_inner();
        let mut maiden_fruit = MaidenWithPluckedFruit::plucked_by_fate();
        maiden_fruit.elevate_via_self_conscious_eye();

        Self {
            reconciled_spirit: nat.reconciled_spirit,
            comic_mask_dropped: input.comic_mask_dropped,
            converse_propositions: ConverseAbsolutePropositions::from_comedy(
                input.proposition_self_is_absolute_essence,
            ),
            unhappy_consciousness: SpiritualUnhappyConsciousness::arise_as_comedy_complement(),
            maiden_fruit,
            birthplace: BirthplaceOfSpirit::assemble_conditions(),
            reverie_critique: AllegoricalReverieCritique::turbid_night_reverie(),
            convergence: DoubleConvergence::converge(),
        }
    }
}

impl ShapeOfConsciousness for BirthOfManifestReligion {
    const NAME: &'static str = "Birth of Manifest Religion (Unhappy Consciousness, Maiden's Fruit & Double Convergence)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 120, 131, 489, 494);

    type Certainty = ConverseAbsolutePropositions;
    type Truth = DoubleConvergence;
    type Contradiction = BirthOfManifestReligionContradiction;
    type Next = IncarnationEmergence;

    fn certainty(&self) -> &Self::Certainty {
        &self.converse_propositions
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            BirthOfManifestReligionContradiction::EmptyHeavenAndBereavedSelfMustConverge {
                god_is_dead_cried: self.unhappy_consciousness.hard_words == "God is dead",
                ancient_vessels_emptied: self
                    .maiden_fruit
                    .bereaved_relics
                    .all_ancient_vessels_emptied(),
                maiden_recollection_achieved: self.maiden_fruit.is_recollectively_internalized(),
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        // Record (a) Comedy -> Legal Status -> Unhappy Consciousness ("God is dead") (VII.120–124)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 120, 124, 489, 490),
            TransitionKind::Inversion,
            "Comic Self-Certainty & Spiritual Unhappy Consciousness",
            format!(
                "'{}' — Comedy divests divine substance into the happy self",
                self.converse_propositions.comic_proposition.sentence
            ),
            "Legal status's abstract person, Stoic thought, and Skeptical restlessness expose the tragic counterpart of Comedy: loss of both substance and self-knowledge — 'God is dead'",
            "Converse self-sacrificial proposition raises Substance to Subject as an equal moment with Self-Consciousness",
        );

        // Record (b) Bereaved Art & The Maiden with Plucked Fruit (VII.125–126)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 125, 126, 490, 491),
            TransitionKind::Recollection,
            "Bereaved Art-Religion & The Maiden Offering Plucked Fruit",
            "Statues are corpses, hymns unbelieved words, altars bare; antiquarian scholarship wipes dust off plucked fruits to imagine ancient life",
            "External historical scaffolding cannot restore the vanished tree, earth, climate, and spring/summer of ancient ethical life",
            "Like the maiden's self-conscious eye integrating nature's scattered conditions, tragic fate's inwardizing recollection (Er-Innerung) gathers all gods into one pantheon of self-conscious Spirit",
        );

        // Record (c) Birthplace Tableau & Double Convergence into Incarnation (VII.127–131)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 127, 131, 491, 494),
            TransitionKind::Sublation,
            Self::NAME,
            "All art-religious forms and Roman legalism gather around Unhappy Consciousness's communal birth pang",
            contradiction,
            "Double convergence of Substance -> Self (implicit father) and Self -> Thinghood (actual mother), rejecting turbid allegorical reverie, unites factual and noetic necessity in Incarnation: God seen, felt, and heard as an actual human being",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for BirthOfManifestReligion {
    type Negated = IncarnationEmergence;

    fn determinate_negate(self) -> Self::Negated {
        let comic_sentence = self.converse_propositions.comic_proposition.sentence;
        let interpenetration = self.converse_propositions.interpenetrate();
        IncarnationEmergence {
            reconciled_spirit: self.reconciled_spirit,
            preserved_art_religion: Moment::preserve("ComicProposition", comic_sentence),
            preserved_interpenetration: Moment::preserve(
                "SubstanceSubjectInterpenetration",
                interpenetration,
            ),
            convergence: self.convergence,
            maiden_recollection: Moment::preserve("MaidenErInnerung", self.maiden_fruit),
        }
    }
}

impl Sublate<IncarnationEmergence> for BirthOfManifestReligion {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> IncarnationEmergence {
        self.experience(trace)
    }
}

/// Runs **VII.C (1) Birth of Manifest Religion & Double Convergence**
/// (`VII.120–131`, `[M489–M494]`).
pub fn run(input: ArtReligionOutcome, trace: &mut PhenomenologicalTrace) -> IncarnationEmergence {
    BirthOfManifestReligion::emerge_from(input).sublate(trace)
}

/// Paragraph coverage for **VII.C (1)** (`VII.120–131`, `[M489–M494]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.C Manifest Religion: Comic Proposition, Unhappy Consciousness ('God Is Dead') & Maiden with Plucked Fruit",
            rust_module: "manifest::birth_and_convergence",
            citation: Citation::new(BookPart::Ch7Religion, 120, 126, 489, 491),
            core_concepts: &[
                "Converse Propositions: Self Is Absolute Being vs Substance Is Subject",
                "Legal Status Abstract Person, Stoicism & Skepticism",
                "Spiritual Unhappy Consciousness: 'God Is Dead' (Gott ist gestorben)",
                "Statues as Corpses, Unbelieved Hymns & Bare Altars",
                "Maiden Presenting Plucked Fruit & Inwardizing Recollection (Er-Innerung)",
            ],
        },
        SectionCoverage {
            heading: "VII.C Manifest Religion: Birthplace of Spirit, Double Convergence & Immediate Incarnation",
            rust_module: "manifest::birth_and_convergence",
            citation: Citation::new(BookPart::Ch7Religion, 127, 131, 491, 494),
            core_concepts: &[
                "Communal Birth Pang Around the Birthplace of Self-Conscious Spirit",
                "Double Convergence: Substance -> Self & Self -> Thinghood",
                "Actual Mother (Self-Consciousness) & Implicit Father (Latent Substance)",
                "Critique of One-Sided Allegorical Reverie ('Turbid Night')",
                "Unity of Factually Existent Necessity & Noetic Necessity in Incarnation",
            ],
        },
    ]
}

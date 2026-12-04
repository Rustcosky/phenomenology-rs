//! VII.A. Natural Religion (`VII.22–42`, `[M450–M458]`).
//!
//! Spirit knows itself initially in the immediate form of *Consciousness* —
//! natural, directly given embodiment:
//!
//! - **Principle of Religious Diversity (`VII.22–26`, `[M450–M452]`)**: why
//!   merely representational selfhood (such as oriental incarnation without an
//!   actually reconciled communal spirit) lacks truth until self-consciousness
//!   brings its object forth by its own doing.
//! - **VII.A.a. The Divine Light (*Lichtwesen*, `VII.27–30`, `[M452–M454]`)**:
//!   Zoroastrian pure luminous essence vs simple darkness; streams of fire and
//!   torrents of light dissolving all determinate shapes ("names of the
//!   many-named One").
//! - **VII.A.b. Plant and Animal (`VII.31–33`, `[M454–M455]`)**: innocent
//!   pantheism of *flower religion* escalating into destructive, mutually
//!   annihilating *animal folk-spirits* — superseded by the steady-handed
//!   laboring self.
//! - **VII.A.c. The Artificer (*Werkmeister*, `VII.34–42`, `[M455–M458]`)**:
//!   Egyptian instinctive craftsman (like bees building honeycombs) ascending
//!   through crystalline pyramids/obelisks, plant-ornamented architecture,
//!   animal-human hieroglyphs, the mute sun-struck **Memnon statue** paired
//!   against the dark **black unwrought stone**, and the self-riddling
//!   **Sphinx** until unconscious natural mixtures dissolve: **"Spirit is
//!   artist."**

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, FuerSich, Moment,
    NaturalReligionOutcome, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage,
    ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::religion_intro::{ImmediateReligiousSpirit, SubstantialKnot};

// ---------------------------------------------------------------------------
// VII.A Intro (VII.22–26 [M450–M452]): Principle of Religious Embodiment
// ---------------------------------------------------------------------------

/// Criterion governing the truth of any specific religious embodiment (`VII.22–26`).
///
/// Hegel emphasizes (`VII.24–26`) that merely *representing* God as a self or
/// incarnate (e.g. in oriental religion) does not sublate the incongruity between
/// consciousness and self-consciousness: a representational self is not an actual
/// self until the self actively produces the embodiment and its actual communal
/// spirit is constituted commensurately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReligiousEmbodimentCriterion {
    pub deity_represented_as_self: bool,
    pub brought_forth_by_self_action: bool,
    pub actual_spirit_reconciled: bool,
}

impl ReligiousEmbodimentCriterion {
    /// Oriental incarnation example (`VII.26 [M452]`): deity is represented as
    /// incarnate, yet actual communal spirit lacks reconciliation -> no truth.
    pub const fn oriental_incarnation_example() -> Self {
        Self {
            deity_represented_as_self: true,
            brought_forth_by_self_action: false,
            actual_spirit_reconciled: false,
        }
    }

    /// Tests whether a religious belief achieves actual truth (`VII.24–26`):
    /// requires that the actual spirit be constituted commensurately with the
    /// embodiment it beholds and actively own it as its doing.
    pub const fn has_actual_truth(&self) -> bool {
        self.deity_represented_as_self
            && self.brought_forth_by_self_action
            && self.actual_spirit_reconciled
    }
}

// ---------------------------------------------------------------------------
// VII.A.a. The Divine Light (Lichtwesen, VII.27–30 [M452–M454])
// ---------------------------------------------------------------------------

/// Emanation of the pure **Divine Light** (*Lichtwesen*) into its unresisting
/// simple otherness, **Darkness** (`VII.28–29`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuminousEmanation {
    /// Pure ever-dawning luminous substance vs simple negative darkness (`VII.28`).
    pub pure_light_vs_darkness: AnSich<&'static str>,
    /// Gushes of light / streams of fire (*Feuerströme*) consuming every determinate shape (`VII.28`).
    pub fire_streams_dissolve_shape: bool,
    /// Attributes that never attain self-sufficiency — mere "names of the many-named One" (`VII.29`).
    pub names_of_the_many_named_one: Vec<&'static str>,
    /// Substance keeps dawning without ever setting so as to become a subject (`VII.29`).
    pub ever_dawning_without_setting: bool,
}

/// Immanent contradiction of **The Divine Light** (`VII.29–30`):
/// because its immediate being is itself the negative potency dissolving every
/// finite shape in sublimity, its formlessness cannot stabilize any attribute;
/// frenzied luminous life must disperse into an infinity of self-oriented forms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DivineLightContradiction {
    /// `VII.29–30`: Formless sublimity reduces all shapes to will-less messengers
    /// and mere names, yet its own negative immediacy forces dispersal into selfhood.
    FormlessSublimityDissolvesDeterminacy {
        unstable_name_count: usize,
        substance_never_sets_into_subject: bool,
    },
}

impl fmt::Display for DivineLightContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FormlessSublimityDissolvesDeterminacy {
                unstable_name_count,
                ..
            } => write!(
                f,
                "Pure Divine Light keeps dawning without setting into a subject: its {unstable_name_count} \
                 attributes remain ephemeral 'names of the many-named One' consumed by streams of fire, \
                 compelling light to disperse itself as an offering to self-oriented being"
            ),
        }
    }
}

/// **VII.A.a. The Divine Light** (*Lichtwesen*, `VII.27–30`, `[M452–M454]`):
/// Zoroastrian immediate religion corresponding to Sense-Certainty (spirit-suffused
/// being) and immediate Self-Consciousness (the Master confronting shrinking
/// consciousness, `VII.28`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DivineLight {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub knot: SubstantialKnot,
    pub emanation: LuminousEmanation,
    pub certainty_claim: String,
}

impl DivineLight {
    /// Enters Natural Religion from Chapter VII Introduction (`VII.22–28`).
    pub fn from_immediate_spirit(input: ImmediateReligiousSpirit) -> Self {
        let knot = SubstantialKnot::bind(
            "VII.A.a Divine Light (Lichtwesen)",
            "Sense-Certainty (spirit-suffused immediate being)",
            "Immediate Master confronting shrinking self-consciousness",
            "Immediate substance without self-articulated categories",
            "Despotic orient of unindividuated substantiality",
        );
        let _previous_knot = input.knot;
        Self {
            reconciled_spirit: input.reconciled_spirit,
            knot,
            emanation: LuminousEmanation {
                pure_light_vs_darkness: AnSich::new("Ever-dawning Divine Light vs simple Darkness"),
                fire_streams_dissolve_shape: true,
                names_of_the_many_named_one: vec![
                    "Will-less Messenger of Might",
                    "Witness to Glory",
                    "Voice Raised in Praise",
                    "Stream of Consuming Fire",
                ],
                ever_dawning_without_setting: true,
            },
            certainty_claim:
                "Absolute Spirit is pure, formless, ever-dawning luminous substantiality"
                    .to_string(),
        }
    }
}

impl DeterminateNegation for DivineLight {
    type Negated = PlantAndAnimal;

    fn determinate_negate(self) -> Self::Negated {
        // VII.30: Pure light disperses its simplicity into an infinity of forms
        // and offers itself up to self-oriented being -> religion of animated perception.
        let dispersed_light = self
            .emanation
            .pure_light_vs_darkness
            .externalize(|_| "Dispersed light offered to an infinity of self-oriented forms");

        PlantAndAnimal {
            reconciled_spirit: self.reconciled_spirit,
            preserved_light: Moment::preserve("DivineLight", dispersed_light),
            phase: NaturalSpiritPhase::FlowerReligion {
                peaceful_spiritual_atoms: vec!["Lotus", "Blossom", "Sacred Grove"],
                selfless_innocence: true,
            },
            certainty_claim:
                "Spirit is dispersed into a manifold pantheism of living natural spirits"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for DivineLight {
    const NAME: &'static str = "VII.A.a The Divine Light (Lichtwesen)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 27, 30, 452, 454);

    type Certainty = String;
    type Truth = PlantAndAnimal;
    type Contradiction = DivineLightContradiction;
    type Next = PlantAndAnimal;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            DivineLightContradiction::FormlessSublimityDissolvesDeterminacy {
                unstable_name_count: self.emanation.names_of_the_many_named_one.len(),
                substance_never_sets_into_subject: self.emanation.ever_dawning_without_setting,
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Citation::new(BookPart::Ch7Religion, 22, 26, 450, 452),
            TransitionKind::Critique,
            "VII.A Principle of Natural Religion",
            "Representing God as a self or incarnate suffices to resolve consciousness and self-consciousness",
            "A representational self is not an actual self unless actual communal spirit is commensurately reconciled",
            "Each religion is defined by the specific embodiment self-consciousness actively makes its own principle",
        );

        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Pure light disperses its simplicity into an infinity of self-oriented forms: Plant and Animal religion",
        );

        self.determinate_negate()
    }
}

impl Sublate<PlantAndAnimal> for DivineLight {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PlantAndAnimal {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.A.b. Plant and Animal (VII.31–33 [M454–M455])
// ---------------------------------------------------------------------------

/// The internal escalation within **Plant and Animal** religion (`VII.31–32`):
/// innocent, placid pantheism of flora (*flower religion*) necessarily turns
/// into transgressive, warring *animal folk-spirits* fighting to the death.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NaturalSpiritPhase {
    /// `VII.31`: Innocent *flower religion* — peacefully abiding spiritual atoms,
    /// a merely selfless representation of self and effete contemplative individuality.
    FlowerReligion {
        peaceful_spiritual_atoms: Vec<&'static str>,
        selfless_innocence: bool,
    },
    /// `VII.31–32`: Transgressive *animal religion* — isolated, antipathetic
    /// folk-spirits (*feindselige Volksgeister*) hating one another and fighting
    /// to the death, venerating specific animal forms as their essence.
    AnimalReligion {
        warring_folk_totems: Vec<&'static str>,
        oblivious_of_commonality: bool,
        mutual_destruction_active: bool,
    },
}

/// Immanent contradiction of **Plant and Animal** (`VII.32–33`):
/// pure negative existence-for-self obliterates itself in mutual animosity;
/// destructive animal spirits yield to the steady-handed, positive laboring self
/// that makes itself into a wrought product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantAnimalContradiction {
    /// `VII.31–32`: Innocent flower pantheism harbors death as its negative moment,
    /// turning peaceful plant-cultivators into warring animal spirits.
    InnocentFloraOverwhelmedByDeath,
    /// `VII.32–33`: Purely negative, mutually hateful animal folk-spirits wipe
    /// themselves out; positive formative labor retains the upper hand.
    MutualAnnihilationOfWarringTotems { warring_count: usize },
}

impl fmt::Display for PlantAnimalContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InnocentFloraOverwhelmedByDeath => write!(
                f,
                "Peaceful flower religion is a merely selfless, effete pantheism whose integral \
                 negativity (death) converts tranquil plant-cultivators into malignant animal warfare"
            ),
            Self::MutualAnnihilationOfWarringTotems { warring_count } => write!(
                f,
                "{warring_count} isolated, antipathetic animal folk-spirits obliterate purely \
                 negative being-for-self in hatred; the steady-handed, positive laboring self \
                 retains the upper hand and turns selfhood into a wrought object"
            ),
        }
    }
}

/// **VII.A.b. Plant and Animal** (`VII.31–33`, `[M454–M455]`):
/// the religion of animated Perception (*wahrnehmende Religion*) dividing into
/// weaker and stronger, richer and poorer spirits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantAndAnimal {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub preserved_light: Moment<FuerAnderes<&'static str>>,
    pub phase: NaturalSpiritPhase,
    pub certainty_claim: String,
}

impl PlantAndAnimal {
    /// Enacts the internal transition from innocent *flower religion* to
    /// destructive *animal religion* (`VII.31–32`).
    pub fn escalate_to_animal_warfare(&mut self) {
        self.phase = NaturalSpiritPhase::AnimalReligion {
            warring_folk_totems: vec![
                "Bull Folk-Spirit",
                "Ibis Folk-Spirit",
                "Crocodile Folk-Spirit",
                "Serpent Folk-Spirit",
            ],
            oblivious_of_commonality: true,
            mutual_destruction_active: true,
        };
        self.certainty_claim =
            "Each isolated folk-spirit takes its particular warring animal form as its essence"
                .to_string();
    }
}

impl DeterminateNegation for PlantAndAnimal {
    type Negated = TheArtificer;

    fn determinate_negate(self) -> Self::Negated {
        // VII.33: Sublated existence-for-self is self as product / self turning into thing:
        // the laboring self (Artificer) giving form to pre-existing material.
        TheArtificer {
            reconciled_spirit: self.reconciled_spirit,
            preserved_nature: Moment::preserve("PlantAndAnimal", self.phase),
            completed_works: vec![ArtificerWork::CrystallineMonument {
                monument_kind: "Pyramid and Obelisk",
                straight_lines_and_flat_surfaces: true,
                curvilinear_incommensurability: false,
                spirit_relation: ExtrinsicSpiritRelation::DeadSoulOrOrientalSunrise,
            }],
            instinctive_like_bees: true,
            certainty_claim:
                "Spirit instinctively shapes pre-existing matter into crystalline monuments of understanding"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for PlantAndAnimal {
    const NAME: &'static str = "VII.A.b Plant and Animal (Flower & Animal Religion)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 31, 33, 454, 455);

    type Certainty = String;
    type Truth = TheArtificer;
    type Contradiction = PlantAnimalContradiction;
    type Next = TheArtificer;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        match &self.phase {
            NaturalSpiritPhase::FlowerReligion { .. } => {
                Comparison::Contradiction(PlantAnimalContradiction::InnocentFloraOverwhelmedByDeath)
            }
            NaturalSpiritPhase::AnimalReligion {
                warring_folk_totems,
                ..
            } => Comparison::Contradiction(
                PlantAnimalContradiction::MutualAnnihilationOfWarringTotems {
                    warring_count: warring_folk_totems.len(),
                },
            ),
        }
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        if matches!(self.phase, NaturalSpiritPhase::FlowerReligion { .. }) {
            trace.record(
                Citation::new(BookPart::Ch7Religion, 31, 32, 454, 454),
                TransitionKind::Inversion,
                "Flower Religion -> Animal Religion",
                self.certainty().clone(),
                PlantAnimalContradiction::InnocentFloraOverwhelmedByDeath.to_string(),
                "Placid contemplative flora inverts into transgressive, warring animal folk-spirits",
            );
            self.escalate_to_animal_warfare();
        }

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
            "Steady-handed, positive formative labor supersedes destructive animality: Spirit emerges as the Artificer",
        );

        self.determinate_negate()
    }
}

impl Sublate<TheArtificer> for PlantAndAnimal {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> TheArtificer {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.A.c. The Artificer (Werkmeister, VII.34–42 [M455–M458])
// ---------------------------------------------------------------------------

/// How spirit initially relates to the Artificer's rigid crystalline monuments (`VII.35`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtrinsicSpiritRelation {
    /// Either a departed dead soul haunting the life-bereft crystal tomb, or the
    /// external light of the orient casting its meaning upon obelisks (`VII.35`).
    DeadSoulOrOrientalSunrise,
}

/// The five progressive works crafted by the Egyptian **Artificer** (*Werkmeister*,
/// `VII.35–41`), gradually bridging the rift between body/shell and soul/speech.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtificerWork {
    /// `VII.35 [M455]`: Crystal-shaped pyramids and obelisks — rigid abstract
    /// understanding of straight lines and flat surfaces, bereft of curvilinear
    /// life, housing only the dead or catching external eastern sunlight.
    CrystallineMonument {
        monument_kind: &'static str,
        straight_lines_and_flat_surfaces: bool,
        curvilinear_incommensurability: bool,
        spirit_relation: ExtrinsicSpiritRelation,
    },
    /// `VII.37 [M456–M457]`: Plant life stripped of sanctity and transitoriness,
    /// subordinated to universal thought-form to dignify straight lines with
    /// enlivened curvilinearity — the root of free-formed architecture.
    PlantOrnamentedArchitecture {
        plant_sanctity_sublated: bool,
        enlivened_curvilinearity: bool,
        root_of_free_architecture: bool,
    },
    /// `VII.38 [M457]`: Animal form seized as being-for-self and intermingled
    /// with human form; hieroglyphs come to signify thought rather than mere beast.
    AnimalHumanHieroglyph {
        hieroglyphs_signify_thought: bool,
        mingled_animal_and_human: bool,
    },
    /// `VII.39–40 [M457]`: The polar split between:
    /// - the human-shaped **Memnon statue** (purified of animality yet mute until
    ///   sunrise elicits mere *resonance*, not inner *speech*), and
    /// - the **black unwrought stone** (undifferentiated dark inwardness cloaked
    ///   in an insignificant natural shell).
    MemnonAndBlackStone {
        memnon_emits_only_resonance_not_speech: bool,
        memnon_needs_dawning_sun: bool,
        black_stone_dark_unanimated_inner: bool,
    },
    /// `VII.41 [M457–M458]`: The **Sphinx** — ambiguous monster mixing natural
    /// and self-conscious forms, a riddle to itself (consciousness wrestling with
    /// the unconscious, simple inner paired with multiform outer), breaking out
    /// into deep, difficult oracular language.
    SphinxRiddle {
        riddle_to_itself: bool,
        consciousness_wrestling_unconscious: bool,
        oracular_language_deep_and_obscure: bool,
    },
}

/// Immanent contradiction of **The Artificer** (`VII.36, 39–42`):
/// instinctive labor splits soul (active self-consciousness) from body (the
/// thing-like work); even after crafting pyramids, plant-columns, Memnon, and
/// the Sphinx, the work lacks genuinely self-expressive inner *speech* until
/// spirit meets spirit and natural monsters dissolve into free artistry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtificerContradiction {
    /// `VII.36–42`: The master artisan has worked himself up to the dividing line
    /// where formative self-consciousness encounters a self-expressive inner,
    /// bursting the shell of instinctive natural mixtures.
    InstinctiveSplitBetweenOuterShellAndInnerSpeech {
        stages_forged: usize,
        memnon_lacked_inner_speech: bool,
        sphinx_remained_ambiguous_riddle: bool,
    },
}

impl fmt::Display for ArtificerContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InstinctiveSplitBetweenOuterShellAndInnerSpeech { stages_forged, .. } => write!(
                f,
                "Across {stages_forged} instinctive works (Pyramids -> Plant-Architecture -> \
                 Hieroglyphs -> Memnon & Black Stone -> Sphinx), the Artificer remained split \
                 between unconscious natural form and self-conscious speech; at the Sphinx \
                 spirit encounters spirit, purging monstrous mixtures: 'Spirit is artist.'"
            ),
        }
    }
}

/// **VII.A.c. The Artificer** (*Werkmeister*, `VII.34–42`, `[M455–M458]`):
/// instinctive labor (like bees building honeycombs) ascending from rigid
/// pyramids through Memnon and the Sphinx to the threshold of Art-Religion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheArtificer {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub preserved_nature: Moment<NaturalSpiritPhase>,
    pub completed_works: Vec<ArtificerWork>,
    pub instinctive_like_bees: bool,
    pub certainty_claim: String,
}

impl TheArtificer {
    /// Advances the Artificer's instinctive labors through plant-architecture,
    /// animal-human hieroglyphs, the Memnon/black-stone polarity, and the Sphinx
    /// riddle (`VII.37–41`).
    pub fn forge_full_progression(&mut self) {
        if self.completed_works.len() < 5 {
            self.completed_works
                .push(ArtificerWork::PlantOrnamentedArchitecture {
                    plant_sanctity_sublated: true,
                    enlivened_curvilinearity: true,
                    root_of_free_architecture: true,
                });
            self.completed_works
                .push(ArtificerWork::AnimalHumanHieroglyph {
                    hieroglyphs_signify_thought: true,
                    mingled_animal_and_human: true,
                });
            self.completed_works
                .push(ArtificerWork::MemnonAndBlackStone {
                    memnon_emits_only_resonance_not_speech: true,
                    memnon_needs_dawning_sun: true,
                    black_stone_dark_unanimated_inner: true,
                });
            self.completed_works.push(ArtificerWork::SphinxRiddle {
                riddle_to_itself: true,
                consciousness_wrestling_unconscious: true,
                oracular_language_deep_and_obscure: true,
            });
            self.certainty_claim =
                "The Artificer unites natural shell and human inwardness in the self-riddling Sphinx"
                    .to_string();
        }
    }

    /// Tests whether the Artificer has reached the Sphinx riddle (`VII.41`).
    pub fn has_forged_sphinx(&self) -> bool {
        self.completed_works
            .iter()
            .any(|w| matches!(w, ArtificerWork::SphinxRiddle { .. }))
    }

    /// Tests whether the Memnon statue emitted only solar resonance, not speech (`VII.39`).
    pub fn memnon_lacks_inner_speech(&self) -> bool {
        self.completed_works.iter().any(|w| {
            matches!(
                w,
                ArtificerWork::MemnonAndBlackStone {
                    memnon_emits_only_resonance_not_speech: true,
                    ..
                }
            )
        })
    }
}

impl DeterminateNegation for TheArtificer {
    type Negated = NaturalReligionOutcome;

    fn determinate_negate(self) -> Self::Negated {
        // VII.42: "These monsters in physical form, word, and deed dissolve into
        // an embodying form animated by spirit... Spirit is artist."
        NaturalReligionOutcome {
            reconciled_spirit: self.reconciled_spirit,
            artificer_instinctual_work: format!(
                "Instinctive honeycomb-like works ({} stages: Pyramids/Obelisks -> Plant-Architecture -> \
                 Hieroglyphs -> Memnon resonance & Black Stone -> Sphinx riddle)",
                self.completed_works.len()
            ),
            emergence_of_self_conscious_artist: FuerSich::new(
                "Spirit is artist: thought engendering thought in a lucid living presence purged of natural monsters"
                    .to_string(),
            ),
        }
    }
}

impl ShapeOfConsciousness for TheArtificer {
    const NAME: &'static str = "VII.A.c The Artificer (Werkmeister)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 34, 42, 455, 458);

    type Certainty = String;
    type Truth = NaturalReligionOutcome;
    type Contradiction = ArtificerContradiction;
    type Next = NaturalReligionOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            ArtificerContradiction::InstinctiveSplitBetweenOuterShellAndInnerSpeech {
                stages_forged: self.completed_works.len(),
                memnon_lacked_inner_speech: self.memnon_lacks_inner_speech(),
                sphinx_remained_ambiguous_riddle: self.has_forged_sphinx(),
            },
        )
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.forge_full_progression();
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Citation::new(BookPart::Ch7Religion, 34, 38, 455, 457),
            TransitionKind::Externalization,
            "Artificer: Pyramids, Plant-Architecture & Hieroglyphs",
            "Instinctive craftsmanship builds rigid crystalline tombs, plant-ornamented habitats, and animal-human hieroglyphs",
            "Soul (active self-consciousness) and body (thing-like shell) remain externally juxtaposed",
            "Formative labor approaches the human form while still haunted by nature's unconsciousness",
        );

        trace.record(
            Citation::new(BookPart::Ch7Religion, 39, 42, 457, 458),
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Memnon's solar resonance, the black stone, and the Sphinx dissolve as spirit meets spirit: 'Spirit is artist' -> VII.B Art-Religion",
        );

        self.determinate_negate()
    }
}

impl Sublate<NaturalReligionOutcome> for TheArtificer {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> NaturalReligionOutcome {
        self.experience(trace)
    }
}

/// Runs the complete dialectical movement of **VII.A Natural Religion**
/// (`VII.22–42`, `[M450–M458]`), transforming [`ImmediateReligiousSpirit`] into
/// [`NaturalReligionOutcome`].
pub fn run(
    input: ImmediateReligiousSpirit,
    trace: &mut PhenomenologicalTrace,
) -> NaturalReligionOutcome {
    let light = DivineLight::from_immediate_spirit(input);
    let plant_animal = light.sublate(trace);
    let artificer = plant_animal.sublate(trace);
    artificer.sublate(trace)
}

/// Paragraph coverage for **VII.A Natural Religion** (`VII.22–42`, `[M450–M458]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.A Natural Religion: Principle of Religious Diversity & Embodiment",
            rust_module: "natural_and_art::natural_religion",
            citation: Citation::new(BookPart::Ch7Religion, 22, 26, 450, 452),
            core_concepts: &[
                "Consciousness vs Self-Consciousness in Religion",
                "Representational Self vs Actual Self",
                "Critique of Unreconciled Oriental Incarnation",
            ],
        },
        SectionCoverage {
            heading: "VII.A.a The Divine Light (Lichtwesen)",
            rust_module: "natural_and_art::natural_religion",
            citation: Citation::new(BookPart::Ch7Religion, 27, 30, 452, 454),
            core_concepts: &[
                "Pure Divine Light vs Darkness",
                "Streams of Fire Consuming Shapes",
                "Names of the Many-Named One",
                "Dispersal of Light into Self-Oriented Forms",
            ],
        },
        SectionCoverage {
            heading: "VII.A.b Plant and Animal",
            rust_module: "natural_and_art::natural_religion",
            citation: Citation::new(BookPart::Ch7Religion, 31, 33, 454, 455),
            core_concepts: &[
                "Religion of Animated Perception",
                "Innocent Flower Religion",
                "Warring Animal Folk-Spirits",
                "Steady-Handed Positive Laboring Self",
            ],
        },
        SectionCoverage {
            heading: "VII.A.c The Artificer (Werkmeister)",
            rust_module: "natural_and_art::natural_religion",
            citation: Citation::new(BookPart::Ch7Religion, 34, 42, 455, 458),
            core_concepts: &[
                "Instinctive Labor Like Bees Building Honeycombs",
                "Crystalline Pyramids & Obelisks",
                "Plant-Ornamented Free-Formed Architecture",
                "Animal-Human Hieroglyphs",
                "Mute Memnon Statue (Resonance, Not Speech) & Black Stone",
                "Self-Riddling Sphinx -> Spirit Is Artist",
            ],
        },
    ]
}

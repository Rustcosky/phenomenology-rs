//! VII.B.c. Spiritual Artwork: Epic, Tragedy, and Comedy
//! (`VII.85–119`, `[M474–M488]`).
//!
//! Having overcome both the mute exteriority of the Olympic Athlete and the
//! formless intoxication of Bacchic frenzy, Art-Religion enters its highest
//! medium — clear, universal **Speech** — unfolding across three literary-
//! religious forms:
//!
//! 1. **Epic** (*Epos*, Homer, `VII.85–94`, `[M474–M478]`): the **Bard**
//!    (*Sänger*), inspired by *mnēmosýnē*, weaves the pan-Hellenic pantheon
//!    through a representational **Syllogism** (Gods — Heroes — Bard), exposing
//!    the comic muddle of double agency and leaving empty **Necessity / Fate**
//!    hovering impersonally over gods and mortals alike.
//! 2. **Tragedy** (*Tragödie*, Aeschylus / Sophocles, with Shakespearean
//!    comparisons to *Macbeth* and *Hamlet*, `VII.95–111`, `[M478–M485]`):
//!    the hero speaks directly through the **Mask** (*Persona*) before the
//!    powerless **Chorus** of elders (Fear and Compassion); ethical substance
//!    and epistemic form split into **Apollo/Light** vs **Furies/Darkness**
//!    linked by **Zeus** as empty necessity; both powers prove equally right
//!    and equally wrong, reconciled only in the forgetting (**Lethe**) of death
//!    or absolution, completing the **depopulation of heaven** and dissociating
//!    the hero into **Mask and Actor**.
//! 3. **Comedy** (*Komödie*, Aristophanes' *Knights* and *Clouds*, `VII.112–119`,
//!    `[M485–M488]`): the actor **drops the mask**, revealing the actual
//!    individual self as the fate of the gods, laughing away natural pretension,
//!    the self-duping *demos*, and dialectical *Clouds* ("Rational thought"),
//!    and establishing in fearless contentment the speculative proposition
//!    **"The self is a being that is absolute"** — emptying heaven and
//!    delivering [`ArtReligionOutcome`] to **VII.C Manifest Religion**.

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, ArtReligionOutcome, BookPart, Citation, Comparison, DeterminateNegation,
    FuerSich, Moment, NaturalReligionOutcome, PhenomenologicalTrace, SectionCoverage,
    ShapeOfConsciousness, SpeculativeProposition, Sublate, Syllogism, TransitionKind,
};

use super::abstract_and_living_art::LivingArtOutcome;

// ---------------------------------------------------------------------------
// VII.B.c (1) Epic (Epos, VII.85–94 [M474–M478])
// ---------------------------------------------------------------------------

/// The pan-Hellenic circle of exemplary divine figures coalescing in epic
/// speech (`VII.85–86 [M474–M475]`): a joint coalition under a supreme
/// commander rather than a permanently imposed unitary state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanHellenicPantheon {
    pub national_spirits_united_in_speech: bool,
    pub supreme_commander_not_sovereign: &'static str,
    pub exemplary_figures: Vec<&'static str>,
}

/// The epic **Bard** (*Sänger*, `VII.87 [M475–M476]`): sole actual source
/// engendering the epic world via *mnēmosýnē* (inwardizing recollection), an
/// organ that vanishes in his muse and common song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicBard {
    pub pathos_is_mnemosyne: bool,
    pub organ_vanishing_in_muse: bool,
    pub stands_aloof_from_action: bool,
}

/// The comic muddle of double agency and Olympian bluster in Epic (`VII.88–92`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicDoubleAgencyMuddle {
    /// `VII.88`: Action disturbs ethical tranquility and tramples graves haunted by blood ties.
    pub deed_arouses_departed_shades: bool,
    /// `VII.89`: Same deed done by gods and men -> gods laughably irrelevant, human toil futile.
    pub gods_laughably_irrelevant_and_mortals_futile: bool,
    /// `VII.91–92`: Eternal gods fighting each other in comical forgetfulness of their eternity —
    /// a risk-free, self-secure blustering game without consequence.
    pub comic_forgetfulness_of_eternal_gods: bool,
}

/// Nonconceptual **Necessity / Fate** hovering impersonally over gods and
/// mortals in Epic (`VII.93–94 [M478]`): lends seriousness to the gods' frolics
/// while the radiant hero (Achilles) gloomily expects an early death.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicAbstractNecessity {
    pub nonconceptual_abyss_over_gods_and_mortals: bool,
    pub hero_gloomily_expects_early_death: bool,
}

/// Immanent contradiction of **Epic** (`VII.93–94`):
/// the two extremes of the epic syllogism — empty abstract Necessity and the
/// aloof narrating Bard — remain external to the ethical content; both must
/// enter directly into the action so the hero speaks in the first person
/// (**Tragedy**).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EpicContradiction {
    /// `VII.89–94`: Double-agency muddle, comic Olympian strife, and the external
    /// split between empty Fate and the aloof narrating Bard force convergence
    /// into Tragedy.
    AloofBardAndEmptyExternalNecessity,
}

impl fmt::Display for EpicContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Epic splits action between laughably meddling gods and futile mortals under an empty \
             nonconceptual abyss of Necessity, while the Bard narrates aloofly from outside; both \
             extremes must enter the ethical content directly in first-person speech (Tragedy)"
        )
    }
}

/// **VII.B.c (1) Epic** (*Epos*, `VII.85–94`, `[M474–M478]`):
/// representational universal speech structured by the syllogism
/// `Pantheon (Universal) — Heroes (Particular) — Bard (Singular)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicArtwork {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_living_art: Moment<AnUndFuerSich<String>>,
    /// `VII.87 [M475–M476]`: Syllogism mediating the universal world of the gods
    /// and the singular real-life Bard through the particular heroes.
    pub syllogism: Syllogism<PanHellenicPantheon, Vec<&'static str>, EpicBard>,
    pub double_agency: EpicDoubleAgencyMuddle,
    pub necessity: EpicAbstractNecessity,
    pub certainty_claim: String,
}

impl EpicArtwork {
    /// Enters Spiritual Artwork from the pan-Hellenic universality of the
    /// Olympic Athlete (`VII.84–87`).
    pub fn emerge_from(input: LivingArtOutcome) -> Self {
        let pantheon = PanHellenicPantheon {
            national_spirits_united_in_speech: true,
            supreme_commander_not_sovereign: "Zeus / Agamemnon as coalition commander",
            exemplary_figures: vec!["Zeus", "Athena", "Apollo", "Poseidon", "Aphrodite", "Ares"],
        };
        let heroes = vec!["Achilles", "Odysseus", "Hector", "Agamemnon"];
        let bard = EpicBard {
            pathos_is_mnemosyne: true,
            organ_vanishing_in_muse: true,
            stands_aloof_from_action: true,
        };

        Self {
            natural_religion: input.natural_religion,
            preserved_living_art: Moment::preserve(
                "LivingArtUniversalSpeech",
                input.universal_speech_element,
            ),
            syllogism: Syllogism::new(pantheon, heroes, bard),
            double_agency: EpicDoubleAgencyMuddle {
                deed_arouses_departed_shades: true,
                gods_laughably_irrelevant_and_mortals_futile: true,
                comic_forgetfulness_of_eternal_gods: true,
            },
            necessity: EpicAbstractNecessity {
                nonconceptual_abyss_over_gods_and_mortals: true,
                hero_gloomily_expects_early_death: true,
            },
            certainty_claim:
                "The Bard weaves gods and heroes into one universal world through mnēmosýnē"
                    .to_string(),
        }
    }

    /// Closes the epic syllogism (`VII.87`) by reporting how Universal (Gods),
    /// Particular (Heroes), and Singular (Bard) are synthetically linked.
    pub fn describe_syllogism(&self) -> String {
        format!(
            "Universal({} gods) -- Particular({} heroes) -- Singular(Bard via mnēmosýnē={})",
            self.syllogism.universal.exemplary_figures.len(),
            self.syllogism.particular.len(),
            self.syllogism.singular.pathos_is_mnemosyne,
        )
    }
}

impl DeterminateNegation for EpicArtwork {
    type Negated = TragicArtwork;

    fn determinate_negate(self) -> Self::Negated {
        let mediated_epic = self.syllogism.mediate(|pantheon, heroes, bard| {
            format!(
                "Epic world of {} gods and {} heroes narrated by aloof Bard (mnēmosýnē={})",
                pantheon.exemplary_figures.len(),
                heroes.len(),
                bard.pathos_is_mnemosyne
            )
        });

        TragicArtwork {
            natural_religion: self.natural_religion,
            preserved_epic: Moment::preserve("EpicSyllogism", mediated_epic),
            actor_and_mask: ActorAndMask {
                hero_speaks_directly_not_narrated: true,
                actor_essential_to_mask: true,
                dissociated_into_persona_and_actual_self: true,
            },
            chorus: ChorusOfElders {
                powerless_wisdom_of_common_folk: true,
                piecemeal_hymns_without_negative_potency: true,
                benumbing_fear: true,
                ineffectual_compassion: true,
                comfortless_submission_to_alien_fate: true,
            },
            substance_split: (
                EthicalPower::HumanLawUpperWorld,
                EthicalPower::DivineLawNetherWorld,
            ),
            epistemic_split: TragicEpistemicTriad {
                revealing_light_god: "Phoebus Apollo (sun-born god of the deceptive oracle)",
                hidden_ambush_power: "The Furies (Eumenides sitting on the same throne as Zeus)",
                zeus_as_empty_necessity: AnSich::new(
                    "Zeus: indivisible simplicity of abstract necessity interconnecting light and darkness",
                ),
            },
            paradigms: TragicHeroParadigm::ALL.to_vec(),
            reconciliations: vec![
                TragicReconciliation::LetheOfNetherworldDeath,
                TragicReconciliation::LetheOfUpperWorldAbsolution {
                    absolved_from_criminality: true,
                    guilt_remains_undeniable: true,
                },
            ],
            heaven_depopulated: true,
            certainty_claim:
                "The tragic hero articulates universal ethical pathos through the Mask before the Chorus under Zeus's necessity"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for EpicArtwork {
    const NAME: &'static str = "VII.B.c (1) Spiritual Artwork: Epic (Epos)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 85, 94, 474, 478);

    type Certainty = String;
    type Truth = TragicArtwork;
    type Contradiction = EpicContradiction;
    type Next = TragicArtwork;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(EpicContradiction::AloofBardAndEmptyExternalNecessity)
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
            "Narrative epic sublates into the higher first-person idiom of Tragedy, where the hero speaks directly through the Mask",
        );

        self.determinate_negate()
    }
}

impl Sublate<TragicArtwork> for EpicArtwork {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> TragicArtwork {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.c (2) Tragedy (Tragödie, VII.95–111 [M478–M485])
// ---------------------------------------------------------------------------

/// The tragic **Actor and Mask** (*Persona*, `VII.95, 111 [M478–M479, M485]`):
/// just as the sculptor's hand is essential to statuary, the real human actor
/// is essential to his mask — yet because true unity of self, fate, and
/// substance is not yet present, solidarity remains "hypocritical" and the
/// tragic hero splits into **Mask (`Persona`) and Actor (`ActualSelf`)**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorAndMask {
    pub hero_speaks_directly_not_narrated: bool,
    pub actor_essential_to_mask: bool,
    pub dissociated_into_persona_and_actual_self: bool,
}

/// The tragic **Chorus of Elders** (`VII.96–97 [M479–M480]`):
/// voices the powerless wisdom of the common people — passive material lacking
/// negative conceptual potency, praising piecemeal gods in hymns and left with
/// benumbing **Fear** (*phobos*) and ineffectual **Compassion** (*eleos*) in
/// comfortless submission to "alien fate".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChorusOfElders {
    pub powerless_wisdom_of_common_folk: bool,
    pub piecemeal_hymns_without_negative_potency: bool,
    pub benumbing_fear: bool,
    pub ineffectual_compassion: bool,
    pub comfortless_submission_to_alien_fate: bool,
}

/// The two substantive ethical powers narrowing the diversiform Olympic
/// pantheon (`VII.99 [M480–M481]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EthicalPower {
    /// Human right, law of the world above, nation/government, masculine (`VII.99`).
    HumanLawUpperWorld,
    /// Divine right, law of the netherworld, family/hearth, feminine (`VII.99`).
    DivineLawNetherWorld,
}

/// The three modes of divine being remaining in Tragedy (`VII.104–106 [M482–M483]`):
/// revealing Light (**Phoebus Apollo**), concealed Ambush (**The Furies**), and
/// **Zeus** as the empty necessity interconnecting them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TragicEpistemicTriad {
    pub revealing_light_god: &'static str,
    pub hidden_ambush_power: &'static str,
    pub zeus_as_empty_necessity: AnSich<&'static str>,
}

/// Verdict on trusting oracular / spectral revelation in Tragedy (`VII.101–108`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OracleVerdict {
    /// Deceived by the inherent equivocation of knowing vs not-knowing (`VII.101, 107`).
    DeceivedByEquivocalRevelation,
    /// Well-founded circumspect mistrust demanding independent proof (`VII.102–103`).
    CircumspectMistrustDemandsProof,
}

/// Hegel's four literary paradigms of tragic knowing vs not-knowing (`VII.101–102`,
/// Fuss & Dobbins footnotes 3–8 `[M481–M482]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TragicHeroParadigm {
    /// `VII.101 n.3`: Oedipus — unlocked the riddle of the Sphinx yet sent to ruin by Apollo's oracle.
    Oedipus,
    /// `VII.101 n.4`: Orestes — gave childlike trust to Apollo's command yet pursued by the Furies.
    Orestes,
    /// `VII.101 n.6–7`: Macbeth — lured into crime by equivocating witches (on par with Delphic priestess).
    Macbeth,
    /// `VII.102 n.8`: Hamlet — purer, more circumspect consciousness tarrying over revenge,
    /// suspecting his father's ghost might be the devil, and contriving additional proof.
    Hamlet,
}

impl TragicHeroParadigm {
    /// All four literary figures explicitly compared by Hegel in `VII.101–102`.
    pub const ALL: [Self; 4] = [Self::Oedipus, Self::Orestes, Self::Macbeth, Self::Hamlet];

    /// Evaluates Hegel's judgment on each hero's relation to revealed/spectral speech (`VII.101–103`).
    pub const fn oracle_verdict(self) -> OracleVerdict {
        match self {
            Self::Oedipus | Self::Orestes | Self::Macbeth => {
                OracleVerdict::DeceivedByEquivocalRevelation
            }
            Self::Hamlet => OracleVerdict::CircumspectMistrustDemandsProof,
        }
    }
}

/// The two forms of tragic reconciliation through **Lethe** (forgetting, `VII.109 [M483–M484]`):
/// both opposing powers prove equally right and equally wrong, and vanish into
/// the indivisible simplicity of Zeus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TragicReconciliation {
    /// `VII.109`: Death — the Lethe of the netherworld.
    LetheOfNetherworldDeath,
    /// `VII.109`: Absolution in the world above (e.g. Orestes) — absolved from
    /// *criminality* with expiatory peace of mind, though never from *guilt*,
    /// since consciousness having committed the act cannot deny it.
    LetheOfUpperWorldAbsolution {
        absolved_from_criminality: bool,
        guilt_remains_undeniable: bool,
    },
}

/// Immanent contradiction of **Tragedy** (`VII.110–112`):
/// Tragedy completes the **depopulation of heaven**, reducing all individual
/// gods into Zeus's empty unconscious necessity — whose real negative potency
/// is actually *self-consciousness itself*; thus the tragic hero splits into
/// **Mask and Actor**, compelling the actor to step forth from the mask (**Comedy**).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TragedyContradiction {
    /// `VII.110–112`: Depopulated heaven leaves only empty Zeus/Fate opposed to
    /// the actor; external "hypocritical" solidarity breaks open as Mask and Actor
    /// dissociate.
    DissociationOfMaskAndActualActor { heaven_depopulated: bool },
}

impl fmt::Display for TragedyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Tragedy completes the depopulation of heaven through Lethe and equal wrongness of \
             Apollo and the Furies, leaving only Zeus's empty necessity; because actual \
             self-consciousness is itself that negative power, the hero dissociates into Mask \
             and Actor, compelling self-consciousness to step forth from the mask (Comedy)"
        )
    }
}

/// **VII.B.c (2) Tragedy** (*Tragödie*, `VII.95–111`, `[M478–M485]`):
/// conceptual splitting of ethical substance and epistemic form culminating in
/// Lethe, the depopulation of heaven, and the split of Mask from Actor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TragicArtwork {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_epic: Moment<String>,
    pub actor_and_mask: ActorAndMask,
    pub chorus: ChorusOfElders,
    pub substance_split: (EthicalPower, EthicalPower),
    pub epistemic_split: TragicEpistemicTriad,
    pub paradigms: Vec<TragicHeroParadigm>,
    pub reconciliations: Vec<TragicReconciliation>,
    /// `VII.110 [M484]`: Already accomplishes the ouster of insubstantial
    /// representational gods demanded by the philosophers of antiquity.
    pub heaven_depopulated: bool,
    pub certainty_claim: String,
}

impl TragicArtwork {
    /// Confirms Hegel's verdict (`VII.109`): both opposing powers are equally
    /// right and equally wrong, and absolution clears criminality without
    /// erasing undeniable guilt.
    pub fn absolution_preserves_guilt(&self) -> bool {
        self.reconciliations.iter().any(|r| {
            matches!(
                r,
                TragicReconciliation::LetheOfUpperWorldAbsolution {
                    absolved_from_criminality: true,
                    guilt_remains_undeniable: true,
                }
            )
        })
    }
}

impl DeterminateNegation for TragicArtwork {
    type Negated = ComicArtwork;

    fn determinate_negate(self) -> Self::Negated {
        // VII.112: "The self-consciousness of the heroes must now step forth from
        // its mask and show that it knows itself to be the fate of the gods..."
        ComicArtwork {
            natural_religion: self.natural_religion,
            preserved_tragedy: Moment::preserve(
                "TragicDepopulationOfHeaven",
                self.epistemic_split.zeus_as_empty_necessity,
            ),
            mask_state: ComicMaskState::WornIronically,
            natural_irony: NaturalSelfSufficiencyIrony {
                habitat_and_feast_expose_natures_secret: true,
                bread_and_wine_irony_explicit: true,
            },
            demos_satire: DemosAndDemagogues {
                aristophanes_knights_demos_dupes_itself: true,
                commonality_vs_commonplaceness: true,
                private_interest_derides_public_order: true,
            },
            clouds_satire: RationalThoughtAsClouds {
                aristophanes_clouds_gods_become_vapors: true,
                abstract_ideas_of_beautiful_and_good: ("The Beautiful", "The Good"),
                corrupts_carefree_youth_and_arms_anxious_elders: true,
                vacuous_plaything_of_caprice: true,
            },
            speculative_proposition: SpeculativeProposition::new(
                FuerSich::new("The actual individual self"),
                AnSich::new("Absolute being (emptied heaven & fate)"),
                "The self is a being that is absolute",
            ),
            healthy_contentment_with_nullity: true,
            certainty_claim:
                "The actual self drops the mask, laughs away gods, demos, and clouds, and abides as absolute being"
                    .to_string(),
        }
    }
}

impl ShapeOfConsciousness for TragicArtwork {
    const NAME: &'static str = "VII.B.c (2) Spiritual Artwork: Tragedy (Tragödie)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 95, 111, 478, 485);

    type Certainty = String;
    type Truth = ComicArtwork;
    type Contradiction = TragedyContradiction;
    type Next = ComicArtwork;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(TragedyContradiction::DissociationOfMaskAndActualActor {
            heaven_depopulated: self.heaven_depopulated,
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Citation::new(BookPart::Ch7Religion, 95, 103, 478, 482),
            TransitionKind::Inversion,
            "Tragedy: Mask, Chorus & Deceptive Oracles",
            "Hero articulates universal ethical right backed by Apollo's revealing light before the fearful, compassionate Chorus",
            "Knowing proves inherently not-knowing (Oedipus, Orestes, Macbeth vs circumspect Hamlet); acting rouses the Furies onto Zeus's throne",
            "Ethical substance narrows to equal opposing powers of upper/nether law and light/darkness",
        );

        trace.record(
            Citation::new(BookPart::Ch7Religion, 104, 111, 482, 485),
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Lethe of death and absolution depopulate heaven into Zeus's empty simplicity; hero splits into Mask and Actor -> Comedy",
        );

        self.determinate_negate()
    }
}

impl Sublate<ComicArtwork> for TragicArtwork {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ComicArtwork {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.B.c (3) Comedy (Komödie, VII.112–119 [M485–M488])
// ---------------------------------------------------------------------------

/// The dramatic gesture defining **Comedy** (`VII.112–113, 119 [M485, M488]`):
/// the actor plays ironically with the mask and then **drops the mask**,
/// reemerging in his own naked ordinariness so performer, persona, and
/// spectator coalesce completely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComicMaskState {
    /// `VII.113`: The self dons the mask ironically to expose any abstract
    /// universal power pretending to be divine.
    WornIronically,
    /// `VII.113, 119`: The actor lets the mask drop — player, persona, and
    /// spectator stand revealed as one ordinary actual self, the fate of the gods.
    DroppedRevealingOrdinarySelf,
}

/// First comic dissolution (`VII.115 [M486]`):
/// by adorning itself with nature and feasting on bread and wine, self-consciousness
/// becomes explicitly conscious of the irony that nature's "inner essence"
/// belongs to the self.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalSelfSufficiencyIrony {
    pub habitat_and_feast_expose_natures_secret: bool,
    pub bread_and_wine_irony_explicit: bool,
}

/// Second comic dissolution (`VII.116 [M486]`, Aristophanes' *Knights*):
/// the *demos* (common mass) imagines itself lord and ruler yet dupes itself,
/// exposing the laughable contrast between commonality and commonplaceness,
/// public order as theorized vs private self-interest deriding it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemosAndDemagogues {
    pub aristophanes_knights_demos_dupes_itself: bool,
    pub commonality_vs_commonplaceness: bool,
    pub private_interest_derides_public_order: bool,
}

/// Third comic dissolution (`VII.117–118 [M486–M487]`, Aristophanes' *Clouds*):
/// rational dialectical thought refines the chorus's fixed maxims into simple
/// abstract ideas (`The Beautiful`, `The Good`) and strips gods of imaginative
/// flesh until they evaporate into **ephemeral vapors (*Clouds*)** — vacuous
/// vessels filled with arbitrary caprice, corrupting carefree youth and arming
/// careworn elders with deception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RationalThoughtAsClouds {
    pub aristophanes_clouds_gods_become_vapors: bool,
    pub abstract_ideas_of_beautiful_and_good: (&'static str, &'static str),
    pub corrupts_carefree_youth_and_arms_anxious_elders: bool,
    pub vacuous_plaything_of_caprice: bool,
}

/// Immanent contradiction consummating **Comedy** and all **Art-Religion** (`VII.119`):
/// by laughing away every alien universal into pure self-certainty ("The self is
/// a being that is absolute"), Comedy unites unconscious Fate with the self yet
/// empties heaven completely — preparing the speculative recoil into **VII.C
/// Manifest Religion** (where Absolute Being itself becomes an actual human Self
/// amid the painful loss of the ancient world).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComedyContradiction {
    /// `VII.119`: All alienness is dissolved into fearless comic contentment,
    /// completing Art-Religion and leaving an emptied heaven ready for Manifest
    /// Religion's recoil ("Absolute Being is the Self").
    EmptiedHeavenCompletesArtReligion { mask_dropped: bool },
}

impl fmt::Display for ComedyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Dropping the mask, Comedy dissolves gods, demos, and rational Clouds into the sole \
             actuality of the individual self ('The self is a being that is absolute'); Art-Religion \
             comes full circle in fearless contentment while emptying heaven for Manifest Religion"
        )
    }
}

/// **VII.B.c (3) Comedy** (*Komödie*, `VII.112–119`, `[M485–M488]`):
/// consummation of Art-Religion in which the actor drops the mask, unites
/// performer with persona and spectator, and establishes `"The self is a being
/// that is absolute"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComicArtwork {
    pub natural_religion: Moment<NaturalReligionOutcome>,
    pub preserved_tragedy: Moment<AnSich<&'static str>>,
    pub mask_state: ComicMaskState,
    pub natural_irony: NaturalSelfSufficiencyIrony,
    pub demos_satire: DemosAndDemagogues,
    pub clouds_satire: RationalThoughtAsClouds,
    /// `VII.119`: Speculative proposition consummating Art-Religion —
    /// `"The self is a being that is absolute"` (*Das Selbst ist das absolute Wesen*).
    pub speculative_proposition: SpeculativeProposition<FuerSich<&'static str>, AnSich<&'static str>>,
    /// `VII.119 [M488]`: Healthy, fearless contentment (*Wohlbefinden*) aware of
    /// how trivial and unimposing all alienness is.
    pub healthy_contentment_with_nullity: bool,
    pub certainty_claim: String,
}

impl ComicArtwork {
    /// Performs the defining comedic act (`VII.112–113, 119`):
    /// the actor **drops the mask** so player, persona, and spectator coalesce
    /// in naked ordinary actuality.
    pub fn drop_the_mask(&mut self) {
        self.mask_state = ComicMaskState::DroppedRevealingOrdinarySelf;
    }

    /// Returns `true` once the comic actor has dropped the mask (`VII.113`).
    pub const fn is_mask_dropped(&self) -> bool {
        matches!(self.mask_state, ComicMaskState::DroppedRevealingOrdinarySelf)
    }
}

impl DeterminateNegation for ComicArtwork {
    type Negated = ArtReligionOutcome;

    fn determinate_negate(self) -> Self::Negated {
        // Demonstrate the speculative recoil anticipating VII.C Manifest Religion:
        // "The self is a being that is absolute" recoils into "Absolute being is the self".
        let recoiled = self.speculative_proposition.recoil();
        let sentence = recoiled.sentence;

        ArtReligionOutcome {
            natural_religion: self.natural_religion,
            comic_mask_dropped: matches!(
                self.mask_state,
                ComicMaskState::DroppedRevealingOrdinarySelf
            ),
            proposition_self_is_absolute_essence: sentence,
        }
    }
}

impl ShapeOfConsciousness for ComicArtwork {
    const NAME: &'static str = "VII.B.c (3) Spiritual Artwork: Comedy (Komödie)";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 112, 119, 485, 488);

    type Certainty = String;
    type Truth = ArtReligionOutcome;
    type Contradiction = ComedyContradiction;
    type Next = ArtReligionOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(ComedyContradiction::EmptiedHeavenCompletesArtReligion {
            mask_dropped: self.is_mask_dropped(),
        })
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.drop_the_mask();
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Citation::new(BookPart::Ch7Religion, 112, 116, 485, 486),
            TransitionKind::Reversal,
            "Comedy: Dropping the Mask & Satire of Demos (Knights)",
            "Actor drops the mask so player, persona, and spectator stand identical as the fate of the gods",
            "Nature's self-sufficiency and the self-duping demos (Aristophanes' Knights) expose every pretentious universal as laughable",
            "Actual individual selfhood reveals itself as the sole negative force sustaining itself amidst vanished pretensions",
        );

        trace.record(
            Citation::new(BookPart::Ch7Religion, 117, 119, 486, 488),
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty().clone(),
            contradiction,
            "Dialectical Clouds evaporate the gods; Art-Religion consummates in 'The self is a being that is absolute' -> VII.C Manifest Religion",
        );

        self.determinate_negate()
    }
}

impl Sublate<ArtReligionOutcome> for ComicArtwork {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ArtReligionOutcome {
        self.experience(trace)
    }
}

/// Runs the complete dialectical movement of **VII.B.c Spiritual Artwork**
/// (`VII.85–119`, `[M474–M488]`): Epic -> Tragedy -> Comedy -> [`ArtReligionOutcome`].
pub fn run(input: LivingArtOutcome, trace: &mut PhenomenologicalTrace) -> ArtReligionOutcome {
    let epic = EpicArtwork::emerge_from(input);
    let tragedy = epic.sublate(trace);
    let comedy = tragedy.sublate(trace);
    comedy.sublate(trace)
}

/// Paragraph coverage for **VII.B.c Spiritual Artwork** (`VII.85–119`, `[M474–M488]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.B.c Spiritual Artwork: Epic (Epos — Pantheon, Bard, Syllogism & Fate)",
            rust_module: "natural_and_art::spiritual_artwork",
            citation: Citation::new(BookPart::Ch7Religion, 85, 94, 474, 478),
            core_concepts: &[
                "Pan-Hellenic Pantheon in Universal Speech",
                "The Bard (Sänger) & Mnēmosýnē",
                "Epic Syllogism (Gods — Heroes — Bard)",
                "Comic Double-Agency Muddle & Olympian Bluster",
                "Nonconceptual Abyss of Necessity (Fate)",
            ],
        },
        SectionCoverage {
            heading: "VII.B.c Spiritual Artwork: Tragedy (Mask, Chorus, Apollo vs Furies & Lethe)",
            rust_module: "natural_and_art::spiritual_artwork",
            citation: Citation::new(BookPart::Ch7Religion, 95, 111, 478, 485),
            core_concepts: &[
                "Hero Speaking Directly Through the Mask (Persona)",
                "Powerless Chorus of Elders (Fear & Compassion)",
                "Human Upper-World Law vs Divine Netherworld Law",
                "Phoebus Apollo vs Furies & Zeus as Empty Necessity",
                "Oedipus, Orestes, Macbeth & Circumspect Hamlet",
                "Lethe of Death & Absolution (Criminality vs Guilt)",
                "Depopulation of Heaven & Split of Mask from Actor",
            ],
        },
        SectionCoverage {
            heading: "VII.B.c Spiritual Artwork: Comedy (Dropping the Mask, Knights, Clouds & Absolute Self)",
            rust_module: "natural_and_art::spiritual_artwork",
            citation: Citation::new(BookPart::Ch7Religion, 112, 119, 485, 488),
            core_concepts: &[
                "Actor Drops the Mask (Player, Persona & Spectator Identical)",
                "Irony of Bread, Wine & Natural Self-Sufficiency",
                "Self-Duping Demos (Aristophanes' Knights)",
                "Rational Thought Dissolving Gods into Vapors (Aristophanes' Clouds)",
                "Speculative Proposition: The Self Is a Being That Is Absolute",
                "Healthy Contentment Consummating Art-Religion",
            ],
        },
    ]
}

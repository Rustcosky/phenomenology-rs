//! **V.B.a Pleasure and Necessity** (*Die Lust und die Notwendigkeit*,
//! `V.204–217`, `[M240–M244]`).
//!
//! Casting off the *"gray and fading shadows"* of custom, observation, and
//! theory (`V.205`), rational individuality is driven by an **earthy spirit**
//! (Goethe's *Faust* — adapted Mephistopheles quatrain, `V.205`) to plunge into
//! life and snatch pleasure *"as though it were ripe fruit that halfway meets
//! the hand that picks it"* (`V.206`).
//!
//! Unlike Chapter IV's appetitive desire, which destroyed its living object
//! utterly, rational pleasure cancels only the *form* of alien independence
//! within the element of the Category (`V.207`). Yet in beholding the union of
//! two autonomous self-consciousnesses, singular individuality defeats its own
//! purpose (`V.208–209`): stripped of ethical content, its actualization
//! unfolds only bare categorical modalities (*sheer oneness*, *sheer
//! diversity*, and *interrelation*, `V.210–212`) — which manifest as cold,
//! alien, blind **Necessity / Fate** (*Notwendigkeit / Schicksal*). In *"taking
//! life"*, he *"embraced death"* (`V.214`), becoming an unmediated **riddle to
//! itself** (`V.215–216`) until reflection recognizes this necessity as its own
//! essence (`V.217`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    Moment, ObservationalOutcome, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness,
    Sublate, TransitionKind,
};

use super::ethical_anticipation::SelfActualizationGround;
use super::law_of_the_heart::HeartLawConsciousness;

/// The Faustian stance launching V.B.a (`V.205–206`, `[M240]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaustianStance {
    /// Receding gray shadows left behind (`V.205`).
    pub discarded_shadows: [&'static str; 3],
    /// Driving principle: not godlike theoretical universality, but earthy spirit.
    pub driving_spirit: &'static str,
    /// Freely adapted verse from Goethe's *Faust* (`V.205`, Fuss & Dobbins p. 178).
    pub goethe_faust_verse: &'static str,
    /// Image of seizing enjoyment (`V.206`).
    pub ripe_fruit_image: &'static str,
}

impl FaustianStance {
    /// Canonical Faustian standpoint of `V.205–206`.
    pub const fn canonical() -> Self {
        Self {
            discarded_shadows: [
                "Rule of custom and common life",
                "Findings garnered by observation",
                "Achievements of theoretical inquiry",
            ],
            driving_spirit: "Earthy spirit (Erdgeist) holding individual conscious experience to be the only true reality",
            goethe_faust_verse: "Heedless of science and common sense / Paramount gifts of humankind, / He's cast his lot with the devil / And cannot but end in ruin.",
            ripe_fruit_image: "Lays hold of life as though it were ripe fruit that halfway meets the hand that picks it",
        }
    }
}

/// Contrast between Chapter IV's appetitive Desire and V.B.a's Rational Pleasure
/// (`V.207`, `[M240–M241]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesireMode {
    /// Chapter IV (*Begierde*): subsists in living existence and destroys the object entirely.
    ImmediateAppetitiveDesire,
    /// Chapter V.B.a (*Lust*): subsists in the Category and cancels only the object's
    /// *form* of alien otherness/independence.
    RationalPleasureDesire,
}

impl DesireMode {
    /// Returns `true` only for immediate appetitive desire; rational pleasure preserves
    /// the object as another self-consciousness (`V.207`).
    pub const fn destroys_object_entirely(self) -> bool {
        matches!(self, DesireMode::ImmediateAppetitiveDesire)
    }

    /// Returns the sustaining medium keeping desire and its object apart (`V.207`).
    pub const fn sustaining_element(self) -> &'static str {
        match self {
            DesireMode::ImmediateAppetitiveDesire => "Living existence (natural life)",
            DesireMode::RationalPleasureDesire => {
                "The Category (projected onto reality as each individual's sense of independence)"
            }
        }
    }
}

/// The three contentless pure modalities of essence unfolded when abstract
/// singular individuality projects itself into objective extension (`V.210–212`, `[M241–M242]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureEssenceModalities {
    /// Sheer oneness (*reine Einheit*).
    pub sheer_oneness: AnSich<&'static str>,
    /// Sheer diversity (*reiner Unterschied*).
    pub sheer_diversity: FuerAnderes<&'static str>,
    /// Indissoluble interrelation (*Beziehung*).
    pub interrelation: AnUndFuerSich<&'static str>,
}

impl PureEssenceModalities {
    /// Constructs the contentless categorical cycle of `V.211–212`.
    pub const fn abstract_cycle() -> Self {
        Self {
            sheer_oneness: AnSich::new("Sheer oneness (empty abstraction inseparable from diversity)"),
            sheer_diversity: FuerAnderes::new("Sheer diversity (empty abstraction inseparable from oneness)"),
            interrelation: AnUndFuerSich::new("Indissoluble interrelation of empty abstractions"),
        }
    }
}

/// Cold, alien, featureless **Necessity / Fate** (*Notwendigkeit / Schicksal*,
/// `V.211–216`, `[M242–M244]`): pure conceptual being seen in the form of alien
/// objectivity whose sole accomplishment is nullifying singular individuality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlindNecessity {
    pub has_positive_content: bool,
    pub sole_accomplishment: &'static str,
    pub fate_description: &'static str,
}

impl DeterminateNegation for PureEssenceModalities {
    type Negated = BlindNecessity;

    fn determinate_negate(self) -> Self::Negated {
        let _ = (self.sheer_oneness, self.sheer_diversity, self.interrelation);
        BlindNecessity {
            has_positive_content: false,
            sole_accomplishment: "Nullification of singular individuality (pulverizing hard-boiled obstinacy)",
            fate_description: "Sheer unqualified conception in the form of being: featureless, irresistible, imperturbable interrelating (Necessity / Fate)",
        }
    }
}

/// Medium attempting to reconcile singular aim/action with universal fate (`V.215`, `[M243]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconciliationMedium {
    /// Singular feeling (*Empfindung*): provides pleasure, but cannot interlink purpose
    /// and fate — producing an unmediated sheer leap and a riddle.
    Feeling,
    /// Universal thinking (*Denken*): pure selfhood capable of containing and uniting
    /// both moments.
    Thinking,
}

impl ReconciliationMedium {
    /// Returns whether this medium can reconcile singular purpose with universal necessity (`V.215`).
    pub const fn reconciles_purpose_and_fate(self) -> bool {
        matches!(self, ReconciliationMedium::Thinking)
    }
}

/// The existential ambiguity experienced by the pleasure-seeker (`V.214–216`, `[M243–M244]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakingLifeAmbiguity {
    /// *"He experiences the ambiguity implicit in his act of 'taking life': in having
    /// taken life he embraced death"* (`V.214`).
    pub epigram: &'static str,
    /// Consciousness becomes a **riddle to itself** (*Rätsel*) because consequences seem alien (`V.216`).
    pub consciousness_is_riddle_to_itself: bool,
    pub medium_used: ReconciliationMedium,
}

/// Certainty claimed by V.B.a (`V.204`, `V.208`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SingularEnjoymentCertainty {
    pub objective: &'static str,
    pub self_conception: &'static str,
    pub desire_mode: DesireMode,
}

/// Immanent contradiction of Pleasure and Necessity (`V.208–216`, `[M241–M244]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PleasureNecessityContradiction {
    pub positive_moment: &'static str,
    pub negative_moment: &'static str,
    pub blind_necessity: BlindNecessity,
    pub taking_life_ambiguity: TakingLifeAmbiguity,
}

impl fmt::Display for PleasureNecessityContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Pleasure ({}) simultaneously effects self-sublation ({}), exposing {} — {}",
            self.positive_moment,
            self.negative_moment,
            self.blind_necessity.fate_description,
            self.taking_life_ambiguity.epigram
        )
    }
}

/// **V.B.a Pleasure and Necessity** (`V.204–217`, `[M240–M244]`): the Faustian
/// individual who plunges into pleasure to realize his unique singularity in
/// another self-consciousness, only to dissolve into blind, alien Necessity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PleasureSeeker {
    pub observational: Moment<ObservationalOutcome>,
    pub faustian_stance: FaustianStance,
    pub modalities: PureEssenceModalities,
    certainty: SingularEnjoymentCertainty,
}

impl PleasureSeeker {
    /// Enters V.B.a by consuming the opening ground of active reason.
    pub fn enter_from_ground(ground: SelfActualizationGround) -> Self {
        Self {
            observational: ground.observational,
            faustian_stance: FaustianStance::canonical(),
            modalities: PureEssenceModalities::abstract_cycle(),
            certainty: SingularEnjoymentCertainty {
                objective: "See oneself as this unique individual realized in another independent self-consciousness",
                self_conception: "This unique individual existing purely for himself (für sich)",
                desire_mode: DesireMode::RationalPleasureDesire,
            },
        }
    }

    /// Evaluates what happens when the pleasure-seeker actually attains union with
    /// another autonomous self-consciousness (`V.208–214`).
    pub fn plunge_into_life(&self) -> PleasureNecessityContradiction {
        let blind_necessity = self.modalities.clone().determinate_negate();
        PleasureNecessityContradiction {
            positive_moment: "Coming into one's own as an objective self-conscious being in pleasure",
            negative_moment: "Objectifying oneself as a union of two self-consciousnesses — superseding isolated singularity into a universal",
            blind_necessity,
            taking_life_ambiguity: TakingLifeAmbiguity {
                epigram: "In having taken life he embraced death",
                consciousness_is_riddle_to_itself: true,
                medium_used: ReconciliationMedium::Feeling,
            },
        }
    }
}

impl ShapeOfConsciousness for PleasureSeeker {
    const NAME: &'static str = "V.B.a Pleasure and Necessity";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 204, 217, 240, 244);

    type Certainty = SingularEnjoymentCertainty;
    type Truth = BlindNecessity;
    type Contradiction = PleasureNecessityContradiction;
    type Next = HeartLawConsciousness;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.plunge_into_life())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = self.plunge_into_life();

        trace.record(
            Citation::new(BookPart::Ch5Reason, 204, 208, 240, 241),
            TransitionKind::Inversion,
            "V.B.a (1): Faustian Plunge into Life & Self-Defeat of Singular Pleasure",
            self.certainty.objective,
            format!(
                "{}; instead of isolated singularity, actualization produces a universal union",
                contradiction.negative_moment
            ),
            "Singular self-realization in another consciousness cancels solitary individuality",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 209, 217, 241, 244),
            TransitionKind::Reversal,
            "V.B.a (2): Blind Alien Necessity & Survival through Inwardizing Reflection",
            "Feeling directly unifies singular aim and vibrant life",
            contradiction.to_string(),
            "Self-consciousness in principle survives its loss in Necessity, realizing pure universality as its own inner essence -> Law of the Heart (V.B.b)",
        );

        let necessity_survived = FuerAnderes::new(contradiction.blind_necessity)
            .return_into_self(|nec| {
                format!(
                    "Necessity internalized as self-consciousness's own essence (sublating '{}')",
                    nec.sole_accomplishment
                )
            });

        HeartLawConsciousness::emerge_from_necessity(self.observational, necessity_survived)
    }
}

impl Sublate<HeartLawConsciousness> for PleasureSeeker {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> HeartLawConsciousness {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.B.a Pleasure and Necessity (`V.204–217`, `[M240–M244]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.B.a (1): Faustian Plunge into Life, Ripe Fruit & Pleasure Defeating Singular Individuality",
            rust_module: "active::pleasure_and_necessity",
            citation: Citation::new(BookPart::Ch5Reason, 204, 208, 240, 241),
            core_concepts: &[
                "Earthy spirit (Goethe's Faust)",
                "Plucking life like ripe fruit",
                "Rational pleasure vs. Chapter IV appetitive desire",
                "Category as sustaining element of separate individuals",
                "Pleasure superseding singularity into universal union",
            ],
        },
        SectionCoverage {
            heading: "V.B.a (2): Pure Modalities of Essence, Blind Alien Necessity & Embracing Death in Taking Life",
            rust_module: "active::pleasure_and_necessity",
            citation: Citation::new(BookPart::Ch5Reason, 209, 217, 241, 244),
            core_concepts: &[
                "Contentless modalities of essence (oneness, diversity, interrelation)",
                "Blind alien Necessity / Fate (Notwendigkeit / Schicksal)",
                "Ambiguity of 'taking life' -> embracing death",
                "Feeling's unmediated leap vs. Thinking's reconciliation",
                "Consciousness as a riddle to itself",
                "Inwardizing survival of self-consciousness in Necessity",
            ],
        },
    ]
}

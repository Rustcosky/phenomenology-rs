//! **V.B.b The Law of the Heart and Arrogance Run Amok** (*Das Gesetz des
//! Herzens und der Wahnsinn des Eigendünkels*, `V.218–236`, `[M244–M251]`).
//!
//! Having internalized Necessity as its own essence (`V.217–218`), rational
//! individuality now knows the universal law directly within itself as **the
//! Law of the Heart** — serious-minded and philanthropic (evoking Schiller's
//! *Karl Moor* and romantic social reformers, `V.222`), determined to end
//! humanity's suffering under a *"brutal world-order"* (`V.220–221`).
//!
//! Yet enacting the heart's law triggers a **double reversal** (`V.224–228`):
//! 1. Once actualized, the law becomes a matter-of-fact **public ordinance**
//!    indifferent and hostile to the heart — ceasing to be the law of *a* heart
//!    (`V.224–225`).
//! 2. Other hearts find not their own law, but *somebody else's* heart, and by
//!    the exact same principle abhor and oppose his admirable intentions
//!    (`V.226–227`).
//!
//! Discovering its own essence and its own creation directly at war inside
//! itself, consciousness sinks into **self-conscious inner derangement**
//! (*Verrücktheit*, `V.229–230`) — distinct from mere objective delusion — and
//! rages with **arrogance run amok** (*Wahnsinn des Eigendünkels*), blaming
//! *"fanatical priests, depraved despots, and their minions"* (`V.231`) while
//! actually colliding with its own internally perverted heart (`V.232–233`).
//! Exposed simultaneously as a living spiritual commonality and as **pandemic
//! strife** (*der Weltlauf*, `V.234–235`), this contradiction gives birth to
//! **Virtue** (`V.236`).

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, FuerSich, Moment, ObservationalOutcome, PhenomenologicalTrace,
    SectionCoverage, ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::virtue_and_way_of_world::KnightOfVirtue;

/// An individual heart's immediate claim to embody universal law (`V.218–223`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeartLaw {
    pub champion: &'static str,
    pub philanthropic_purpose: &'static str,
    /// Whether individuality has undergone the mediative discipline (*Zucht*) of the universal (`V.222`).
    /// For the immediate Law of the Heart this is strictly `false` — "a coarse, unmannerly character".
    pub disciplined_by_mediation: bool,
    /// Even if the established order coincides in content, the heart insists on
    /// conscious self-satisfaction in conforming or superiority in overstepping it (`V.223`).
    pub insists_on_self_satisfaction: bool,
}

impl HeartLaw {
    /// Creates a romantic philanthropic heart (`V.218–223`).
    pub const fn new(champion: &'static str, philanthropic_purpose: &'static str) -> Self {
        Self {
            champion,
            philanthropic_purpose,
            disciplined_by_mediation: false,
            insists_on_self_satisfaction: true,
        }
    }
}

/// The evolving status of the world-order confronting the heart (`V.220–235`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldOrder {
    /// `V.220–221`: Seen initially as a brutal alien order oppressing individuality and
    /// making humanity suffer (which *für uns* is the inherited cloven relation of Necessity).
    BrutalAlienOrder {
        inherited_from_necessity_behind_its_back: bool,
    },
    /// `V.224–225`: What the heart's own enacted law instantaneously turns into —
    /// an indifferent matter-of-fact general ordinance no longer belonging to the heart.
    PublicOrdinanceIndifferentToHeart,
    /// `V.227–228`, `V.234`: No longer lifeless necessity, but a living order
    /// pulsating with everyone's consciousness — a law for all hearts.
    PulsatingLawOfAllHearts,
    /// `V.235`: Pandemic strife (*Kampf Aller gegen Alle*) — each asserting his own
    /// heart only to be toppled by others = the **Way of the World** (*Weltlauf*).
    PandemicStrifeWayOfTheWorld,
}

/// Outcome of enacting the Law of the Heart into public reality (`V.224–228`, `[M246–M248]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnactmentResult {
    /// Precisely in being actualized, the law of the heart ceases to be the law of a heart (`V.224`).
    pub ceased_to_be_law_of_heart: bool,
    /// Ironic implication (`V.225`): acting to establish oneself against the universal
    /// order is a *de facto* acknowledgment that the universal order is essential.
    pub de_facto_recognized_universal_order: bool,
    /// Other hearts find somebody else's heart, not theirs, and resist by the same principle (`V.227`).
    pub opposing_hearts: Vec<&'static str>,
    /// Resulting status of the actual order (`V.228`).
    pub resulting_order: WorldOrder,
}

/// Hegel's exact philosophical distinction between mere objective delusion and
/// self-conscious inner derangement (`V.230`, `[M248–M249]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerangementKind {
    /// Taking an unreal *object* to be real: here only the envisioned object is
    /// deranged, not consciousness as such in and relative to itself (`V.230`).
    ObjectiveDelusion {
        object_mistaken_as_real: &'static str,
    },
    /// Self-consciousness itself knows its own nature to be unnatural and its own
    /// reality to be unreal — holding both contradictory sides directly as its
    /// essence, **deranged to the core** (`V.230`).
    SelfConsciousInnerDerangement {
        own_nature_taken_as_unnatural: bool,
        own_reality_taken_as_unreal: bool,
        both_contradictory_sides_held_as_essence: bool,
    },
}

impl DerangementKind {
    /// Returns `true` only when consciousness itself (not merely an external object)
    /// is internally unhinged (`V.230`).
    pub const fn is_consciousness_itself_deranged(&self) -> bool {
        matches!(self, DerangementKind::SelfConsciousInnerDerangement { .. })
    }
}

/// **Arrogance Run Amok** (*Wahnsinn des Eigendünkels*, `V.231–233`, `[M249–M250]`):
/// projecting one's own inner perversity onto external conspirators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScapegoatProjection {
    /// The external villains blamed by the raging heart (`V.231`).
    pub blamed_culprits: [&'static str; 3],
    /// Truth exposed at `V.232–233`: the heart itself (ephemeral private intent
    /// claiming to be universal order) is internally perverted and perverting.
    pub true_source_of_perversity: &'static str,
}

impl ScapegoatProjection {
    /// Constructs the projection mechanism of `V.231–233`.
    pub const fn rage_against_order() -> Self {
        Self {
            blamed_culprits: [
                "fanatical priests",
                "depraved despots",
                "their minions seeking to compensate for their own degradation",
            ],
            true_source_of_perversity: "Not an alien or adventitious individuality, but this very heart itself — internally perverted and perverting",
        }
    }
}

/// The twofold truth of the prevailing public order (`V.234–236`, `[M250–M251]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicOrderDuality {
    /// Positive truth (`V.234`): a living spiritual commonality to which even
    /// complaining individuals cling with all their hearts (losing everything if deprived of it).
    pub living_spiritual_commonality: &'static str,
    /// Negative truth (`V.235`): pandemic strife of all immediate hearts asserting
    /// and toppling one another — the **Way of the World** (*der Weltlauf*).
    pub pandemic_strife: &'static str,
    /// Resulting split (`V.236`): turbulent active individuality (Way of the World)
    /// vs. quiescent inner universal demanding sacrifice of individuality (**Virtue**).
    pub yields_virtue_vs_way_of_world: bool,
}

impl PublicOrderDuality {
    /// Exposes both sides of the public order at `V.234–236`.
    pub const fn expose() -> Self {
        Self {
            living_spiritual_commonality: "Vibrant spiritual substance in which individuals live and to which they cling even while complaining",
            pandemic_strife: "All-out resistance and free-for-all of hearts establishing themselves only to be toppled (the Way of the World)",
            yields_virtue_vs_way_of_world: true,
        }
    }
}

/// Certainty claimed by V.B.b (`V.218–222`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeartCertainty {
    pub heart: HeartLaw,
    pub thesis: &'static str,
}

/// Immanent contradiction of the Law of the Heart (`V.224–235`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawOfTheHeartContradiction {
    pub enactment: EnactmentResult,
    pub derangement: DerangementKind,
    pub projection: ScapegoatProjection,
    pub order_duality: PublicOrderDuality,
}

impl fmt::Display for LawOfTheHeartContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Enacting the heart's law turns it into an alien public ordinance rejected by {} other \
             hearts -> inner derangement projecting perversity onto {:?}, while truly: {}",
            self.enactment.opposing_hearts.len(),
            self.projection.blamed_culprits,
            self.projection.true_source_of_perversity
        )
    }
}

/// **V.B.b The Law of the Heart and Arrogance Run Amok** (`V.218–236`, `[M244–M251]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeartLawConsciousness {
    pub observational: Moment<ObservationalOutcome>,
    pub internalized_necessity: FuerSich<String>,
    pub opposing_order: WorldOrder,
    pub other_hearts: Vec<&'static str>,
    certainty: HeartCertainty,
}

impl HeartLawConsciousness {
    /// Emerges from V.B.a when self-consciousness survives Necessity and recognizes
    /// universal law directly within its own heart (`V.217–218`).
    pub fn emerge_from_necessity(
        observational: Moment<ObservationalOutcome>,
        internalized_necessity: FuerSich<String>,
    ) -> Self {
        Self {
            observational,
            internalized_necessity,
            opposing_order: WorldOrder::BrutalAlienOrder {
                inherited_from_necessity_behind_its_back: true,
            },
            other_hearts: vec![
                "Rival Philanthropist's Heart",
                "Citizen's Attached Heart",
                "Rebellious Heart",
            ],
            certainty: HeartCertainty {
                heart: HeartLaw::new(
                    "Romantic Philanthropist",
                    "Sublate cruel alien necessity and realize the welfare of humankind directly from the heart",
                ),
                thesis: "Individuality and universal necessity are directly one: the law is the law of my heart",
            },
        }
    }

    /// Enacts the heart's law into matter-of-fact reality (`V.224–228`), exposing
    /// both alienation into an indifferent public ordinance and rejection by all other hearts.
    pub fn enact_heart_law(&self) -> EnactmentResult {
        EnactmentResult {
            ceased_to_be_law_of_heart: true,
            de_facto_recognized_universal_order: true,
            opposing_hearts: self.other_hearts.clone(),
            resulting_order: WorldOrder::PulsatingLawOfAllHearts,
        }
    }

    /// Diagnoses the full derangement and emergence of the Way of the World (`V.229–236`).
    pub fn diagnose_derangement(&self) -> LawOfTheHeartContradiction {
        LawOfTheHeartContradiction {
            enactment: self.enact_heart_law(),
            derangement: DerangementKind::SelfConsciousInnerDerangement {
                own_nature_taken_as_unnatural: true,
                own_reality_taken_as_unreal: true,
                both_contradictory_sides_held_as_essence: true,
            },
            projection: ScapegoatProjection::rage_against_order(),
            order_duality: PublicOrderDuality::expose(),
        }
    }
}

impl ShapeOfConsciousness for HeartLawConsciousness {
    const NAME: &'static str = "V.B.b The Law of the Heart and Arrogance Run Amok";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 218, 236, 244, 251);

    type Certainty = HeartCertainty;
    type Truth = PublicOrderDuality;
    type Contradiction = LawOfTheHeartContradiction;
    type Next = KnightOfVirtue;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.diagnose_derangement())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = self.diagnose_derangement();

        trace.record(
            Citation::new(BookPart::Ch5Reason, 218, 227, 244, 247),
            TransitionKind::Inversion,
            "V.B.b (1): Enacting the Law of the Heart & Double Reversal",
            self.certainty.thesis,
            "Once enacted, the heart's law becomes an indifferent general ordinance no longer its own AND is abhorred by every other heart seeking its own law",
            "Public order revealed not as dead necessity, but as a living order pulsating with the consciousness of all hearts",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 228, 236, 247, 251),
            TransitionKind::Sublation,
            "V.B.b (2): Inner Derangement, Arrogance Run Amok & Birth of Virtue",
            "Perversity is an external conspiracy of fanatical priests, depraved despots, and their minions",
            contradiction.to_string(),
            "Immediate individuality is recognized as perverted and perverting; consciousness resolves to sacrifice singular individuality for the inherently true and good -> Virtue (V.B.c)",
        );

        KnightOfVirtue::emerge_from_heart_collapse(
            self.observational,
            self.internalized_necessity,
            contradiction.order_duality,
        )
    }
}

impl Sublate<KnightOfVirtue> for HeartLawConsciousness {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> KnightOfVirtue {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.B.b (`V.218–236`, `[M244–M251]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.B.b (1): The Law of the Heart, Oppressive Order & the Double Reversal of Enactment",
            rust_module: "active::law_of_the_heart",
            citation: Citation::new(BookPart::Ch5Reason, 218, 227, 244, 247),
            core_concepts: &[
                "Law of the Heart (Gesetz des Herzens)",
                "Brutal world-order & suffering humanity",
                "Undisciplined philanthropy",
                "Enactment alienating the heart's law into public ordinance",
                "Revolt of all other hearts against a stranger's law",
            ],
        },
        SectionCoverage {
            heading: "V.B.b (2): Inner Derangement, Arrogance Run Amok, Pandemic Strife & Birth of Virtue",
            rust_module: "active::law_of_the_heart",
            citation: Citation::new(BookPart::Ch5Reason, 228, 236, 247, 251),
            core_concepts: &[
                "Order pulsating with everyone's consciousness",
                "Objective delusion vs. self-conscious inner derangement (Verrücktheit)",
                "Arrogance run amok (Wahnsinn des Eigendünkels)",
                "Projection onto fanatical priests and depraved despots",
                "Pandemic strife (Way of the World / Weltlauf)",
                "Sacrifice of singular individuality -> Virtue",
            ],
        },
    ]
}

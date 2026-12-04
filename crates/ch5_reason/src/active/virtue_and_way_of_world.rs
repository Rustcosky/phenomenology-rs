//! **V.B.c Virtue and the Way of the World** (*Die Tugend und der Weltlauf*,
//! `V.237–258`, `[M251–M259]`).
//!
//! Having learned that immediate singular individuality is perverted and
//! perverting (`V.236`), consciousness enters its third active shape as the
//! **Knight of Virtue** (*Ritter der Tugend*, evoking *Don Quixote*, `V.247`),
//! resolved to sacrifice individuality so that the *"inherently true and good"*
//! may triumph over the selfish **Way of the World** (*der Weltlauf*,
//! `V.237–243`).
//!
//! Yet the combatants' **living weapons** are identical: shared *"gifts,
//! capabilities, powers"* (*Gaben, Fähigkeiten, Kräfte*, `V.244–247`). Virtue's
//! secret hope of an **"ambush from behind"** (*Hinterhalt*) by the
//! good-in-principle fails against an alert enemy *"fronting in every
//! direction"* (`V.247`, `V.251`), reducing the knight to a **mock struggle**
//! (*Spiegelfechterei*) — like *"a warrior whose only concern in battle is to
//! keep his sword clean"* and who must even safeguard his enemy's weapons
//! because they are actual bastions of the good (`V.248–249`).
//!
//! Defeated by the Way of the World (`V.250–255`), modern rhetorical virtue —
//! contrasted sharply with **ancient virtue** rooted in a people's substance
//! (`V.255`) — collapses as empty verbiage that *"makes the heart swell and
//! leaves the head empty"* (`V.254`) and breeds only boredom (`V.255`). Letting
//! the cloak of unrealized good slip from its shoulders (`V.256`),
//! consciousness discovers the speculative truth: **"The dynamic of
//! individuality is the actual reality of the universal"** (`V.256`).
//! Simultaneously, the Way of the World's cynical selfishness is *also*
//! vanquished — active individuality is **"better than it means to be"**
//! (`V.257–258`), handing off [`ActiveReasonOutcome`] to Section V.C.

use std::fmt;

use dialectic::{
    ActiveReasonOutcome, AnSich, BookPart, Citation, Comparison, FuerSich, Moment,
    ObservationalOutcome, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, TransitionKind,
};

use super::law_of_the_heart::PublicOrderDuality;

/// Architectural summary of all three shapes of V.B (`V.237`, `[M251–M252]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveReasonTriad {
    /// V.B.a: Bare individuality vs. contrasting abyssal universality.
    pub first_pleasure_necessity: &'static str,
    /// V.B.b: Both moments in each side — direct unity in the heart, opposition in reality.
    pub second_law_of_heart: &'static str,
    /// V.B.c: Both Virtue and Way of the World each unify and contrast law and individuality.
    pub third_virtue_way_of_world: &'static str,
}

impl ActiveReasonTriad {
    /// Constructs Hegel's structural retrospect at `V.237`.
    pub const fn canonical() -> Self {
        Self {
            first_pleasure_necessity: "Sheer individuality contrasted with abyssal universality",
            second_law_of_heart: "Law and individuality directly united in the heart, opposed in the world-order",
            third_virtue_way_of_world: "Reciprocal adversarial dynamic in which both Virtue and the Way of the World contain law and individuality",
        }
    }
}

/// The two preceding shapes preserved inside the actual Way of the World (`V.240–242`, `[M252–M253]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WayOfTheWorldAnatomy {
    /// Pleasure-seeking individuality undone by empty necessity (`V.241`).
    pub pleasure_moment: &'static str,
    /// Arrogant heart-law colliding with general law -> pandemic perversity (`V.242`).
    pub heart_law_moment: &'static str,
    /// The universal exists inside the Way of the World as its inner essence (`V.239`, `V.243`).
    pub inner_good: AnSich<&'static str>,
}

impl WayOfTheWorldAnatomy {
    /// Constructs the concrete composition of the Way of the World (`V.240–242`).
    pub const fn from_preceding_shapes() -> Self {
        Self {
            pleasure_moment: "Individualistic pleasure and enjoyment meeting empty necessity as sheer negative repercussion",
            heart_law_moment: "Individuality claiming to be law unto itself colliding with general law in pandemic perversity",
            inner_good: AnSich::new("The inherently true and good present implicitly as the inner essence of the Way of the World"),
        }
    }
}

/// How ethically indifferent gifts/capabilities are animated (`V.246`, `[M254]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponUse {
    /// Animated by virtue-oriented consciousness ("put to good use").
    PutToGoodUse,
    /// Animated by unconstrained individuality in the Way of the World ("misused").
    MisusedForIndividuality,
}

/// The shared **living weapons** (*Waffen*) of both Virtue and the Way of the World:
/// **"gifts, capabilities, powers"** (*Gaben, Fähigkeiten, Kräfte*, `V.244–247`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivingWeapon {
    pub name: &'static str,
    /// Passive universal aptitude with no independent life until animated by individuality (`V.246`).
    pub ethically_indifferent_in_itself: bool,
    pub mode_of_use: WeaponUse,
}

impl LivingWeapon {
    /// Creates a shared weapon (gift, capability, or power) used by one combatant.
    pub const fn new(name: &'static str, mode_of_use: WeaponUse) -> Self {
        Self {
            name,
            ethically_indifferent_in_itself: true,
            mode_of_use,
        }
    }
}

/// Outcome of Virtue's secret plan to **"ambush the enemy from behind"**
/// (*Hinterhalt im Rücken*, `V.247`, `V.251`, `[M255–M256]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmbushOutcome {
    /// Completely vain: the Way of the World is an alert, self-assured consciousness
    /// **fronting in every direction**, while the merely implicit "good in principle"
    /// is a slumbering consciousness tucked away who knows where (`V.251`).
    VainAgainstAllSidedFront {
        way_of_world_alertness: &'static str,
        good_in_principle_state: &'static str,
    },
}

/// Result of the combat between the Knight of Virtue and the Way of the World
/// (`V.247–253`, `[M255–M257]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockStruggleVerdict {
    /// Both sides wield identical strengths and abilities (`V.247`).
    pub weapons_identical: bool,
    /// Virtue resembles *"a warrior whose only concern in battle is to keep his sword clean"* (`V.249`).
    pub must_keep_own_sword_clean: bool,
    /// Virtue must safeguard even the enemy's weapons from itself, since they are
    /// actual bastions of the good (`V.249`).
    pub must_safeguard_enemy_weapons: bool,
    /// For the Way of the World nothing is sacrosanct; it can risk and lose anything (`V.250`).
    pub enemy_can_risk_everything: bool,
    pub ambush_outcome: AmbushOutcome,
    /// The Way of the World prevails — transforming abstract *Ansich* into actual *Sein* (`V.252–253`).
    pub way_of_world_prevails: bool,
}

/// Hegel's stark historical contrast between **Ancient Virtue** and **Modern
/// Rhetorical Virtue** (`V.254–255`, `[M257–M258]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtueKind {
    /// Grounded in the actual substance of a free people; aimed at an already
    /// actual good, not pitted against a "perverted" world (`V.255`).
    AncientVirtue {
        rooted_in_peoples_substance: bool,
        purpose_already_actual: bool,
    },
    /// Abiding outside substance: empty verbiage that *"makes the heart swell and
    /// leaves the head empty, which edifies but doesn't do anything constructive"*
    /// (`V.254`) and breeds only **boredom** (*Langeweile*, `V.255`).
    ModernRhetoricalVirtue {
        swells_heart_leaves_head_empty: bool,
        produces_boredom: bool,
    },
}

impl VirtueKind {
    /// Tests what happens when this virtue is demanded to state outright what its
    /// lofty phrases actually mean (`V.255`, `[M258]`).
    pub const fn demand_meaning_of_phrases(&self) -> &'static str {
        match self {
            VirtueKind::AncientVirtue { .. } => {
                "Points directly to the concrete, already actual laws and customs of the people"
            }
            VirtueKind::ModernRhetoricalVirtue { .. } => {
                "Responds with a fresh swell of lofty phrases or appeals 'inwardly' to the heart -> evokes only boredom"
            }
        }
    }
}

/// Refutation of the Way of the World's *own* cynical self-interpretation (`V.257`, `[M258–M259]`):
/// vanquished right alongside pompous virtue!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CynicalSelfishnessRefutation {
    /// *"While individuality may intend to act selfishly, it is better than it means to be"* (`V.257`).
    pub better_than_it_means_to_be: bool,
    /// Claiming all human beings act selfishly only shows ignorance of what action is (`V.257`).
    pub unmasking_cynicism_vanishes: bool,
    pub reason: &'static str,
}

impl CynicalSelfishnessRefutation {
    /// Evaluates the Way of the World's cynical selfishness at `V.257`.
    pub const fn evaluate() -> Self {
        Self {
            better_than_it_means_to_be: true,
            unmasking_cynicism_vanishes: true,
            reason: "Acting 'for itself' is precisely what actualizes what exists in principle: action is inherently universal",
        }
    }
}

/// Certainty claimed by the Knight of Virtue (`V.238–245`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtueCertainty {
    pub thesis: &'static str,
    pub strategy: &'static str,
    pub virtue_kind: VirtueKind,
}

/// Immanent contradiction exposing Virtue's mock struggle and hollow rhetoric (`V.247–256`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtueContradiction {
    pub combat_verdict: MockStruggleVerdict,
    pub rhetorical_collapse: &'static str,
    pub speculative_truth: SpeculativeProposition<&'static str, &'static str>,
    pub cynicism_also_sublated: CynicalSelfishnessRefutation,
}

impl fmt::Display for VirtueContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Virtue's struggle is shadow-boxing (clean sword={}, safeguards enemy weapons={}): {} \
             -> '{}' (and cynical selfishness is also sublated: better_than_it_means={})",
            self.combat_verdict.must_keep_own_sword_clean,
            self.combat_verdict.must_safeguard_enemy_weapons,
            self.rhetorical_collapse,
            self.speculative_truth.sentence,
            self.cynicism_also_sublated.better_than_it_means_to_be
        )
    }
}

/// **V.B.c Virtue and the Way of the World** (`V.237–258`, `[M251–M259]`):
/// the Knight of Virtue challenging the Way of the World, discovering that
/// individuality is the very actuality of the universal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnightOfVirtue {
    pub observational: Moment<ObservationalOutcome>,
    pub preserved_heart_truth: Moment<PublicOrderDuality>,
    pub triad: ActiveReasonTriad,
    pub way_of_the_world: WayOfTheWorldAnatomy,
    pub virtue_weapons: Vec<LivingWeapon>,
    pub world_weapons: Vec<LivingWeapon>,
    certainty: VirtueCertainty,
}

impl KnightOfVirtue {
    /// Emerges from the collapse of the Law of the Heart (`V.236–238`).
    pub fn emerge_from_heart_collapse(
        observational: Moment<ObservationalOutcome>,
        _internalized_necessity: FuerSich<String>,
        order_duality: PublicOrderDuality,
    ) -> Self {
        Self {
            observational,
            preserved_heart_truth: Moment::preserve("PublicOrderDuality", order_duality),
            triad: ActiveReasonTriad::canonical(),
            way_of_the_world: WayOfTheWorldAnatomy::from_preceding_shapes(),
            virtue_weapons: vec![
                LivingWeapon::new("Gifts", WeaponUse::PutToGoodUse),
                LivingWeapon::new("Capabilities", WeaponUse::PutToGoodUse),
                LivingWeapon::new("Powers", WeaponUse::PutToGoodUse),
            ],
            world_weapons: vec![
                LivingWeapon::new("Gifts", WeaponUse::MisusedForIndividuality),
                LivingWeapon::new("Capabilities", WeaponUse::MisusedForIndividuality),
                LivingWeapon::new("Powers", WeaponUse::MisusedForIndividuality),
            ],
            certainty: VirtueCertainty {
                thesis: "The law (the inherently true and good) is indispensable; singular individuality is perverse and must be sacrificed",
                strategy: "Subordinate individuality via discipline and rely on the good-in-principle to ambush the Way of the World from behind",
                virtue_kind: VirtueKind::ModernRhetoricalVirtue {
                    swells_heart_leaves_head_empty: true,
                    produces_boredom: true,
                },
            },
        }
    }

    /// Executes the combat and ambush test between Virtue and the Way of the World (`V.247–253`).
    pub fn engage_way_of_the_world(&self) -> MockStruggleVerdict {
        let weapons_identical = self.virtue_weapons.len() == self.world_weapons.len()
            && self
                .virtue_weapons
                .iter()
                .zip(self.world_weapons.iter())
                .all(|(v, w)| v.name == w.name);

        MockStruggleVerdict {
            weapons_identical,
            must_keep_own_sword_clean: true,
            must_safeguard_enemy_weapons: true,
            enemy_can_risk_everything: true,
            ambush_outcome: AmbushOutcome::VainAgainstAllSidedFront {
                way_of_world_alertness: "Alert, self-assured consciousness fronting in every direction (hat nach allen Seiten Front)",
                good_in_principle_state: "Slumbering consciousness tucked away who knows where; passive materiel put to no actual use",
            },
            way_of_world_prevails: true,
        }
    }

    /// Evaluates the full breakdown of abstract Virtue and double sublation (`V.252–258`).
    pub fn evaluate_defeat(&self) -> VirtueContradiction {
        let combat_verdict = self.engage_way_of_the_world();
        let speculative_truth = SpeculativeProposition::new(
            "The dynamic of individuality",
            "the actual reality of the universal",
            "The dynamic of individuality is the actual reality of the universal",
        );

        VirtueContradiction {
            combat_verdict,
            rhetorical_collapse: "Distinction between abstract 'in principle' (Ansich) and actual 'being' (Sein) collapses; highfalutin rhetoric makes the heart swell and leaves the head empty, yielding only boredom",
            speculative_truth,
            cynicism_also_sublated: CynicalSelfishnessRefutation::evaluate(),
        }
    }
}

impl ShapeOfConsciousness for KnightOfVirtue {
    const NAME: &'static str = "V.B.c Virtue and the Way of the World";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 237, 258, 251, 259);

    type Certainty = VirtueCertainty;
    type Truth = SpeculativeProposition<&'static str, &'static str>;
    type Contradiction = VirtueContradiction;
    type Next = ActiveReasonOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.evaluate_defeat())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = self.evaluate_defeat();

        trace.record(
            Citation::new(BookPart::Ch5Reason, 237, 251, 251, 256),
            TransitionKind::Critique,
            "V.B.c (1): Knight of Virtue vs. Way of the World — Mock Struggle & Vain Ambush",
            self.certainty.thesis,
            "Shared weapons (gifts, capabilities, powers) force Virtue into a mock struggle keeping its sword clean and safeguarding enemy weapons, while its ambush from behind fails against an alert enemy fronting in every direction",
            "Way of the World prevails by risking everything and animating the universal through concrete individuality",
        );

        let recoiled = contradiction.speculative_truth.clone().recoil();
        let unified_insight = recoiled.comprehend(|universal, individuality| {
            format!(
                "{universal} <-> {individuality}: letting the cloak of unrealized good slip off, \
                 both pompous virtue and shallow cynical selfishness vanish; active individuality \
                 is an end in itself (V.256–258 [M258–M259])"
            )
        });

        trace.record(
            Citation::new(BookPart::Ch5Reason, 252, 258, 256, 259),
            TransitionKind::Sublation,
            "V.B.c (2): Collapse of Hollow Rhetoric & Vindication of Active Individuality",
            "Good exists abstractly 'in principle' against a perverted world (or conversely, all men act merely selfishly)",
            contradiction.to_string(),
            unified_insight.clone(),
        );

        ActiveReasonOutcome {
            observational: self.observational,
            way_of_the_world_vindicated: contradiction.combat_verdict.way_of_world_prevails,
            individuality_real_for_itself: FuerSich::new(unified_insight),
        }
    }
}

impl Sublate<ActiveReasonOutcome> for KnightOfVirtue {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ActiveReasonOutcome {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.B.c Virtue and the Way of the World (`V.237–258`, `[M251–M259]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.B.c (1): Knight of Virtue vs. Way of the World, Shared Weapons, Mock Struggle & Vain Ambush",
            rust_module: "active::virtue_and_way_of_world",
            citation: Citation::new(BookPart::Ch5Reason, 237, 251, 251, 256),
            core_concepts: &[
                "Reciprocal adversarial dynamic of Virtue and Way of the World",
                "Shared living weapons (gifts, capabilities, powers)",
                "Mock struggle (Spiegelfechterei) & keeping one's sword clean",
                "Safeguarding even the enemy's weapons as bastions of the good",
                "Vain ambush from behind vs. alert enemy fronting in every direction",
            ],
        },
        SectionCoverage {
            heading: "V.B.c (2): Collapse of Hollow Rhetoric, Ancient vs. Modern Virtue & Vindication of Active Individuality",
            rust_module: "active::virtue_and_way_of_world",
            citation: Citation::new(BookPart::Ch5Reason, 252, 258, 256, 259),
            core_concepts: &[
                "False distinction between abstract Ansich and actual Sein",
                "Highfalutin rhetoric swelling the heart and emptying the head",
                "Ancient virtue rooted in a people's substance vs. modern boring rhetoric",
                "Dynamic of individuality is the actual reality of the universal",
                "Way of the World better than it means to be (vanishing of cynical selfishness)",
            ],
        },
    ]
}

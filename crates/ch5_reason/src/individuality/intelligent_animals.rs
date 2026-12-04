//! **V.C Introduction & V.C.a A Realm of Intelligent Animals and Deceit:
//! The Abiding Concern** (*Das geistige Tierreich und der Betrug, oder die
//! Sache selbst*, `V.259–303`, `[M259–M277]`).
//!
//! Having shed the hollow opposition between abstract *Ansich* and active
//! reality (`V.259–262`), rational self-consciousness is now the **Category
//! become conscious of itself**: action no longer opposes an alien world, but
//! moves in broad daylight as a transparent transition in form from *unseen*
//! (implicit thought) to *seen* (manifest actuality).
//!
//! Yet this self-containedly real individuality begins immediately as an
//! **original determinative nature** (*ursprüngliche bestimmte Natur*,
//! `V.263–265`, analogized to the animal life-principle animating water, air,
//! and earth). Caught in the apparent **circle of action** — *"the individual
//! can't know what he is until he realizes himself in action"* (`V.269`) — it
//! simply starts right in, uniting encountered circumstances, **interest**,
//! **talent** (means), and **achievement** (*Werk*, `V.269–272`), where only
//! empty quantitative comparisons apply (`V.273–276`).
//!
//! Once exposed to **public scrutiny**, however, the achievement is tossed
//! into the counterplay of other natures and dissolves into **fourfold
//! contingency** (`V.277–283`). Experiencing the **fleetingness of
//! fleetingness** (*Verschwinden des Verschwindens*, `V.284–286`),
//! consciousness rescues the unity of being and acting as **the Abiding
//! Concern** (*die Sache selbst*, `V.287–289`). Treating *die Sache selbst* as
//! an abstract predicate, **"straightforward"** (*ehrlich*) consciousness
//! consoles itself through four comic dodges (`V.290–295`), exposing a game of
//! **mutual deception** (*Betrug*, `V.296–301`) where others flock *"like
//! flies to fresh-poured milk"* (`V.301`) — until deception sublates itself
//! into **Spiritual Substance**, *"the endeavor of each and all"*
//! (*Tun Aller und Jeder*, `V.302–303`).

use std::fmt;

use dialectic::{
    ActiveReasonOutcome, AnSich, AnUndFuerSich, BookPart, Citation, Comparison, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate,
    Syllogism, TransitionKind,
};

use super::lawgiving_reason::LawgivingReason;

/// The transparent element of action opening V.C (`V.259–262`, `[M259–M261]`):
/// pure transition in form from unseen (implicit thought) to seen (broad daylight).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BroadDaylightAction {
    pub unseen_implicit: AnSich<&'static str>,
    pub seen_manifest: FuerSich<&'static str>,
    /// Action alters nothing and opposes nothing; previous shapes lie in a forgotten past (`V.261–262`).
    pub opposes_alien_reality: bool,
}

impl BroadDaylightAction {
    /// Constructs V.C's starting certainty that action is its own immanent truth (`V.259–262`).
    pub const fn transparent_play() -> Self {
        Self {
            unseen_implicit: AnSich::new("Action as self-contained unity conceived in thought"),
            seen_manifest: FuerSich::new("Action as matter-of-factly existent unity in broad daylight"),
            opposes_alien_reality: false,
        }
    }
}

/// Rudimentary natural elements analogizing how an original determinative nature
/// animates its domain freely (`V.264`, `[M262]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimalElement {
    Water,
    Air,
    Earth,
}

/// **Original Determinative Nature** (*ursprüngliche bestimmte Natur*, `V.264–272`, `[M262–M265]`):
/// spirit's own distinctive tincture — abilities, talents, and character traits —
/// functioning simultaneously as starting point, means, and end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalDeterminativeNature {
    pub agent_name: &'static str,
    pub element_analogy: AnimalElement,
    pub talent: &'static str,
    pub encountered_circumstances: &'static str,
    pub interest: &'static str,
    /// Relative quantitative scope of nature (`V.273`: stronger/more bountiful vs. humbler).
    pub scope_magnitude: u32,
}

impl OriginalDeterminativeNature {
    /// Constructs an original determinative nature.
    pub const fn new(
        agent_name: &'static str,
        element_analogy: AnimalElement,
        talent: &'static str,
        encountered_circumstances: &'static str,
        interest: &'static str,
        scope_magnitude: u32,
    ) -> Self {
        Self {
            agent_name,
            element_analogy,
            talent,
            encountered_circumstances,
            interest,
            scope_magnitude,
        }
    }

    /// Resolves the apparent **circle of action** (`V.269–272`, `[M264–M265]`):
    /// because an individual *"can't know what he is until he realizes himself in action"*,
    /// he simply goes right ahead and acts immediately — uniting circumstances/interest
    /// (starting point), talent + enterprise (means), and completed **Achievement** (*Werk*)
    /// via a Hegelian [`Syllogism`].
    pub fn act_immediately(&self) -> Achievement {
        let syllogism = Syllogism::new(
            self.encountered_circumstances,
            format!("Talent ({}) united with enterprise interest ({})", self.talent, self.interest),
            self.agent_name,
        );
        let work_description = syllogism.mediate(|circumstances, means, agent| {
            format!("{agent} actualizes '{circumstances}' via [{means}] into manifest Achievement (Werk)")
        });

        Achievement {
            author: self.agent_name,
            scope_magnitude: self.scope_magnitude,
            manifest_work: work_description,
            self_delight_achieved: true,
        }
    }
}

/// Completed **Achievement / Work** (*Werk*, `V.266–276`, `[M263–M266]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achievement {
    pub author: &'static str,
    pub scope_magnitude: u32,
    pub manifest_work: String,
    /// Before public dissolution, consciousness knows only sheer self-delight (`V.276`).
    pub self_delight_achieved: bool,
}

/// Comparing disparate achievements within the Realm of Intelligent Animals (`V.273–276`, `[M265–M266]`):
/// yields only an empty **quantitative distinction**, NEVER "good" vs. "bad",
/// and leaves no place for exultation, lamenting, or regret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementComparison {
    pub broader_agent: &'static str,
    pub humbler_agent: &'static str,
    pub scope_difference: u32,
    /// Moralizing 'good' vs. 'bad' judgment is null and void here (`V.274`).
    pub good_vs_bad_applicable: bool,
    /// Exultation, lamenting, and regret have no place here (`V.276`).
    pub exultation_lament_regret_justified: bool,
}

impl Achievement {
    /// Compares two achievements per `V.273–276`: only a sterile quantitative
    /// comparison of scope is possible, never substantive moral evaluation.
    pub fn compare_with(&self, other: &Self) -> AchievementComparison {
        let (broader, humbler, diff) = if self.scope_magnitude >= other.scope_magnitude {
            (self.author, other.author, self.scope_magnitude - other.scope_magnitude)
        } else {
            (other.author, self.author, other.scope_magnitude - self.scope_magnitude)
        };
        AchievementComparison {
            broader_agent: broader,
            humbler_agent: humbler,
            scope_difference: diff,
            good_vs_bad_applicable: false,
            exultation_lament_regret_justified: false,
        }
    }
}

/// The **fourfold contingency** exposed when an Achievement enters public
/// scrutiny and collides with other individuals (`V.278–283`, `[M267–M269]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FourfoldContingency {
    /// `V.283`: Coincidence whether inner original nature becomes conscious purpose.
    pub purpose_vs_original_nature: &'static str,
    /// `V.283`: Accident whether chosen means actually conduces to the end.
    pub purpose_vs_means: &'static str,
    /// `V.283`: Fortune smiles or frowns on well- or ill-chosen action alike.
    pub inner_unity_vs_fortune: &'static str,
    /// `V.279–280`: Other individuals' countervailing interests obliterate the work.
    pub work_vs_other_forces: &'static str,
}

impl FourfoldContingency {
    /// Exposes the complete disintegration of the Achievement in public existence (`V.278–283`).
    pub const fn expose() -> Self {
        Self {
            purpose_vs_original_nature: "Sheer coincidence that inner principle becomes conscious purpose",
            purpose_vs_means: "Sheer accident that chosen means is conducive to the end",
            inner_unity_vs_fortune: "Fortune is as likely to smile on ill-defined purpose and badly chosen means as to frown",
            work_vs_other_forces: "Achievement is altered and obliterated by the counterplay of other individuals' forces and interests",
        }
    }
}

/// Distinction between a perceptual **Thing** (*Ding*) and a spiritual
/// **Concern** (*Sache*, `V.289`, `[M271]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectMode {
    /// Chapters I–II (*Ding*): alien sensuous object confronting consciousness.
    PerceptualThing,
    /// V.C.a (*Sache*): an object born of self-consciousness's own being without
    /// ceasing to be a free and distinct object in its own right.
    AbidingConcern,
}

impl ObjectMode {
    /// Returns whether this object derives its entire significance from self-consciousness (`V.289`).
    pub const fn born_of_self_consciousness(self) -> bool {
        matches!(self, ObjectMode::AbidingConcern)
    }
}

/// **The Abiding Concern** (*die Sache selbst*, `V.284–291`, `[M269–M272]`):
/// rescued via the **fleetingness of fleetingness** (*Verschwinden des Verschwindens*)
/// as the enduring unity of action and being, wanting and doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbidingConcern {
    /// The negating vanishes together with the negated achievement (`V.284–286`).
    pub fleetingness_is_itself_fleeting: bool,
    pub object_mode: ObjectMode,
    /// Initially grasped only immediately as an inert abstract **genus / predicate** (`V.291`).
    pub initially_merely_predicate_not_subject: bool,
}

impl AbidingConcern {
    /// Emerges from the dissolution of the transitory Achievement (`V.284–291`).
    pub const fn emerge_from_dissolution() -> Self {
        Self {
            fleetingness_is_itself_fleeting: true,
            object_mode: ObjectMode::AbidingConcern,
            initially_merely_predicate_not_subject: true,
        }
    }
}

/// The **four comic scenarios** through which **"straightforward"** (*ehrlich*)
/// consciousness invariably gratifies itself by shifting subjects under the
/// predicate *die Sache selbst* (`V.292–294`, `[M272–M273]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StraightforwardScenario {
    /// Failed to realize a given objective (`V.293`).
    FailedObjective,
    /// Achievement was undone by others (`V.293`).
    WorkUndoneByOthers,
    /// Never even tried to do anything (`V.293`).
    NeverEvenTried,
    /// Some unrelated world event or stroke of fortune occurred (`V.293`).
    UnrelatedWorldEvent,
}

/// Self-consoling rationalization offered by straightforward consciousness (`V.293–294`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfGratificationDodge {
    pub scenario: StraightforwardScenario,
    pub excuse: &'static str,
    /// Genuine forthrightness fails because the moments are plainly interconnected (`V.295`).
    pub genuinely_forthright: bool,
}

/// Evaluates how **"straightforward"** (*ehrlich*) consciousness consoles itself
/// in any of Hegel's four scenarios (`V.292–295`, `[M272–M273]`).
pub const fn straightforward_dodge(scenario: StraightforwardScenario) -> SelfGratificationDodge {
    let excuse = match scenario {
        StraightforwardScenario::FailedObjective => {
            "At least I aspired to it: sheer busyness (trying) is my main business"
        }
        StraightforwardScenario::WorkUndoneByOthers => {
            "I lured others into undoing it — delighting in the fleetingness just like brats who delight in getting their ears boxed"
        }
        StraightforwardScenario::NeverEvenTried => {
            "Then I didn't want to: however reality actually stands is precisely what I resolved"
        }
        StraightforwardScenario::UnrelatedWorldEvent => {
            "By taking a passive partisan interest pro or con, I make this world event my own personal affair"
        }
    };
    SelfGratificationDodge {
        scenario,
        excuse,
        genuinely_forthright: false,
    }
}

/// The two alternating postures in the game of **Mutual Deception** (*Betrug*,
/// `V.296–301`, `[M273–M276]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeceptionPosture {
    /// `V.298`, `V.301`: Claims to care purely about the enterprise "for its own sake"
    /// while secretly caring about *his own* doing.
    ClaimsPureEnterpriseConcern,
    /// `V.299–301`: Claims to care purely about *his own private doing* while meddling
    /// in others' works as critic and stepping into the public limelight.
    ClaimsPurePrivateDoing,
}

/// Exposure produced by playing a round of Mutual Deception (`V.298–301`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeceptionExposure {
    pub posture: DeceptionPosture,
    pub overt_display: FuerAnderes<&'static str>,
    pub hidden_inner_motive: FuerSich<&'static str>,
    pub others_counter_move: &'static str,
    /// Both postures collapse identically into the same public truth (`V.301–302`).
    pub exposed_truth: &'static str,
}

/// Plays a round of the alternating **"now you see it, now you don't"**
/// deception game (`V.297–301`, `[M274–M276]`).
pub const fn play_deception_round(posture: DeceptionPosture) -> DeceptionExposure {
    match posture {
        DeceptionPosture::ClaimsPureEnterpriseConcern => DeceptionExposure {
            posture,
            overt_display: FuerAnderes::new("Pretends only the enterprise itself matters, regardless of who accomplishes it"),
            hidden_inner_motive: FuerSich::new("Secretly cares only about his own action and effort"),
            others_counter_move: "Others flock like flies to fresh-poured milk, rushing to help or claim completion — purely to show off their own powers",
            exposed_truth: "Both sides deceive themselves and each other: the enterprise is simultaneously individual doing and public concern of all",
        },
        DeceptionPosture::ClaimsPurePrivateDoing => DeceptionExposure {
            posture,
            overt_display: FuerAnderes::new("Pretends to mind only his own private business and keep a low profile"),
            hidden_inner_motive: FuerSich::new("Meddles in others' works as critic — praising to enjoy his own magnanimity or faulting to enjoy his own action"),
            others_counter_move: "Stepping forth into the public limelight directly invites everyone in; every private act is within the purview of all",
            exposed_truth: "Both sides expose that individual action exists only in the universal element common to all — the endeavor of each and all",
        },
    }
}

/// Culminating truth of V.C.a (`V.302–303`, `[M276–M277]`): *die Sache selbst*
/// ceases to be an inert predicate and becomes **Spiritual Substance as Subject**
/// — *"the endeavor of each and all"* (*das Tun Aller und Jeder*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritualSubstanceSubject {
    pub definition: &'static str,
    pub work_of_each_and_all: AnUndFuerSich<&'static str>,
    pub predicate_elevated_to_subject: bool,
}

impl SpiritualSubstanceSubject {
    /// Sublates mutual deception into spiritual substance (`V.302–303`).
    pub const fn realize() -> Self {
        Self {
            definition: "Substance permeated by individuality: a subject whose being consists in the action of the single individual and of all individuals",
            work_of_each_and_all: AnUndFuerSich::new(
                "The endeavor of each and all (Tun Aller und Jeder): unity of content (purpose, action, actuality) and form (for-self, for-other) with the pure Category",
            ),
            predicate_elevated_to_subject: true,
        }
    }
}

/// Certainty claimed by V.C.a (`V.259–265`, `V.276`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntelligentAnimalCertainty {
    pub thesis: &'static str,
    pub broad_daylight: BroadDaylightAction,
    pub circle_motto: &'static str,
}

/// Immanent contradiction propelling V.C.a from original nature through
/// achievement dissolution and mutual deception to spiritual substance (`V.277–303`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntelligentAnimalContradiction {
    pub contingency: FourfoldContingency,
    pub abiding_concern: AbidingConcern,
    pub straightforward_dodges: [SelfGratificationDodge; 4],
    pub deception_exposures: [DeceptionExposure; 2],
    pub spiritual_substance: SpiritualSubstanceSubject,
}

impl fmt::Display for IntelligentAnimalContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Achievement dissolves in public scrutiny ({}) -> 'straightforwardness' fails across \
             all 4 dodges -> mutual deception ('flies to fresh-poured milk') exposes {}",
            self.contingency.work_vs_other_forces, self.spiritual_substance.definition
        )
    }
}

/// **V.C Intro & V.C.a A Realm of Intelligent Animals and Deceit: The Abiding Concern**
/// (`V.259–303`, `[M259–M277]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntelligentAnimalRealm {
    pub active_outcome: Moment<ActiveReasonOutcome>,
    pub protagonist: OriginalDeterminativeNature,
    pub rival: OriginalDeterminativeNature,
    certainty: IntelligentAnimalCertainty,
}

impl IntelligentAnimalRealm {
    /// Enters V.C from V.B's vindication of active individuality (`V.258–259`).
    pub fn enter_from_active_reason(input: ActiveReasonOutcome) -> Self {
        Self {
            active_outcome: Moment::preserve("ActiveReasonOutcome", input),
            protagonist: OriginalDeterminativeNature::new(
                "Scholar-Artisan",
                AnimalElement::Air,
                "Speculative and literary talent",
                "Public sphere of letters and crafts",
                "Composing a treatise to express his original nature",
                80,
            ),
            rival: OriginalDeterminativeNature::new(
                "Critic-Rival",
                AnimalElement::Water,
                "Critical acuity",
                "Public sphere of letters and crafts",
                "Commenting on and reframing others' treatises",
                65,
            ),
            certainty: IntelligentAnimalCertainty {
                thesis: "Self-containedly real individuality is all reality; action is transparent self-expression of original determinative nature",
                broad_daylight: BroadDaylightAction::transparent_play(),
                circle_motto: "The individual can't know what he is until he realizes himself in action",
            },
        }
    }

    /// Executes the full experience of V.C.a: immediate action -> public
    /// dissolution -> Abiding Concern -> Straightforwardness -> Mutual Deception ->
    /// Spiritual Substance (`V.263–303`).
    pub fn enact_and_expose(&self) -> IntelligentAnimalContradiction {
        let _work_a = self.protagonist.act_immediately();
        let _work_b = self.rival.act_immediately();

        IntelligentAnimalContradiction {
            contingency: FourfoldContingency::expose(),
            abiding_concern: AbidingConcern::emerge_from_dissolution(),
            straightforward_dodges: [
                straightforward_dodge(StraightforwardScenario::FailedObjective),
                straightforward_dodge(StraightforwardScenario::WorkUndoneByOthers),
                straightforward_dodge(StraightforwardScenario::NeverEvenTried),
                straightforward_dodge(StraightforwardScenario::UnrelatedWorldEvent),
            ],
            deception_exposures: [
                play_deception_round(DeceptionPosture::ClaimsPureEnterpriseConcern),
                play_deception_round(DeceptionPosture::ClaimsPurePrivateDoing),
            ],
            spiritual_substance: SpiritualSubstanceSubject::realize(),
        }
    }
}

impl ShapeOfConsciousness for IntelligentAnimalRealm {
    const NAME: &'static str = "V.C.a A Realm of Intelligent Animals and Deceit: The Abiding Concern";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 259, 303, 259, 277);

    type Certainty = IntelligentAnimalCertainty;
    type Truth = SpiritualSubstanceSubject;
    type Contradiction = IntelligentAnimalContradiction;
    type Next = LawgivingReason;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.enact_and_expose())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = self.enact_and_expose();

        trace.record(
            Citation::new(BookPart::Ch5Reason, 259, 262, 259, 261),
            TransitionKind::Sublation,
            "V.C Intro: Self-Containedly Real Individuality & Action in Broad Daylight",
            self.certainty.thesis,
            "Category is conscious of itself as pure self-expression opposing nothing, yet still harbors unexamined specificity",
            "Enters the Realm of Intelligent Animals as immediate original determinative nature",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 263, 276, 261, 266),
            TransitionKind::Externalization,
            "V.C.a (1): Original Determinative Nature, Circle of Action & Self-Delight",
            self.certainty.circle_motto,
            "Apparent circle of knowing oneself only after acting is cut by immediate interest and talent, yielding an Achievement (Werk) admitting only quantitative scope comparison",
            "Individuality steps into the daylight of a determinate Achievement",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 277, 289, 266, 271),
            TransitionKind::Reversal,
            "V.C.a (2): Public Dissolution of Achievement & Emergence of the Abiding Concern",
            "Achievement permanently objectifies original nature without opposition",
            format!(
                "Achievement dissolves into fourfold contingency ({}) and vanishes in others' counterplay",
                contradiction.contingency.work_vs_other_forces
            ),
            "Fleetingness is itself fleeting -> consciousness salvages unity of action and being as the Abiding Concern (die Sache selbst)",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 290, 303, 271, 277),
            TransitionKind::Sublation,
            "V.C.a (3): Straightforwardness, Mutual Deception & Work of Each and All",
            "Straightforward consciousness treats die Sache selbst as an inert abstract predicate guaranteeing self-gratification",
            contradiction.to_string(),
            "Die Sache selbst ceases to be an abstract predicate and becomes Spiritual Substance as Subject — the endeavor of each and all -> Reason as Lawgiver (V.C.b)",
        );

        LawgivingReason::emerge_from_deception(self.active_outcome, contradiction.spiritual_substance)
    }
}

impl Sublate<LawgivingReason> for IntelligentAnimalRealm {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> LawgivingReason {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.C Intro & V.C.a (`V.259–303`, `[M259–M277]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.C Intro: Self-Containedly Real Individuality & Action in Broad Daylight",
            rust_module: "individuality::intelligent_animals",
            citation: Citation::new(BookPart::Ch5Reason, 259, 262, 259, 261),
            core_concepts: &[
                "Category become conscious of itself",
                "Action as transition in form from unseen to seen (broad daylight)",
                "Circular play without opposing alien reality",
            ],
        },
        SectionCoverage {
            heading: "V.C.a (1): Original Determinative Nature, Circle of Action, Talent/Means & Self-Delight",
            rust_module: "individuality::intelligent_animals",
            citation: Citation::new(BookPart::Ch5Reason, 263, 276, 261, 266),
            core_concepts: &[
                "Original determinative nature (animal life-principle in water/air/earth)",
                "Circle of action (cannot know what one is until one has acted)",
                "Circumstances, Interest, Talent as inner means, and Achievement (Werk)",
                "Quantitative scope disparity vs. nullity of good/bad judgment",
                "Self-delight without exultation, lamenting, or regret",
            ],
        },
        SectionCoverage {
            heading: "V.C.a (2): Public Dissolution of Achievement, Fourfold Contingency & the Abiding Concern (die Sache selbst)",
            rust_module: "individuality::intelligent_animals",
            citation: Citation::new(BookPart::Ch5Reason, 277, 289, 266, 271),
            core_concepts: &[
                "Public scrutiny and obliteration of Achievement by other forces",
                "Fourfold contingency (nature/purpose/means/fortune)",
                "Fleetingness of fleetingness (Verschwinden des Verschwindens)",
                "The Abiding Concern (die Sache selbst)",
                "Distinction between perceptual Thing (Ding) and spiritual Concern (Sache)",
            ],
        },
        SectionCoverage {
            heading: "V.C.a (3): Straightforwardness, Mutual Deception (Flies to Milk) & Work of Each and All",
            rust_module: "individuality::intelligent_animals",
            citation: Citation::new(BookPart::Ch5Reason, 290, 303, 271, 277),
            core_concepts: &[
                "Straightforwardness (Ehrlichkeit) and four self-consoling dodges",
                "Brats delighting in getting their ears boxed",
                "Mutual Deception (Betrug) & flies drawn to fresh-poured milk",
                "Critic's self-enjoyment in praise and faultfinding",
                "Die Sache selbst elevated from predicate to Subject: work of each and all (Tun Aller und Jeder)",
            ],
        },
    ]
}

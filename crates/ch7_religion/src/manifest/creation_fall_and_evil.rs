//! VII.C (3) The Second Element (Representation Proper): Creation, The Fall,
//! the First-Born Son of Light, and the Speculative Dialectic of Good and Evil
//! (`VII.156–174`, `[M503–M509]`).
//!
//! Having broken out of pure thought's non-antithetic "play of love," Spirit
//! enters its **Second Element — Representation Proper (*Vorstellung*)** —
//! across two dialectical shapes:
//!
//! 1. **[`CreationAndFall`] (`VII.156–167`, `[M503–M507]`)**:
//!    - **Creation (`VII.156`)**: `'create'` is representation's word for the
//!      Concept's unrestricted dynamic (*AnSich* externalizing into *FuerAnderes*
//!      as a dispersed world of particularity).
//!    - **Innocence vs. The Fall (`VII.157–160`)**: immediate natural selfhood
//!      in paradise (*"the garden in which the animals live"*) is *innocent*,
//!      not yet *good*. To become Spirit, it must **involute into itself**
//!      (*Insichgehen*) — represented as contingently eating from the **Tree of
//!      the Knowledge of Good and Evil**.
//!    - **Lucifer / First-born Son of Light & Critique of Counting (`VII.161–163`)**:
//!      representation relocates evil's origin into primal thought (the fallen
//!      first-born Son of Light, replaced by another), splitting the Trinity into
//!      **"quadr-une" (4)** and **"quint-une" (5)** — which Hegel rejects as
//!      utterly useless quantitative counting.
//!    - **Good vs. Evil, Kenosis, Wrath & Self-Sacrifice (`VII.164–167`)**:
//!      divine essence *"humbles itself"* (kenosis) while representation strains
//!      barrenly to think evil inside God as **"wrath"** (*Zorn*). Twofold
//!      inequality cannot be resolved by external battle; the one deeming simple
//!      divine essence essential goes to his death — twofold becoming-other:
//!      **"To die thus is to rise up as spirit!"**
//! 2. **[`GoodEvilSpeculativeDialectic`] (`VII.168–174`, `[M507–M509]`)**:
//!    - **Speculative recoil of "Good is Evil" vs. "Good is NOT Evil" (`VII.171–172`)**:
//!      flatly asserting *"Evil is inherently the same as Good"* is unspiritual
//!      and must be met with unflagging insistence that they are *utterly at
//!      variance*. Both isolated claims are equally right and equally wrong;
//!      truth lives solely in their self-differentiating movement!
//!    - **Critique of ordinary judgment & the copula `'is'` (`VII.173–174`)**:
//!      clinging to the static, noetically impoverished copula `'is'` forgets
//!      *thinking*, in which moments both are and are not — returning the entire
//!      dynamic out of Representation into **Self-Consciousness (Community)**!

use std::fmt;

use dialectic::{
    AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes, FuerSich,
    Moment, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, TransitionKind,
};

use super::incarnation_and_elements::{
    ImmanentTrinitySyllogism, PureThoughtExternalization, ThreeElementsOfSpirit,
};

// ---------------------------------------------------------------------------
// VII.C (3a) Creation, Innocence, The Fall & Lucifer (VII.156–163 [M503–M505])
// ---------------------------------------------------------------------------

/// Representation of **Creation** (`VII.156 [M503]`): `'create'` is
/// representation's word for the Concept in its unrestricted dynamic — an
/// abstract simple essence is negative of itself, passive, and relative to
/// otherness (*Sein-für-Anderes*), dispersing universality into a world of
/// particularity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldCreationRepresentation {
    pub representational_word: &'static str,
    pub conceptual_meaning: &'static str,
    pub world_as_being_for_other: FuerAnderes<String>,
    pub universality_dispersed_into_particularity: bool,
}

impl WorldCreationRepresentation {
    /// Externalizes pure thought's abstract essence into a created world (`VII.156`).
    pub fn create_world(externalized: FuerAnderes<String>) -> Self {
        Self {
            representational_word: "Create",
            conceptual_meaning: "The Concept in its unrestricted dynamic: simple essence becoming other to itself",
            world_as_being_for_other: externalized,
            universality_dispersed_into_particularity: true,
        }
    }
}

/// The state of the finite conscious self inside the created world
/// (`VII.157–160 [M503–M504]`): immediate **innocence** is NOT yet **goodness**
/// or **Spirit**; Spirit requires inward withdrawal (*Insichgehen*) into
/// thinking that harbors otherness — represented as plucking fruit from the
/// **Tree of the Knowledge of Good and Evil**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FiniteSelfMoralState {
    /// `VII.158, 160`: Immediate natural existence in paradise — *"the garden
    /// in which the animals live"* (*der Park der Tiere*). Innocent, NOT good,
    /// and NOT yet actual Spirit.
    InnocentParadiseImmediacy,
    /// `VII.159–160`: Knowledge involuting into itself (*Insichgehen*),
    /// turning immediate sense-existence into thought harboring otherness ->
    /// expelled from animal paradise via the Tree of Knowledge of Good and Evil.
    InvolutedKnowledgeOfGoodAndEvil,
}

impl FiniteSelfMoralState {
    /// Immediate innocence is NOT yet "good" (`VII.158`): *"while it might be
    /// called 'innocent,' it could hardly be called 'good.'"*
    pub const fn is_truly_good(self) -> bool {
        false
    }

    /// Returns `true` only once the self has become other to its bare animal
    /// immediacy via inward involution (`VII.158–159`).
    pub const fn has_entered_thought_and_spirit_process(self) -> bool {
        matches!(self, FiniteSelfMoralState::InvolutedKnowledgeOfGoodAndEvil)
    }

    /// Performs the conceptual Fall: inward involution (*Insichgehen*) out of
    /// animal paradise into the conflictive thought of Good and Evil (`VII.159–160`).
    pub const fn involute_from_innocence(self) -> Self {
        FiniteSelfMoralState::InvolutedKnowledgeOfGoodAndEvil
    }
}

/// Numerical enumerations produced when representation splits divine otherness
/// into separate heavenly figures (`VII.162–163 [M504–M505]`):
///
/// - **Triune (3)**: Essence, Son, Spirit.
/// - **Quadr-une (4)**: splitting otherness into (a) Son knowing essence and
///   (b) emanated being-for-self living to appreciate essence (angels).
/// - **Quint-une (5)**: splitting emanated being-for-self again into good
///   angels and fallen/evil angels (Lucifer)!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MomentEnumeration {
    Triune(u8),
    QuadrUne(u8),
    QuintUne(u8),
}

impl MomentEnumeration {
    /// Hegel's verdict (`VII.163 [M505]`): counting how many moments there are
    /// is *utterly useless* — quantitative/numerical distinctions convey
    /// nothing conceptual!
    pub const fn conveys_conceptual_truth(self) -> bool {
        false
    }

    /// Raw integer count used by external picture-thinking.
    pub const fn raw_count(self) -> u8 {
        match self {
            MomentEnumeration::Triune(n)
            | MomentEnumeration::QuadrUne(n)
            | MomentEnumeration::QuintUne(n) => n,
        }
    }
}

/// Representation of the **Fall of the First-born Son of Light (Lucifer)**
/// and Hegel's critique of counting divine moments (`VII.161–163 [M504–M505]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstbornSonOfLightFall {
    /// `VII.161`: Representation relocates evil's genesis outside the world
    /// into primal thought: *"the first-born Son of Light had already fallen,
    /// with another instantly created in his place."*
    pub lucifer_relocated_into_primal_thought: bool,
    pub another_son_instantly_created_in_place: bool,
    /// `VII.162`: Splitting otherness yields 3 -> 4 -> 5 enumerated moments.
    pub enumerations: [MomentEnumeration; 3],
    /// `VII.163`: Counting moments is utterly superfluous and nonconceptual.
    pub counting_is_conceptually_useless: bool,
}

impl FirstbornSonOfLightFall {
    /// Constructs the representational myth of Lucifer and its conceptual critique.
    pub const fn analyze() -> Self {
        Self {
            lucifer_relocated_into_primal_thought: true,
            another_son_instantly_created_in_place: true,
            enumerations: [
                MomentEnumeration::Triune(3),
                MomentEnumeration::QuadrUne(4),
                MomentEnumeration::QuintUne(5),
            ],
            counting_is_conceptually_useless: true,
        }
    }
}

// ---------------------------------------------------------------------------
// VII.C (3b) Good & Evil Alienation, Kenosis, Wrath & Death (VII.164–167)
// ---------------------------------------------------------------------------

/// The twofold inequality arising when Spirit's self and its simplex idea
/// dissociate (`VII.165 [M506]`): sharing only the vacuous mean of abstract
/// `"existence"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlienatedInequalityRelation {
    /// `VII.165` (Good side): divine being deemed essential; natural existence
    /// and individual self deemed unessential and to be superseded.
    DivineEssenceEssentialSelfUnessential,
    /// `VII.165` (Evil side): individual existence-for-self (*Fürsichsein*)
    /// deemed essential; monolithic divinity deemed unessential.
    BeingForSelfEssentialDivinityUnessential,
}

/// The alienation of Good and Evil, **Kenosis** ("humbling itself"), Böhme's
/// **"wrath"** (*Zorn*), and why external battle cannot resolve them
/// (`VII.164–166 [M505–M506]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodAndEvilAlienation {
    /// `VII.164`: Humankind is portrayed as the insubstantial stage upon which
    /// Good and Evil battle, even though both universal powers inhere in the self.
    pub humankind_as_battleground_stage: bool,
    /// `VII.164`: Good enters actuality as an existentially present
    /// self-consciousness — divine being **"humbling itself"** (*erniedrigt
    /// sich* / kenosis), renouncing its abstractness and nonactuality.
    pub divine_kenosis_humbling_itself: bool,
    /// `VII.164`: Representation treats evil as extrinsic to God; trying to
    /// grasp evil as intrinsic to God (e.g., **"wrath"** / *Zorn*) is
    /// representation's supreme, strenuous, yet conceptually barren effort!
    pub wrath_as_conceptually_barren_effort: bool,
    /// `VII.165`: The two unequal relations sharing only the vacuous mean `"existence"`.
    pub two_inequalities: [AlienatedInequalityRelation; 2],
    pub vacuous_mean: &'static str,
}

impl GoodAndEvilAlienation {
    /// Constructs the twofold alienation of Good and Evil (`VII.164–166`).
    pub const fn analyze() -> Self {
        Self {
            humankind_as_battleground_stage: true,
            divine_kenosis_humbling_itself: true,
            wrath_as_conceptually_barren_effort: true,
            two_inequalities: [
                AlienatedInequalityRelation::DivineEssenceEssentialSelfUnessential,
                AlienatedInequalityRelation::BeingForSelfEssentialDivinityUnessential,
            ],
            vacuous_mean: "Abstract 'existence' (vacuous mean)",
        }
    }

    /// `VII.166 [M506]`: Can an opposition between two independent,
    /// self-sufficient powers be resolved via an external struggle? **No** —
    /// each has independent being outside the opposition, so each must resolve
    /// *itself from within itself*, initiated by the side stipulated as existing
    /// in-and-for-itself!
    pub const fn external_battle_resolves_opposition(&self) -> bool {
        false
    }
}

/// **Self-Sacrifice of the Incarnate Good & Rising as Spirit** (`VII.167`,
/// `[M506–M507]`): though represented as an act of free will, going outside
/// itself is conceptually necessary because an entity existing in-itself *only
/// by contrast* has no staying power. Through a **twofold becoming-other**
/// (abstract essence -> sensuous self -> sublated universal via death):
/// **"To die thus is to rise up as spirit!"**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncarnateSelfSacrifice {
    pub represented_as_free_will_yet_conceptually_necessary: bool,
    /// First becoming-other: abstract essence alienated into nature and actual
    /// sensuous self.
    pub first_becoming_other: FuerAnderes<&'static str>,
    /// Second becoming-other: sensuous presence negated in death and raised
    /// into sublated universal Spirit.
    pub second_becoming_other_resurrection: AnUndFuerSich<&'static str>,
    pub maxim_dying_is_rising_as_spirit: &'static str,
}

impl IncarnateSelfSacrifice {
    /// Performs the twofold becoming-other of Incarnation and Death (`VII.167`).
    pub fn enact() -> Self {
        let first = FuerAnderes::new(
            "Abstract divine essence alienated into nature and actual sensuous self",
        );
        let second = first.clone().sublate_into_actuality(|_| {
            "Sensuous presence negated in death -> sublated universal Spirit"
        });
        Self {
            represented_as_free_will_yet_conceptually_necessary: true,
            first_becoming_other: first,
            second_becoming_other_resurrection: second,
            maxim_dying_is_rising_as_spirit: "To die thus is to rise up as spirit",
        }
    }
}

/// Immanent contradiction of **Creation, The Fall & Good/Evil Representation**
/// (`VII.156–167`): picture-thinking treats Creation, the Fall, Lucifer,
/// Kenosis, and Death as external contingent events ("once upon a time") and
/// separate autonomous powers locked in combat, whereas conceptually the
/// twofold becoming-other already sublates the fixed antithesis of Good and
/// Evil into Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreationAndFallContradiction {
    /// `VII.164–167`: External opposition of Good and Evil cannot be resolved
    /// by combat; self-sacrifice of the incarnate Good sublates sensuous
    /// otherness into universality and forces conceptual scrutiny of the
    /// speculative relation between Good and Evil.
    ExternalAntithesisSublatedBySelfSacrifice {
        external_battle_futile: bool,
        counting_moments_useless: bool,
        death_raises_into_universal_spirit: bool,
    },
}

impl fmt::Display for CreationAndFallContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CreationAndFallContradiction::ExternalAntithesisSublatedBySelfSacrifice {
                external_battle_futile,
                counting_moments_useless,
                death_raises_into_universal_spirit,
            } => write!(
                f,
                "Representation treats Creation, Fall, Lucifer, and Good vs Evil as contingent events \
                 and external powers (external_battle_futile={external_battle_futile}, \
                 counting_useless={counting_moments_useless}, death_rises_as_spirit=\
                 {death_raises_into_universal_spirit}); self-sacrifice sublates the antithesis, \
                 exposing the failure of static predication ('Good is Evil')"
            ),
        }
    }
}

/// **Shape 4 of VII.C**: **Creation, The Fall, First-Born Son of Light, and
/// Self-Sacrifice of the Incarnate Good** (`VII.156–167`, `[M503–M507]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreationAndFall {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub three_elements: ThreeElementsOfSpirit,
    pub preserved_trinity: Moment<ImmanentTrinitySyllogism>,
    pub creation: WorldCreationRepresentation,
    pub initial_state: FiniteSelfMoralState,
    pub fallen_state: FiniteSelfMoralState,
    pub son_of_light: FirstbornSonOfLightFall,
    pub alienation: GoodAndEvilAlienation,
    pub self_sacrifice: IncarnateSelfSacrifice,
}

impl CreationAndFall {
    /// Enters Representation Proper from [`PureThoughtExternalization`] (`VII.156`).
    pub fn emerge_from(input: PureThoughtExternalization) -> Self {
        let initial_state = FiniteSelfMoralState::InnocentParadiseImmediacy;
        let fallen_state = initial_state.involute_from_innocence();
        Self {
            reconciled_spirit: input.reconciled_spirit,
            three_elements: input.three_elements,
            preserved_trinity: input.preserved_trinity,
            creation: WorldCreationRepresentation::create_world(
                input.externalized_into_representation,
            ),
            initial_state,
            fallen_state,
            son_of_light: FirstbornSonOfLightFall::analyze(),
            alienation: GoodAndEvilAlienation::analyze(),
            self_sacrifice: IncarnateSelfSacrifice::enact(),
        }
    }
}

impl ShapeOfConsciousness for CreationAndFall {
    const NAME: &'static str = "Second Element: Creation, The Fall, Lucifer & Self-Sacrifice";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 156, 167, 503, 507);

    type Certainty = GoodAndEvilAlienation;
    type Truth = IncarnateSelfSacrifice;
    type Contradiction = CreationAndFallContradiction;
    type Next = GoodEvilSpeculativeDialectic;

    fn certainty(&self) -> &Self::Certainty {
        &self.alienation
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            CreationAndFallContradiction::ExternalAntithesisSublatedBySelfSacrifice {
                external_battle_futile: !self.alienation.external_battle_resolves_opposition(),
                counting_moments_useless: self.son_of_light.counting_is_conceptually_useless,
                death_raises_into_universal_spirit: true,
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        // Record (a) Creation, Innocence, The Fall, First-Born Son of Light & Counting Critique (VII.156–163)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 156, 163, 503, 505),
            TransitionKind::Externalization,
            "Creation, Tree of Knowledge, Fall of First-Born Son of Light & Critique of Counting",
            "Eternal essence 'creates' a world; immediate self in animal paradise involutes via Tree of Knowledge; Lucifer's fall splits Trinity into quadr-une (4) and quint-une (5)",
            "Innocence is not yet goodness or Spirit; contingent picture-thinking and counting moments (3, 4, 5) convey nothing conceptual",
            "Involution into self-centered thought (Evil) and selfless simplicity (Good) emerge as necessary dialectical poles of Spirit's self-alienation",
        );

        // Record (b) Good vs Evil Alienation, Kenosis, Wrath & Death as Rising in Spirit (VII.164–167)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 164, 167, 505, 507),
            TransitionKind::Sublation,
            "Good & Evil Alienation, Kenosis, Wrath & Self-Sacrifice",
            "Good enters actuality via divine kenosis ('humbling itself') while representation strains barrenly to think evil inside God as 'wrath'",
            contradiction,
            "Through twofold becoming-other, the incarnate Good goes to his death and rises up as universal Spirit ('To die thus is to rise up as spirit')",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for CreationAndFall {
    type Negated = GoodEvilSpeculativeDialectic;

    fn determinate_negate(self) -> Self::Negated {
        GoodEvilSpeculativeDialectic::emerge_from(self)
    }
}

impl Sublate<GoodEvilSpeculativeDialectic> for CreationAndFall {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> GoodEvilSpeculativeDialectic {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.C (3c) Speculative Dialectic of Good & Evil & Copula Critique (VII.168–174)
// ---------------------------------------------------------------------------

/// The conceptual poles underlying the representational antithesis of **Good**
/// and **Evil** (`VII.171–172 [M508–M509]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoralPole {
    /// **Good**: selfless simple existence (*selbstloses Einfaches*).
    GoodSelflessSimplicity,
    /// **Evil**: involuted existence-for-self (*Insichgehen des Fürsichseins*).
    EvilInvolutedBeingForSelf,
}

impl fmt::Display for MoralPole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoralPole::GoodSelflessSimplicity => f.write_str("Good (selfless simplicity)"),
            MoralPole::EvilInvolutedBeingForSelf => {
                f.write_str("Evil (involuted existence-for-self)")
            }
        }
    }
}

/// Verdict on taking either static assertion (*"Good is Evil"* OR *"Good is NOT
/// Evil"*) in isolation (`VII.171–172 [M508–M509]`): since both are equally
/// right, **both are equally wrong** when they freeze abstract forms (`same` /
/// `not-same`) as fixed truths!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsolatedPropositionVerdict {
    pub identity_claim_alone_adequate: bool,
    pub difference_claim_alone_adequate: bool,
    pub both_equally_right_and_equally_wrong: bool,
    pub truth_is_living_interaction_only: bool,
}

/// The **Speculative Proposition Pair** of Good and Evil (`VII.171–172`,
/// `[M508–M509]`): demonstrates why flatly declaring *"Evil is inherently the
/// same as Good"* is an unspiritual distortion unless immediately countered by
/// *"Good and Evil are NOT the same, but utterly at variance"*, sublating both
/// static extremes into Spirit's self-differentiating movement!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodEvilSpeculativePair {
    /// `VII.171`: Unspiritual flat identity claim: *"Evil is inherently the
    /// same as Good"* — recoils because Evil (involuted `FuerSich` = simple
    /// knowing) and Good (selfless simplicity = involuted `FuerSich`) sublate
    /// into each other.
    pub flat_identity_claim: SpeculativeProposition<MoralPole, MoralPole>,
    /// `VII.172`: Unflagging counter-proposition: *"Good and Evil are NOT the
    /// same, but utterly at variance"* (both simple `FuerSich` and pure knowing
    /// are purely negative / absolutely self-differing).
    pub unflagging_difference_counterclaim: SpeculativeProposition<MoralPole, MoralPole>,
}

impl GoodEvilSpeculativePair {
    /// Constructs both counterbalanced propositions (`VII.171–172`).
    pub fn establish() -> Self {
        let identity = SpeculativeProposition::new(
            MoralPole::EvilInvolutedBeingForSelf,
            MoralPole::GoodSelflessSimplicity,
            "Evil is inherently the same as Good",
        );
        let difference = SpeculativeProposition::new(
            MoralPole::GoodSelflessSimplicity,
            MoralPole::EvilInvolutedBeingForSelf,
            "Good and Evil are NOT the same, but utterly at variance",
        );
        Self {
            flat_identity_claim: identity,
            unflagging_difference_counterclaim: difference,
        }
    }

    /// Evaluates the two static assertions (`VII.171–172`).
    pub const fn evaluate_static_propositions(&self) -> IsolatedPropositionVerdict {
        IsolatedPropositionVerdict {
            identity_claim_alone_adequate: false,
            difference_claim_alone_adequate: false,
            both_equally_right_and_equally_wrong: true,
            truth_is_living_interaction_only: true,
        }
    }

    /// Executes the speculative recoil (*Gegenstoß*) of `"Evil is Good"` and
    /// comprehends both propositions into the living movement of Spirit
    /// (`VII.171–172`).
    pub fn comprehend_as_living_movement(self) -> AnUndFuerSich<String> {
        let recoiled_identity = self.flat_identity_claim.recoil();
        let first = recoiled_identity.comprehend(|good, evil| {
            format!("Identity recoils: {good} <-> {evil} (both sublated as moments)")
        });
        let second = self.unflagging_difference_counterclaim.comprehend(|good, evil| {
            format!("Absolute variance: {good} != {evil} (intrinsic self-differentiation)")
        });
        AnUndFuerSich::new(format!(
            "Living self-differentiating movement of Spirit: [{first}] & [{second}]"
        ))
    }
}

/// Critique of **ordinary judgment and its noetically impoverished copula
/// `'is'`** (`VII.173–174 [M509]`): applies identically to *Good & Evil* and to
/// *Divine Being & Nature*. Clinging to the static `'is'` forgets *thinking*,
/// in which moments both are and are not!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopulaIsCritique {
    /// `VII.173`: Divinity is nature insofar as divinity is not *just* abstract
    /// divinity; nature is divine with respect to her essence.
    pub divine_nature_unity_cannot_use_static_is: bool,
    /// `VII.173`: Nature outside its essence is "nothing", yet this nullity
    /// *exists* as total abstraction / pure involuted thought -> Evil when set
    /// against spiritual unity.
    pub existing_nullity_is_pure_abstraction_evil: bool,
    /// `VII.174`: Difficulty stems from clinging to `'is'` and forgetting
    /// thinking, in which moments both are and are not.
    pub clinging_to_is_forgets_thinking: bool,
}

impl CopulaIsCritique {
    /// Constructs Hegel's critique of judgment's static copula `'is'` (`VII.173–174`).
    pub const fn establish() -> Self {
        Self {
            divine_nature_unity_cannot_use_static_is: true,
            existing_nullity_is_pure_abstraction_evil: true,
            clinging_to_is_forgets_thinking: true,
        }
    }

    /// Ordinary predicative judgment (`S is P`) cannot express spiritual unity
    /// (`VII.173`).
    pub const fn ordinary_copula_expresses_spiritual_unity(&self) -> bool {
        false
    }
}

/// What representational consciousness implicitly admits in its narrative of
/// Incarnation, Fall, and Sacrifice (`VII.168–170 [M507–M508]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImplicitRepresentationalAdmissions {
    /// `VII.168`: Sublated individual as absolute being announces the emerging
    /// **Community** turning back into Self-Consciousness.
    pub community_in_the_making: bool,
    /// `VII.169`: Asserting incarnation implies divine and human nature are NOT
    /// inherently separate; evil/involution is NOT inherently alien to God
    /// (else the Absolute would be "absolute" in name only).
    pub evil_not_inherently_alien_to_divine: bool,
    /// `VII.170`: Representation grasps reconciliation as an "afterthought"
    /// through kenosis and sacrifice of direct particular existence.
    pub reconciliation_grasped_as_afterthought: bool,
}

/// Immanent contradiction of static predicative judgment (`VII.171–174`):
/// representational consciousness tries to state reconciliation with fixed
/// predicates (`"same"`, `"not-same"`, `"is"`), yet the spiritual unity where
/// differences exist solely as sublated moments dissolves representation's
/// external form and returns the entire dynamic into **Self-Consciousness**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticCopulaContradiction {
    /// `VII.171–174`: Static `'is'` cannot hold together simultaneous identity
    /// and absolute variance; recognizing spiritual unity returns Spirit from
    /// Element 2 (Representation) into Element 3 (Universal Self-Consciousness /
    /// Community).
    StaticCopulaCannotExpressSpiritualMovement {
        flat_identity_inadequate: bool,
        ordinary_copula_fails: bool,
    },
}

impl fmt::Display for StaticCopulaContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StaticCopulaContradiction::StaticCopulaCannotExpressSpiritualMovement {
                flat_identity_inadequate,
                ordinary_copula_fails,
            } => write!(
                f,
                "Neither 'Good is Evil' nor 'Good is not Evil' holds in isolation \
                 (flat_identity_inadequate={flat_identity_inadequate}, ordinary_copula_fails=\
                 {ordinary_copula_fails}); clinging to the noetically impoverished copula 'is' \
                 forgets living thinking, forcing the dynamic back into Universal Self-Consciousness (Community)"
            ),
        }
    }
}

/// Output token handed from **VII.C (3) Creation, Fall & Good/Evil Dialectic**
/// (`VII.156–174`) to **VII.C (4) Spiritual Community & Limit of
/// Representation** (`VII.175–190`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReturnToSelfConsciousness {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub three_elements: ThreeElementsOfSpirit,
    pub preserved_sacrifice: Moment<IncarnateSelfSacrifice>,
    pub sublated_good_evil_movement: Moment<AnUndFuerSich<String>>,
    /// `VII.174`: Spirit's dynamic has returned from Element 2 (Representation)
    /// into Element 3 (Universal Self-Consciousness / Community).
    pub returned_to_community_self_consciousness: FuerSich<String>,
}

/// **Shape 5 of VII.C**: **The Speculative Dialectic of Good and Evil &
/// Critique of the Static Copula `'is'`** (`VII.168–174`, `[M507–M509]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodEvilSpeculativeDialectic {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub three_elements: ThreeElementsOfSpirit,
    pub preserved_sacrifice: Moment<IncarnateSelfSacrifice>,
    pub implicit_admissions: ImplicitRepresentationalAdmissions,
    pub speculative_pair: GoodEvilSpeculativePair,
    pub copula_critique: CopulaIsCritique,
}

impl GoodEvilSpeculativeDialectic {
    /// Arises via determinate negation of [`CreationAndFall`] (`VII.168`).
    pub fn emerge_from(fall: CreationAndFall) -> Self {
        Self {
            reconciled_spirit: fall.reconciled_spirit,
            three_elements: fall.three_elements,
            preserved_sacrifice: Moment::preserve("IncarnateSelfSacrifice", fall.self_sacrifice),
            implicit_admissions: ImplicitRepresentationalAdmissions {
                community_in_the_making: true,
                evil_not_inherently_alien_to_divine: true,
                reconciliation_grasped_as_afterthought: true,
            },
            speculative_pair: GoodEvilSpeculativePair::establish(),
            copula_critique: CopulaIsCritique::establish(),
        }
    }
}

impl ShapeOfConsciousness for GoodEvilSpeculativeDialectic {
    const NAME: &'static str = "Speculative Dialectic of Good & Evil and Critique of the Copula 'Is'";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 168, 174, 507, 509);

    type Certainty = GoodEvilSpeculativePair;
    type Truth = CopulaIsCritique;
    type Contradiction = StaticCopulaContradiction;
    type Next = ReturnToSelfConsciousness;

    fn certainty(&self) -> &Self::Certainty {
        &self.speculative_pair
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let verdict = self.speculative_pair.evaluate_static_propositions();
        Comparison::Contradiction(
            StaticCopulaContradiction::StaticCopulaCannotExpressSpiritualMovement {
                flat_identity_inadequate: !verdict.identity_claim_alone_adequate,
                ordinary_copula_fails: !self
                    .copula_critique
                    .ordinary_copula_expresses_spiritual_unity(),
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Critique,
            Self::NAME,
            "Representation implicitly admits non-separation of divine/human and good/evil, tempting flat identity assertions ('Evil is inherently the same as Good')",
            contradiction,
            "Sublating static 'same'/'not-same' and the impoverished copula 'is' into living thinking where moments both are and are not returns the entire dynamic into Element 3: Universal Self-Consciousness (Community)",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for GoodEvilSpeculativeDialectic {
    type Negated = ReturnToSelfConsciousness;

    fn determinate_negate(self) -> Self::Negated {
        let movement = self.speculative_pair.comprehend_as_living_movement();
        let rep_element = FuerAnderes::new("Representational reconciliation of Good & Evil");
        let returned = rep_element.return_into_self(|r| {
            format!("{r} returns out of picture-thinking into Universal Self-Consciousness (Community)")
        });

        ReturnToSelfConsciousness {
            reconciled_spirit: self.reconciled_spirit,
            three_elements: self.three_elements,
            preserved_sacrifice: self.preserved_sacrifice,
            sublated_good_evil_movement: Moment::preserve("GoodEvilLivingMovement", movement),
            returned_to_community_self_consciousness: returned,
        }
    }
}

impl Sublate<ReturnToSelfConsciousness> for GoodEvilSpeculativeDialectic {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ReturnToSelfConsciousness {
        self.experience(trace)
    }
}

/// Runs **VII.C (3) Creation, Fall & Speculative Dialectic of Good and Evil**
/// (`VII.156–174`, `[M503–M509]`).
pub fn run(
    input: PureThoughtExternalization,
    trace: &mut PhenomenologicalTrace,
) -> ReturnToSelfConsciousness {
    let creation_and_fall = CreationAndFall::emerge_from(input);
    let speculative_good_evil = creation_and_fall.sublate(trace);
    speculative_good_evil.sublate(trace)
}

/// Paragraph coverage for **VII.C (3)** (`VII.156–174`, `[M503–M509]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.C Manifest Religion: Second Element — Creation, Innocence, The Fall, First-Born Son of Light & Counting Critique",
            rust_module: "manifest::creation_fall_and_evil",
            citation: Citation::new(BookPart::Ch7Religion, 156, 163, 503, 505),
            core_concepts: &[
                "'Create' as Representation's Word for the Concept's Unrestricted Dynamic",
                "Innocence ('Garden in Which the Animals Live') Is Not Yet Good or Spirit",
                "Tree of the Knowledge of Good and Evil: Involution (Insichgehen) into Self-Centeredness",
                "Fall of the First-Born Son of Light (Lucifer) in Primal Thought",
                "Triune (3), Quadr-une (4), Quint-une (5) & Uselessness of Counting Moments",
            ],
        },
        SectionCoverage {
            heading: "VII.C Manifest Religion: Good vs Evil Alienation, Kenosis, Wrath, Failure of External Struggle & Death as Rising in Spirit",
            rust_module: "manifest::creation_fall_and_evil",
            citation: Citation::new(BookPart::Ch7Religion, 164, 167, 505, 507),
            core_concepts: &[
                "Humankind as Stage of Good and Evil & Divine Kenosis ('Humbling Itself')",
                "Divine 'Wrath' (Zorn) as Representation's Conceptually Barren Struggle",
                "Twofold Inequality Sharing Only the Vacuous Mean of Abstract Existence",
                "Why External Combat Cannot Resolve Autonomous Opposites",
                "Twofold Becoming-Other: 'To Die Thus Is to Rise Up as Spirit'",
            ],
        },
        SectionCoverage {
            heading: "VII.C Manifest Religion: Speculative Dialectic of Good & Evil ('Same' vs 'Not-Same') & Critique of the Copula 'Is'",
            rust_module: "manifest::creation_fall_and_evil",
            citation: Citation::new(BookPart::Ch7Religion, 168, 174, 507, 509),
            core_concepts: &[
                "Implicit Non-Separation of Divine/Human and Evil/Divine in Representation",
                "Speculative Recoil: 'Evil Is the Same as Good' vs 'Utterly at Variance'",
                "Equally Right and Equally Wrong When Freezing 'Same' and 'Not-Same'",
                "Critique of Ordinary Judgment and the Noetically Impoverished Copula 'Is'",
                "Return from Representation into Universal Self-Consciousness (Community)",
            ],
        },
    ]
}

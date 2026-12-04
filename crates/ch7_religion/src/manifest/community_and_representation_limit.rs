//! VII.C (4) The Third Element: Spiritual Community (*Gemeinde*), Death of the
//! Mediator as Death of the Abstract Beyond, Resurrection, and the Final Limit
//! of Representation (*Vorstellung*) (`VII.175–190`, `[M509–M516]`).
//!
//! Having returned from Representation into universal Self-Consciousness,
//! Manifest Religion completes Chapter VII across its final two dialectical
//! shapes:
//!
//! 1. **[`SpiritualCommunity`] (`VII.175–184`, `[M509–M513]`)**:
//!    - **Dying to Sin (`VII.175–179`)**: knowing natural immediacy as evil is
//!      already the *first moment of reconciliation* ("dying to sin"), yet its
//!      circular immediacy (*"on account of evil humankind has to involute,
//!      although to do so is itself evil"*) still requires representational
//!      intermediation.
//!    - **Transfiguration of Death -> Daily Dying and Rising (`VII.180–181`)**:
//!      death ceases to be the bare natural nonbeing of one individual and
//!      becomes the living universality of Spirit dwelling in its **Community**,
//!      where **each day it dies and rises again** (*täglich stirbt und
//!      aufersteht*).
//!    - **Death of the Abstract Beyond & "God Himself Is Dead" (`VII.182–183`)**:
//!      the Mediator's death is simultaneously the **demise of the divine
//!      being's abstractness** (*der Tod der Abstraktion des göttlichen
//!      Wesens*). The anguish *"God himself has died"* plunges consciousness
//!      into the **deepest night of `I = I`**, transforming dead, alien
//!      object-substance into actual, simplex, universal **Subject**!
//!    - **Self-Knowing Spirit & Chapter VI's Forgiveness (`VII.184`)**:
//!      religious consciousness directly intuits the reconciliatory **`"Yes!"`**
//!      of Forgiveness bridging antagonists.
//! 2. **[`RepresentationLimit`] (`VII.185–190`, `[M513–M516]`)**:
//!    - **Devotional Dualism (`VII.185–186`)**: devotional consciousness still
//!      mistakes the positive substantiality of its own pure inward negativity
//!      for an **outside intervention / alien grace**.
//!    - **Distant Past and Distant Future (`VII.187`)**: reconciliation remains
//!      obstructed by **the beyond** (*das Jenseits*) — projected into the
//!      **distant past** (the God-man) and the **distant future** (eschatological
//!      fulfillment).
//!    - **Inversion of Parentage (`VII.188`)**: mirroring `VII.128`, the
//!      Community has as its **father** its own action and knowledge, and as its
//!      **mother** an **"eternal love"** merely *felt* in its heart — leaving
//!      its conscious existence divided and actual reality riven.
//!    - **Split of Worldly and Religious Consciousness (`VII.189–190`)**:
//!      reconciled *in principle* (`AnSich`), yet not fully realized *for
//!      itself* (`FuerSich`) -> yields [`ManifestSpiritInRepresentation`] for
//!      **Chapter VIII: Absolute Knowing**!

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerSich,
    ManifestSpiritInRepresentation, Moment, PhenomenologicalTrace, ReconciledSpirit,
    SectionCoverage, ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::creation_fall_and_evil::{IncarnateSelfSacrifice, ReturnToSelfConsciousness};
use super::incarnation_and_elements::ThreeElementsOfSpirit;

// ---------------------------------------------------------------------------
// VII.C (4a) Spiritual Community & Death of the Abstract Beyond (VII.175–184)
// ---------------------------------------------------------------------------

/// The paradoxical first moment of reconciliation inside self-consciousness:
/// **Dying to Sin** (`VII.175–179 [M509–M511]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DyingToSinParadox {
    /// `VII.176`: Self withdraws from natural immediacy, convincing itself that
    /// natural existence is evil.
    pub knows_natural_immediacy_as_evil: bool,
    /// `VII.177`: Every representational component reverses into its opposite
    /// significance, completed in its contrary.
    pub representational_components_reversed_in_meaning: bool,
    /// `VII.178`: Coming to know evil as inherent in natural immediacy is
    /// already the *first moment of reconciliation* — abandoning it and **dying
    /// to sin** (*der Sünde absterben*).
    pub knowledge_of_evil_is_first_moment_of_reconciliation: bool,
    /// `VII.178`: Circular mediated immediacy: *"On account of evil humankind
    /// has to involute, although to do so is itself evil."*
    pub circular_involution_paradox: &'static str,
    /// `VII.179`: Because this direct movement is still naïve, uncomprehending
    /// self-consciousness requires representational intermediation (seizing on
    /// the once-upon-a-time incarnation and death).
    pub requires_representational_intermediation: bool,
}

impl DyingToSinParadox {
    /// Enacts the self-conscious movement of dying to sin (`VII.175–179`).
    pub const fn enact() -> Self {
        Self {
            knows_natural_immediacy_as_evil: true,
            representational_components_reversed_in_meaning: true,
            knowledge_of_evil_is_first_moment_of_reconciliation: true,
            circular_involution_paradox: "On account of evil humankind has to involute, although to do so is itself evil",
            requires_representational_intermediation: true,
        }
    }
}

/// The transfiguration of the **Death of the God-Man** from literal natural
/// nonbeing into spiritual resurrection inside the Community (`VII.180–181`,
/// `[M511–M512]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeathSignificance {
    /// `VII.180`: Literal natural death — bare abstract negativity ending only
    /// in natural universality (the nonbeing of this particular individual).
    NaturalAbstractNegativity,
    /// `VII.180–181`: Spiritual transfiguration — particularity perishes in
    /// universal knowing, becoming Spirit dwelling within its Community, where
    /// **each day it dies and rises again** (*täglich stirbt und aufersteht*).
    TransfiguredCommunitySpirit,
}

impl DeathSignificance {
    /// Transfigures natural death into the living Spirit of the Community (`VII.180`).
    pub const fn transfigure(self) -> Self {
        DeathSignificance::TransfiguredCommunitySpirit
    }

    /// Returns `true` when death has been transfigured into universal knowing
    /// in the Community (`VII.180–181`).
    pub const fn is_daily_dying_and_rising_in_community(self) -> bool {
        matches!(self, DeathSignificance::TransfiguredCommunitySpirit)
    }
}

/// **The Death of the Mediator = Death of the Abstractness of Divine Being**
/// (`VII.182–183 [M512–M513]`):
///
/// The Mediator's death is NOT merely the demise of his natural body (nor of
/// an already dead husk), but simultaneously **the demise of the divine being's
/// abstractness** (*der Tod der Abstraktion des göttlichen Wesens*). The
/// painful feeling *"God himself has died"* reverts consciousness to the
/// **deepest night of `I = I`** — where the loss of alien object-substance
/// reveals itself as the **pure subjectivity integral to substance**, the
/// spiritual animator transforming dead substance into actual, universal
/// **Subject**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeathOfAbstractBeyond {
    pub natural_death_transfigured: DeathSignificance,
    /// `VII.182`: Not merely loss of natural body or dead husk, but the demise
    /// of the abstractness of a divine being not yet established as self.
    pub abstractness_of_divine_being_dies: bool,
    /// `VII.182`: Prior to death the Mediator was still one-sided (valuing
    /// simple thought-essence above actual selfhood).
    pub mediator_onesidedness_sublated: bool,
    /// `VII.183`: *"God himself has died"* (*Gott selbst ist gestorben*).
    pub hard_words_god_himself_is_dead: &'static str,
    /// `VII.183`: Reversion to the deepest night of `I = I` knowing nothing
    /// outside itself.
    pub deepest_night_of_i_equals_i: bool,
    /// `VII.183`: Substance loses its alien inanimateness and becomes actual,
    /// simplex, universal Subject (`AnUndFuerSich`).
    pub substance_animated_into_subject: AnUndFuerSich<String>,
}

impl DeathOfAbstractBeyond {
    /// Executes the transfiguration of the Mediator's death (`VII.180–183`).
    pub fn accomplish() -> Self {
        let transfigured = DeathSignificance::NaturalAbstractNegativity.transfigure();
        let animated = AnSich::new("Abstract, inanimate divine Substance (beyond the self)")
            .externalize(|s| {
                format!(
                    "{s} dies with the Mediator ('God himself has died' -> deepest night of I = I)"
                )
            })
            .sublate_into_actuality(|died| {
                format!(
                    "{died} -> pure subjectivity animates Substance into actual, simplex, universal Subject (Gemeinde)"
                )
            });

        Self {
            natural_death_transfigured: transfigured,
            abstractness_of_divine_being_dies: true,
            mediator_onesidedness_sublated: true,
            hard_words_god_himself_is_dead: "God himself has died",
            deepest_night_of_i_equals_i: true,
            substance_animated_into_subject: animated,
        }
    }
}

/// **Self-Knowing Spirit in the Community & Recall of Chapter VI Forgiveness**
/// (`VII.184 [M513]`): Spirit traverses all three elements as both the subject
/// of the dynamic and the dynamism itself — directly intuiting the
/// reconciliatory **`"Yes!"`** of Chapter VI.C's Forgiveness bridging
/// antagonists, so that Subject == Substance!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfKnowingCommunitySpirit {
    pub traverses_all_three_elements: bool,
    pub subject_of_dynamic_and_dynamism_itself: bool,
    /// `VII.184`: Explicitly recalls Chapter VI's Forgiveness of evil and the
    /// reconciliatory `"Yes!"` bridging antagonists.
    pub forgiveness_reconciliatory_yes_intuited: bool,
    pub subject_and_substance_united_in_content: bool,
}

impl SelfKnowingCommunitySpirit {
    /// Actualizes Spirit's self-knowledge inside the Community (`VII.184`).
    pub const fn actualize() -> Self {
        Self {
            traverses_all_three_elements: true,
            subject_of_dynamic_and_dynamism_itself: true,
            forgiveness_reconciliatory_yes_intuited: true,
            subject_and_substance_united_in_content: true,
        }
    }
}

/// Immanent contradiction of the **Spiritual Community** (`VII.185 [M513–M514]`):
/// although the Community has attained the complete spiritual **Content**
/// (Subject == Substance, daily resurrection in Spirit), its self-consciousness
/// is NOT yet complete in **Form** — it still holds its content in
/// **Representation (*Vorstellung*)** and remains beset by devotional dualism!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommunityResidualFormContradiction {
    /// `VII.185`: Complete spiritual content remains clad in representational
    /// form; the Community does not yet behold itself openly as its own object.
    TrueContentRemainsInRepresentationalForm {
        community_spirit_actualized_in_content: bool,
        still_beset_by_representational_dualism: bool,
    },
}

impl fmt::Display for CommunityResidualFormContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommunityResidualFormContradiction::TrueContentRemainsInRepresentationalForm {
                community_spirit_actualized_in_content,
                still_beset_by_representational_dualism,
            } => write!(
                f,
                "The Spiritual Community actualizes Absolute Spirit in content (actualized=\
                 {community_spirit_actualized_in_content}), yet its self-consciousness remains \
                 clad in representational form and dualism (dualism=\
                 {still_beset_by_representational_dualism}), exposing the final limit of Vorstellung"
            ),
        }
    }
}

/// **Shape 6 of VII.C**: **The Third Element — The Spiritual Community
/// (*Gemeinde*)** (`VII.175–184`, `[M509–M513]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritualCommunity {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub three_elements: ThreeElementsOfSpirit,
    pub preserved_sacrifice: Moment<IncarnateSelfSacrifice>,
    pub returned_self_consciousness: FuerSich<String>,
    pub dying_to_sin: DyingToSinParadox,
    pub death_of_abstract_beyond: DeathOfAbstractBeyond,
    pub self_knowing_spirit: SelfKnowingCommunitySpirit,
}

impl SpiritualCommunity {
    /// Arises as Element 3 from [`ReturnToSelfConsciousness`] (`VII.175`).
    pub fn emerge_from(input: ReturnToSelfConsciousness) -> Self {
        Self {
            reconciled_spirit: input.reconciled_spirit,
            three_elements: input.three_elements,
            preserved_sacrifice: input.preserved_sacrifice,
            returned_self_consciousness: input.returned_to_community_self_consciousness,
            dying_to_sin: DyingToSinParadox::enact(),
            death_of_abstract_beyond: DeathOfAbstractBeyond::accomplish(),
            self_knowing_spirit: SelfKnowingCommunitySpirit::actualize(),
        }
    }
}

impl ShapeOfConsciousness for SpiritualCommunity {
    const NAME: &'static str = "Third Element: Spiritual Community (Gemeinde) & Resurrection in Spirit";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 175, 184, 509, 513);

    type Certainty = DeathOfAbstractBeyond;
    type Truth = SelfKnowingCommunitySpirit;
    type Contradiction = CommunityResidualFormContradiction;
    type Next = RepresentationLimit;

    fn certainty(&self) -> &Self::Certainty {
        &self.death_of_abstract_beyond
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            CommunityResidualFormContradiction::TrueContentRemainsInRepresentationalForm {
                community_spirit_actualized_in_content: self
                    .self_knowing_spirit
                    .subject_and_substance_united_in_content,
                still_beset_by_representational_dualism: true,
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        // Record (a) Dying to Sin & Transfiguration of Death -> Death of Abstract Beyond ("God himself has died") (VII.175–183)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 175, 183, 509, 513),
            TransitionKind::Reconciliation,
            "Spiritual Community (Gemeinde): Dying to Sin & Death of the Abstract Beyond",
            "Knowing natural immediacy as evil ('dying to sin') begins reconciliation; the Mediator's death is transfigured into Spirit dying and rising each day in the Community",
            "Death of the Mediator is simultaneously the demise of the divine being's abstractness — 'God himself has died' in the deepest night of I = I",
            "Pure subjectivity animates dead abstract Substance into actual, simplex, universal Subject living in the Community",
        );

        // Record (b) Self-Knowing Spirit & Link to Chapter VI Forgiveness ("Yes!") -> Limit of Representation (VII.184)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 184, 184, 513, 513),
            TransitionKind::Sublation,
            Self::NAME,
            "Self-knowing Spirit traverses all three elements and directly intuits Chapter VI's reconciliatory 'Yes!' of Forgiveness (Subject == Substance)",
            contradiction,
            "Community Spirit confronts its final formal boundary: the residual veil of Representation (Vorstellung) splitting heart from world",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for SpiritualCommunity {
    type Negated = RepresentationLimit;

    fn determinate_negate(self) -> Self::Negated {
        RepresentationLimit::emerge_from(self)
    }
}

impl Sublate<RepresentationLimit> for SpiritualCommunity {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> RepresentationLimit {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.C (4b) The Final Limit of Representation (Vorstellung) (VII.185–190)
// ---------------------------------------------------------------------------

/// The unbridged temporal horizons across which representational consciousness
/// projects reconciliation (`VII.187 [M514]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemporalBeyondHorizon {
    /// `VII.187`: The reconciliation achieved by the other self (the historical
    /// God-man) appears in the **distant past** (*Ferne der Vergangenheit*).
    DistantPast,
    /// `VII.187`: The community's own reconciliation enters consciousness in
    /// the **distant future** (*Ferne der Zukunft* — eschatological beyond).
    DistantFuture,
}

/// Devotional dualism inside the Community (`VII.185–186 [M513–M514]`): even in
/// its pure inward turning, devotional consciousness fails to see *itself* as
/// its own object and attributes the substantiality of its reconciliation to an
/// **outside intervention / alien grace** (*fremde Genugtuung*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevotionalDualism {
    /// `VII.185`: Community does not yet openly see itself as the object it is.
    pub sees_itself_openly_as_object: bool,
    /// `VII.186`: Grasps pure inwardness's substantiality as an outside
    /// intervention rather than conceptual self-movement.
    pub treats_reconciliation_as_outside_intervention: bool,
    /// `VII.186`: Misses that in the depth of the pure self lies the potency
    /// drawing abstract divinity down even as devotion raises consciousness to selfhood.
    pub unaware_of_pure_self_potency: bool,
    /// `VII.187`: Action of the self still carries a negative significance
    /// counter to the self.
    pub self_action_still_feels_negative: bool,
}

impl DevotionalDualism {
    /// Captures the devotional alienation of `VII.185–186`.
    pub const fn diagnose() -> Self {
        Self {
            sees_itself_openly_as_object: false,
            treats_reconciliation_as_outside_intervention: true,
            unaware_of_pure_self_potency: true,
            self_action_still_feels_negative: true,
        }
    }
}

/// The temporal split of **the beyond** (*das Jenseits*, `VII.187 [M514]`):
/// reconciliation is deferred behind consciousness (distant past) and ahead of
/// consciousness (distant future), never fully present here and now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalBeyondSplit {
    pub obstructed_by_the_beyond: bool,
    pub mediator_reconciliation: TemporalBeyondHorizon,
    pub community_reconciliation: TemporalBeyondHorizon,
}

impl TemporalBeyondSplit {
    /// The dual projection into distant past and distant future (`VII.187`).
    pub const fn split_past_and_future() -> Self {
        Self {
            obstructed_by_the_beyond: true,
            mediator_reconciliation: TemporalBeyondHorizon::DistantPast,
            community_reconciliation: TemporalBeyondHorizon::DistantFuture,
        }
    }

    /// Returns `false`: reconciliation is projected into distant past and
    /// distant future rather than grasped as present self-conscious actuality.
    pub const fn is_presently_unified(&self) -> bool {
        !self.obstructed_by_the_beyond
    }
}

/// **Inversion of the Natural-Generation Metaphor for the Community**
/// (`VII.188 [M514]`, directly inverting `VII.128 [M492–M493]`!):
///
/// - Individual God-man (`VII.128`): **implicit father** (substance) + **actual
///   mother** (self-consciousness).
/// - Divinized humankind / Community (`VII.188`): **actual father** (its own
///   action and knowledge / *eigenes Tun und Wissen*) + **felt mother** (an
///   **"eternal love"** / *ewige Liebe* that it *merely feels* rather than
///   directly beholds as an actual present object!).
///
/// Result: reconciliation takes place **in its heart**, while its conscious
/// existence remains **divided** and its actual reality **riven** (*entzweit*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityParentageInversion {
    pub actual_father_action_and_knowledge: FuerSich<&'static str>,
    pub felt_mother_eternal_love: AnSich<&'static str>,
    pub reconciliation_in_heart_only: bool,
    pub conscious_existence_divided: bool,
    pub actual_reality_riven: bool,
}

impl CommunityParentageInversion {
    /// Captures the mirror-inversion of `VII.128` inside the Community (`VII.188`).
    pub const fn invert_from_incarnation() -> Self {
        Self {
            actual_father_action_and_knowledge: FuerSich::new("Its own action and knowledge"),
            felt_mother_eternal_love: AnSich::new(
                "Eternal love merely felt, not beheld as actual present object",
            ),
            reconciliation_in_heart_only: true,
            conscious_existence_divided: true,
            actual_reality_riven: true,
        }
    }
}

/// The final split between **Worldly / Immediate Consciousness** and
/// **Religious Consciousness** (`VII.189–190 [M514–M516]`): *in principle*
/// (`AnSich`) the world is reconciled with divine being and like unto it in its
/// love, yet *for self-consciousness* (`FuerSich`) immediate worldly reality
/// still awaits transfiguration!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldlyVsReligiousSplit {
    /// `VII.189`: Present world still awaits its transfiguration.
    pub world_still_awaits_transfiguration: bool,
    /// `VII.189`: *In principle* (`AnSich`), the world is already reconciled
    /// with the divine being.
    pub reconciled_in_principle_an_sich: bool,
    /// `VII.190`: *For self-consciousness* (`FuerSich`), immediate communal
    /// spirit remains separate from religious consciousness.
    pub immediate_presence_embodied_as_spirit: bool,
    pub worldly_separate_from_religious_consciousness: bool,
}

impl WorldlyVsReligiousSplit {
    /// Captures the closing split at `VII.189–190 [M514–M516]`.
    pub const fn closing_split() -> Self {
        Self {
            world_still_awaits_transfiguration: true,
            reconciled_in_principle_an_sich: true,
            immediate_presence_embodied_as_spirit: false,
            worldly_separate_from_religious_consciousness: true,
        }
    }
}

/// Final immanent contradiction of **Chapter VII: Religion** (`VII.185–190`,
/// `[M513–M516]`): Absolute Spirit has won its complete reconciled **Content**
/// in the Spiritual Community, yet its **Form** remains **Representation**
/// (*Vorstellung*) — projecting reconciliation into a distant past and distant
/// future, holding eternal love only in the heart, and splitting immediate
/// worldly consciousness from religious consciousness. Sublating this last
/// formal veil into the pure **Concept** (*Begriff*) is the sole task of
/// **Chapter VIII: Absolute Knowing**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepresentationLimitContradiction {
    /// `VII.185–190`: True absolute content trapped in the dualistic form of
    /// *Vorstellung* (distant past/future, felt heart-love, worldly vs
    /// religious split) -> necessitates Chapter VIII: Absolute Knowing.
    AbsoluteContentSplitByVorstellungForm {
        past_and_future_beyond: bool,
        reconciliation_merely_in_heart: bool,
        worldly_and_religious_split: bool,
    },
}

impl fmt::Display for RepresentationLimitContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepresentationLimitContradiction::AbsoluteContentSplitByVorstellungForm {
                past_and_future_beyond,
                reconciliation_merely_in_heart,
                worldly_and_religious_split,
            } => write!(
                f,
                "Manifest Religion achieves absolute Spirit in content yet retains the dualistic \
                 form of Representation (Vorstellung): reconciliation is projected into a distant \
                 past and distant future (beyond={past_and_future_beyond}), felt merely in the \
                 heart (heart_only={reconciliation_merely_in_heart}), and leaves worldly \
                 consciousness split from religious consciousness (split=\
                 {worldly_and_religious_split}) — demanding sublation into the pure Concept in \
                 Chapter VIII: Absolute Knowing"
            ),
        }
    }
}

/// **Shape 7 (Culminating Shape of Chapter VII)**: **The Final Limit of
/// Representation (*Vorstellung*)** (`VII.185–190`, `[M513–M516]`), consuming
/// the entire religious trajectory to hand off [`ManifestSpiritInRepresentation`]
/// directly to **Chapter VIII: Absolute Knowing**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepresentationLimit {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub preserved_community: Moment<AnUndFuerSich<String>>,
    pub devotional_dualism: DevotionalDualism,
    pub temporal_beyond: TemporalBeyondSplit,
    pub parentage_inversion: CommunityParentageInversion,
    pub worldly_religious_split: WorldlyVsReligiousSplit,
}

impl RepresentationLimit {
    /// Arises from [`SpiritualCommunity`] as it confronts its own residual
    /// representational form (`VII.185`).
    pub fn emerge_from(community: SpiritualCommunity) -> Self {
        Self {
            reconciled_spirit: community.reconciled_spirit,
            preserved_community: Moment::preserve(
                "SpiritualCommunity",
                community
                    .death_of_abstract_beyond
                    .substance_animated_into_subject,
            ),
            devotional_dualism: DevotionalDualism::diagnose(),
            temporal_beyond: TemporalBeyondSplit::split_past_and_future(),
            parentage_inversion: CommunityParentageInversion::invert_from_incarnation(),
            worldly_religious_split: WorldlyVsReligiousSplit::closing_split(),
        }
    }
}

impl ShapeOfConsciousness for RepresentationLimit {
    const NAME: &'static str = "Limit of Representation (Vorstellung): Past/Future Beyond & Worldly-Religious Split";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 185, 190, 513, 516);

    type Certainty = DevotionalDualism;
    type Truth = WorldlyVsReligiousSplit;
    type Contradiction = RepresentationLimitContradiction;
    type Next = ManifestSpiritInRepresentation;

    fn certainty(&self) -> &Self::Certainty {
        &self.devotional_dualism
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            RepresentationLimitContradiction::AbsoluteContentSplitByVorstellungForm {
                past_and_future_beyond: self.temporal_beyond.obstructed_by_the_beyond,
                reconciliation_merely_in_heart: self
                    .parentage_inversion
                    .reconciliation_in_heart_only,
                worldly_and_religious_split: self
                    .worldly_religious_split
                    .worldly_separate_from_religious_consciousness,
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
            TransitionKind::Sublation,
            Self::NAME,
            "The Spiritual Community holds reconciled eternal love in its heart (actual father = action & knowledge; felt mother = eternal love)",
            contradiction,
            "Chapter VII hands off ManifestSpiritInRepresentation (community_spirit_actualized=true, representation_form_remaining=true) to Chapter VIII: Absolute Knowing to sublate Vorstellung into pure Begriff",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for RepresentationLimit {
    type Negated = ManifestSpiritInRepresentation;

    fn determinate_negate(self) -> Self::Negated {
        let community_summary = self.preserved_community.into_inner().into_inner();
        ManifestSpiritInRepresentation {
            reconciled_spirit: self.reconciled_spirit,
            community_spirit_actualized: true,
            representation_form_remaining: true,
            absolute_content_in_vorstellung: AnSich::new(format!(
                "Reconciled Absolute Spirit in the Community ({community_summary}), still clad in \
                 Vorstellung (distant past, distant future, felt heart-love, worldly/religious \
                 split) awaiting sublation into pure Begriff in Chapter VIII"
            )),
        }
    }
}

impl Sublate<ManifestSpiritInRepresentation> for RepresentationLimit {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ManifestSpiritInRepresentation {
        self.experience(trace)
    }
}

/// Runs **VII.C (4) Spiritual Community & Limit of Representation**
/// (`VII.175–190`, `[M509–M516]`), yielding [`ManifestSpiritInRepresentation`].
pub fn run(
    input: ReturnToSelfConsciousness,
    trace: &mut PhenomenologicalTrace,
) -> ManifestSpiritInRepresentation {
    let community = SpiritualCommunity::emerge_from(input);
    let limit = community.sublate(trace);
    limit.sublate(trace)
}

/// Paragraph coverage for **VII.C (4)** (`VII.175–190`, `[M509–M516]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.C Manifest Religion: Third Element — Spiritual Community (Gemeinde), Dying to Sin & Death of the Abstract Beyond",
            rust_module: "manifest::community_and_representation_limit",
            citation: Citation::new(BookPart::Ch7Religion, 175, 184, 509, 513),
            core_concepts: &[
                "Spiritual Community (Gemeinde) as Universal Self-Consciousness",
                "Knowledge of Evil as First Moment of Reconciliation ('Dying to Sin')",
                "Transfiguration of Death: Spirit Dying and Rising Each Day in the Community",
                "Death of the Mediator as Demise of the Divine Being's Abstractness",
                "'God Himself Has Died' -> Deepest Night of I = I -> Substance Animated into Subject",
                "Direct Intuition of Chapter VI Forgiveness's Reconciliatory 'Yes!'",
            ],
        },
        SectionCoverage {
            heading: "VII.C Manifest Religion: Limit of Representation (Vorstellung) — Devotional Dualism, Past/Future Beyond & Worldly-Religious Split",
            rust_module: "manifest::community_and_representation_limit",
            citation: Citation::new(BookPart::Ch7Religion, 185, 190, 513, 516),
            core_concepts: &[
                "Devotional Dualism Mistaking Pure Inwardness for Outside Intervention",
                "Temporal Split of the Beyond: Distant Past (God-Man) & Distant Future (Eschaton)",
                "Community Parentage Inversion: Actual Father (Action & Knowledge) & Felt Mother (Eternal Love)",
                "Reconciliation in the Heart vs Divided Conscious Existence & Riven Reality",
                "Split Between Immediate Worldly Consciousness and Religious Consciousness",
                "Handoff of ManifestSpiritInRepresentation to Chapter VIII: Absolute Knowing",
            ],
        },
    ]
}

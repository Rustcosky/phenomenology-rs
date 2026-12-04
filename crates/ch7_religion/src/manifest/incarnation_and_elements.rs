//! VII.C (2) Incarnation, Why This Religion Is Manifest, Sensuous Passing,
//! the Three Elements of Spirit, and the Immanent Trinity in Pure Thought
//! (`VII.132–155`, `[M494–M503]`).
//!
//! Having emerged from the double convergence of Substance and Self-Consciousness,
//! **Manifest Religion** (*offenbare Religion*) unfolds across two dialectical
//! shapes in this module:
//!
//! 1. **[`ImmediateIncarnation`] (`VII.132–139`, `[M494–M497]`)**:
//!    - God is directly intuited as an actual individual human being — neither
//!      merely envisioned (Natural Religion) nor artistically produced
//!      (Art-Religion).
//!    - Why this religion is *manifest*: abstract predicates (*"the good, the
//!      righteous, the holy, Creator of heaven and earth"*) leave their subject
//!      hidden; as **Self**, nothing is hidden — divine nature is human nature.
//!    - **"Lowest is highest" (`VII.136`)**: seeming "descent" into sensuous
//!      immediacy is actually absolute essence's highest conceptual consummation.
//!    - God exists solely in **speculative knowing** (`VII.138–139`).
//! 2. **[`PureThoughtTrinity`] (`VII.140–155`, `[M497–M503]`)**:
//!    - The sensuous individual must pass over into **"having been"**
//!      (*Gewesensein*, `VII.140–144`), ceasing to be merely seen and heard so
//!      that he rises in Spirit as an emerging **Community** — yet still framed
//!      in the imperfect mediation of **"long ago" and "far away"**
//!      (*Vorstellung*).
//!    - **Critique of historicist genealogy (`VII.145`)**: unraveling living
//!      community spirit back to an inchoate origin or ancient sayings yields
//!      only dead external history.
//!    - **The Three Elements of Spirit (`VII.146`)**: Pure Thought,
//!      Representation (*Vorstellung*), and Self-Consciousness (Community), with
//!      Representation spanning all three.
//!    - **First Element — Eternal Essence / Immanent Trinity (`VII.148–155`)**:
//!      `Syllogism<Essence, BeingForSelfAsOther, KnowingSelfInOther>` and the
//!      **Spoken Word** (*das Wort*), accompanied by Hegel's sharp critique of
//!      natural-kinship picture-thinking (**Father / Son / begetting**),
//!      instinctual Enlightenment dismissal, and the non-antithetic **"play of
//!      love"** that forces Spirit out of pure thought into Creation and Fall!

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage,
    ShapeOfConsciousness, Sublate, Syllogism, TransitionKind,
};

use super::birth_and_convergence::{DoubleConvergence, IncarnationEmergence};

// ---------------------------------------------------------------------------
// VII.C (2a) Immediate Incarnation & Concept of Manifest Spirit (VII.132–139)
// ---------------------------------------------------------------------------

/// Contrasts how the divine self appears across the three divisions of
/// Chapter VII (`VII.132 [M494]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeityPresentationMode {
    /// VII.A Natural Religion: envisioned in immediate thought/nature representation.
    NaturalEnvisionedInRepresentation,
    /// VII.B Art-Religion: creatively produced by the self-conscious artist.
    ArtCreativelyProduced,
    /// VII.C Manifest Religion: directly intuited as an actual, individual human
    /// being — a simplex positive self (mirroring Unhappy Consciousness's
    /// simplex self-conscious negativity).
    ManifestDirectlyIntuitedActualHuman,
}

impl DeityPresentationMode {
    /// Only as an actual, individual human being is the deity directly a
    /// self-conscious being (`VII.132`).
    pub const fn is_immediately_self_conscious_deity(self) -> bool {
        matches!(self, DeityPresentationMode::ManifestDirectlyIntuitedActualHuman)
    }
}

/// Proof of why this religion is **manifest / revealed** (*offenbar*,
/// `VII.133–135 [M494–M495]`): bare universal predicates keep the subject
/// hidden, whereas as **Self**, divine essence has nothing concealed from
/// consciousness — **the divine nature is the same as the human**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestnessProof {
    /// `VII.135`: Universal predicates that, taken on their own, still leave
    /// their ground and subject unmanifest.
    pub hidden_subject_predicates: [&'static str; 4],
    /// `VII.134`: True once the object of consciousness is Self/Spirit itself.
    pub nothing_hidden_from_consciousness: bool,
    /// `VII.135`: *"The divine nature is the same as the human, and this
    /// oneness of nature is what's being intuited."*
    pub divine_nature_equals_human_nature: bool,
    /// `VII.133`: Substance reflecting into its accidents abides within itself
    /// -> Substance is Subject, is Self.
    pub substance_is_subject_manifest: bool,
}

impl ManifestnessProof {
    /// Establishes full manifestation through the concept of Self (`VII.133–135`).
    pub const fn established() -> Self {
        Self {
            hidden_subject_predicates: [
                "The Good",
                "The Righteous",
                "The Holy",
                "The Creator of heaven and earth",
            ],
            nothing_hidden_from_consciousness: true,
            divine_nature_equals_human_nature: true,
            substance_is_subject_manifest: true,
        }
    }

    /// Evaluates whether knowing a mere list of divine predicates makes God
    /// manifest (`VII.135`): returns `false`, since specific instances/predicates
    /// are not the manifest Subject itself.
    pub const fn predicates_alone_make_subject_manifest(&self) -> bool {
        false
    }
}

/// The speculative inversion **"Lowest is highest"** (*Das Tiefste ist das
/// Höchste*, `VII.136 [M495–M496]`): while appearing to "descend" from eternal
/// simplicity into sensuous immediacy, absolute essence actually attains its
/// **highest** conceptual consummation — because pure thought's absolute
/// abstraction and sense-consciousness's immediate being coincide in the pure
/// simplexity of the Self!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowestIsHighestInversion {
    pub apparent_descent_from_eternal_simplicity: bool,
    pub pure_thought_abstraction_is_immediate_being: bool,
    pub surface_manifestation_is_deepest_essence: bool,
    pub seen_heard_as_conceptual_consummation: bool,
}

impl LowestIsHighestInversion {
    /// Confirms the identity of outermost sensuous manifestation and deepest
    /// conceptual essence (`VII.136`).
    pub const fn consummate() -> Self {
        Self {
            apparent_descent_from_eternal_simplicity: true,
            pure_thought_abstraction_is_immediate_being: true,
            surface_manifestation_is_deepest_essence: true,
            seen_heard_as_conceptual_consummation: true,
        }
    }
}

/// **Speculative Knowing of God** (`VII.137–139 [M496–M497]`): God is
/// attainable solely in, and exists as, pure speculative knowing — uniting
/// Being and Essence across three pellucid moments and filling the waiting
/// world with joy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeculativeKnowingOfGod {
    /// `VII.137`: Unity of Being and Essence present in both mediative thought
    /// and intuitive religious consciousness.
    pub being_and_essence_united: bool,
    /// `VII.138`: God exists solely in, and as, pure speculative knowing.
    pub attainable_solely_in_speculative_knowing: bool,
    /// `VII.139`: Three pellucid moments of speculative knowing:
    /// (1) Thought / pure essence -> (2) Being and presence -> (3) Negative
    /// modality as Self (at once *this particular* self and a *universal* self).
    pub triadic_knowing: Syllogism<&'static str, &'static str, &'static str>,
    /// `VII.139`: World-historical joy fulfilling the hopes and expectations of
    /// the preceding world.
    pub world_enthralled_by_joy: bool,
}

impl SpeculativeKnowingOfGod {
    /// Constructs the manifest speculative knowledge of God (`VII.137–139`).
    pub const fn manifest_knowing() -> Self {
        Self {
            being_and_essence_united: true,
            attainable_solely_in_speculative_knowing: true,
            triadic_knowing: Syllogism::new(
                "Pure Thought / Eternal Essence",
                "Being and Immediate Presence",
                "Negative Modality as Self (at once This Particular Self and Universal Self)",
            ),
            world_enthralled_by_joy: true,
        }
    }
}

/// Immanent contradiction of **Immediate Incarnation** (`VII.140–141 [M497–M498]`):
/// as an immediately present, exclusive individual human being, Spirit still
/// confronts self-consciousness at large as a **sensuous other** — not yet as
/// **universal self-consciousness**. Therefore the sensuous `This` must undergo
/// its own dialectic and pass away into **"having been"** (*Gewesensein*) so
/// that Spirit may arise universally in the Community.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncarnationImmediacyContradiction {
    /// `VII.140–141`: Exclusive sensuous individuality cannot yet be every
    /// consciousness's own universal self; seeing and hearing must pass into
    /// *having seen and heard* so he arises in Spirit.
    ExclusiveSensuousIndividualMustPassIntoHavingBeen {
        remains_sensuous_other_for_believers: bool,
        sensuous_presence_passes_into_having_been: bool,
    },
}

impl fmt::Display for IncarnationImmediacyContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IncarnationImmediacyContradiction::ExclusiveSensuousIndividualMustPassIntoHavingBeen {
                remains_sensuous_other_for_believers,
                sensuous_presence_passes_into_having_been,
            } => write!(
                f,
                "Immediate Incarnation exists as an exclusive sensuous individual (other_for_believers=\
                 {remains_sensuous_other_for_believers}, passes_into_having_been=\
                 {sensuous_presence_passes_into_having_been}), not yet universal self-consciousness; \
                 sensuous seeing/hearing must sublate into 'having been' and arising in Spirit"
            ),
        }
    }
}

/// **Shape 2 of VII.C**: **Immediate Incarnation & the Concept of Manifest
/// Spirit** (`VII.132–139`, `[M494–M497]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmediateIncarnation {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub convergence: Moment<DoubleConvergence>,
    pub presentation_mode: DeityPresentationMode,
    pub manifestness: ManifestnessProof,
    pub lowest_is_highest: LowestIsHighestInversion,
    pub speculative_knowing: SpeculativeKnowingOfGod,
}

impl ImmediateIncarnation {
    /// Enters immediate manifest revelation from [`IncarnationEmergence`] (`VII.132`).
    pub fn emerge_from(input: IncarnationEmergence) -> Self {
        Self {
            reconciled_spirit: input.reconciled_spirit,
            convergence: Moment::preserve("DoubleConvergence", input.convergence),
            presentation_mode: DeityPresentationMode::ManifestDirectlyIntuitedActualHuman,
            manifestness: ManifestnessProof::established(),
            lowest_is_highest: LowestIsHighestInversion::consummate(),
            speculative_knowing: SpeculativeKnowingOfGod::manifest_knowing(),
        }
    }
}

impl ShapeOfConsciousness for ImmediateIncarnation {
    const NAME: &'static str = "Immediate Incarnation & Concept of Manifest Spirit";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 132, 139, 494, 497);

    type Certainty = ManifestnessProof;
    type Truth = SpeculativeKnowingOfGod;
    type Contradiction = IncarnationImmediacyContradiction;
    type Next = PureThoughtTrinity;

    fn certainty(&self) -> &Self::Certainty {
        &self.manifestness
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            IncarnationImmediacyContradiction::ExclusiveSensuousIndividualMustPassIntoHavingBeen {
                remains_sensuous_other_for_believers: true,
                sensuous_presence_passes_into_having_been: true,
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
            "Absolute essence is directly intuited as an actual human self ('Lowest is highest'); nothing is hidden — divine nature is human nature, known in speculative knowing",
            contradiction,
            "Sensuous immediacy of the singular individual passes over into 'having been' (Gewesensein), raising consciousness into the emerging spiritual Community and unfolding Spirit's three representational elements",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for ImmediateIncarnation {
    type Negated = PureThoughtTrinity;

    fn determinate_negate(self) -> Self::Negated {
        PureThoughtTrinity::emerge_from(self)
    }
}

impl Sublate<PureThoughtTrinity> for ImmediateIncarnation {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PureThoughtTrinity {
        self.experience(trace)
    }
}

// ---------------------------------------------------------------------------
// VII.C (2b) Sensuous Passing, Three Elements & Immanent Trinity (VII.140–155)
// ---------------------------------------------------------------------------

/// The transition from immediate sensuous presence to **"having been"**
/// (*Gewesensein*) and imperfect universalization in **Representation**
/// (`VII.140–144 [M497–M499]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensuousPassingToRepresentation {
    /// `VII.140`: Analogy to Chapter I -> II: a sublated sensuous `This`
    /// initially becomes a Thing of Perception (Representation) before becoming
    /// a Universal of Understanding (Concept).
    pub analogous_to_perception_thing: bool,
    /// `VII.141`: Consciousness ceases to see and hear him — it *did* see and
    /// hear him — and only thereby does he arise in Spirit.
    pub passed_from_seeing_to_having_seen: bool,
    pub arisen_in_spirit: bool,
    /// `VII.142`: Spirit endures as communal self-consciousness (*Gemeinde*).
    pub emerging_community_consciousness: bool,
    /// `VII.143–144`: Imperfect mediation via `"long ago"` (time) and
    /// `"far away"` (space): synthetically combines sensuous immediacy and
    /// thought, leaving present reality split from a beyond.
    pub mediated_via_long_ago_and_far_away: bool,
    pub content_genuine_but_form_nonconceptual: bool,
}

impl SensuousPassingToRepresentation {
    /// Executes the sensuous passing into representation (`VII.140–144`).
    pub const fn pass_into_having_been() -> Self {
        Self {
            analogous_to_perception_thing: true,
            passed_from_seeing_to_having_seen: true,
            arisen_in_spirit: true,
            emerging_community_consciousness: true,
            mediated_via_long_ago_and_far_away: true,
            content_genuine_but_form_nonconceptual: true,
        }
    }
}

/// Critique of **historicist / genealogical reductionism** (`VII.145 [M499]`):
/// unraveling the Community's rich living Spirit back to "images of an inchoate
/// community" or "what some actual individual said way back then" confuses
/// immediate historical origin with conceptual simplicity, leaving only dead
/// external details and a spiritless recollection of a bygone onetime event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoricistGenealogyCritique {
    pub reduces_community_to_initial_threads: bool,
    pub confuses_immediate_origin_with_concept: bool,
}

impl HistoricistGenealogyCritique {
    /// The reductive historicism Hegel explicitly rejects (`VII.145`).
    pub const fn reductive_origin_quest() -> Self {
        Self {
            reduces_community_to_initial_threads: true,
            confuses_immediate_origin_with_concept: true,
        }
    }

    /// Returns `false`: stripping away the present community's life never
    /// elicits the Concept, only spiritless bygone details (`VII.145`).
    pub const fn elicits_living_concept(&self) -> bool {
        !self.reduces_community_to_initial_threads && !self.confuses_immediate_origin_with_concept
    }
}

/// Comparison of the Community's experiential content against two earlier
/// shapes (`VII.147 [M500]`): Unhappy Consciousness (Ch. IV) and Believing
/// Consciousness / Faith (Ch. VI.B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReligiousContentStandpoint {
    /// `VII.147`: Yearns for a content brought forth from itself, yet finds
    /// neither satisfaction nor repose because it is not yet Spirit's own
    /// substance.
    UnhappyConsciousnessYearning,
    /// `VII.147`: Treats its content as an objectivistic world devoid of self,
    /// fleeing actuality and losing touch under vanity or Pure Insight.
    BelievingConsciousnessFlightFromActuality,
    /// `VII.147`: Has its *very own substance* as its experiential content, and
    /// this content is its certainty of its own Spirit!
    CommunitySubstantiveSelfCertainty,
}

impl ReligiousContentStandpoint {
    /// Only the Community has its own substance as self-certain experiential
    /// content (`VII.147`).
    pub const fn possesses_own_substance_as_certainty(self) -> bool {
        matches!(
            self,
            ReligiousContentStandpoint::CommunitySubstantiveSelfCertainty
        )
    }
}

/// The **Three Elements (*Elemente*) of Absolute Spirit** (`VII.146 [M499–M500]`):
/// structured as a syllogism whose middle term — **Representation** — also
/// spans all three elements as their common synthetic specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreeElementsOfSpirit {
    /// (1) Pure Thought / Pure Substance, (2) Representation (*Vorstellung*),
    /// (3) Self-Consciousness (Community returning from otherness to itself).
    pub elements: Syllogism<AnSich<&'static str>, FuerAnderes<&'static str>, FuerSich<&'static str>>,
    /// `VII.146`: Representation is both the middle element AND spans all three
    /// elements as their shared synthetic mode.
    pub representation_spans_all_three: bool,
}

impl ThreeElementsOfSpirit {
    /// Constructs Spirit's triadic architecture across its three elements (`VII.146`).
    pub const fn establish() -> Self {
        Self {
            elements: Syllogism::new(
                AnSich::new("Element 1: Pure Thought / Pure Substance (Eternal Essence)"),
                FuerAnderes::new("Element 2: Representation / Transmutative Consciousness (Creation, Fall, Incarnation)"),
                FuerSich::new("Element 3: Universal Self-Consciousness (Return to Self in the Community)"),
            ),
            representation_spans_all_three: true,
        }
    }
}

/// The **Spoken Word** (*das Wort*, `VII.149 [M501]`): the eternal essence's
/// self-knowledge separating from it exists as the Word which, in being spoken,
/// empties the speaker (*entäußert*) the instant it is heard and exists solely
/// in making itself heard — distinctions dissolving as soon as posited, and
/// posited as soon as dissolved!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenWord {
    pub empties_speaker_when_spoken: bool,
    pub exists_solely_in_being_heard: bool,
    pub distinctions_dissolve_as_soon_as_posited: bool,
}

impl SpokenWord {
    /// The living dynamic of the Logos / *Wort* inside pure thought (`VII.149`).
    pub const fn uttered_and_heard() -> Self {
        Self {
            empties_speaker_when_spoken: true,
            exists_solely_in_being_heard: true,
            distinctions_dissolve_as_soon_as_posited: true,
        }
    }
}

/// The **Immanent Trinity** in the First Element of Pure Thought (`VII.148–150`,
/// `[M500–M501]`): three restlessly conceptual moments united in a
/// [`Syllogism`] rather than static isolated substances:
///
/// 1. **Essence** (*das Wesen*)
/// 2. **Presence-to-self entailing otherness** (*Fürsichsein* as internal other)
/// 3. **Presence-to-self in otherness** (knowing itself in its own other)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmanentTrinitySyllogism {
    pub moments: Syllogism<AnSich<&'static str>, FuerAnderes<&'static str>, FuerSich<&'static str>>,
    pub spoken_word: SpokenWord,
    /// `VII.148`: Simple essence is abstract -> inherently negative of itself ->
    /// generates pure intrinsic otherness and immediately turns back into itself.
    pub abstract_simplicity_negates_itself: bool,
    /// `VII.150`: Without this dynamic, essence is abstract vacuity and
    /// "Spirit" is an empty word.
    pub restless_conceptual_cycling: bool,
}

impl ImmanentTrinitySyllogism {
    /// Constructs the eternal self-inhering syllogism of Spirit in pure thought
    /// (`VII.148–150`).
    pub const fn eternality_cycling() -> Self {
        Self {
            moments: Syllogism::new(
                AnSich::new("Essence (Simple Eternal Being — represented as Father)"),
                FuerAnderes::new("Being-for-self entailing intrinsic otherness (The Word — represented as Son)"),
                FuerSich::new("Knowing of self in otherness (Returned Unity — represented as Spirit)"),
            ),
            spoken_word: SpokenWord::uttered_and_heard(),
            abstract_simplicity_negates_itself: true,
            restless_conceptual_cycling: true,
        }
    }

    /// Closes the immanent syllogism into its dynamic unity (`VII.149–150`).
    pub fn describe_cycling(&self) -> String {
        self.moments
            .clone()
            .mediate(|u, p, s| format!("{} -> {} -> {}", u.implicit(), p.mediated(), s.explicit()))
    }
}

/// Critique of **natural-kinship metaphors** (*Father / Son / begetting*) AND
/// of **instinctual Enlightenment rationalism** (`VII.151–152 [M501–M502]`):
///
/// - Representational picture-thinking imports biological kinship ("Father and
///   Son") into pure consciousness, letting the moments fall apart as isolated
///   substances externally revealed by an alien power (`VII.151`).
/// - Yet instinctual rationalism, trying to discard these natural metaphors,
///   misunderstands its own urge toward the Concept: it throws away *both* form
///   and content, downgrading faith to dead historical heirlooms (`VII.152`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrinityMisunderstanding {
    /// `VII.151`: Imports biological Father/Son/begetting metaphors, freezing
    /// transitional moments into isolated imperturbable substances.
    NaturalKinshipPictureThinking,
    /// `VII.152`: Instinctual urge to conceptualize that misunderstands itself,
    /// discarding BOTH representational form AND true spiritual content into
    /// dead historical tradition.
    InstinctualEnlightenmentDismissal,
    /// `VII.150–152`: Conceptual comprehension that sublates natural-kinship
    /// form while preserving the restless conceptual content of Spirit.
    ConceptualComprehension,
}

impl TrinityMisunderstanding {
    /// Only conceptual comprehension preserves the living spiritual content
    /// without freezing it in biological metaphors (`VII.150–152`).
    pub const fn preserves_living_spiritual_content(self) -> bool {
        matches!(self, TrinityMisunderstanding::ConceptualComprehension)
    }

    /// Returns `true` if biological metaphors ("Father", "Son", "begetting")
    /// cause the moments to fall apart externally (`VII.151`).
    pub const fn imports_biological_kinship_metaphors(self) -> bool {
        matches!(self, TrinityMisunderstanding::NaturalKinshipPictureThinking)
    }
}

/// Deficiency of the First Element (`VII.153–155 [M502–M503]`): inside pure
/// thought alone, the relation of Father and Son is a simplex **"loving
/// recognition"** (*Play of Love*) in which the two are NOT genuinely
/// antithetic — real otherness has not yet been established!
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PureThoughtAbstractionContradiction {
    /// `VII.153–155`: Pure thought's simple oneness is itself abstract and
    /// therefore negative of its own simplicity; non-antithetic "loving
    /// recognition" cannot establish real otherness, driving Spirit out of
    /// pure thought into the element of **Representation Proper** (Creation & Fall).
    PlayOfLoveLacksRealOtherness {
        natural_kinship_separates_moments: bool,
        pure_thought_otherness_is_non_antithetic: bool,
    },
}

impl fmt::Display for PureThoughtAbstractionContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PureThoughtAbstractionContradiction::PlayOfLoveLacksRealOtherness {
                natural_kinship_separates_moments,
                pure_thought_otherness_is_non_antithetic,
            } => write!(
                f,
                "Pure thought's immanent Trinity remains an abstract 'play of love' lacking real \
                 antithetic otherness (natural_kinship_split={natural_kinship_separates_moments}, \
                 non_antithetic={pure_thought_otherness_is_non_antithetic}); Spirit must externalize \
                 into Representation Proper — Creation of a World and Finite Self-Consciousness"
            ),
        }
    }
}

/// Output token handed from **VII.C (2) Incarnation & Pure Thought**
/// (`VII.132–155`) to **VII.C (3) Creation, Fall & Good/Evil** (`VII.156–174`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureThoughtExternalization {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub preserved_incarnation: Moment<AnUndFuerSich<String>>,
    pub three_elements: ThreeElementsOfSpirit,
    pub preserved_trinity: Moment<ImmanentTrinitySyllogism>,
    /// `VII.155`: Pure thought externalized (`AnSich` -> `FuerAnderes`) into
    /// Representation Proper where moments stand as independent contrasting subjects.
    pub externalized_into_representation: FuerAnderes<String>,
}

/// **Shape 3 of VII.C**: **Sensuous Passing, the Three Elements of Spirit, and
/// the First Element (Pure Thought / Immanent Trinity)** (`VII.140–155`,
/// `[M497–M503]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureThoughtTrinity {
    pub reconciled_spirit: Moment<ReconciledSpirit>,
    pub sensuous_passing: SensuousPassingToRepresentation,
    pub historicist_critique: HistoricistGenealogyCritique,
    pub three_elements: ThreeElementsOfSpirit,
    pub standpoint_comparison: [ReligiousContentStandpoint; 3],
    pub immanent_trinity: ImmanentTrinitySyllogism,
    pub representation_critique: TrinityMisunderstanding,
    pub enlightenment_critique: TrinityMisunderstanding,
}

impl PureThoughtTrinity {
    /// Arises via determinate negation of [`ImmediateIncarnation`] (`VII.140–148`).
    pub fn emerge_from(incarnation: ImmediateIncarnation) -> Self {
        Self {
            reconciled_spirit: incarnation.reconciled_spirit,
            sensuous_passing: SensuousPassingToRepresentation::pass_into_having_been(),
            historicist_critique: HistoricistGenealogyCritique::reductive_origin_quest(),
            three_elements: ThreeElementsOfSpirit::establish(),
            standpoint_comparison: [
                ReligiousContentStandpoint::UnhappyConsciousnessYearning,
                ReligiousContentStandpoint::BelievingConsciousnessFlightFromActuality,
                ReligiousContentStandpoint::CommunitySubstantiveSelfCertainty,
            ],
            immanent_trinity: ImmanentTrinitySyllogism::eternality_cycling(),
            representation_critique: TrinityMisunderstanding::NaturalKinshipPictureThinking,
            enlightenment_critique: TrinityMisunderstanding::InstinctualEnlightenmentDismissal,
        }
    }
}

impl ShapeOfConsciousness for PureThoughtTrinity {
    const NAME: &'static str = "Sensuous Passing, Three Elements & Immanent Trinity in Pure Thought";
    const CITATION: Citation = Citation::new(BookPart::Ch7Religion, 140, 155, 497, 503);

    type Certainty = ImmanentTrinitySyllogism;
    type Truth = ThreeElementsOfSpirit;
    type Contradiction = PureThoughtAbstractionContradiction;
    type Next = PureThoughtExternalization;

    fn certainty(&self) -> &Self::Certainty {
        &self.immanent_trinity
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(
            PureThoughtAbstractionContradiction::PlayOfLoveLacksRealOtherness {
                natural_kinship_separates_moments: self
                    .representation_critique
                    .imports_biological_kinship_metaphors(),
                pure_thought_otherness_is_non_antithetic: true,
            },
        )
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::new(),
        };

        // Record (a) Sensuous Passing ("Having Been"), Historicism Critique & Three Elements (VII.140–147)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 140, 147, 497, 500),
            TransitionKind::Reversal,
            "Sensuous Passing ('Having Been') & Three Elements of Spirit",
            "Sensuous individual passes from seeing/hearing into 'having been', rising in Spirit as emerging Community",
            "Mediation via 'long ago' and 'far away' remains representational (splitting present reality and beyond), while genealogical historicism confuses immediate origin with the living Concept",
            "Spirit unfolds across three syllogistic elements — Pure Thought, Representation (spanning all three), and Community Self-Consciousness — having its own substance as experiential certainty",
        );

        // Record (b) First Element: Immanent Trinity, Spoken Word & Critique of Natural Kinship (VII.148–155)
        trace.record(
            Citation::new(BookPart::Ch7Religion, 148, 155, 500, 503),
            TransitionKind::Externalization,
            "First Element: Pure Thought (Immanent Trinity & Critique of Natural-Kinship Metaphors)",
            format!(
                "Eternal Essence cycles conceptually as {} via the Spoken Word (das Wort)",
                self.immanent_trinity.describe_cycling()
            ),
            contradiction,
            "Abstract simplicity of pure thought negates itself and externalizes (Entäußerung) into the Second Element — Representation Proper (Creation of the World and Finite Self-Consciousness)",
        );

        self.determinate_negate()
    }
}

impl DeterminateNegation for PureThoughtTrinity {
    type Negated = PureThoughtExternalization;

    fn determinate_negate(self) -> Self::Negated {
        let pure_thought = AnSich::new("Eternal Essence in Pure Thought (non-antithetic play of love)");
        let externalized = pure_thought.externalize(|pt| {
            format!(
                "{pt} negates its own abstract simplicity -> Representation Proper (independent contrasting subjects)"
            )
        });

        PureThoughtExternalization {
            reconciled_spirit: self.reconciled_spirit,
            preserved_incarnation: Moment::preserve(
                "ManifestIncarnation",
                AnUndFuerSich::new(
                    "Divine nature equals human nature; lowest sensuous immediacy is highest conceptual consummation"
                        .to_string(),
                ),
            ),
            three_elements: self.three_elements,
            preserved_trinity: Moment::preserve("ImmanentTrinity", self.immanent_trinity),
            externalized_into_representation: externalized,
        }
    }
}

impl Sublate<PureThoughtExternalization> for PureThoughtTrinity {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PureThoughtExternalization {
        self.experience(trace)
    }
}

/// Runs **VII.C (2) Incarnation, Sensuous Passing & Pure Thought Trinity**
/// (`VII.132–155`, `[M494–M503]`).
pub fn run(
    input: IncarnationEmergence,
    trace: &mut PhenomenologicalTrace,
) -> PureThoughtExternalization {
    let incarnation = ImmediateIncarnation::emerge_from(input);
    let trinity = incarnation.sublate(trace);
    trinity.sublate(trace)
}

/// Paragraph coverage for **VII.C (2)** (`VII.132–155`, `[M494–M503]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VII.C Manifest Religion: Immediate Incarnation, Manifestness of Self, 'Lowest Is Highest' & Speculative Knowing",
            rust_module: "manifest::incarnation_and_elements",
            citation: Citation::new(BookPart::Ch7Religion, 132, 139, 494, 497),
            core_concepts: &[
                "Directly Intuited Actual Individual Human Deity",
                "Why This Religion Is Manifest (Self vs Hidden Universal Predicates)",
                "Identity of Divine Nature and Human Nature",
                "Speculative Inversion: Lowest Is Highest",
                "Unity of Being and Essence in Pure Speculative Knowing",
            ],
        },
        SectionCoverage {
            heading: "VII.C Manifest Religion: Sensuous Passing ('Having Been'), Critique of Historicism & Three Elements of Spirit",
            rust_module: "manifest::incarnation_and_elements",
            citation: Citation::new(BookPart::Ch7Religion, 140, 147, 497, 500),
            core_concepts: &[
                "Sensuous Individual Passing into 'Having Been' (Gewesensein) & Arising in Spirit",
                "Imperfect Mediation of 'Long Ago' and 'Far Away' in Representation",
                "Critique of Historicist Genealogy (Origin vs Living Community Concept)",
                "Three Elements of Spirit (Pure Thought, Representation, Community Self-Consciousness)",
                "Community Substance Certainty vs Unhappy Consciousness & Believing Consciousness",
            ],
        },
        SectionCoverage {
            heading: "VII.C Manifest Religion: First Element — Pure Thought (Immanent Trinity, Spoken Word & Critique of Natural Kinship)",
            rust_module: "manifest::incarnation_and_elements",
            citation: Citation::new(BookPart::Ch7Religion, 148, 155, 500, 503),
            core_concepts: &[
                "Immanent Trinity Syllogism (Essence — Being-for-Self as Other — Knowing Self in Other)",
                "The Spoken Word (das Wort): Empties Speaker and Exists in Being Heard",
                "Critique of Natural-Kinship Metaphors (Father, Son, Begetting)",
                "Critique of Instinctual Enlightenment Rejection of Form and Content",
                "Deficiency of Pure Thought's Non-Antithetic 'Play of Love'",
            ],
        },
    ]
}

//! **VI.B.1.b. Faith and Pure Insight** (`VI.148–169`, `[M349–M355]`).
//!
//! Beyond the self-estranged actual world of Culture lies the nonactual world
//! of **Pure Consciousness** (*reines Bewußtsein*) — the element of pure
//! thinking (`VI.148`). Because this realm arises in **flight** from the
//! disrupted actual world, it harbors estrangement *within itself* (`VI.152`)
//! and splits into two complementary poles (`VI.153–157`):
//!
//! 1. **Faith** (*Glauben*): holds **substantive content** in the serene
//!    element of pure thought, yet lacks conceptual insight — its absolute
//!    divine being devolves from thought into **representation** (*Vorstellung*),
//!    a tranquil "supersensuous beyond" structured into an eternal triad
//!    (Eternal Substance -> Self-Offering Incarnation -> Reverted Spirit,
//!    `VI.155–163`). Faith is *not yet* true Religion in and for itself because
//!    it stands antagonistically in flight from the actual world (`VI.151`).
//! 2. **Pure Insight** (*reine Einsicht*): the **Concept's** (*Begriff*)
//!    restless, unrestricted negativity recognizing no alien beyond — its sole
//!    object is the **pure `I`**, initially devoid of positive content yet
//!    calling out universally to every conscious being:
//!    *"Be manifestly for yourselves what you are latently within yourselves—be
//!    reasonable"* (`VI.164–169`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerSich, LegalStatusOutcome, Moment,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Syllogism, TransitionKind,
};

use super::actuality_and_culture::CultureActualityOutcome;

/// Pure Insight's universal imperative to all self-conscious beings (`VI.169` `[M355]`).
pub const PURE_INSIGHT_CALL: &str =
    "Be manifestly for yourselves what you are latently within yourselves—be reasonable.";

// ---------------------------------------------------------------------------
// Distinguishing Faith from Earlier Shapes of Thought & Religion (VI.148–151)
// ---------------------------------------------------------------------------

/// Earlier shapes of thought or religion that Hegel explicitly contrasts with
/// Culture's **Faith** (`VI.149–151`, `[M349–M350]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EarlierThoughtOrReligionShape {
    /// **Stoicism** (`IV.B.a`, `VI.149`): cares only for thought's abstract form,
    /// importing all content extraneously from actuality.
    Stoicism,
    /// **Virtue** (`V.B.c`, `VI.149`): posits an inherent essence of the real
    /// that is merely unrealized, opposing the way of the world.
    VirtuousConsciousness,
    /// **Law-giving & Law-testing Reason** (`V.C.b–c`, `VI.149`): abstractly
    /// right/all-inclusive maxims lacking the definiteness of actual reality.
    LawGivingAndLawTestingReason,
    /// **Unhappy Consciousness** (`IV.B.c`, `VI.151`): pure yearning movement
    /// devoid of spiritual substance.
    UnhappyConsciousness,
    /// **Ethical Nether World** (`VI.A.a`, `VI.151`): mindfulness of departed kin
    /// abiding *directly in the present* within the family, not in flight to a beyond.
    EthicalNetherWorld,
}

/// Diagnosis explaining how Culture's **Faith** differs from an earlier shape
/// (`VI.149–151`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaithContrastDiagnosis {
    pub compared_with: EarlierThoughtOrReligionShape,
    pub faith_has_enriched_substance: bool,
    pub faith_is_flight_from_actual_world: bool,
    pub faith_is_true_religion_in_and_for_itself: bool,
    pub distinction: &'static str,
}

impl FaithContrastDiagnosis {
    /// Compares Culture's Faith against one of the five historical/phenomenological
    /// precedents discussed in `VI.149–151`.
    pub const fn contrast(shape: EarlierThoughtOrReligionShape) -> Self {
        let distinction = match shape {
            EarlierThoughtOrReligionShape::Stoicism => {
                "Unlike Stoicism, Faith does not prize abstract logical form with extraneous content; its pure thought has been enriched by the whole judgmental content of Culture"
            }
            EarlierThoughtOrReligionShape::VirtuousConsciousness => {
                "Unlike Virtue's unrealized moral ideal, Faith posits its substance as an already subsisting eternal reality beyond the actual world"
            }
            EarlierThoughtOrReligionShape::LawGivingAndLawTestingReason => {
                "Unlike Law-giving and Law-testing Reason's formal tautologies, Faith's content carries the full definiteness of an actual spiritual world raised into pure thought"
            }
            EarlierThoughtOrReligionShape::UnhappyConsciousness => {
                "Unlike the Unhappy Consciousness's substanceless yearning, Faith emerges from ethical substance and possesses concrete spiritual content — yet remains antagonistic to actuality"
            }
            EarlierThoughtOrReligionShape::EthicalNetherWorld => {
                "Unlike the Ethical Nether World abiding directly in the present family bloodline, Faith flees the present world into a supersensuous beyond — hence is faith, not yet true Religion"
            }
        };

        Self {
            compared_with: shape,
            faith_has_enriched_substance: true,
            faith_is_flight_from_actual_world: true,
            faith_is_true_religion_in_and_for_itself: false,
            distinction,
        }
    }
}

// ---------------------------------------------------------------------------
// Bifurcation of Pure Consciousness: Faith vs. Pure Insight (VI.152–157)
// ---------------------------------------------------------------------------

/// The structural asymmetry between **Faith** and **Pure Insight** inside the
/// common element of Pure Consciousness (`VI.154–157`, `[M351–M352]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PureConsciousnessAsymmetry {
    pub faith_has_substantive_content: bool,
    pub faith_has_conceptual_insight: bool,
    pub pure_insight_has_initial_content: bool,
    pub pure_insight_has_pure_self_as_object: bool,
}

impl PureConsciousnessAsymmetry {
    /// Returns the exact complementarity established in `VI.155–157`:
    /// Faith has content without concept (devolving into representation /
    /// supersensuous world); Pure Insight has concept/pure `I` without initial
    /// content (object is true only in the form of self).
    pub const fn initial() -> Self {
        Self {
            faith_has_substantive_content: true,
            faith_has_conceptual_insight: false,
            pure_insight_has_initial_content: false,
            pure_insight_has_pure_self_as_object: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Faith: Three Aspects & Representational Triad (VI.158–163)
// ---------------------------------------------------------------------------

/// The three perspectives from which both Faith and Pure Insight are analyzed
/// (`VI.158`, `[M352]`): in and for itself, toward the actual world of culture,
/// and toward each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PureConsciousnessAspect {
    /// What the shape is in and for itself outside external relation.
    InAndForItself,
    /// How the shape stands toward the actual world of Culture.
    TowardActualWorld,
    /// How the shape relates to its counterpart within Pure Consciousness.
    TowardCounterpart,
}

/// The three immutable eternal moments of Faith's divine being in
/// representation (*Vorstellung*, `VI.160–161`, `[M352–M353]`):
/// mirroring State Power, Wealth, and Spirit in the serene beyond.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaithRepresentationalTriad {
    /// **Universal**: simple eternal Divine Substance (Father — corresponding to
    /// State Power / the Good elevated into pure thought).
    pub eternal_substance: AnSich<&'static str>,
    /// **Particular / Incarnation**: absolute being "offering itself up" as a
    /// being-for-other, becoming a transitory self (Son — corresponding to
    /// self-sacrificing Wealth).
    pub self_offering_mediator: &'static str,
    /// **Singular / Reverted Spirit**: return of humbled substance and estranged
    /// self into initial simplicity as Spirit (Holy Spirit).
    pub reverted_spirit: &'static str,
}

impl FaithRepresentationalTriad {
    /// Constructs Faith's representational syllogism (`VI.160–161`).
    pub fn build_syllogism() -> Syllogism<AnSich<&'static str>, &'static str, &'static str> {
        let triad = Self {
            eternal_substance: AnSich::new(
                "Absolute Divine Being as simple eternal substance",
            ),
            self_offering_mediator:
                "Externalized absolute being offering itself up as a transitory incarnate self",
            reverted_spirit:
                "Reversion of estranged self and humbled substance into eternal Spirit",
        };
        Syllogism::new(
            triad.eternal_substance,
            triad.self_offering_mediator,
            triad.reverted_spirit,
        )
    }
}

/// Contradiction of **Faith** (`VI.156–163`, `[M351–M354]`):
/// although Faith's content is pure thinking, it treats its absolute essence
/// in the pictorial form of *representation* (*Vorstellung*) — a static beyond
/// remote in space and time — so its dutiful service and praise keep seeking
/// unity without attaining it in the present, leaving Faith vulnerable to its
/// own twin, Pure Insight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaithContradiction {
    pub thought_devolved_into_representation: bool,
    pub unity_unattained_in_present: bool,
    pub remote_in_space_and_time: bool,
    pub summary: &'static str,
}

impl fmt::Display for FaithContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **Faith** (*Glauben*, `VI.148–163`, `[M349–M354]`):
/// tranquil pure consciousness fleeing the vain actual world into a
/// representational supersensuous beyond, opposing culture's witty banter with
/// dutiful service and praise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaithConsciousness {
    pub triad: Syllogism<AnSich<&'static str>, &'static str, &'static str>,
    pub counts_wit_among_vanities: bool,
    pub service_and_praise_attain_present_unity: bool,
    pub remote_in_space_and_time: bool,
    pub certainty_claim: String,
}

impl FaithConsciousness {
    /// Forms Faith out of the conflicted world of Culture (`VI.148–163`).
    pub fn emerge() -> Self {
        Self {
            triad: FaithRepresentationalTriad::build_syllogism(),
            counts_wit_among_vanities: true,
            service_and_praise_attain_present_unity: false,
            remote_in_space_and_time: true,
            certainty_claim: "Serene pure thinking contemplates the eternal divine essence beyond the vain actual world through service and praise".to_string(),
        }
    }

    /// Evaluates Faith's stance along any of the three aspects of `VI.158–164`.
    pub const fn aspect_summary(&self, aspect: PureConsciousnessAspect) -> &'static str {
        match aspect {
            PureConsciousnessAspect::InAndForItself => {
                "Eternal triad of immutable spirits (Substance, Self-Offering Mediator, Reverted Spirit) held statically in representation"
            }
            PureConsciousnessAspect::TowardActualWorld => {
                "Rejects witty banter as vanity; dutiful service and praise continually elicit unity without attaining it in the present (remote in space and time)"
            }
            PureConsciousnessAspect::TowardCounterpart => {
                "Confronts Pure Insight within the same element of pure consciousness, viewing Pure Insight's restlessness as its sheer negation"
            }
        }
    }
}

impl ShapeOfConsciousness for FaithConsciousness {
    const NAME: &'static str = "Faith (Glauben — Representational Pure Consciousness)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 148, 163, 349, 354);

    type Certainty = String;
    type Truth = PureConsciousnessAsymmetry;
    type Contradiction = FaithContradiction;
    type Next = PureInsightConsciousness;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.service_and_praise_attain_present_unity && self.remote_in_space_and_time {
            Comparison::Contradiction(FaithContradiction {
                thought_devolved_into_representation: true,
                unity_unattained_in_present: true,
                remote_in_space_and_time: true,
                summary: "Faith's pure thinking devolves into static representation of a beyond remote in space and time; its service never reaches actual present unity and remains exposed to Pure Insight",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::Externalization,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "Faith's non-conceptual representation summons its twin pole within pure consciousness: Pure Insight (the Concept's restless negativity)",
        );

        PureInsightConsciousness::confront_faith(self)
    }
}

// ---------------------------------------------------------------------------
// Pure Insight: Concept's Restless Negativity & Call to Be Reasonable (VI.164–169)
// ---------------------------------------------------------------------------

/// Special natural distinctions in the actual world that Pure Insight
/// nullifies (`VI.167–168`, `[M355]`): echoing Ch. V's Spiritual Animal Kingdom
/// ("a feral realm of would-be intelligent beings").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CulturalIdiosyncrasy {
    Genius,
    SpecialTalent,
    IngenuousType,
    QuantitativeEnergyDifference,
}

/// Contradiction of **Pure Insight** at its initial emergence (`VI.165–169`, `[M354–M355]`):
/// Pure Insight *knows* (not merely is certain) that everything real is
/// conceptual and belongs to the pure `I`, yet initially it is a pure
/// negativity *devoid of positive content* whose universal intention remains
/// an unrealized aim until it engages Culture and Faith as Enlightenment!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureInsightContradiction {
    pub initially_devoid_of_content: bool,
    pub universal_intention_not_yet_actualized: bool,
    pub requires_negative_engagement_with_faith: bool,
    pub summary: &'static str,
}

impl fmt::Display for PureInsightContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// Handoff token produced by **VI.B.1.b Faith and Pure Insight** (`VI.148–169`)
/// and consumed by **VI.B.2 Enlightenment** (`VI.170–240`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureConsciousnessPolarity {
    pub legal_status: Moment<LegalStatusOutcome>,
    pub culture_actuality: Moment<CultureActualityOutcome>,
    pub faith: FaithConsciousness,
    pub pure_insight: Moment<PureInsightConsciousness>,
    pub asymmetry: PureConsciousnessAsymmetry,
    pub rational_summons: &'static str,
    pub pure_i_self_certainty: FuerSich<String>,
}

/// **Pure Insight** (*reine Einsicht*, `VI.164–169`, `[M354–M355]`):
/// self-conscious conceptual negativity dissolving every alien objectivity and
/// natural talent into the universal identity `I = I`, issuing the universal
/// summons *"Be manifestly for yourselves what you are latently within
/// yourselves—be reasonable."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureInsightConsciousness {
    pub opposed_faith: FaithConsciousness,
    pub knows_it_is_all_truth: bool,
    pub initially_contentless: bool,
    pub universal_intention_realized: bool,
    pub summons: &'static str,
    pub certainty_claim: String,
}

impl PureInsightConsciousness {
    /// Emerges as the restless conceptual counterpart confronting [`FaithConsciousness`]
    /// inside Pure Consciousness (`VI.164–169`).
    pub fn confront_faith(opposed_faith: FaithConsciousness) -> Self {
        Self {
            opposed_faith,
            knows_it_is_all_truth: true,
            initially_contentless: true,
            universal_intention_realized: false,
            summons: PURE_INSIGHT_CALL,
            certainty_claim: "Nothing objective is true except in the form of self; all beings must become for themselves what they are in themselves — reasonable".to_string(),
        }
    }

    /// Nullifies all natural idiosyncrasies (genius, talent, ingenuous types,
    /// quantitative energy differences) into pure qualitative self-identity
    /// `I = I` (`VI.167–168`).
    pub const fn nullify_idiosyncrasy(idiosyncrasy: CulturalIdiosyncrasy) -> &'static str {
        match idiosyncrasy {
            CulturalIdiosyncrasy::Genius | CulturalIdiosyncrasy::SpecialTalent => {
                "Dissolved from the feral realm of would-be intelligent beings into universal cultivated rationality"
            }
            CulturalIdiosyncrasy::IngenuousType => {
                "No room for ingenuous particularity; individuality is valued solely as universally cultivated"
            }
            CulturalIdiosyncrasy::QuantitativeEnergyDifference => {
                "Negligible quantitative disparity sublated into qualitative self-identity: what the I deems other is only the I itself"
            }
        }
    }

    /// Evaluates Pure Insight's stance along any of the three aspects of `VI.158`, `VI.164`.
    pub const fn aspect_summary(&self, aspect: PureConsciousnessAspect) -> &'static str {
        match aspect {
            PureConsciousnessAspect::InAndForItself => {
                "Self-conscious Spirit knowing pure self as all truth and issuing the universal summons to be reasonable"
            }
            PureConsciousnessAspect::TowardActualWorld => {
                "Nullifies genius, talent, and ingenuous types; prepares a formal synopsis of Culture's witty discourse"
            }
            PureConsciousnessAspect::TowardCounterpart => {
                "Turns against Faith as its negative complement — becoming Enlightenment"
            }
        }
    }

    /// Transitions into [`PureConsciousnessPolarity`] while preserving the
    /// lineage from [`CultureActualityOutcome`].
    pub fn enter_enlightenment(
        self,
        culture_outcome: CultureActualityOutcome,
        trace: &mut PhenomenologicalTrace,
    ) -> PureConsciousnessPolarity {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            format!(
                "Pure Insight issues '{}' and turns against Faith's positive content, transforming into Enlightenment",
                self.summons
            ),
        );

        let legal_status = culture_outcome.legal_status.clone();
        let faith = self.opposed_faith.clone();
        PureConsciousnessPolarity {
            legal_status,
            culture_actuality: Moment::preserve("CultureActualityOutcome", culture_outcome),
            faith,
            pure_insight: Moment::preserve("PureInsightConsciousness", self),
            asymmetry: PureConsciousnessAsymmetry::initial(),
            rational_summons: PURE_INSIGHT_CALL,
            pure_i_self_certainty: FuerSich::new(
                "Pure Insight knowing pure I as universal rationality, turning against Faith as Enlightenment".to_string(),
            ),
        }
    }
}

impl ShapeOfConsciousness for PureInsightConsciousness {
    const NAME: &'static str = "Pure Insight (Reine Einsicht — Concept's Restless Negativity)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 164, 169, 354, 355);

    type Certainty = String;
    type Truth = FuerSich<String>;
    type Contradiction = PureInsightContradiction;
    type Next = FuerSich<String>;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.initially_contentless || !self.universal_intention_realized {
            Comparison::Contradiction(PureInsightContradiction {
                initially_devoid_of_content: self.initially_contentless,
                universal_intention_not_yet_actualized: !self.universal_intention_realized,
                requires_negative_engagement_with_faith: true,
                summary: "Pure Insight initially lacks positive content and remains an unrealized aim until it actively disseminates itself against Culture and Faith as Enlightenment",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "Pure Insight turns outward as Enlightenment to actualize its universal conceptual intention",
        );

        FuerSich::new(self.summons.to_string())
    }
}

/// Executes **VI.B.1.b Faith and Pure Insight** (`VI.148–169`, `[M349–M355]`),
/// moving from [`CultureActualityOutcome`] into [`PureConsciousnessPolarity`].
pub fn run(
    input: CultureActualityOutcome,
    trace: &mut PhenomenologicalTrace,
) -> PureConsciousnessPolarity {
    let faith = FaithConsciousness::emerge();
    let pure_insight = faith.experience(trace);
    pure_insight.enter_enlightenment(input, trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.148–169` (`[M349–M355]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.B.1.b. Faith and Pure Insight in the Element of Pure Consciousness",
            rust_module: "culture::faith_and_pure_insight",
            citation: Citation::new(BookPart::Ch6Spirit, 148, 157, 349, 352),
            core_concepts: &[
                "Pure consciousness as flight from culture",
                "Faith distinguished from Stoicism, Virtue, Law-testing, Unhappy Consciousness, and Ethical Nether World",
                "Bifurcation into Faith (content without insight) and Pure Insight (concept without content)",
                "Representation (Vorstellung) vs. pure self-form",
            ],
        },
        SectionCoverage {
            heading: "Three Aspects of Faith: Representational Trinity, Flight from Culture, and Pure Insight",
            rust_module: "culture::faith_and_pure_insight",
            citation: Citation::new(BookPart::Ch6Spirit, 158, 163, 352, 354),
            core_concepts: &[
                "Faith's representational triad (Substance, Self-Offering Mediator, Reverted Spirit)",
                "Rejection of witty banter as vanity",
                "Service and praise failing to attain present unity",
                "Remoteness in space and time",
            ],
        },
        SectionCoverage {
            heading: "Pure Insight: Concept's Restless Negativity and the Call to Be Reasonable",
            rust_module: "culture::faith_and_pure_insight",
            citation: Citation::new(BookPart::Ch6Spirit, 164, 169, 354, 355),
            core_concepts: &[
                "Pure Insight knowing itself as all truth",
                "Nullification of genius, talent, and ingenuous particularity",
                "Qualitative self-identity I = I",
                "Summons: Be for yourselves what you are in yourselves — be reasonable",
            ],
        },
    ]
}

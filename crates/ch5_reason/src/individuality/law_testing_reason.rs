//! **V.C.c Reason That Puts Laws to the Test** (*Die gesetzprüfende Vernunft*,
//! `V.318–331`, `[M281–M288]`).
//!
//! Reduced to **probative reason**, consciousness no longer generates laws but
//! tests pre-given precepts by the Kantian formal criterion of **tautology /
//! non-contradiction** (`V.318–319`). Yet testing **Private Property**
//! (*Eigentum*) against **Non-Property / Communism** (*Nichteigentum*,
//! `V.320–322`) proves the criterion bankrupt:
//!
//! - Taken as simple abstract specifications, **BOTH** Private Property AND
//!   Non-Ownership / First-Claim / Communal Ownership pass non-contradiction
//!   equally well (`V.320`)!
//! - Resolved into concrete moments, **BOTH** harbor internal contradictions:
//!   communism by need contradicts equality while equal shares contradict need
//!   (`V.321`), and private property contradicts a thing's perishable usable
//!   nature, universal acknowledgment's equality, and generic thinghood (`V.322`)!
//! - Hence tautology fits *everything* and *nothing* — indifferent to practical
//!   truth just as it is to theoretical truth (`V.322`).
//!
//! Exposed in isolation, **lawgiving** is a **tyrannical outrage** making
//! caprice into law, while **law-testing** is an **intellectual outrage**
//! rationalizing itself free of absolute laws (`V.323–326`). Both survive only
//! as **superseded moments** within Spirit's actual **Ethical Substance**
//! (`V.326–327`).
//!
//! Citing **Sophocles' *Antigone*** (*"the unwritten and unerring law of the
//! gods, not of now, not of yesterday, but alive forever, and no one knows from
//! whence it came"*, `V.328`), Hegel refutes Kant's famous **Deposit** test
//! (`V.330` — keeping another's deposit yields *zero* formal contradiction once
//! one switches one's point of view!) and concludes that right is right
//! *because it is right* (`V.331`): consciousness stands directly within
//! **Living Ethical Substance**, handing off [`EthicalSubstance`] to Chapter
//! VI: Spirit!

use std::fmt;

use dialectic::{
    ActiveReasonOutcome, AnUndFuerSich, BookPart, Citation, Comparison, EthicalSubstance, Moment,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::intelligent_animals::SpiritualSubstanceSubject;
use super::lawgiving_reason::FormalTautologyCriterion;

/// Competing property regimes tested by formal probative reason (`V.320–322`, `[M282–M284]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyRegime {
    /// Private property (*Eigentum*).
    PrivateProperty,
    /// Permanent ownerlessness (*Nichteigentum*).
    NonOwnership,
    /// Ad hoc possession by the first self-conscious organism that lays claim.
    FirstClaimEntitlement,
    /// Communism distributing goods *"each according to his need"* (`V.320–321`).
    CommunalByNeed,
    /// Communism distributing goods *"in equal lots"* (`V.320–321`).
    CommunalEqualShares,
}

/// Level of conceptual examination applied to a [`PropertyRegime`] (`V.320–322`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExaminationMode {
    /// `V.320`: Left as a simple, unelaborated specification tested solely for formal tautology.
    AbstractSimpleSpecification,
    /// `V.321–322`: Resolved into its concrete moments (human need, life-planning,
    /// equality, thinghood, perishability, mutual acknowledgment).
    ConcreteMomentsResolved,
}

/// Result of applying Kantian formal testing vs. concrete dialectical analysis
/// to a [`PropertyRegime`] (`V.320–322`, `[M282–M284]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegimeEvaluation {
    /// Every single regime passes formal non-contradiction when left abstract (`V.320`, `V.322`).
    PassesFormalTautology {
        regime: PropertyRegime,
        justification: &'static str,
    },
    /// Every single regime contradicts itself when resolved into its concrete moments (`V.321–322`).
    ExhibitsConcreteContradictions {
        regime: PropertyRegime,
        contradictions: Vec<&'static str>,
    },
}

/// Evaluates any [`PropertyRegime`] under either [`ExaminationMode`] (`V.320–322`).
pub fn evaluate_property_regime(
    regime: PropertyRegime,
    mode: ExaminationMode,
) -> RegimeEvaluation {
    match mode {
        ExaminationMode::AbstractSimpleSpecification => RegimeEvaluation::PassesFormalTautology {
            regime,
            justification: "Set forth simply as a self-consistent ad hoc specification, it contains zero formal contradiction",
        },
        ExaminationMode::ConcreteMomentsResolved => {
            let contradictions = match regime {
                PropertyRegime::PrivateProperty => vec![
                    "Lasting, secure isolation contradicts the thing's nature, which consists in being used and used up (V.322)",
                    "Being acknowledged by all others makes me implicitly equal with everyone else, contradicting exclusivity (V.322)",
                    "A thing belongs generically within the purview of others at large, contradicting exclusive tie sheerly to me (V.322)",
                ],
                PropertyRegime::NonOwnership => vec![
                    "If a thing is an object of basic need, it must become someone's possession; making ownerlessness sacrosanct contradicts survival (V.321)",
                ],
                PropertyRegime::FirstClaimEntitlement => vec![
                    "Random ad hoc possession for immediate use contradicts a rational self-conscious being who must plan and secure his entire existence lastingly (V.321)",
                ],
                PropertyRegime::CommunalByNeed => vec![
                    "Allocating unequal amounts according to differing needs contradicts a consciousness whose core principle is the equality of individuals (V.321)",
                ],
                PropertyRegime::CommunalEqualShares => vec![
                    "Distributing strictly equal shares severs shares from actual need — contradicting what the very concept of sharing is all about (V.321)",
                ],
            };
            RegimeEvaluation::ExhibitsConcreteContradictions {
                regime,
                contradictions,
            }
        }
    }
}

/// The two symmetrical **outrages** (*Frevel*) exposed when lawgiving or
/// law-testing operates in isolation outside ethical substance (`V.325`, `[M285]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EthicalOutrage {
    /// Isolated lawgiving (`V.325`): makes arbitrary caprice into law — obedience to
    /// mere laws that are not conjointly ethical precepts.
    TyrannicalOutrage { description: &'static str },
    /// Isolated law-testing (`V.325`): intimates modifying what cannot be modified,
    /// rationalizing itself free of absolute laws as alien arbitrary inventions.
    IntellectualOutrage { description: &'static str },
}

/// Actions evaluated in Hegel's refutation of Kant's **Deposit** (*Depositum*)
/// test (`V.330–331`, `[M287–M288]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepositAction {
    /// Recognize the entrusted deposit directly as someone else's property (`V.330–331`).
    HonorAsAnothersProperty,
    /// Keep the deposit as my own by switching my point of view (`V.330`).
    KeepAsOwnByChangingPointOfView,
    /// Give my own property away to another by switching my point of view (`V.330`).
    GiveOwnAwayAsAnothers,
}

/// Verdict of ethical substance (as opposed to formal tautology) on a deposit (`V.330–331`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EthicalDepositVerdict {
    /// Direct ethical constancy: right *because it is right* (`V.331`).
    RightBecauseItIsRight,
    /// Perverting the fundamental ethical relationship by arbitrary point-of-view juggling (`V.330–331`).
    UnethicalPerversion,
}

/// Refutation of Kant's formal deposit example (`V.330–331`, `[M287–M288]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepositRefutation;

impl DepositRefutation {
    /// Tests whether formal **tautology** detects a contradiction in `action` (`V.330`).
    ///
    /// Always returns `false`! Changing one's point of view from *"another's"* to
    /// *"mine"* (embezzlement) involves no more formal contradiction than changing
    /// *"mine"* to *"another's"* (giving a gift)!
    pub const fn tautology_detects_contradiction(action: DepositAction) -> bool {
        let _ = action;
        false
    }

    /// Evaluates `action` from within actual **Ethical Substance** (`V.330–331`).
    pub const fn ethical_substance_verdict(action: DepositAction) -> EthicalDepositVerdict {
        match action {
            DepositAction::HonorAsAnothersProperty | DepositAction::GiveOwnAwayAsAnothers => {
                EthicalDepositVerdict::RightBecauseItIsRight
            }
            DepositAction::KeepAsOwnByChangingPointOfView => {
                EthicalDepositVerdict::UnethicalPerversion
            }
        }
    }
}

/// **Antigone's Eternal Unwritten Laws** & Immediate **Ethical Substance**
/// (`V.327–331`, `[M285–M288]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AntigoneEternalLaw {
    /// Sophocles' *Antigone* (vv. 456–457), quoted at `V.328` (Fuss & Dobbins p. 213).
    pub sophocles_antigone_quote: &'static str,
    /// Simple transparent mode of being (`V.328`): *"they are, and nothing more."*
    pub mode_of_being: &'static str,
    /// Why ethical self-consciousness does NOT merely "believe" (*Glaube*) in the laws (`V.327`).
    pub distinction_from_faith: &'static str,
    /// Why probing their origin or demanding validation by "my inner light" is already unethical (`V.329`, `V.331`).
    pub probing_origin_is_unethical: &'static str,
}

impl AntigoneEternalLaw {
    /// Constructs the culminating ethical insight of Chapter V (`V.327–331`).
    pub const fn eternal_unwritten() -> Self {
        Self {
            sophocles_antigone_quote: "the unwritten and unerring law of the gods, not of now, not of yesterday, but alive forever, and no one knows from whence it came.",
            mode_of_being: "They are, and nothing more (Sie sind, und weiter nichts)",
            distinction_from_faith: "Faith begins with the singular individual and contemplates essence as something alien without ever fully uniting with it; ethical consciousness has superseded isolated singularity and is directly one with essence (V.327)",
            probing_origin_is_unethical: "Probing their origin or demanding legitimation by 'my inner light' places the singular I above the universal as judge, already embarking on an unethical course (V.329, V.331)",
        }
    }

    /// Evaluates what happens if the singular I presumes to put eternal ethical laws
    /// to a formal test (`V.329`, `V.331`).
    pub const fn test_by_singular_inner_light(&self) -> EthicalDepositVerdict {
        EthicalDepositVerdict::UnethicalPerversion
    }
}

/// Certainty claimed by V.C.c (`V.318–319`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbativeCertainty {
    pub thesis: &'static str,
    pub criterion: FormalTautologyCriterion,
}

/// Immanent contradiction exposing the utter impotence and ethical outrage of
/// formal law-testing (`V.320–331`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawTestingContradiction {
    pub abstract_results: [RegimeEvaluation; 5],
    pub concrete_results: [RegimeEvaluation; 5],
    pub tyrannical_outrage: EthicalOutrage,
    pub intellectual_outrage: EthicalOutrage,
    /// Tautology fails even on Kant's deposit embezzlement (`V.330`).
    pub tautology_condemns_embezzling_deposit: bool,
    pub antigone_laws: AntigoneEternalLaw,
}

impl fmt::Display for LawTestingContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "All 5 property regimes pass formal tautology abstractly AND all 5 contradict \
             themselves concretely; tautology fails even to condemn keeping an entrusted deposit \
             (condemns={}) -> formal law-testing is an intellectual outrage, sublated into \
             Antigone's eternal laws: '{}'",
            self.tautology_condemns_embezzling_deposit, self.antigone_laws.mode_of_being
        )
    }
}

/// **V.C.c Reason That Puts Laws to the Test** (*Die gesetzprüfende Vernunft*,
/// `V.318–331`, `[M281–M288]`).
///
/// Consumes the reduced tautological criterion of [`super::lawgiving_reason::LawgivingReason`],
/// refutes formal Kantian law-testing via Property/Non-Property and the Deposit
/// test, and hands off [`EthicalSubstance`] to **Chapter VI: Spirit**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawTestingReason {
    pub active_outcome: Moment<ActiveReasonOutcome>,
    pub ethical_substance_subject: Moment<SpiritualSubstanceSubject>,
    certainty: ProbativeCertainty,
}

impl LawTestingReason {
    /// Emerges from V.C.b's collapse into formal tautology (`V.317–318`).
    pub fn emerge_from_lawgiving(
        active_outcome: Moment<ActiveReasonOutcome>,
        ethical_substance_subject: Moment<SpiritualSubstanceSubject>,
        criterion: FormalTautologyCriterion,
    ) -> Self {
        Self {
            active_outcome,
            ethical_substance_subject,
            certainty: ProbativeCertainty {
                thesis: "Formal non-contradiction (tautology) is the criterion deciding whether any pre-given precept is capable of being an ethical law",
                criterion,
            },
        }
    }

    /// Runs the full battery of tests from `V.320–331`: all 5 property regimes
    /// in abstract and concrete modes, the two outrages, the Deposit test, and
    /// Antigone's unwritten laws.
    pub fn test_criterion(&self) -> LawTestingContradiction {
        let regimes = [
            PropertyRegime::PrivateProperty,
            PropertyRegime::NonOwnership,
            PropertyRegime::FirstClaimEntitlement,
            PropertyRegime::CommunalByNeed,
            PropertyRegime::CommunalEqualShares,
        ];

        let abstract_results = regimes
            .map(|r| evaluate_property_regime(r, ExaminationMode::AbstractSimpleSpecification));
        let concrete_results =
            regimes.map(|r| evaluate_property_regime(r, ExaminationMode::ConcreteMomentsResolved));

        LawTestingContradiction {
            abstract_results,
            concrete_results,
            tyrannical_outrage: EthicalOutrage::TyrannicalOutrage {
                description: "Ad hoc lawgiving makes arbitrary caprice into law and reduces uprightness to obeying mere laws without ethical precept (V.325)",
            },
            intellectual_outrage: EthicalOutrage::IntellectualOutrage {
                description: "Isolated law-testing intimates modifying what cannot be modified and rationalizes itself free of absolute laws as alien inventions (V.325)",
            },
            tautology_condemns_embezzling_deposit: DepositRefutation::tautology_detects_contradiction(
                DepositAction::KeepAsOwnByChangingPointOfView,
            ),
            antigone_laws: AntigoneEternalLaw::eternal_unwritten(),
        }
    }
}

impl ShapeOfConsciousness for LawTestingReason {
    const NAME: &'static str = "V.C.c Reason That Puts Laws to the Test";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 318, 331, 281, 288);

    type Certainty = ProbativeCertainty;
    type Truth = AntigoneEternalLaw;
    type Contradiction = LawTestingContradiction;
    type Next = EthicalSubstance;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.test_criterion())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = self.test_criterion();

        trace.record(
            Citation::new(BookPart::Ch5Reason, 318, 322, 281, 284),
            TransitionKind::Critique,
            "V.C.c (1): Formal Tautology Tested on Property vs. Non-Property and Communism",
            self.certainty.thesis,
            "Abstractly, both Private Property and Non-Property/Communism pass tautology; concretely, both contradict themselves (equality vs. need; perishability & universal acknowledgment vs. exclusive ownership)",
            "Tautology is indifferent to practical truth and untruth — not a criterion at all",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 323, 326, 284, 285),
            TransitionKind::Sublation,
            "V.C.c (2): Tyrannical vs. Intellectual Outrage & Sublation of Isolated Moments",
            "Isolated lawgiving and law-testing pose as ethical 'probity' (Rechtschaffenheit)",
            "Isolated lawgiving is a tyrannical outrage (caprice as law); isolated law-testing is an intellectual outrage (rationalizing oneself free of absolute laws)",
            "Both nullified as independent stances and preserved solely as superseded moments within Spirit's self-conscious substance",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 327, 331, 285, 288),
            TransitionKind::Reconciliation,
            "V.C.c (3): Antigone's Eternal Unwritten Laws, the Deposit Refutation & Living Ethical Substance",
            "Right must be legitimated by my singular 'inner light' or tautological test (e.g. an entrusted deposit)",
            contradiction.to_string(),
            "Right is right because it is right ('They are, and nothing more'): consciousness stands directly within Living Ethical Substance -> Chapter VI: Spirit",
        );

        let active_outcome = self.active_outcome.into_inner();
        let way_vindicated = active_outcome.way_of_the_world_vindicated;
        let obs = active_outcome.observational.into_inner();
        let bone_sublated = !obs.infinite_judgment_spirit_is_bone.is_empty() && way_vindicated;

        EthicalSubstance {
            rational_certainty: obs.rational_certainty,
            infinite_judgment_sublated: bone_sublated,
            formal_law_testing_overcome: !contradiction.tautology_condemns_embezzling_deposit,
            living_ethical_substance: AnUndFuerSich::new(format!(
                "Living Ethical Substance (Sittlichkeit): {} — Antigone: \"{}\" (V.327–331 [M285–M288])",
                contradiction.antigone_laws.mode_of_being,
                contradiction.antigone_laws.sophocles_antigone_quote
            )),
        }
    }
}

impl Sublate<EthicalSubstance> for LawTestingReason {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> EthicalSubstance {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.C.c Reason That Puts Laws to the Test
/// (`V.318–331`, `[M281–M288]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.C.c (1): Formal Tautological Testing of Private Property vs. Non-Property and Communism",
            rust_module: "individuality::law_testing_reason",
            citation: Citation::new(BookPart::Ch5Reason, 318, 322, 281, 284),
            core_concepts: &[
                "Probative reason & formal tautological criterion",
                "Private property (Eigentum) vs. non-ownership and communism",
                "Both pass formal non-contradiction abstractly",
                "Concrete contradictions of communism (equality vs. need) and property (perishability, recognition, generic thinghood)",
                "Tautology indifferent to practical truth and untruth",
            ],
        },
        SectionCoverage {
            heading: "V.C.c (2): Tyrannical vs. Intellectual Outrage & Sublation of Isolated Lawgiving and Law-Testing",
            rust_module: "individuality::law_testing_reason",
            citation: Citation::new(BookPart::Ch5Reason, 323, 326, 284, 285),
            core_concepts: &[
                "Ethical probity (Rechtschaffenheit)",
                "Tyrannical outrage of ad hoc lawgiving (caprice as law)",
                "Intellectual outrage of isolated law-testing",
                "Return into Spirit's actual self-conscious substance",
            ],
        },
        SectionCoverage {
            heading: "V.C.c (3): Antigone's Eternal Unwritten Laws, the Deposit Refutation & Living Ethical Substance",
            rust_module: "individuality::law_testing_reason",
            citation: Citation::new(BookPart::Ch5Reason, 327, 331, 285, 288),
            core_concepts: &[
                "Eternal existential law vs. mere precept and alienated faith (Glaube)",
                "Sophocles' Antigone: unwritten eternal laws ('They are, and nothing more')",
                "Unethical arrogance of probing origins or demanding inner-light validation",
                "Refutation of Kant's Deposit (Depositum) test via point-of-view switching",
                "Right because it is right -> Living Ethical Substance (Chapter VI: Spirit)",
            ],
        },
    ]
}

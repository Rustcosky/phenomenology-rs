//! **V.C.b Reason as Lawgiver** (*Die gesetzgebende Vernunft*,
//! `V.304–317`, `[M277–M281]`).
//!
//! Having shed its original determinative nature as a superseded moment
//! (`V.304`), self-consciousness now stands as an immediate ethical awareness
//! (*sittliches Bewußtsein*) directly one with absolute **ethical substance**,
//! whose conceptual apportionments appear as specific laws (`V.305–306`).
//! Speaking as **"sound reason"** (*gesunde Vernunft*), it announces outright:
//! *"This is right and good"* (`V.307`).
//!
//! Scrutinizing these immediate ethical maxims exactly as Chapter I scrutinized
//! Sense-Certainty's immediate *"This"* (`V.308`), Hegel tests two classic
//! absolute commands:
//!
//! 1. ***"Everyone ought to tell the truth"*** (`V.309–311`): immediately
//!    requires the hidden proviso *"if one knows the truth"* — meaning sound
//!    reason *violated its own maxim in uttering it* (saying something other
//!    than what it meant, `V.309`)! Rewritten as *"according to what he knows
//!    and is convinced is true"*, absolute ethical necessity collapses into
//!    sheer contingency (`V.310`). Emended again to *"one ought to know the
//!    truth"*, it contradicts sound reason's initial claim to direct knowledge
//!    and strips away all specific content (`V.311`).
//! 2. ***"Love thy neighbor as thyself"*** (`V.312–314`): efficacious love
//!    must be *intelligent*, since unintelligent love can harm more than hatred
//!    (`V.312`). Yet substantive, intelligent beneficence belongs to the
//!    **State** at large, compared to which private sentiment is paltry (`V.313`),
//!    shrinking to random, short-lived *"acts of help in need"* — mere
//!    **precepts / "oughts"** (*Gebote*), not effectual laws (`V.314`).
//!
//! Because any specific content contradicts the absolute simplicity of ethical
//! substance (`V.315`), legislative reason collapses into empty **formal
//! universality / tautology** (non-contradiction, `V.316`), reducing itself to
//! **probative / law-testing reason** (`V.317`).

use std::fmt;

use dialectic::{
    ActiveReasonOutcome, BookPart, Citation, Comparison, DeterminateNegation, Moment,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::intelligent_animals::SpiritualSubstanceSubject;
use super::law_testing_reason::LawTestingReason;

/// The two canonical immediate ethical maxims proclaimed by "sound reason"
/// (*gesunde Vernunft*) and tested in V.C.b (`V.309–314`, `[M278–M281]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImmediateEthicalMaxim {
    /// `V.309–311`: *"Everyone ought to tell the truth."*
    TellTheTruth,
    /// `V.312–314`: *"Love thy neighbor as thyself."*
    LoveThyNeighbor,
}

/// Three-stage immanent collapse of **"Everyone ought to tell the truth"**
/// (`V.309–311`, `[M278–M280]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TellTheTruthCollapse {
    pub original_maxim: &'static str,
    pub forced_qualification: &'static str,
    /// `V.309`: In saying the unconditional maxim while secretly meaning the qualified
    /// version, sound reason *said something other than what it meant* -> failed to tell the truth!
    pub violated_own_maxim_in_uttering_it: bool,
    /// `V.310`: Qualified form (*"according to what he knows and is convinced is true"*)
    /// turns absolute necessity into sheer contingency (truth and falsehood spoken helter-skelter).
    pub contingent_reformulation: &'static str,
    pub universal_form_contradicts_contingent_content: bool,
    /// `V.311`: Second emendation (*"one ought to know the truth"*) flatly contradicts
    /// sound reason's opening competence claim AND strips away all specific content.
    pub ought_to_know_emendation: &'static str,
    pub contradicts_initial_sound_reason_premise: bool,
    pub specific_content_evaporated: bool,
}

/// Three-stage immanent collapse of **"Love thy neighbor as thyself"**
/// (`V.312–314`, `[M280–M281]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoveThyNeighborCollapse {
    pub original_maxim: &'static str,
    /// `V.312`: Efficacious love requires intelligent discernment; unintelligent love
    /// can harm the neighbor more than hatred.
    pub unintelligent_love_harms_more_than_hatred: bool,
    /// `V.313`: The most bounteous intelligent beneficence is judicious action of the State,
    /// compared with which individual action is paltry (and opposing the state out of
    /// criminality or sentimental love is futile and ruinous).
    pub substantive_beneficence_belongs_to_state: bool,
    pub private_action_paltry_and_opposing_state_ruinous: bool,
    /// `V.314`: Sentimental charity shrinks to random, circumstantial, short-lived
    /// "acts of help in need" -> mere **precepts / oughts** (*Gebote*), not effectual **laws** (*Gesetze*).
    pub reduces_to_chance_help_in_need: bool,
    pub merely_precept_ought_not_effectual_law: bool,
}

/// Verdict of testing an [`ImmediateEthicalMaxim`] (`V.309–314`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaximTestVerdict {
    TruthCollapse(TellTheTruthCollapse),
    NeighborLoveCollapse(LoveThyNeighborCollapse),
}

impl ImmediateEthicalMaxim {
    /// Scrutinizes this immediate maxim using sound reason's own criterion (`V.308–314`).
    pub const fn scrutinize(self) -> MaximTestVerdict {
        match self {
            ImmediateEthicalMaxim::TellTheTruth => {
                MaximTestVerdict::TruthCollapse(TellTheTruthCollapse {
                    original_maxim: "Everyone ought to tell the truth",
                    forced_qualification: "If one knows the truth",
                    violated_own_maxim_in_uttering_it: true,
                    contingent_reformulation: "Everyone ought to tell the truth according to what he at that time knows and is convinced is true",
                    universal_form_contradicts_contingent_content: true,
                    ought_to_know_emendation: "One ought to know the truth",
                    contradicts_initial_sound_reason_premise: true,
                    specific_content_evaporated: true,
                })
            }
            ImmediateEthicalMaxim::LoveThyNeighbor => {
                MaximTestVerdict::NeighborLoveCollapse(LoveThyNeighborCollapse {
                    original_maxim: "Love thy neighbor as thyself",
                    unintelligent_love_harms_more_than_hatred: true,
                    substantive_beneficence_belongs_to_state: true,
                    private_action_paltry_and_opposing_state_ruinous: true,
                    reduces_to_chance_help_in_need: true,
                    merely_precept_ought_not_effectual_law: true,
                })
            }
        }
    }
}

/// Result of abandoning all absolute specific ethical content (`V.315–317`, `[M281]`):
/// sheer **formal universality / tautology** (*non-contradiction*), reducing
/// legislative reason to **probative reason** (*gesetzprüfende Vernunft*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormalTautologyCriterion {
    pub content_void_of_content: &'static str,
    pub sole_remaining_criterion: &'static str,
}

/// The body of immediate ethical maxims proclaimed by "sound reason" (`V.307–314`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmediateEthicalCode {
    pub maxims: [ImmediateEthicalMaxim; 2],
}

impl DeterminateNegation for ImmediateEthicalCode {
    type Negated = FormalTautologyCriterion;

    fn determinate_negate(self) -> Self::Negated {
        let _ = self;
        FormalTautologyCriterion {
            content_void_of_content: "Something distinct that isn't different — a content void of content (V.315)",
            sole_remaining_criterion: "Formal universality / tautological self-identity (non-contradiction) -> Probative Reason (V.316–317)",
        }
    }
}

/// Certainty claimed by V.C.b (`V.305–308`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundReasonCertainty {
    pub declaration: &'static str,
    pub sense_certainty_parallel: &'static str,
    pub code: ImmediateEthicalCode,
}

/// Immanent contradiction collapsing Lawgiving Reason into Formal Tautology (`V.309–317`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawgivingContradiction {
    pub truth_collapse: TellTheTruthCollapse,
    pub neighbor_collapse: LoveThyNeighborCollapse,
    pub formal_reduction: FormalTautologyCriterion,
}

impl fmt::Display for LawgivingContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "'{}' violates itself in utterance and collapses into contingency; '{}' shrinks to \
             chance precepts paltry beside the State -> {}",
            self.truth_collapse.original_maxim,
            self.neighbor_collapse.original_maxim,
            self.formal_reduction.sole_remaining_criterion
        )
    }
}

/// **V.C.b Reason as Lawgiver** (*Die gesetzgebende Vernunft*, `V.304–317`, `[M277–M281]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawgivingReason {
    pub active_outcome: Moment<ActiveReasonOutcome>,
    pub ethical_substance_subject: Moment<SpiritualSubstanceSubject>,
    certainty: SoundReasonCertainty,
}

impl LawgivingReason {
    /// Emerges from V.C.a when *die Sache selbst* becomes Spiritual Substance as Subject (`V.303–305`).
    pub fn emerge_from_deception(
        active_outcome: Moment<ActiveReasonOutcome>,
        substance: SpiritualSubstanceSubject,
    ) -> Self {
        Self {
            active_outcome,
            ethical_substance_subject: Moment::preserve("SpiritualSubstanceSubject", substance),
            certainty: SoundReasonCertainty {
                declaration: "This is right and good (sound reason has direct knowledge of specific absolute laws)",
                sense_certainty_parallel: "Scrutinized just like Sense-Certainty's straightforward 'This' (V.308)",
                code: ImmediateEthicalCode {
                    maxims: [
                        ImmediateEthicalMaxim::TellTheTruth,
                        ImmediateEthicalMaxim::LoveThyNeighbor,
                    ],
                },
            },
        }
    }

    /// Runs Hegel's complete critique of both canonical maxims and proves the
    /// reduction to formal tautology (`V.309–317`).
    pub fn test_immediate_laws(&self) -> LawgivingContradiction {
        let truth_collapse = match ImmediateEthicalMaxim::TellTheTruth.scrutinize() {
            MaximTestVerdict::TruthCollapse(c) => c,
            MaximTestVerdict::NeighborLoveCollapse(_) => unreachable!(),
        };
        let neighbor_collapse = match ImmediateEthicalMaxim::LoveThyNeighbor.scrutinize() {
            MaximTestVerdict::NeighborLoveCollapse(c) => c,
            MaximTestVerdict::TruthCollapse(_) => unreachable!(),
        };
        let formal_reduction = self.certainty.code.determinate_negate();
        LawgivingContradiction {
            truth_collapse,
            neighbor_collapse,
            formal_reduction,
        }
    }
}

impl ShapeOfConsciousness for LawgivingReason {
    const NAME: &'static str = "V.C.b Reason as Lawgiver";
    const CITATION: Citation = Citation::new(BookPart::Ch5Reason, 304, 317, 277, 281);

    type Certainty = SoundReasonCertainty;
    type Truth = FormalTautologyCriterion;
    type Contradiction = LawgivingContradiction;
    type Next = LawTestingReason;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        Comparison::Contradiction(self.test_immediate_laws())
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = self.test_immediate_laws();

        trace.record(
            Citation::new(BookPart::Ch5Reason, 304, 311, 277, 280),
            TransitionKind::Critique,
            "V.C.b (1): Sound Reason & Self-Refutation of 'Everyone Ought to Tell the Truth'",
            "Everyone ought to tell the truth (unconditional immediate duty of sound reason)",
            "Adding 'if one knows the truth' means sound reason said other than it meant (violating its own maxim); the qualified form turns necessity into contingency, and 'ought to know' destroys both immediate competence and specific content",
            "First immediate law collapses into empty form without necessary content",
        );

        trace.record(
            Citation::new(BookPart::Ch5Reason, 312, 317, 280, 281),
            TransitionKind::DeterminateNegation,
            "V.C.b (2): Critique of 'Love Thy Neighbor' & Reduction to Formal Tautology",
            "Love thy neighbor as thyself (absolute sentimental precept)",
            contradiction.to_string(),
            "All specific absolute ethical content abandoned -> legislative reason reduces itself to mere probative reason testing formal non-contradiction (V.C.c)",
        );

        LawTestingReason::emerge_from_lawgiving(
            self.active_outcome,
            self.ethical_substance_subject,
            contradiction.formal_reduction,
        )
    }
}

impl Sublate<LawTestingReason> for LawgivingReason {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> LawTestingReason {
        self.experience(trace)
    }
}

/// Paragraph-coverage entries for V.C.b Reason as Lawgiver (`V.304–317`, `[M277–M281]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "V.C.b (1): Immediate Ethical Substance, Sound Reason & Self-Refutation of 'Tell the Truth'",
            rust_module: "individuality::lawgiving_reason",
            citation: Citation::new(BookPart::Ch5Reason, 304, 311, 277, 280),
            core_concepts: &[
                "Immediate ethical awareness & sound reason (gesunde Vernunft)",
                "Parallel with Sense-Certainty's immediate 'This'",
                "'Everyone ought to tell the truth' violating itself in utterance",
                "Contingent qualification vs. universal propositional form",
                "Self-contradiction of 'ought to know the truth'",
            ],
        },
        SectionCoverage {
            heading: "V.C.b (2): Critique of 'Love Thy Neighbor', State Beneficence & Collapse into Tautology",
            rust_module: "individuality::lawgiving_reason",
            citation: Citation::new(BookPart::Ch5Reason, 312, 317, 280, 281),
            core_concepts: &[
                "Unintelligent love harming more than hatred",
                "Judicious action of the State vs. paltry individual charity",
                "Chance acts of help in need: mere precepts (ought) vs. effectual laws",
                "Specific content incongruous with simple ethical substance",
                "Reduction of legislative reason to probative tautological reason",
            ],
        },
    ]
}

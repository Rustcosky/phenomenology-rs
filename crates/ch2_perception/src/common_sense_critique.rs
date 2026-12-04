//! # Critique of Perceptual "Sound Common Sense" (*gesunder Menschenverstand*) and Transition to Understanding (`II.¶24–28`, `[M90–M93]`)
//!
//! Having reached unconditioned universality at the end of the Third Cycle
//! (`II.¶23`), Hegel turns back to expose the **sophistry of perceptual
//! understanding** — so-called **"sound common sense"** (*gesunder
//! Menschenverstand*, `II.¶24–28`, `[M90–M93]`):
//!
//! - **The Arsenal of Sophistry (`II.¶25`, `[M90]`)**: Perceptual sophistry tries
//!   to rescue contradictory moments by distinguishing **"respects"** (*Rücksichten*),
//!   clinging to **"also's"** (*Auch*) and **"insofar's"** (*Insofern*), and
//!   splitting the **"essential"** from the **"unessential yet necessary."** Every
//!   expedient is self-defeating, proving in *one and the same respect* the very
//!   opposite.
//! - **Poorest Where It Imagines Itself Richest (`II.¶26`, `[M90–M91]`)**:
//!   Perceptual understanding prides itself on holding tangible material reality
//!   and accuses philosophy of trafficking merely in things of thought
//!   (*Gedankendinge*). In fact, common sense is unconsciously under the sway of
//!   empty abstractions (*Unwesen* — singularity vs universality, one vs also,
//!   essential vs unessential-yet-necessary), while **philosophy** recognizes them
//!   as **pure essences, absolute elemental components and potencies** (*reine
//!   Wesenheiten, absolute Elemente und Mächte*) and — knowing their specificity —
//!   is **master of them** (*ist ihrer Meister*).
//! - **The Maelstrom (`II.¶27–28`, `[M91–M93]`)**: Rather than integrating and
//!   sublating these nonentities as their own dialectic demands, sound common sense
//!   alternates between blaming itself and blaming the unreliability of things —
//!   swept into a **maelstrom** (*Wirbel*) where it fails to procure truth and
//!   succeeds only in **giving itself the lie** (*gibt sich selbst die Lüge*).
//!
//! Sublating this sophistry completes Chapter II and hands consciousness its
//! [`UnconditionedUniversal`] object — entering Chapter III (**Force and
//! Understanding**).

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, Moment, PhenomenologicalTrace, ShapeOfConsciousness, Sublate,
    TransitionKind, UnconditionedUniversal,
};

use crate::third_cycle::CollapsedInsofarUnity;

/// Citation for the retrospective diagnosis of perceptual sophistry (`II.¶24–25`, `[M90]`).
pub const SOPHISTRY_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 24, 25, 90, 90);

/// Citation for Hegel's critique of common-sense understanding vs philosophical mastery (`II.¶26`, `[M90–M91]`).
pub const COMMON_SENSE_VS_PHILOSOPHY_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 26, 26, 90, 91);

/// Citation for the maelstrom of abstractions where sound common sense gives itself the lie (`II.¶27–28`, `[M91–M93]`).
pub const MAELSTROM_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 27, 28, 91, 93);

/// The exact sophistical dodges (*Ausflüchte*) deployed by perceptual understanding
/// to ward off contradiction (`II.¶25, 27–28`, `[M90–M93]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SophisticalExpedient {
    /// Distinguishing various *"respects"* (*Rücksichten*, `II.¶25, 27`).
    DistinguishingRespects,
    /// Clinging to its *"also's"* (*Auch*, `II.¶25`).
    ClingingToAlso,
    /// Invoking its *"insofar's"* (*Insofern*, `II.¶25, 27`).
    InvokingInsofar,
    /// Separating *"essential"* from *"necessary yet unessential"* (`II.¶25, 28`).
    SeparatingEssentialFromUnessential,
    /// Assuming responsibility for untruth so as to keep the opposite moment pure (`II.¶27–28`).
    AssumingResponsibilityForUntruth,
    /// Invoking deceptiveness as indication of the unreliability of things (`II.¶28`).
    BlamingUnreliabilityOfThings,
}

impl SophisticalExpedient {
    /// All six sophistical expedients cataloged across `II.¶25–28`.
    pub const ALL: [SophisticalExpedient; 6] = [
        SophisticalExpedient::DistinguishingRespects,
        SophisticalExpedient::ClingingToAlso,
        SophisticalExpedient::InvokingInsofar,
        SophisticalExpedient::SeparatingEssentialFromUnessential,
        SophisticalExpedient::AssumingResponsibilityForUntruth,
        SophisticalExpedient::BlamingUnreliabilityOfThings,
    ];
}

impl fmt::Display for SophisticalExpedient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SophisticalExpedient::DistinguishingRespects => {
                f.write_str("distinguishing 'respects' (Rücksichten)")
            }
            SophisticalExpedient::ClingingToAlso => f.write_str("clinging to 'also's' (Auch)"),
            SophisticalExpedient::InvokingInsofar => {
                f.write_str("invoking 'insofar's' (Insofern)")
            }
            SophisticalExpedient::SeparatingEssentialFromUnessential => {
                f.write_str("separating 'essential' from 'necessary yet unessential'")
            }
            SophisticalExpedient::AssumingResponsibilityForUntruth => {
                f.write_str("assuming responsibility for untruth to save the object")
            }
            SophisticalExpedient::BlamingUnreliabilityOfThings => {
                f.write_str("invoking deceptiveness as the unreliability of things")
            }
        }
    }
}

/// The four pairs of vacuous abstractions ("nonentities" / *Unwesen*) swirling
/// in perceptual common sense's maelstrom (`II.¶26–27`, `[M90–M92]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EmptyAbstractionPair {
    /// `'singularity and the universality contrary to it'`
    SingularityAndUniversality,
    /// `'also-ness and oneness'` (*Auch und Eins*)
    AlsoAndOne,
    /// `'essence bound to the unessential'`
    EssentialBoundToUnessential,
    /// `'the unessential that is nonetheless necessary'`
    UnessentialYetNecessary,
}

impl EmptyAbstractionPair {
    /// All four nonentity pairs listed explicitly by Hegel in `II.¶26–27`.
    pub const ALL: [EmptyAbstractionPair; 4] = [
        EmptyAbstractionPair::SingularityAndUniversality,
        EmptyAbstractionPair::AlsoAndOne,
        EmptyAbstractionPair::EssentialBoundToUnessential,
        EmptyAbstractionPair::UnessentialYetNecessary,
    ];
}

impl fmt::Display for EmptyAbstractionPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EmptyAbstractionPair::SingularityAndUniversality => {
                f.write_str("singularity vs contrary universality")
            }
            EmptyAbstractionPair::AlsoAndOne => f.write_str("also-ness (Auch) vs oneness (Eins)"),
            EmptyAbstractionPair::EssentialBoundToUnessential => {
                f.write_str("essential necessarily linked to nonessential")
            }
            EmptyAbstractionPair::UnessentialYetNecessary => {
                f.write_str("nonessential that is nonetheless necessary")
            }
        }
    }
}

/// Result of attempting any [`SophisticalExpedient`]: proves that perceptual
/// "logic" backfires in *one and the same respect* into its direct opposite (`II.¶25, 28`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SophistryBackfire {
    pub expedient: SophisticalExpedient,
    pub intended_rescue: &'static str,
    pub actual_reversal: &'static str,
    pub gives_itself_the_lie: bool,
}

/// Contrast between **Perceptual Common Sense** (*gesunder Menschenverstand*) and
/// **Speculative Philosophy** (`II.¶26`, `[M90–M91]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttitudeTowardPureEssences {
    /// **Sound Common Sense**: imagines itself dealing with tangible material
    /// content, accuses philosophy of dealing only with *Gedankendinge* ("things
    /// of thought"), yet is blindly ruled by empty abstractions — *"consistently
    /// poorest where it imagines itself richest."*
    SoundCommonSenseVictim,
    /// **Philosophy**: recognizes these determinations as *pure essences, absolute
    /// elemental components and potencies* (*reine Wesenheiten, absolute Elemente
    /// und Mächte*), knows their specificity, and is **master of them** (*ist
    /// ihrer Meister*), integrating and sublating them.
    PhilosophicalMastery,
}

impl AttitudeTowardPureEssences {
    /// Returns `true` only for [`AttitudeTowardPureEssences::PhilosophicalMastery`] (`II.¶26`, `[M91]`).
    pub const fn is_master_of_abstractions(self) -> bool {
        matches!(self, AttitudeTowardPureEssences::PhilosophicalMastery)
    }

    /// Returns `true` when the standpoint imagines itself richest in concrete
    /// reality while actually remaining poorest in empty abstractions (`II.¶26`).
    pub const fn poorest_where_imagining_richest(self) -> bool {
        matches!(self, AttitudeTowardPureEssences::SoundCommonSenseVictim)
    }
}

/// Contradiction exposed in the final critique of perceptual "sound common sense"
/// (`II.¶24–28`, `[M90–M93]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommonSenseContradiction {
    /// Every sophistical expedient backfires into its opposite in one and the same
    /// respect; the empty abstractions coalesce naturally into a maelstrom (*Wirbel*)
    /// where sound common sense succeeds only in giving itself the lie (*gibt sich
    /// selbst die Lüge*).
    GivesItselfTheLieInMaelstrom {
        backfired_expedients: usize,
        coalescing_abstractions: usize,
    },
}

impl fmt::Display for CommonSenseContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommonSenseContradiction::GivesItselfTheLieInMaelstrom {
                backfired_expedients,
                coalescing_abstractions,
            } => write!(
                f,
                "All {backfired_expedients} sophistical expedients backfire into their opposites; the {coalescing_abstractions} empty abstraction pairs coalesce naturally into a maelstrom in which sound common sense gives itself the lie."
            ),
        }
    }
}

/// **Perceptual "Sound Common Sense" (*gesunder Menschenverstand*, `II.¶24–28`, `[M90–M93]`)**:
/// struggles against integrating its own abstractions by deploying `"respects"`,
/// `"also's"`, `"insofar's"`, and `"essential vs unessential"`, only to be swept
/// into their natural coalescence (*Wirbel*) and give itself the lie — forcing
/// sublation into [`UnconditionedUniversal`] (Chapter III: Force and Understanding).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundCommonSense {
    /// The already-collapsed unity of `FuerSich` and `FuerAnderes` that common sense tries to resist.
    pub collapsed_unity: Moment<CollapsedInsofarUnity>,
    /// The sophistical expedients it frantically deploys (`II.¶25, 27–28`).
    pub expedients: Vec<SophisticalExpedient>,
    /// The empty abstractions swirling around it (`II.¶26–27`).
    pub abstractions_in_maelstrom: Vec<EmptyAbstractionPair>,
    /// Its uncomprehending posture toward pure essences (`II.¶26`).
    pub attitude: AttitudeTowardPureEssences,
    pub certainty_claim: &'static str,
}

impl SoundCommonSense {
    /// Constructs `SoundCommonSense` confronting the collapsed unity of `II.¶22–23`.
    pub fn from_collapsed_unity(collapsed: CollapsedInsofarUnity) -> Self {
        Self {
            collapsed_unity: Moment::preserve("CollapsedInsofarUnity", collapsed),
            expedients: SophisticalExpedient::ALL.to_vec(),
            abstractions_in_maelstrom: EmptyAbstractionPair::ALL.to_vec(),
            attitude: AttitudeTowardPureEssences::SoundCommonSenseVictim,
            certainty_claim: "Sound common sense stays securely in touch with tangible material things by keeping 'respects', 'also's', 'insofar's', and 'essential vs unessential' apart — leaving mere 'things of thought' to philosophy.",
        }
    }

    /// Evaluates any [`SophisticalExpedient`] deployed by sound common sense and
    /// proves that it defeats itself in one and the same respect (`II.¶25, 28`).
    pub fn deploy_expedient(&self, expedient: SophisticalExpedient) -> SophistryBackfire {
        match expedient {
            SophisticalExpedient::DistinguishingRespects => SophistryBackfire {
                expedient,
                intended_rescue: "Separate self-relation and other-relation into distinct respects.",
                actual_reversal: "In one and the same respect, self-relation IS relation to another (II.¶22, 25).",
                gives_itself_the_lie: true,
            },
            SophisticalExpedient::ClingingToAlso => SophistryBackfire {
                expedient,
                intended_rescue: "Preserve diversity as an indifferent 'Also' free from exclusion.",
                actual_reversal: "Properties are specific only via exclusion, converting the Also back into One (II.¶7, 11, 25).",
                gives_itself_the_lie: true,
            },
            SophisticalExpedient::InvokingInsofar => SophistryBackfire {
                expedient,
                intended_rescue: "Keep contrary determinations apart by qualifying each with 'insofar as'.",
                actual_reversal: "The last 'insofar' collapses: the object is self-related insofar as it is other-related (II.¶15, 22, 25).",
                gives_itself_the_lie: true,
            },
            SophisticalExpedient::SeparatingEssentialFromUnessential => SophistryBackfire {
                expedient,
                intended_rescue: "Confine contradiction to an 'unessential' manifold while keeping an 'essential character' pure.",
                actual_reversal: "An 'unessential' that is nonetheless 'necessary' is sheerly verbal and self-nullifying, while the essential property undoes independence (II.¶19, 21, 28).",
                gives_itself_the_lie: true,
            },
            SophisticalExpedient::AssumingResponsibilityForUntruth => SophistryBackfire {
                expedient,
                intended_rescue: "Take untruth upon consciousness so the Thing stays self-same.",
                actual_reversal: "Consciousness alternately turns both itself and the Thing into One and Also, proving untruth lies in the perceptual split itself (II.¶13–16, 28).",
                gives_itself_the_lie: true,
            },
            SophisticalExpedient::BlamingUnreliabilityOfThings => SophistryBackfire {
                expedient,
                intended_rescue: "Cite deceptiveness as the unreliability of external things to rescue the criterion.",
                actual_reversal: "Contradicts common sense's own claim to hold tangible true reality, giving itself the lie (II.¶28).",
                gives_itself_the_lie: true,
            },
        }
    }

    /// Evaluates every expedient in the maelstrom (`II.¶25–28`).
    pub fn evaluate_all_expedients(&self) -> Vec<SophistryBackfire> {
        self.expedients
            .iter()
            .copied()
            .map(|e| self.deploy_expedient(e))
            .collect()
    }

    /// Elevates from common-sense victimhood to philosophical mastery (`II.¶26–27`):
    /// integrates and sublates all four abstraction pairs into **Unconditioned
    /// Universality** (*unbedingte absolute Allgemeinheit*).
    pub fn integrate_with_philosophical_mastery(
        self,
        trace: &mut PhenomenologicalTrace,
    ) -> UnconditionedUniversal {
        let backfires = self.evaluate_all_expedients();
        let backfired_count = backfires.iter().filter(|b| b.gives_itself_the_lie).count();

        trace.record(
            SOPHISTRY_CITATION,
            TransitionKind::Critique,
            "Sophistical Perception ('Respects', 'Also', 'Insofar')",
            "Sophistical perception tries to rescue contradictory moments via 'respects', 'also's', 'insofar's', and 'essential vs unessential'.",
            format!(
                "All {backfired_count} expedients backfire into their opposite in one and the same respect, leaving universality stripped of fixed perceptual distinctions."
            ),
            "Perceptual 'logic' proves entirely self-defeating.",
        );

        trace.record(
            COMMON_SENSE_VS_PHILOSOPHY_CITATION,
            TransitionKind::Critique,
            "Sound Common Sense vs Speculative Philosophy",
            "Common-sense understanding imagines itself holding tangible material reality while accusing philosophy of dealing only with 'things of thought' (Gedankendinge).",
            "Common sense is poorest where it imagines itself richest, blindly bandied about by empty abstractions (Unwesen).",
            "Philosophy recognizes them as pure essences, absolute elemental components and potencies, and becomes master of them (ist ihrer Meister).",
        );

        let collapsed = self.collapsed_unity.into_inner();
        let (sense_truth, unified_properties, being_for_self_and_other_united) =
            collapsed.comprehend_unconditioned_unity();

        trace.record(
            MAELSTROM_CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim,
            "The empty abstractions coalesce naturally into a maelstrom (Wirbel); sound common sense fails to procure their truth and succeeds only in giving itself the lie (gibt sich selbst die Lüge).",
            format!(
                "Integrating and sublating One/Also and Für-sich/Für-anderes yields Unconditioned Absolute Universality ({}): consciousness truly enters the realm of Understanding (Chapter III).",
                being_for_self_and_other_united.actual()
            ),
        );

        UnconditionedUniversal {
            sense_truth,
            unified_properties,
            being_for_self_and_other_united,
        }
    }
}

impl ShapeOfConsciousness for SoundCommonSense {
    const NAME: &'static str =
        "Perception — Critique of Sound Common Sense (gesunder Menschenverstand)";
    const CITATION: Citation = MAELSTROM_CITATION;

    type Certainty = &'static str;
    type Truth = UnconditionedUniversal;
    type Contradiction = CommonSenseContradiction;
    type Next = UnconditionedUniversal;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let backfires = self.evaluate_all_expedients();
        let backfired_expedients = backfires.iter().filter(|b| b.gives_itself_the_lie).count();
        let coalescing_abstractions = self.abstractions_in_maelstrom.len();

        if backfired_expedients > 0 && self.attitude.poorest_where_imagining_richest() {
            Comparison::Contradiction(CommonSenseContradiction::GivesItselfTheLieInMaelstrom {
                backfired_expedients,
                coalescing_abstractions,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.integrate_with_philosophical_mastery(trace)
    }
}

impl Sublate<UnconditionedUniversal> for SoundCommonSense {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> UnconditionedUniversal {
        self.experience(trace)
    }
}

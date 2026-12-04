//! **VI.C Introduction & VI.C.a The Moral World-View**
//! (*Der seiner selbst gewisse Geist. Die Moralität — Die moralische
//! Weltanschauung*, `VI.270–303`, `[M395–M405]`).
//!
//! Having passed through the dissolution of Ethical Life into Legal Status
//! (`VI.A`) and the total estrangement of Culture, Enlightenment, and the Reign
//! of Terror (`VI.B`), Spirit returns to itself as **Spirit Certain of Itself**
//! (`VI.270–272`): its knowing is now substance itself, and its knowledge of
//! its own freedom comprises its substance, purpose, and sole content.
//!
//! Yet in **VI.C.a The Moral World-View** (`VI.273–303`, Hegel's immanent
//! reconstruction of Kantian practical philosophy), pure duty-centered
//! self-consciousness releases external and internal **Nature** into an equally
//! autonomous, indifferent realm. Attempting to reunite pure duty with reality
//! without comprehending their conceptual unity, moral consciousness erects the
//! three **Postulates of Practical Reason** (*Postulate*) in imaginative
//! representation (*Vorstellung*):
//!
//! 1. **Postulate 1** (`VI.276–279`, `[M396–M398]`): Harmony of Morality and
//!    external Nature — **Happiness** (*Glückseligkeit*) commensurate with
//!    worthiness, postulated *in itself* (*an sich*).
//! 2. **Postulate 2** (`VI.280–285`, `[M398–M400]`): Harmony of Morality and
//!    inner **Sensuality** (*Sinnlichkeit* — drives and inclinations), postulated
//!    *for itself* (*für sich*) via an **infinite progress** (*unendlicher
//!    Progreß*) thrust into the dark recesses of infinity.
//! 3. **Postulate 3** (`VI.286–295`, `[M400–M403]`): Mediated by efficacious
//!    action confronting complex concrete cases, a **Holy Moral Lawgiver**
//!    (*heiliger Gesetzgeber* / *Herr und Beherrscher der Welt*) sanctifies the
//!    multiplicity of duties and allots happiness by **Grace** (*Gnade*) to an
//!    imperfect, unworthy human agent.
//!
//! Finally (`VI.296–303`, `[M403–M405]`), the Moral World-View's purely
//! representational form (*thinking, not comprehending*) crystallizes into
//! three antinomial propositions whose self-contradictory synthesis prepares
//! **VI.C.b Misrepresentation** (*Die Verstellung*).

use std::fmt;

use dialectic::{
    AbsoluteFreedomOutcome, AnSich, AnUndFuerSich, BookPart, Citation, Comparison,
    DeterminateNegation, FuerSich, LegalStatusOutcome, Moment, PhenomenologicalTrace,
    SectionCoverage, ShapeOfConsciousness, Sublate, Syllogism, TransitionKind,
};

use super::misrepresentation::MoralDissemblance;

/// Iconic maxim of Spirit Certain of Itself (`VI.272 [M395]`).
pub const FREEDOM_KNOWLEDGE_AS_SUBSTANCE: &str =
    "In knowing itself to be free, such consciousness is free absolutely; and precisely this \
     knowledge of its freedom comprises its substance and purpose and sole content.";

/// The second postulate's formula uniting sensuality with pure duty (`VI.282 [M399]`).
pub const SENSUALITY_CONFORMITY_PROPOSITION: &str = "sensuality must conform to morality";

/// First antinomial proposition of the Moral World-View (`VI.299 [M403–M404]`).
pub const PROPOSITION_ONE_MORAL_REALITY: &str = "There is actual moral self-consciousness.";

/// Second antinomial proposition of the Moral World-View (`VI.300 [M404]`).
pub const PROPOSITION_TWO_NO_MORAL_REALITY: &str =
    "There is no actual self-consciousness that's morally complete — there is no such thing as \
     moral reality.";

/// Third synthetic proposition of the Moral World-View (`VI.301–303 [M404–M405]`).
pub const PROPOSITION_THREE_BEYOND_SYNTHESIS: &str =
    "Complete morality exists beyond actual self-consciousness in imaginative representation, \
     yet ought to be actual.";

/// Retrospective contrast situating **Spirit Certain of Itself** (`VI.270–271 [M395]`)
/// against Spirit's two prior worlds: Ethical Life (`VI.A`) and Culture/Faith (`VI.B`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfCertaintyLineage {
    /// Unlike ethical consciousness, moral Spirit is not limited to one-sided
    /// `'character'` that adheres to one law while failing to know its other side (`VI.271`).
    pub transcends_onesided_ethical_character: bool,
    /// Unlike self-cultivating and believing consciousness, it achieves universality
    /// neither via estrangement/conflictedness nor by flight from reality (`VI.271`).
    pub mediates_without_estrangement_or_flight: bool,
    /// Opposition between certainty of self and certainty of object has vanished
    /// not only *for us*, but *for such self-consciousness itself* (`VI.270`).
    pub subject_object_opposition_mastered_for_itself: bool,
}

/// **VI.C Introduction — Spirit Certain of Itself** (`VI.270–272`, `[M395]`):
/// knowing itself as substance, directly present to itself and thoroughly
/// mediated through the total negation of Absolute Freedom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritCertainOfItself {
    /// Preserved legal-status and ethical-substance lineage from `VI.A` and `VI.B`.
    pub legal_status: Moment<LegalStatusOutcome>,
    /// Preserved pure self-certain will emerging from the Terror (`VI.269`).
    pub self_certain_will: Moment<FuerSich<String>>,
    /// Knowing adequate to its truth as pure being refined by total negation (`VI.271`).
    pub knowing_as_substance: AnUndFuerSich<String>,
    /// Structural comparison with Spirit's prior two worlds (`VI.270–271`).
    pub lineage: SelfCertaintyLineage,
    /// Maxim capturing knowledge of freedom as sole substance, purpose, and content (`VI.272`).
    pub freedom_substance_maxim: &'static str,
}

impl SpiritCertainOfItself {
    /// Receives the handoff from **VI.B.3 Total Freedom and Terror** (`VI.269 -> VI.270`)
    /// by move, inaugurating Spirit's third world: **Morality** (*die Moralität*).
    pub fn emerge_from_absolute_freedom(
        input: AbsoluteFreedomOutcome,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let lineage = SelfCertaintyLineage {
            transcends_onesided_ethical_character: true,
            mediates_without_estrangement_or_flight: true,
            subject_object_opposition_mastered_for_itself: true,
        };

        let knowing_as_substance = AnUndFuerSich::new(format!(
            "Pure knowing as substance itself — direct self-presence mediated through total \
             negation (refined from: {})",
            input.moral_self_certain_will.explicit()
        ));

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 270, 272, 395, 395),
            TransitionKind::Recollection,
            "VI.C Spirit Certain of Itself (Der seiner selbst gewisse Geist)",
            "Knowing is wholly adequate to its truth; all objectivity has withdrawn into the \
             knowing will, and knowledge of freedom is its sole substance, purpose, and content.",
            "Closed entirely upon itself in pure duty, moral self-consciousness still bears a \
             negative conceptual relation to otherness — releasing Nature into an autonomous, \
             indifferent realm over against duty.",
            "Emergence of VI.C.a The Moral World-View interconnecting pure duty and independent \
             Nature.",
        );

        Self {
            legal_status: input.legal_status,
            self_certain_will: Moment::preserve(
                "AbsoluteFreedomSelfCertainWill",
                input.moral_self_certain_will,
            ),
            knowing_as_substance,
            lineage,
            freedom_substance_maxim: FREEDOM_KNOWLEDGE_AS_SUBSTANCE,
        }
    }

    /// Returns `true` when knowing itself to be free constitutes Spirit's sole
    /// substance, purpose, and content (`VI.272`).
    pub fn knows_freedom_as_sole_content(&self) -> bool {
        self.lineage.subject_object_opposition_mastered_for_itself
            && self.lineage.transcends_onesided_ethical_character
            && self.lineage.mediates_without_estrangement_or_flight
    }

    /// Consumes immediate self-certainty and enters **VI.C.a The Moral World-View**
    /// (`VI.273–303`), where pure duty confronts the autonomous realm of Nature.
    pub fn open_moral_worldview(self, trace: &mut PhenomenologicalTrace) -> MoralWorldView {
        MoralWorldView::construct(self, trace)
    }
}

/// The autonomous realm of external Nature released by pure duty's complete
/// disengagement from otherness (`VI.273–274 [M396]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutonomousNature {
    /// Nature has laws and workings intrinsic to itself (`VI.273`).
    pub laws_intrinsic_to_itself: bool,
    /// Nature is as unconcerned with moral consciousness as moral consciousness is with it (`VI.273`).
    pub indifferent_to_morality: bool,
    /// For moral consciousness, Nature carries zero intrinsic moral significance (`VI.273–274`).
    pub has_intrinsic_moral_significance: bool,
    /// Quantitative index illustrating the inverse-freeing law (`VI.273`):
    /// the freer self-consciousness becomes, the freer becomes its negatively complementary object.
    pub complementary_freedom_degree: u8,
}

impl AutonomousNature {
    /// Models Hegel's law of complementary liberation (`VI.273 [M396]`):
    /// *"the freer self-consciousness becomes, the freer becomes this negatively
    /// complementary object of its consciousness."*
    pub const fn release_complementary_to(self_consciousness_freedom_degree: u8) -> Self {
        Self {
            laws_intrinsic_to_itself: true,
            indifferent_to_morality: true,
            has_intrinsic_moral_significance: false,
            complementary_freedom_degree: self_consciousness_freedom_degree,
        }
    }
}

/// The nexus of starkly conflicting presuppositions grounding the Moral
/// World-View (`VI.274–275 [M396]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictingPresuppositions {
    /// Pure duty alone is absolutely essential (`VI.273–274`).
    pub duty_as_sole_essence: FuerSich<&'static str>,
    /// Nature stands over against duty as an autonomous, morally nonessential whole (`VI.273–274`).
    pub autonomous_nature: AnSich<AutonomousNature>,
}

/// Logical status of a Kantian **Postulate** (*Postulat*, `VI.278–279 [M397–M398]`):
/// not casual wishful thinking, yet not actually present — something insisted upon
/// by reason as necessary to exist even though it is only thought.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PostulateStatus {
    /// Demanded by reason as necessary, yet nonactual and projected into a beyond.
    DemandedByReasonNotYetActual,
}

/// Empirical outcome when moral or amoral consciousness acts within indifferent
/// Nature (`VI.276–277 [M396–M397]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalFortuneOutcome {
    /// Whether the acting agent acted from pure duty.
    pub agent_is_moral: bool,
    /// Whether indifferent Nature happened to let the deed turn out well.
    pub nature_let_action_succeed: bool,
    /// Whether moral consciousness experiences grounds for complaint about unfairness (`VI.276`).
    pub grounds_for_moral_complaint: bool,
    /// Whether gratification / happiness of witnessing self-actualization is attained (`VI.277`).
    pub happiness_realized: bool,
    /// Philosophical diagnosis of the experience (`VI.276–277`).
    pub diagnosis: &'static str,
}

/// Evaluates the contingency of fortune in an indifferent Nature (`VI.276–277 [M396–M397]`):
/// an amoral agent may succeed by accident, while a moral agent sees cause for
/// action without guarantee of success or happiness.
pub const fn experience_nature_indifference(
    agent_is_moral: bool,
    nature_cooperates: bool,
) -> NaturalFortuneOutcome {
    match (agent_is_moral, nature_cooperates) {
        (true, false) => NaturalFortuneOutcome {
            agent_is_moral: true,
            nature_let_action_succeed: false,
            grounds_for_moral_complaint: true,
            happiness_realized: false,
            diagnosis: "Incongruity and unfairness: moral consciousness is restricted to pure duty \
                        while denied the sure prospect of seeing its object and itself actualized.",
        },
        (false, true) => NaturalFortuneOutcome {
            agent_is_moral: false,
            nature_let_action_succeed: true,
            grounds_for_moral_complaint: true,
            happiness_realized: true,
            diagnosis: "An amoral consciousness quite by accident accomplishes what it would and \
                        enjoys good fortune, heightening moral consciousness's complaint.",
        },
        (true, true) => NaturalFortuneOutcome {
            agent_is_moral: true,
            nature_let_action_succeed: true,
            grounds_for_moral_complaint: false,
            happiness_realized: true,
            diagnosis: "Contingent alignment: nature happened to let things turn out well, yet \
                        moral consciousness cannot count on this as necessary from nature itself.",
        },
        (false, false) => NaturalFortuneOutcome {
            agent_is_moral: false,
            nature_let_action_succeed: false,
            grounds_for_moral_complaint: false,
            happiness_realized: false,
            diagnosis: "Neither duty nor natural fortune is attained.",
        },
    }
}

/// **First Postulate** (`VI.276–279`, `[M396–M398]`): Harmony of Morality and
/// external Nature — **Happiness** (*Glückseligkeit*) as the substantive content
/// of moral aim and existence as its form, postulated *in itself* (*an sich*) as
/// the ultimate aim of the world (`VI.286`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstPostulateHarmonyWithNature {
    /// Postulated *an sich* (implicit harmony of morality and independent Nature, `VI.286`).
    pub harmony_in_itself: AnSich<&'static str>,
    /// Gratification / happiness cannot be forsworn because actualizing duty includes
    /// individual self-consciousness witnessing its own realization (`VI.277`).
    pub happiness_integral_even_to_disposition: bool,
    /// Substantive content of the aim (`VI.279`).
    pub substantive_content: &'static str,
    /// Objective form of the aim (`VI.279`).
    pub formal_mode: &'static str,
    /// Demanded by reason, yet nonactual (`VI.278–279`).
    pub status: PostulateStatus,
}

impl FirstPostulateHarmonyWithNature {
    /// Establishes the first postulate as demanded by reason (`VI.278–279`).
    pub const fn postulate() -> Self {
        Self {
            harmony_in_itself: AnSich::new(
                "Implicit harmony of morality and external Nature (ultimate aim of the world)",
            ),
            happiness_integral_even_to_disposition: true,
            substantive_content: "Happiness (Glückseligkeit) commensurate with duty fulfilled",
            formal_mode: "Existence as such (actual reality)",
            status: PostulateStatus::DemandedByReasonNotYetActual,
        }
    }
}

/// Candidate ways of relating pure duty and inner **Sensuality** (*Sinnlichkeit* —
/// drives and inclinations) within consciousness itself (`VI.280–282 [M398–M399]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SensualityResolutionAttempt {
    /// Mere original immediate unity of pure thought and sensuality in one individual (`VI.281`).
    OriginalImmediateUnity,
    /// Completely annulling / extinguishing sensuality (`VI.282`).
    AnnulSensualityCompletely,
    /// Tensive unity issuing from known opposition: *"sensuality must conform to morality"* (`VI.281–282`).
    ConformSensualityToMorality,
}

/// Verdict on attempting to resolve the conflict between reason and inner
/// sensuality (`VI.281–282 [M398–M399]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensualityVerdict {
    /// Attempted mode of unification.
    pub attempt: SensualityResolutionAttempt,
    /// Whether this resolution satisfies the Moral World-View's concept of morality.
    pub viable_for_moral_worldview: bool,
    /// Explanation grounded in `VI.281–282`.
    pub rationale: &'static str,
}

/// Inner Nature immanent within moral consciousness itself: **Sensuality**
/// (*Sinnlichkeit*) as drives and inclinations (*Triebe und Neigungen*) having
/// specialized purposes contrasting with pure will (`VI.280–282 [M398–M399]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InnerSensuality {
    /// Drives and inclinations pursue specialized natural purposes (`VI.280`).
    pub has_specialized_natural_purposes: bool,
    /// Sensuality is indispensable as the moment of actualization / reality (`VI.282`).
    pub is_moment_of_actualization: bool,
}

impl InnerSensuality {
    /// Tests a candidate resolution of the conflict between pure duty and sensuality (`VI.281–282`).
    pub const fn evaluate_resolution(attempt: SensualityResolutionAttempt) -> SensualityVerdict {
        match attempt {
            SensualityResolutionAttempt::OriginalImmediateUnity => SensualityVerdict {
                attempt,
                viable_for_moral_worldview: false,
                rationale: "Fails (VI.281): morality is real only in a unity issuing from the \
                            known opposition between pure thought and sensuality, not their \
                            unmediated original coexistence in one individual.",
            },
            SensualityResolutionAttempt::AnnulSensualityCompletely => SensualityVerdict {
                attempt,
                viable_for_moral_worldview: false,
                rationale: "Fails (VI.282): sensuality is itself a moment of the actualization \
                            process — the moment having to do with reality — so annulling it \
                            would abolish moral actualization.",
            },
            SensualityResolutionAttempt::ConformSensualityToMorality => SensualityVerdict {
                attempt,
                viable_for_moral_worldview: true,
                rationale: "Postulated tensive unity (VI.282): 'sensuality must conform to \
                            morality', preserving the mediating opposition indispensable to moral \
                            self-consciousness.",
            },
        }
    }
}

/// Paradox exposed when examining the consummation of the second postulate
/// (`VI.284–285 [M399–M400]`): if harmony were attained, moral consciousness
/// itself vanishes!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsummationParadox {
    /// If sensuality fully conformed to duty, negative opposition would cease and
    /// moral consciousness as actual struggle would vanish (`VI.284`).
    pub moral_consciousness_vanishes_if_attained: bool,
    /// If harmony remains strictly an unaccomplished task, what is unqualifiedly
    /// obligatory appears unrealizable (`VI.285`).
    pub task_must_remain_undone_yet_be_accomplished: bool,
    /// Evasive retreat into *"the dark recesses of infinity"* (*unendlicher Progreß*, `VI.285`).
    pub thrust_into_dark_recesses_of_infinity: bool,
}

/// **Second Postulate** (`VI.280–285`, `[M398–M400]`): Harmony of Morality and
/// inner **Sensuality** (*Sinnlichkeit*), postulated *for itself* (*für sich*)
/// as the ultimate aim of self-conscious existence via **infinite progress**
/// (*unendlicher Progreß*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecondPostulateHarmonyWithSensuality {
    /// Postulated *für sich* (harmony to be brought about by consciousness itself, `VI.283, 286`).
    pub harmony_for_itself: FuerSich<&'static str>,
    /// Immanent natural drives and inclinations (`VI.280–282`).
    pub inner_sensuality: InnerSensuality,
    /// Formula *"sensuality must conform to morality"* (`VI.282`).
    pub conformity_proposition: &'static str,
    /// Consummation deferred *ad infinitum* as a task (*Aufgabe*) that must remain a task (`VI.284–285`).
    pub infinite_progress_paradox: ConsummationParadox,
    /// Postulated rather than actual (`VI.283`).
    pub status: PostulateStatus,
}

impl SecondPostulateHarmonyWithSensuality {
    /// Establishes the second postulate and records its *ad infinitum* deferral (`VI.280–285`).
    pub const fn postulate() -> Self {
        Self {
            harmony_for_itself: FuerSich::new(
                "Self-conscious harmony of morality and sensuous will (ultimate aim of \
                 self-consciousness)",
            ),
            inner_sensuality: InnerSensuality {
                has_specialized_natural_purposes: true,
                is_moment_of_actualization: true,
            },
            conformity_proposition: SENSUALITY_CONFORMITY_PROPOSITION,
            infinite_progress_paradox: Self::test_if_consummated_now(),
            status: PostulateStatus::DemandedByReasonNotYetActual,
        }
    }

    /// Proves the immanent antinomy of the second postulate (`VI.284–285 [M399–M400]`):
    /// *"when in harmony, morality as consciousness, as what it actually is, vanishes —
    /// just as in moral consciousness, in its being what it actually is, its harmoniousness
    /// vanishes."*
    pub const fn test_if_consummated_now() -> ConsummationParadox {
        ConsummationParadox {
            moral_consciousness_vanishes_if_attained: true,
            task_must_remain_undone_yet_be_accomplished: true,
            thrust_into_dark_recesses_of_infinity: true,
        }
    }
}

/// The mediating middle term between Postulate 1 (*an sich*) and Postulate 2
/// (*für sich*): **Efficacious Action** (*das Handeln*) confronting a complex
/// actual case (*mannigfaltigen Fall*) and generating manifold specific duties
/// (`VI.286–288 [M400–M401]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EfficaciousAction {
    /// Engaging a complex concrete case splits simple pure duty into manifold duties (`VI.287`).
    pub engages_complex_case: bool,
    /// Multiplicity of concrete moral laws generated by concrete actuality (`VI.287–288`).
    pub manifold_specific_duties: Vec<&'static str>,
    /// Contrary formal modes of moral efficacy: morally knowledgeable vs. non-knowledgeable (`VI.287`).
    pub splits_into_knowledgeable_and_unknowledgeable: bool,
}

/// Self-assessment of the actuality-oriented human moral agent once sacred duty
/// is consigned to the Holy Moral Lawgiver (`VI.292–294 [M401–M403]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImperfectAgentStatus {
    /// Knowledge and motivation are assessed as imperfect and contingency-ridden (`VI.293`).
    pub contingent_knowledge_and_motivation: bool,
    /// Volition and purposes are tainted with sensuality (`VI.293`).
    pub volition_tainted_with_sensuality: bool,
    /// Owing to unworthiness, happiness cannot be demanded as due — only hoped for
    /// as a gratuitous **gift of grace** (*Gnade*, `VI.293`).
    pub happiness_hoped_for_only_as_grace: bool,
    /// Yet in pure thinking/willing it deems itself complete in principle (`VI.294`).
    pub deems_self_complete_in_pure_thought: bool,
}

/// **Third Postulate** (`VI.286–295`, `[M400–M403]`): Another moral consciousness
/// postulated as **Holy Moral Lawgiver** (*heiliger Gesetzgeber*) and **World's
/// Lord and Master** (*Herr und Beherrscher der Welt*) who sanctifies the
/// multiplicity of concrete duties and distributes happiness according to worthiness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThirdPostulateHolyLawgiver {
    /// Sanctifies the many concrete duties as duties, uniting universal form and
    /// particular content (`VI.288–290`).
    pub sanctifies_multiplicity_of_duties: bool,
    /// World's lord and master harmonizing morality and happiness (`VI.291`).
    pub lord_and_master_of_world: bool,
    /// Acts as mediator between specific duties and pure duty (`VI.291`).
    pub mediates_specific_and_pure_duty: bool,
    /// Pure duty is relocated outside the acting individual, becoming only indirectly
    /// sacrosanct for him (`VI.292`).
    pub pure_duty_relocated_outside_agent: bool,
    /// Resulting self-devaluation of actual moral consciousness (`VI.293–294`).
    pub agent_status: ImperfectAgentStatus,
    /// Postulated beyond actual reality, where morally imperfect knowing/willing counts
    /// as perfect (`VI.294–295`).
    pub status: PostulateStatus,
}

impl ThirdPostulateHolyLawgiver {
    /// Closes the syllogism of Postulate 1, Efficacious Action, and Postulate 2
    /// (`VI.286–295`), producing the Third Postulate of the Holy Moral Lawgiver.
    pub fn arise_from_action_syllogism(
        syllogism: Syllogism<
            FirstPostulateHarmonyWithNature,
            EfficaciousAction,
            SecondPostulateHarmonyWithSensuality,
        >,
    ) -> (
        FirstPostulateHarmonyWithNature,
        EfficaciousAction,
        SecondPostulateHarmonyWithSensuality,
        Self,
    ) {
        syllogism.mediate(|p1, action, p2| {
            let p3 = Self {
                sanctifies_multiplicity_of_duties: !action.manifold_specific_duties.is_empty(),
                lord_and_master_of_world: true,
                mediates_specific_and_pure_duty: true,
                pure_duty_relocated_outside_agent: true,
                agent_status: ImperfectAgentStatus {
                    contingent_knowledge_and_motivation: true,
                    volition_tainted_with_sensuality: true,
                    happiness_hoped_for_only_as_grace: true,
                    deems_self_complete_in_pure_thought: true,
                },
                status: PostulateStatus::DemandedByReasonNotYetActual,
            };
            (p1, action, p2, p3)
        })
    }
}

/// Formal representational structure (*Vorstellung*) and the three antinomial
/// propositions rounding out **VI.C.a The Moral World-View** (`VI.296–303 [M403–M405]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralWorldViewTriad {
    /// *"What it's doing is just thinking, not comprehending"* (`VI.296`).
    pub thinking_not_comprehending: bool,
    /// Union of being and thought in representation amounts to something *imaginary* (`VI.297`).
    pub object_is_imaginary_representation: bool,
    /// Proposition 1 (`VI.299`): actual moral self-consciousness exists.
    pub proposition_one: &'static str,
    /// Proposition 2 (`VI.300`): no actual self-consciousness is morally complete.
    pub proposition_two: &'static str,
    /// Proposition 3 (`VI.301–303`): synthetic unity in a Beyond where duty and reality
    /// merely trade roles in representation.
    pub proposition_three_synthesis: &'static str,
    /// Duty and self-conscious reality change roles merely in representation (`VI.302–303`).
    pub moments_trade_roles_in_representation: bool,
}

impl MoralWorldViewTriad {
    /// Constructs the formal antinomial triad of `VI.296–303`.
    pub const fn articulate() -> Self {
        Self {
            thinking_not_comprehending: true,
            object_is_imaginary_representation: true,
            proposition_one: PROPOSITION_ONE_MORAL_REALITY,
            proposition_two: PROPOSITION_TWO_NO_MORAL_REALITY,
            proposition_three_synthesis: PROPOSITION_THREE_BEYOND_SYNTHESIS,
            moments_trade_roles_in_representation: true,
        }
    }
}

/// Explicit certainty claimed by the Moral World-View (`VI.273–295`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralWorldViewCertainty {
    /// Pure duty is the sole absolute essence (`VI.273`).
    pub pure_duty_is_absolute_essence: bool,
    /// Nature (external and internal) is independent yet postulated to harmonize with duty (`VI.274–285`).
    pub harmony_postulated_beyond_actuality: bool,
    /// Sacredness of concrete duties and distribution of happiness belong to the Holy Lawgiver (`VI.288–294`).
    pub holy_lawgiver_guarantees_moral_order: bool,
}

/// Immanent contradiction revealed when testing the Moral World-View by its own
/// criterion (`VI.296–303 [M403–M405]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralWorldViewContradiction {
    /// Claims actual moral self-consciousness exists (Prop 1) yet denies any actual
    /// self-consciousness is morally complete (Prop 2) (`VI.299–300`).
    pub asserts_and_denies_moral_reality: bool,
    /// Consciousness itself engenders the moral object yet casts it outside itself into
    /// an imaginary beyond (`VI.297, 303–304`).
    pub projects_own_concept_into_imaginary_beyond: bool,
    /// Duty and actuality are left unintegrated, merely trading roles in representation (`VI.296, 302`).
    pub uncomprehended_role_swapping: bool,
}

impl fmt::Display for MoralWorldViewContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Moral World-View Antinomy (VI.296–303 [M403–M405]): simultaneously asserts actual \
             moral self-consciousness and denies any moral reality, projecting its own concept \
             into an imaginary beyond where duty and actuality trade roles without comprehension."
        )
    }
}

/// **VI.C.a The Moral World-View** (*Die moralische Weltanschauung*, `VI.273–303`,
/// `[M395–M405]`): Kant's system of pure duty, autonomous Nature, and the three
/// postulates of practical reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralWorldView {
    /// Preserved Spirit Certain of Itself (`VI.270–272`).
    pub spirit_certainty: Moment<SpiritCertainOfItself>,
    /// Conflicting presuppositions: pure duty vs. autonomous indifferent Nature (`VI.273–275`).
    pub presuppositions: ConflictingPresuppositions,
    /// Postulate 1: Harmony of Morality and External Nature / Happiness (`VI.276–279`).
    pub postulate_one: FirstPostulateHarmonyWithNature,
    /// Efficacious action mediating Postulates 1 and 2 (`VI.286–287`).
    pub action_mediation: EfficaciousAction,
    /// Postulate 2: Harmony of Morality and Inner Sensuality / Infinite Progress (`VI.280–285`).
    pub postulate_two: SecondPostulateHarmonyWithSensuality,
    /// Postulate 3: The Holy Moral Lawgiver, Multiplicity of Duties & Grace (`VI.288–295`).
    pub postulate_three: ThirdPostulateHolyLawgiver,
    /// Formal representational structure and three antinomial propositions (`VI.296–303`).
    pub antinomial_triad: MoralWorldViewTriad,
    /// Explicit certainty held by the Moral World-View.
    certainty: MoralWorldViewCertainty,
}

impl MoralWorldView {
    /// Constructs the fully articulated Moral World-View from [`SpiritCertainOfItself`]
    /// (`VI.273–303`), logging the emergence of autonomous Nature and the three postulates.
    pub fn construct(
        spirit: SpiritCertainOfItself,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let nature = AutonomousNature::release_complementary_to(10);
        let presuppositions = ConflictingPresuppositions {
            duty_as_sole_essence: FuerSich::new("Pure duty as absolute essence"),
            autonomous_nature: AnSich::new(nature),
        };

        let p1 = FirstPostulateHarmonyWithNature::postulate();
        let p2 = SecondPostulateHarmonyWithSensuality::postulate();
        let action = EfficaciousAction {
            engages_complex_case: true,
            manifold_specific_duties: vec![
                "Duty to preserve life and family",
                "Duty to tell the truth in complex circumstances",
                "Duty to promote universal welfare",
            ],
            splits_into_knowledgeable_and_unknowledgeable: true,
        };

        let syllogism = Syllogism::new(p1, action, p2);
        let (postulate_one, action_mediation, postulate_two, postulate_three) =
            ThirdPostulateHolyLawgiver::arise_from_action_syllogism(syllogism);
        let antinomial_triad = MoralWorldViewTriad::articulate();

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 273, 279, 395, 398),
            TransitionKind::Externalization,
            "VI.C.a Postulate 1: Pure Duty, Autonomous Nature, and Happiness",
            "Duty is the sole absolute essence; indifferent Nature stands free outside it, yet \
             reason postulates the harmony of morality and happiness (Glückseligkeit) in itself.",
            "Experience reveals nature's indifference — the moral agent may fare poorly while the \
             amoral thrives — yet moral actualization cannot forswear the gratification of seeing \
             itself realized.",
            "Postulate 1: harmony of morality and external Nature demanded as necessary yet \
             postponed to a beyond.",
        );

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 280, 285, 398, 400),
            TransitionKind::Critique,
            "VI.C.a Postulate 2: Inner Sensuality and Infinite Progress",
            "Sensuality (drives and inclinations) within consciousness must conform to morality \
             through continual moral progress toward perfection.",
            "Were harmony ever attained, the negative struggle constituting moral consciousness \
             would vanish; thus consummation is thrust into the dark recesses of infinity as a \
             task that must remain undone yet be accomplished.",
            "Postulate 2: infinite progress (unendlicher Progreß) suspending morality in permanent \
             incompletion.",
        );

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 286, 295, 400, 403),
            TransitionKind::Externalization,
            "VI.C.a Postulate 3: The Holy Moral Lawgiver and Grace",
            "Concrete action encounters manifold duties; another holy consciousness — lord and \
             master of the world — sanctifies specific duties and apportions happiness according \
             to worthiness.",
            "Relocating sacred duty into a Holy Lawgiver degrades the acting self into an \
             imperfect, sensuously tainted agent unworthy of happiness except as a gratuitous gift \
             of grace (Gnade).",
            "Postulate 3: complete morality consigned to an idealized other beyond actual reality.",
        );

        Self {
            spirit_certainty: Moment::preserve("SpiritCertainOfItself", spirit),
            presuppositions,
            postulate_one,
            action_mediation,
            postulate_two,
            postulate_three,
            antinomial_triad,
            certainty: MoralWorldViewCertainty {
                pure_duty_is_absolute_essence: true,
                harmony_postulated_beyond_actuality: true,
                holy_lawgiver_guarantees_moral_order: true,
            },
        }
    }
}

impl DeterminateNegation for MoralWorldView {
    type Negated = MoralDissemblance;

    fn determinate_negate(self) -> Self::Negated {
        MoralDissemblance::unmask_worldview(self)
    }
}

impl Sublate<MoralDissemblance> for MoralWorldView {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> MoralDissemblance {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for MoralWorldView {
    const NAME: &'static str = "VI.C.a The Moral World-View (Die moralische Weltanschauung)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 273, 303, 395, 405);

    type Certainty = MoralWorldViewCertainty;
    type Truth = MoralWorldViewTriad;
    type Contradiction = MoralWorldViewContradiction;
    type Next = MoralDissemblance;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let triad = &self.antinomial_triad;
        if triad.thinking_not_comprehending
            && triad.object_is_imaginary_representation
            && triad.moments_trade_roles_in_representation
        {
            Comparison::Contradiction(MoralWorldViewContradiction {
                asserts_and_denies_moral_reality: true,
                projects_own_concept_into_imaginary_beyond: true,
                uncomprehended_role_swapping: true,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("Unexpected correspondence"),
        };

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 296, 303, 403, 405),
            TransitionKind::Reversal,
            Self::NAME,
            "Three postulates harmonize pure duty with nature, sensuality, and concrete duties \
             via a Holy Lawgiver beyond actuality.",
            contradiction,
            "The representational shuffling of conflicting propositions exposes itself as \
             conscious bad-faith shifting: VI.C.b Misrepresentation (Die Verstellung).",
        );

        self.determinate_negate()
    }
}

/// Returns exact contiguous [`SectionCoverage`] entries for `VI.270–303`
/// (`[M395–M405]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.C Introduction: Spirit Certain of Itself — Knowing as Substance",
            rust_module: "morality::moral_worldview",
            citation: Citation::new(BookPart::Ch6Spirit, 270, 272, 395, 395),
            core_concepts: &[
                "Spirit Certain of Itself",
                "Knowing as Substance",
                "Freedom as Sole Substance and Content",
                "Contrast with Ethical Character and Cultural Estrangement",
            ],
        },
        SectionCoverage {
            heading: "VI.C.a Pure Duty vs. Autonomous Indifferent Nature",
            rust_module: "morality::moral_worldview",
            citation: Citation::new(BookPart::Ch6Spirit, 273, 275, 395, 396),
            core_concepts: &[
                "Moral World-View",
                "Pure Duty as Absolute Essence",
                "Autonomous Indifferent Nature",
                "Conflicting Presuppositions",
            ],
        },
        SectionCoverage {
            heading: "VI.C.a Postulate 1: Harmony of Morality and External Nature (Happiness)",
            rust_module: "morality::moral_worldview",
            citation: Citation::new(BookPart::Ch6Spirit, 276, 279, 396, 398),
            core_concepts: &[
                "Postulate of Practical Reason",
                "Harmony of Morality and Happiness (Glückseligkeit)",
                "Gratification Integral to Actualization",
                "Harmony In-Itself (An sich)",
            ],
        },
        SectionCoverage {
            heading: "VI.C.a Postulate 2: Harmony of Morality and Inner Sensuality (Infinite Progress)",
            rust_module: "morality::moral_worldview",
            citation: Citation::new(BookPart::Ch6Spirit, 280, 285, 398, 400),
            core_concepts: &[
                "Sensuality (Sinnlichkeit)",
                "Drives and Inclinations",
                "Tensive Unity of Reason and Sensuality",
                "Infinite Progress (Unendlicher Progreß)",
                "Task (Aufgabe) Thrust into Infinity",
            ],
        },
        SectionCoverage {
            heading: "VI.C.a Postulate 3: Action, Multiplicity of Duties, Holy Moral Lawgiver & Grace",
            rust_module: "morality::moral_worldview",
            citation: Citation::new(BookPart::Ch6Spirit, 286, 295, 400, 403),
            core_concepts: &[
                "Efficacious Action Mediating Both Postulates",
                "Multiplicity of Concrete Duties",
                "Holy Moral Lawgiver (Heiliger Gesetzgeber)",
                "Lord and Master of the World",
                "Imperfect Agent and Happiness as Grace (Gnade)",
            ],
        },
        SectionCoverage {
            heading: "VI.C.a Representational Form and the Three Antinomial Propositions",
            rust_module: "morality::moral_worldview",
            citation: Citation::new(BookPart::Ch6Spirit, 296, 303, 403, 405),
            core_concepts: &[
                "Thinking Not Comprehending",
                "Imaginary Representation (Vorstellung)",
                "Three Antinomial Propositions",
                "Role-Swapping of Duty and Reality",
            ],
        },
    ]
}

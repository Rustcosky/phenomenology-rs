//! **VI.C. Spirit Certain of Itself: Morality, Misrepresentation, and Conscience /
//! The Beautiful Soul / Evil and Its Forgiveness** (`VI.270–396`, `[M395–M443]`).
//!
//! Translates the culminating movement of Chapter VI (*Spirit / Geist*) from the
//! Fuss & Dobbins (2019) translation with Felix Meiner pagination into an
//! executable, move-checked typestate dialectic across three submodules:
//!
//! 1. [`moral_worldview`] (`VI.270–303`, `[M395–M405]`): **VI.C Intro & VI.C.a
//!    The Moral World-View** (*Die moralische Weltanschauung*, Kant's ethics) —
//!    knowing as substance and freedom as sole content, autonomous indifferent
//!    Nature, **Postulate 1** (harmony of morality and happiness *an sich*),
//!    **Postulate 2** (harmony of morality and inner sensuality *für sich* via
//!    infinite progress), **Postulate 3** (action mediating manifold duties into
//!    the **Holy Moral Lawgiver** and happiness as **Grace**), and the three
//!    antinomial representational propositions.
//! 2. [`misrepresentation`] (`VI.304–327`, `[M405–M415]`): **VI.C.b
//!    Misrepresentation / Dissemblance** (*Die Verstellung*) — Hegel's immanent
//!    exposure of the **"whole nest" of thoughtless contradictions**: action
//!    realizes harmony now while the **Highest Good** abolishes action;
//!    sensuality is action's organ, infinite progress is *regression* misapplying
//!    quantity to indivisible duty, and resentment toward the thriving is **envy
//!    masquerading as morality** (contrasted with comradery / *Freundschaft*);
//!    autonomy and struggle-less holiness refute the **Holy Moral Lawgiver**;
//!    verbal collapse drives pure moral consciousness in horror at hypocrisy
//!    into **Conscience**.
//! 3. [`conscience_forgiveness`] (`VI.328–396`, `[M415–M443]`): **VI.C.c
//!    Conscience; The Beautiful Soul; Evil and Its Forgiveness** (*Das Gewissen,
//!    die schöne Seele, das Böse und seine Verzeihung*) — Conscience as Spirit's
//!    third self elevating *die Sache selbst* to Subject, infinitely ramifying
//!    circumstances, capricious reinterpretation (imposture, injustice,
//!    cowardice), majesty of absolute autarchy, **Speech** (*Sprache*) as the
//!    medium of recognition, **The Beautiful Soul** (*die schöne Seele*)
//!    dissolving like a wisp of smoke, collision of **Acting** vs. **Judging
//!    Consciousness** (**Moral Valet** / *Kammerdiener*), **Confession**
//!    (*"This I am"*), **The Hard Heart** (*hartes Herz*) and derangement, the
//!    **Breaking of the Hard Heart** (*"When spirit's wounds heal, they leave no
//!    lasting scars"*), mutual **Forgiveness**, and the **Reconciliatory "Yes!"**
//!    (*das versöhnende Ja*), handing [`ReconciledSpirit`] directly to
//!    **Chapter VII: Religion**.

pub mod conscience_forgiveness;
pub mod misrepresentation;
pub mod moral_worldview;

pub use conscience_forgiveness::{
    ABSOLUTE_AUTARCHY_FORMULA, AbidingConcernSubject, ActingConsciousness,
    ActingVsJudgingCollision, BEAUTIFUL_SOUL_DISSOLUTION_IMAGE, BeautifulSoul,
    BeautifulSoulCertainty, BeautifulSoulVoidContradiction, BreakingOfHardHeartAndForgiveness,
    CONFESSION_UTTERANCE, CollisionCertainty, CommonGoodVsIndividualDutyAudit,
    ConcreteConscience, ConcreteDeedAspect, Confession, ConfessionAndHardHeart,
    ConscienceArbitrarinessContradiction, ConscienceCertainty, ConscientiousReinterpretationCase,
    ConscientiousVerdict, DeedRecognitionGap, DoggedJudgmentBackfire, DreadOfDefilement,
    EvilSelfAdmission, ExhaustiveWeighingVerdict, HardHeartCertainty, HardHeartContradiction,
    HardHeartRebuff, HypocrisyMaskRefutation, JudgeHypocrisyVerdict, JudgingConsciousness,
    LAW_FOR_SAKE_OF_SELF_MAXIM, MoralGeniusAndDivineService, MoralisticDerangement,
    MutualHypocrisyContradiction, RECONCILIATORY_YES_DEITY, RamifyingCircumstances,
    ReconciliatoryYes, SPOKEN_CONVICTION_ASSURANCE, SincerityScrupleDismissal, SpiritSelfDiagnosis,
    SpiritSelfForm, SpiritSpeechEpoch, SpiritSpeechProfile, SpokenConviction, VALET_APHORISM,
    ValetReduction, WOUNDS_WITHOUT_SCARS,
};
pub use misrepresentation::{
    ActionAndHighestGoodCritique, DissemblanceCertainty, DissemblanceCollapse, DissemblanceShift,
    ENVY_MASQUERADING_AS_MORALITY, EnvyDiagnosis, GroundOfWishingFortune,
    HIGHEST_GOOD_PARADOX_MAXIM, HighestGoodActionVerdict, HolyBeingMoralityVerdict,
    HolyLawgiverCritique, MoralDissemblance, MoralProgressRefutation,
    SensualityProgressAndEnvyCritique, WHOLE_NEST_OF_CONTRADICTIONS, WholeNestOfContradictions,
};
pub use moral_worldview::{
    AutonomousNature, ConflictingPresuppositions, ConsummationParadox, EfficaciousAction,
    FREEDOM_KNOWLEDGE_AS_SUBSTANCE, FirstPostulateHarmonyWithNature, ImperfectAgentStatus,
    InnerSensuality, MoralWorldView, MoralWorldViewCertainty, MoralWorldViewContradiction,
    MoralWorldViewTriad, NaturalFortuneOutcome, PROPOSITION_ONE_MORAL_REALITY,
    PROPOSITION_THREE_BEYOND_SYNTHESIS, PROPOSITION_TWO_NO_MORAL_REALITY, PostulateStatus,
    SENSUALITY_CONFORMITY_PROPOSITION, SecondPostulateHarmonyWithSensuality, SelfCertaintyLineage,
    SensualityResolutionAttempt, SensualityVerdict, SpiritCertainOfItself,
    ThirdPostulateHolyLawgiver, experience_nature_indifference,
};

use dialectic::{
    AbsoluteFreedomOutcome, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage,
    ShapeOfConsciousness,
};

/// Executes the complete dialectical movement of **VI.C Spirit Certain of Itself:
/// Morality, Misrepresentation, and Conscience / The Beautiful Soul / Evil & Its
/// Forgiveness** (`VI.270–396`, `[M395–M443]`), transforming
/// [`AbsoluteFreedomOutcome`] into [`ReconciledSpirit`] via move-enforced
/// *Aufhebung*.
pub fn run(
    input: AbsoluteFreedomOutcome,
    trace: &mut PhenomenologicalTrace,
) -> ReconciledSpirit {
    let spirit_certain = SpiritCertainOfItself::emerge_from_absolute_freedom(input, trace);
    let worldview = spirit_certain.open_moral_worldview(trace);
    let dissemblance = worldview.experience(trace);
    let conscience = dissemblance.experience(trace);
    let beautiful_soul = conscience.experience(trace);
    let collision = beautiful_soul.experience(trace);
    let confession = collision.experience(trace);
    confession.experience(trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.270–396` (`[M395–M443]`)
/// with 100% contiguous paragraph coverage and zero gaps.
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = moral_worldview::sections();
    all.extend(misrepresentation::sections());
    all.extend(conscience_forgiveness::sections());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, EthicalSubstance, FuerSich,
        InfinityAndSelfRelation, LegalStatusOutcome, MediatedUniversalThis, MethodOfExperience,
        Moment, PhenomenologicalTrace, PrefaceResult, RationalCertainty, ShapeOfConsciousness,
        UnconditionedUniversal,
    };

    /// Builds a realistic Chapter V [`EthicalSubstance`] fixture for end-to-end tests.
    fn sample_ethical_substance() -> EthicalSubstance {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve(
                "TruthIsTheWhole",
                "Substance is equally Subject".to_string(),
            )],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("MethodOfExperience", method),
            universal_now: "Mediated Now".to_string(),
            universal_here: "Mediated Here".to_string(),
            universal_i: "Universal I".to_string(),
            negated_immediacy: AnSich::new("Immediate This".to_string()),
        };
        let perception = UnconditionedUniversal {
            sense_truth: Moment::preserve("SenseCertainty", sense),
            unified_properties: vec!["One".to_string(), "Also".to_string()],
            being_for_self_and_other_united: AnUndFuerSich::new(
                "Unconditioned universal".to_string(),
            ),
        };
        let understanding = InfinityAndSelfRelation {
            perceptual_truth: Moment::preserve("Perception", perception),
            law_of_inversion_grasped: true,
            curtain_drawn_back: true,
            infinite_self_distinction: FuerSich::new("Self-repelling infinity".to_string()),
        };
        let rational = RationalCertainty {
            understanding_truth: Moment::preserve("Understanding", understanding),
            labor_formed_selfhood: true,
            singular_will_surrendered: true,
            category_certainty_of_all_reality: FuerSich::new(
                "Certainty of being all reality".to_string(),
            ),
        };

        EthicalSubstance {
            rational_certainty: Moment::preserve("RationalCertainty", rational),
            infinite_judgment_sublated: true,
            formal_law_testing_overcome: true,
            living_ethical_substance: AnUndFuerSich::new(
                "Immediate ethical substance of a people".to_string(),
            ),
        }
    }

    /// Builds a realistic [`AbsoluteFreedomOutcome`] handoff fixture from VI.B.
    fn sample_absolute_freedom_outcome() -> AbsoluteFreedomOutcome {
        let legal = LegalStatusOutcome {
            ethical_substance: Moment::preserve("EthicalSubstance", sample_ethical_substance()),
            atomic_personhood_alienated: true,
            lord_of_the_world_excess: "Titanic capricious excess of the Roman Master of the World"
                .to_string(),
        };
        AbsoluteFreedomOutcome {
            legal_status: Moment::preserve("LegalStatusOutcome", legal),
            terror_dissolved_fixed_masses: true,
            moral_self_certain_will: FuerSich::new(
                "Pure knowing and pure willing of Moral Spirit".to_string(),
            ),
        }
    }

    #[test]
    fn morality_sections_cover_vi_270_to_396_contiguously_with_zero_gaps() {
        let secs = sections();
        assert!(!secs.is_empty());

        let mut covered = vec![0usize; 397];
        let mut expected_next_start = 270u16;
        let mut prev_meiner_end = 395u16;

        for sec in &secs {
            assert_eq!(sec.citation.part, BookPart::Ch6Spirit);
            assert_eq!(
                sec.citation.para_start, expected_next_start,
                "Gap or overlap before section '{}'",
                sec.heading
            );
            assert!(sec.citation.para_start <= sec.citation.para_end);
            assert!(
                sec.citation.meiner_start <= sec.citation.meiner_end,
                "Inverted Meiner span in '{}'",
                sec.heading
            );
            assert!(
                sec.citation.meiner_start >= prev_meiner_end,
                "Non-monotonic Meiner start in '{}': expected >= {}, got {}",
                sec.heading,
                prev_meiner_end,
                sec.citation.meiner_start
            );
            assert!(!sec.core_concepts.is_empty());

            for p in sec.citation.para_start..=sec.citation.para_end {
                covered[p as usize] += 1;
            }
            expected_next_start = sec.citation.para_end + 1;
            prev_meiner_end = sec.citation.meiner_end;
        }

        assert_eq!(expected_next_start, 397, "Must terminate cleanly at VI.396");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 395);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 443);

        for (p, count) in covered.iter().enumerate().take(397).skip(270) {
            assert_eq!(
                *count, 1,
                "Paragraph VI.{p} must be covered exactly once, found {count}"
            );
        }
    }

    #[test]
    fn chapter_six_manifest_audit_is_100_percent_complete_across_all_396_paragraphs() {
        let manifest = crate::manifest();
        let audit = manifest.audit();

        assert_eq!(audit.part, BookPart::Ch6Spirit);
        assert_eq!(audit.expected_paragraphs, 396);
        assert_eq!(audit.covered_paragraphs, 396);
        assert!(
            audit.missing_paragraphs.is_empty(),
            "Missing paragraphs in Chapter VI: {:?}",
            audit.missing_paragraphs
        );
        assert!(
            audit.out_of_range_paragraphs.is_empty(),
            "Out-of-range paragraphs in Chapter VI: {:?}",
            audit.out_of_range_paragraphs
        );
        assert!(audit.is_complete());
    }

    #[test]
    fn moral_worldview_postulates_and_antinomial_triad_execute_accurately() {
        let mut trace = PhenomenologicalTrace::new();
        let spirit = SpiritCertainOfItself::emerge_from_absolute_freedom(
            sample_absolute_freedom_outcome(),
            &mut trace,
        );
        assert!(spirit.knows_freedom_as_sole_content());
        assert_eq!(spirit.freedom_substance_maxim, FREEDOM_KNOWLEDGE_AS_SUBSTANCE);

        // Complementary liberation of Nature (VI.273) and indifferent fortune outcomes (VI.276).
        let nature = AutonomousNature::release_complementary_to(10);
        assert_eq!(nature.complementary_freedom_degree, 10);
        assert!(nature.indifferent_to_morality);
        assert!(!nature.has_intrinsic_moral_significance);

        let moral_unfortunate = experience_nature_indifference(true, false);
        assert!(moral_unfortunate.grounds_for_moral_complaint);
        assert!(!moral_unfortunate.happiness_realized);
        let amoral_fortunate = experience_nature_indifference(false, true);
        assert!(amoral_fortunate.grounds_for_moral_complaint);
        assert!(amoral_fortunate.happiness_realized);

        // Inner Sensuality resolution tests (VI.281–282).
        assert!(
            !InnerSensuality::evaluate_resolution(
                SensualityResolutionAttempt::OriginalImmediateUnity
            )
            .viable_for_moral_worldview
        );
        assert!(
            !InnerSensuality::evaluate_resolution(
                SensualityResolutionAttempt::AnnulSensualityCompletely
            )
            .viable_for_moral_worldview
        );
        assert!(
            InnerSensuality::evaluate_resolution(
                SensualityResolutionAttempt::ConformSensualityToMorality
            )
            .viable_for_moral_worldview
        );

        let worldview = spirit.open_moral_worldview(&mut trace);
        assert_eq!(
            worldview.postulate_one.status,
            PostulateStatus::DemandedByReasonNotYetActual
        );
        assert!(worldview.postulate_one.happiness_integral_even_to_disposition);
        assert_eq!(
            worldview.postulate_two.conformity_proposition,
            SENSUALITY_CONFORMITY_PROPOSITION
        );
        assert!(
            worldview
                .postulate_two
                .infinite_progress_paradox
                .moral_consciousness_vanishes_if_attained
        );
        assert!(worldview.postulate_three.sanctifies_multiplicity_of_duties);
        assert!(worldview.postulate_three.lord_and_master_of_world);
        assert!(
            worldview
                .postulate_three
                .agent_status
                .happiness_hoped_for_only_as_grace
        );
        assert_eq!(
            worldview.antinomial_triad.proposition_one,
            PROPOSITION_ONE_MORAL_REALITY
        );
        assert_eq!(
            worldview.antinomial_triad.proposition_two,
            PROPOSITION_TWO_NO_MORAL_REALITY
        );
        assert_eq!(
            worldview.antinomial_triad.proposition_three_synthesis,
            PROPOSITION_THREE_BEYOND_SYNTHESIS
        );
        assert!(worldview.certainty().pure_duty_is_absolute_essence);

        assert!(matches!(
            worldview.examine(),
            Comparison::Contradiction(MoralWorldViewContradiction {
                asserts_and_denies_moral_reality: true,
                projects_own_concept_into_imaginary_beyond: true,
                uncomprehended_role_swapping: true,
            })
        ));
    }

    #[test]
    fn misrepresentation_exposes_highest_good_progress_envy_and_holy_lawgiver() {
        let mut trace = PhenomenologicalTrace::new();
        let spirit = SpiritCertainOfItself::emerge_from_absolute_freedom(
            sample_absolute_freedom_outcome(),
            &mut trace,
        );
        let worldview = spirit.open_moral_worldview(&mut trace);
        let dissemblance = worldview.experience(&mut trace);

        // First cycle: Action & Highest Good paradox (VI.306–312).
        assert!(dissemblance.first_cycle.action_already_realizes_harmony_and_happiness);
        assert_eq!(
            dissemblance.first_cycle.highest_good_verdict,
            HighestGoodActionVerdict::SuperfluousAndViolatesHarmoniousLaw
        );
        assert_eq!(
            dissemblance.first_cycle.paradox_maxim,
            HIGHEST_GOOD_PARADOX_MAXIM
        );
        assert!(dissemblance.first_cycle.shifts.iter().all(|s| !s.is_serious_about_either));

        // Second cycle: Sensuality, Infinite Progress as Regression & Envy (VI.313–317).
        assert!(dissemblance.second_cycle.sensuality_is_organ_of_actualization);
        let prog = SensualityProgressAndEnvyCritique::evaluate_moral_progress(5);
        assert!(prog.is_actually_regression_toward_nullity);
        assert!(prog.quantitative_degrees_inapplicable_to_duty);
        assert!(prog.reduces_to_midway_state_of_amorality);

        let envy = &dissemblance.second_cycle.envy_diagnosis;
        assert_eq!(envy.exposed_motive, GroundOfWishingFortune::EnvyMasqueradingAsMorality);
        assert_eq!(envy.exposed_label, ENVY_MASQUERADING_AS_MORALITY);
        assert_eq!(envy.authentic_ground, GroundOfWishingFortune::ComraderyAndFriendship);

        // Third cycle: Holy Moral Lawgiver unmasked (VI.318–322).
        assert!(!HolyLawgiverCritique::can_external_holy_being_sanctify(false));
        assert!(HolyLawgiverCritique::can_external_holy_being_sanctify(true));
        assert_eq!(
            HolyLawgiverCritique::audit_holy_being_morality(false),
            HolyBeingMoralityVerdict::VitiatedAndLacksMorality
        );
        assert_eq!(
            HolyLawgiverCritique::audit_holy_being_morality(true),
            HolyBeingMoralityVerdict::ImperfectAndImmoral
        );

        // Collapse & horror at hypocrisy (VI.323–327).
        assert!(dissemblance.collapse.separation_recognized_as_hypocrisy);
        assert!(dissemblance.collapse.flees_in_horror_to_pure_conscience);

        assert!(matches!(
            dissemblance.examine(),
            Comparison::Contradiction(WholeNestOfContradictions {
                epithet: WHOLE_NEST_OF_CONTRADICTIONS,
                not_serious_about_any_moment: true,
                all_three_postulates_self_destruct: true,
                exposed_as_hypocrisy: true,
            })
        ));
    }

    #[test]
    fn conscience_speech_beautiful_soul_valet_confession_and_forgiveness_unfold_completely() {
        // Three forms of Spirit's Self (VI.330–331).
        assert!(!SpiritSelfForm::EthicalLegalPerson.diagnose().provides_substantive_content);
        assert!(!SpiritSelfForm::TotalFreedomSelf.diagnose().provides_substantive_content);
        assert!(SpiritSelfForm::ConscienceSelf.diagnose().provides_substantive_content);
        assert!(SpiritSelfForm::ConscienceSelf.diagnose().directly_existent_presence);

        // Evolution of Speech across Spirit (VI.364–365): Moral World-View is mute!
        assert!(SpiritSpeechEpoch::EthicalWorld.profile().is_articulate);
        assert!(SpiritSpeechEpoch::WorldOfCulture.profile().is_articulate);
        assert!(!SpiritSpeechEpoch::MoralWorldView.profile().is_articulate);
        assert!(SpiritSpeechEpoch::Conscience.profile().is_articulate);

        // Hegel's 3 capricious conscientious reinterpretation cases (VI.352–353).
        for case in [
            ConscientiousReinterpretationCase::FinancialSelfAdvancement,
            ConscientiousReinterpretationCase::ViolentSelfAssertion,
            ConscientiousReinterpretationCase::CowardlySelfPreservation,
        ] {
            let verdict = case.interpret_by_conscience();
            assert!(verdict.enjoys_full_subjective_conviction);
            assert!(!verdict.external_label_by_others.is_empty());
        }

        // Step-by-step typestate progression across VI.C.c.
        let mut trace = PhenomenologicalTrace::new();
        let spirit = SpiritCertainOfItself::emerge_from_absolute_freedom(
            sample_absolute_freedom_outcome(),
            &mut trace,
        );
        let worldview = spirit.open_moral_worldview(&mut trace);
        let dissemblance = worldview.experience(&mut trace);
        let conscience = dissemblance.experience(&mut trace);

        assert!(conscience.abiding_concern.elevated_from_predicate_to_subject);
        assert!(!conscience.circumstances.attempt_exhaustive_weighing().exhaustive_weighing_possible);
        assert!(conscience.common_good_audit.cuts_short_utilitarian_calculation);
        assert_eq!(conscience.spoken_conviction.utterance, SPOKEN_CONVICTION_ASSURANCE);
        assert!(
            conscience
                .spoken_conviction
                .scruple_dismissal
                .scruple_meaningless_against_conscience
        );
        assert!(matches!(conscience.examine(), Comparison::Contradiction(_)));

        // Beautiful Soul recoils from concrete action and dissolves like smoke (VI.370–375).
        let beautiful_soul = conscience.experience(&mut trace);
        let dread = beautiful_soul
            .attempt_concrete_action("Intervene in public political conflict")
            .expect_err("Beautiful Soul must recoil in dread from concrete action");
        assert!(dread.lacks_strength_to_externalize);
        assert!(dread.cannot_bear_burden_of_being);
        assert_eq!(dread.narcissistic_effeteness, BEAUTIFUL_SOUL_DISSOLUTION_IMAGE);
        assert!(beautiful_soul.moral_genius.anticipates_religion);
        assert!(matches!(beautiful_soul.examine(), Comparison::Contradiction(_)));

        // Collision of Acting vs. Judging Consciousness & the Moral Valet (VI.376–387).
        let collision = beautiful_soul.experience(&mut trace);
        assert!(!ActingConsciousness::test_mask_of_virtue_excuse().mask_honors_virtue);
        assert!(ActingConsciousness::assert_private_inner_law().directly_admits_being_evil);
        assert!(JudgingConsciousness::inveigh_doggedly_against_evil().concedes_equal_right_to_evil);

        for aspect in [
            ConcreteDeedAspect::ElicitsPublicPraise,
            ConcreteDeedAspect::FulfillsAndElevatesStation,
            ConcreteDeedAspect::YieldsJoyAndSelfEsteem,
        ] {
            let reduction = JudgingConsciousness::play_moral_valet(aspect);
            assert_eq!(reduction.aphorism, VALET_APHORISM);
            assert!(reduction.no_actual_deed_can_elude_valet);
        }
        assert!(collision.judge.hypocrisy_verdict.is_ignoble);
        assert!(collision.judge.hypocrisy_verdict.is_hypocritical);
        assert!(matches!(collision.examine(), Comparison::Contradiction(_)));

        // Confession, Hard Heart, Derangement pathology, Breaking & Forgiveness (VI.388–396).
        let confession_stage = collision.experience(&mut trace);
        assert_eq!(confession_stage.confession.utterance, CONFESSION_UTTERANCE);
        assert!(!confession_stage.confession.is_humiliation_or_self_abasement);
        assert!(confession_stage.hard_heart.tables_turned_judge_in_wrong);
        assert!(confession_stage.hard_heart.forsaken_by_spirit);

        let pathology = confession_stage.hard_heart.simulate_unbroken_persistence();
        assert!(pathology.degenerates_into_derangement);
        assert!(pathology.achieves_only_spiritless_unity_of_sheer_being);
        assert!(matches!(confession_stage.examine(), Comparison::Contradiction(_)));

        let reconciled = confession_stage.experience(&mut trace);
        assert!(reconciled.confession_and_forgiveness_achieved);
        assert_eq!(reconciled.reconciliatory_yes.actual(), RECONCILIATORY_YES_DEITY);
    }

    #[test]
    fn full_morality_pipeline_and_full_chapter_six_pipeline_produce_reconciled_spirit() {
        let original_ethical = sample_ethical_substance();

        // 1. VI.C morality::run directly
        let mut morality_trace = PhenomenologicalTrace::new();
        let outcome_vic = run(sample_absolute_freedom_outcome(), &mut morality_trace);
        assert_eq!(outcome_vic.ethical_truth.get(), &original_ethical);
        assert!(outcome_vic.confession_and_forgiveness_achieved);
        assert!(outcome_vic
            .reconciliatory_yes
            .actual()
            .contains("deity resplendent amidst those who know themselves as pure knowing"));

        let vic_events = morality_trace.events_for(BookPart::Ch6Spirit);
        assert!(
            vic_events.len() >= 12,
            "Expected comprehensive trace across VI.270–396, got {}",
            vic_events.len()
        );
        assert_eq!(vic_events.first().unwrap().citation.para_start, 270);
        assert_eq!(vic_events.last().unwrap().citation.para_end, 396);

        // 2. Full Chapter VI pipeline (VI.A Ethical -> VI.B Culture -> VI.C Morality)
        let mut full_ch6_trace = PhenomenologicalTrace::new();
        let reconciled = crate::run(original_ethical.clone(), &mut full_ch6_trace);
        assert_eq!(reconciled.ethical_truth.get(), &original_ethical);
        assert!(reconciled.confession_and_forgiveness_achieved);
        assert_eq!(reconciled.reconciliatory_yes.actual(), RECONCILIATORY_YES_DEITY);

        let all_events = full_ch6_trace.events_for(BookPart::Ch6Spirit);
        assert_eq!(all_events.first().unwrap().citation.para_start, 1);
        assert_eq!(all_events.last().unwrap().citation.para_end, 396);
    }
}

//! **V.C Individuality That Deems Itself to Be Self-Containedly Real and
//! Realistically Self-Oriented** (*Die Individualität, welche sich an und für
//! sich selbst reell ist*, `V.259–331`, `[M259–M288]`).
//!
//! Translates the culminating division of Chapter V (Fuss & Dobbins 2019,
//! exact span `V.259–331`, Felix Meiner `[M259–M288]`) into move-checked,
//! executable Rust shapes of consciousness:
//!
//! 1. [`intelligent_animals`] (`V.259–303`, `[M259–M277]`): **V.C Intro &
//!    V.C.a A Realm of Intelligent Animals and Deceit: The Abiding Concern**
//!    (*Das geistige Tierreich und der Betrug, oder die Sache selbst*) —
//!    action in broad daylight, original determinative nature, resolving the
//!    circle of action through immediate interest and talent, public
//!    dissolution of the Achievement (*Werk*) into fourfold contingency, the
//!    **fleetingness of fleetingness** yielding **the Abiding Concern**
//!    (*die Sache selbst*), **"straightforwardness"** (*Ehrlichkeit*) and its
//!    four comic dodges, **mutual deception** (*Betrug* — *"like flies to
//!    fresh-poured milk"*), and elevation of *die Sache selbst* into **Spiritual
//!    Substance as Subject** (*"the endeavor of each and all"*).
//! 2. [`lawgiving_reason`] (`V.304–317`, `[M277–M281]`): **V.C.b Reason as
//!    Lawgiver** (*Die gesetzgebende Vernunft*) — *"sound reason"* pronouncing
//!    immediate ethical maxims, immanent refutation of *"Everyone ought to tell
//!    the truth"* and *"Love thy neighbor as thyself"* (contrasted with
//!    judicious beneficence of the State), and collapse into empty **formal
//!    tautology** (*non-contradiction*).
//! 3. [`law_testing_reason`] (`V.318–331`, `[M281–M288]`): **V.C.c Reason That
//!    Puts Laws to the Test** (*Die gesetzprüfende Vernunft*) — testing
//!    **Private Property** vs. **Non-Property / Communism** (all pass abstract
//!    tautology AND all contradict themselves concretely), tyrannical vs.
//!    intellectual outrage, **Sophocles' *Antigone*** (*"the unwritten and
//!    unerring law of the gods"*), refutation of Kant's **Deposit** test, and
//!    transition into **Living Ethical Substance** ([`EthicalSubstance`]).

pub mod intelligent_animals;
pub mod law_testing_reason;
pub mod lawgiving_reason;

use dialectic::{
    ActiveReasonOutcome, EthicalSubstance, PhenomenologicalTrace, SectionCoverage,
    ShapeOfConsciousness,
};

use intelligent_animals::IntelligentAnimalRealm;

/// Executes the complete dialectical movement of **V.C Individuality Real in
/// and for Itself** (`V.259–331`, `[M259–M288]`), transforming
/// [`ActiveReasonOutcome`] into [`EthicalSubstance`] via affine move
/// transitions and recording every reversal in `trace`.
pub fn run(input: ActiveReasonOutcome, trace: &mut PhenomenologicalTrace) -> EthicalSubstance {
    let animals = IntelligentAnimalRealm::enter_from_active_reason(input);
    let lawgiver = animals.experience(trace);
    let law_tester = lawgiver.experience(trace);
    law_tester.experience(trace)
}

/// Returns the complete contiguous paragraph-coverage manifest for **V.C**
/// (`V.259..=331`, `[M259–M288]`).
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = intelligent_animals::sections();
    all.extend(lawgiving_reason::sections());
    all.extend(law_testing_reason::sections());
    all
}

#[cfg(test)]
mod tests {
    use dialectic::{
        ActiveReasonOutcome, AnSich, AnUndFuerSich, BookPart, Comparison, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment,
        ObservationalOutcome, PhenomenologicalTrace, PrefaceResult, RationalCertainty,
        ShapeOfConsciousness, TransitionKind, UnconditionedUniversal,
    };

    use super::intelligent_animals::{
        AnimalElement, DeceptionPosture, IntelligentAnimalRealm, ObjectMode,
        OriginalDeterminativeNature, StraightforwardScenario, play_deception_round,
        straightforward_dodge,
    };
    use super::law_testing_reason::{
        AntigoneEternalLaw, DepositAction, DepositRefutation, EthicalDepositVerdict,
        EthicalOutrage, ExaminationMode, PropertyRegime, RegimeEvaluation,
        evaluate_property_regime,
    };
    use super::lawgiving_reason::{ImmediateEthicalMaxim, MaximTestVerdict};
    use super::{run, sections};

    fn fixture_rational_certainty() -> RationalCertainty {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve("Truth", "The True is the whole".into())],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("Method", method),
            universal_now: "Mediated Now".into(),
            universal_here: "Mediated Here".into(),
            universal_i: "Universal I".into(),
            negated_immediacy: AnSich::new("Sublated This".into()),
        };
        let perception = UnconditionedUniversal {
            sense_truth: Moment::preserve("SenseCertainty", sense),
            unified_properties: vec!["white".into(), "cubical".into()],
            being_for_self_and_other_united: AnUndFuerSich::new("Unconditioned Universal".into()),
        };
        let understanding = InfinityAndSelfRelation {
            perceptual_truth: Moment::preserve("Perception", perception),
            law_of_inversion_grasped: true,
            curtain_drawn_back: true,
            infinite_self_distinction: FuerSich::new("Self-distinguishing Infinity".into()),
        };
        RationalCertainty {
            understanding_truth: Moment::preserve("Understanding", understanding),
            labor_formed_selfhood: true,
            singular_will_surrendered: true,
            category_certainty_of_all_reality: FuerSich::new("All reality".into()),
        }
    }

    fn fixture_active_outcome() -> ActiveReasonOutcome {
        let obs = ObservationalOutcome {
            rational_certainty: Moment::preserve("RationalCertainty", fixture_rational_certainty()),
            infinite_judgment_spirit_is_bone: "The being of Spirit is a bone",
            observation_inverted_into_action: FuerSich::new("Active Self-Actualization".into()),
        };
        ActiveReasonOutcome {
            observational: Moment::preserve("ObservationalOutcome", obs),
            way_of_the_world_vindicated: true,
            individuality_real_for_itself: FuerSich::new(
                "The dynamic of individuality is the actual reality of the universal".into(),
            ),
        }
    }

    #[test]
    fn contiguous_paragraph_coverage_v259_through_v331_with_zero_gaps() {
        let secs = sections();
        assert_eq!(secs.len(), 9);

        let mut expected_next: u16 = 259;
        let mut prev_meiner_start: u16 = 259;

        for sec in &secs {
            assert_eq!(sec.citation.part, BookPart::Ch5Reason);
            assert_eq!(
                sec.citation.para_start, expected_next,
                "Gap or overlap before '{}'",
                sec.heading
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            assert!(sec.citation.meiner_start >= prev_meiner_start);
            assert!(sec.citation.meiner_end >= sec.citation.meiner_start);
            assert!(!sec.core_concepts.is_empty());

            expected_next = sec.citation.para_end + 1;
            prev_meiner_start = sec.citation.meiner_start;
        }

        assert_eq!(expected_next - 1, 331, "V.C must end at V.331 [M288]");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 259);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 288);
    }

    #[test]
    fn full_chapter_five_manifest_audits_331_of_331_paragraphs_contiguously() {
        let manifest = crate::manifest();
        let audit = manifest.audit();

        assert!(
            audit.is_complete(),
            "Chapter V audit failed: missing={:?}, out_of_range={:?}",
            audit.missing_paragraphs,
            audit.out_of_range_paragraphs
        );
        assert_eq!(audit.expected_paragraphs, 331);
        assert_eq!(audit.covered_paragraphs, 331);

        // Also enforce strict contiguity and zero overlap across V.1..=331
        let mut expected_next: u16 = 1;
        let mut prev_meiner_start: u16 = 158;
        for sec in &manifest.sections {
            assert_eq!(
                sec.citation.para_start, expected_next,
                "Overlap or gap across Chapter V at '{}'",
                sec.heading
            );
            assert!(
                sec.citation.meiner_start >= prev_meiner_start,
                "Meiner page regression at '{}'",
                sec.heading
            );
            expected_next = sec.citation.para_end + 1;
            prev_meiner_start = sec.citation.meiner_start;
        }
        assert_eq!(expected_next - 1, 331);
        assert_eq!(manifest.sections.first().unwrap().citation.meiner_start, 158);
        assert_eq!(manifest.sections.last().unwrap().citation.meiner_end, 288);
    }

    #[test]
    fn intelligent_animals_circle_of_action_dodges_and_mutual_deception() {
        let nature_a = OriginalDeterminativeNature::new(
            "Architect",
            AnimalElement::Earth,
            "Spatial design",
            "Civic square",
            "Building a monument",
            95,
        );
        let nature_b = OriginalDeterminativeNature::new(
            "Poet",
            AnimalElement::Air,
            "Lyric verse",
            "Festival",
            "Writing an ode",
            60,
        );

        let work_a = nature_a.act_immediately();
        let work_b = nature_b.act_immediately();
        assert!(work_a.self_delight_achieved);
        let cmp = work_a.compare_with(&work_b);
        assert_eq!(cmp.broader_agent, "Architect");
        assert_eq!(cmp.scope_difference, 35);
        assert!(!cmp.good_vs_bad_applicable);
        assert!(!cmp.exultation_lament_regret_justified);

        assert!(!ObjectMode::PerceptualThing.born_of_self_consciousness());
        assert!(ObjectMode::AbidingConcern.born_of_self_consciousness());

        // All 4 straightforward dodges (V.293-295)
        let d1 = straightforward_dodge(StraightforwardScenario::FailedObjective);
        let d2 = straightforward_dodge(StraightforwardScenario::WorkUndoneByOthers);
        let d3 = straightforward_dodge(StraightforwardScenario::NeverEvenTried);
        let d4 = straightforward_dodge(StraightforwardScenario::UnrelatedWorldEvent);
        assert!(d1.excuse.contains("aspired"));
        assert!(d2.excuse.contains("ears boxed"));
        assert!(d3.excuse.contains("didn't want"));
        assert!(d4.excuse.contains("partisan"));
        assert!(!d1.genuinely_forthright && !d2.genuinely_forthright);

        // Both deception postures (V.298-301)
        let r1 = play_deception_round(DeceptionPosture::ClaimsPureEnterpriseConcern);
        let r2 = play_deception_round(DeceptionPosture::ClaimsPurePrivateDoing);
        assert!(r1.others_counter_move.contains("flies to fresh-poured milk"));
        assert!(r2.hidden_inner_motive.explicit().contains("critic"));
        assert!(r2.exposed_truth.contains("endeavor of each and all"));

        let animals = IntelligentAnimalRealm::enter_from_active_reason(fixture_active_outcome());
        match animals.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.abiding_concern.fleetingness_is_itself_fleeting);
                assert!(c.spiritual_substance.predicate_elevated_to_subject);
            }
            Comparison::Corresponds => panic!("Realm of Intelligent Animals must sublate deception"),
        }
    }

    #[test]
    fn lawgiving_reason_refutes_tell_the_truth_and_love_thy_neighbor() {
        match ImmediateEthicalMaxim::TellTheTruth.scrutinize() {
            MaximTestVerdict::TruthCollapse(c) => {
                assert!(c.violated_own_maxim_in_uttering_it);
                assert!(c.universal_form_contradicts_contingent_content);
                assert!(c.contradicts_initial_sound_reason_premise);
                assert!(c.specific_content_evaporated);
            }
            _ => panic!("Expected TruthCollapse"),
        }

        match ImmediateEthicalMaxim::LoveThyNeighbor.scrutinize() {
            MaximTestVerdict::NeighborLoveCollapse(c) => {
                assert!(c.unintelligent_love_harms_more_than_hatred);
                assert!(c.substantive_beneficence_belongs_to_state);
                assert!(c.private_action_paltry_and_opposing_state_ruinous);
                assert!(c.reduces_to_chance_help_in_need);
                assert!(c.merely_precept_ought_not_effectual_law);
            }
            _ => panic!("Expected NeighborLoveCollapse"),
        }

        let mut trace = PhenomenologicalTrace::new();
        let animals = IntelligentAnimalRealm::enter_from_active_reason(fixture_active_outcome());
        let lawgiver = animals.experience(&mut trace);
        assert!(matches!(lawgiver.examine(), Comparison::Contradiction(_)));
    }

    #[test]
    fn law_testing_reason_refutes_property_tautology_deposit_and_enters_ethical_substance() {
        let regimes = [
            PropertyRegime::PrivateProperty,
            PropertyRegime::NonOwnership,
            PropertyRegime::FirstClaimEntitlement,
            PropertyRegime::CommunalByNeed,
            PropertyRegime::CommunalEqualShares,
        ];

        // V.320: ALL 5 pass formal tautology when abstract
        for &r in &regimes {
            assert!(matches!(
                evaluate_property_regime(r, ExaminationMode::AbstractSimpleSpecification),
                RegimeEvaluation::PassesFormalTautology { .. }
            ));
        }

        // V.321-322: ALL 5 exhibit concrete contradictions when resolved into moments
        for &r in &regimes {
            match evaluate_property_regime(r, ExaminationMode::ConcreteMomentsResolved) {
                RegimeEvaluation::ExhibitsConcreteContradictions { contradictions, .. } => {
                    assert!(!contradictions.is_empty());
                }
                _ => panic!("Expected concrete contradictions for {:?}", r),
            }
        }

        // V.330-331: Deposit test — tautology detects ZERO contradiction even in embezzlement!
        assert!(!DepositRefutation::tautology_detects_contradiction(
            DepositAction::KeepAsOwnByChangingPointOfView
        ));
        assert!(!DepositRefutation::tautology_detects_contradiction(
            DepositAction::GiveOwnAwayAsAnothers
        ));
        assert_eq!(
            DepositRefutation::ethical_substance_verdict(DepositAction::HonorAsAnothersProperty),
            EthicalDepositVerdict::RightBecauseItIsRight
        );
        assert_eq!(
            DepositRefutation::ethical_substance_verdict(
                DepositAction::KeepAsOwnByChangingPointOfView
            ),
            EthicalDepositVerdict::UnethicalPerversion
        );

        // V.327-329: Antigone's unwritten laws
        let antigone = AntigoneEternalLaw::eternal_unwritten();
        assert!(antigone.sophocles_antigone_quote.contains("alive forever"));
        assert!(antigone.mode_of_being.contains("They are"));
        assert_eq!(
            antigone.test_by_singular_inner_light(),
            EthicalDepositVerdict::UnethicalPerversion
        );

        let mut trace = PhenomenologicalTrace::new();
        let animals = IntelligentAnimalRealm::enter_from_active_reason(fixture_active_outcome());
        let lawgiver = animals.experience(&mut trace);
        let tester = lawgiver.experience(&mut trace);
        match tester.examine() {
            Comparison::Contradiction(c) => {
                assert!(matches!(
                    c.tyrannical_outrage,
                    EthicalOutrage::TyrannicalOutrage { .. }
                ));
                assert!(matches!(
                    c.intellectual_outrage,
                    EthicalOutrage::IntellectualOutrage { .. }
                ));
                assert!(!c.tautology_condemns_embezzling_deposit);
            }
            Comparison::Corresponds => panic!("Formal law-testing must collapse"),
        }

        let substance = tester.experience(&mut trace);
        assert!(substance.infinite_judgment_sublated);
        assert!(substance.formal_law_testing_overcome);
        assert!(substance
            .living_ethical_substance
            .actual()
            .contains("Antigone"));
    }

    #[test]
    fn full_chapter_five_end_to_end_pipeline_yields_ethical_substance() {
        let mut trace = PhenomenologicalTrace::new();
        let ethical_substance = crate::run(fixture_rational_certainty(), &mut trace);

        assert!(ethical_substance.infinite_judgment_sublated);
        assert!(ethical_substance.formal_law_testing_overcome);
        assert!(ethical_substance.rational_certainty.get().singular_will_surrendered);
        assert!(ethical_substance
            .living_ethical_substance
            .actual()
            .contains("They are, and nothing more"));

        let events = trace.events_for(BookPart::Ch5Reason);
        assert!(
            events.len() >= 30,
            "Expected rich dialectical trace across V.1-331, got {} events",
            events.len()
        );
        assert_eq!(events.last().unwrap().kind, TransitionKind::Reconciliation);

        // Also test standalone individuality::run
        let mut vc_trace = PhenomenologicalTrace::new();
        let vc_result = run(fixture_active_outcome(), &mut vc_trace);
        assert!(vc_result.infinite_judgment_sublated);
        assert!(vc_result.formal_law_testing_overcome);
        assert_eq!(vc_trace.events_for(BookPart::Ch5Reason).len(), 9);
    }
}

//! **VI.B. Self-Estranged Spirit: Culture, Enlightenment, and Total Freedom &
//! Terror** (`VI.78–269`, `[M321–M394]`).
//!
//! Translates the central movement of Chapter VI (*Spirit / Geist*) from the
//! Fuss & Dobbins (2019) translation with Felix Meiner pagination into an
//! executable, move-checked typestate dialectic across four submodules:
//!
//! 1. [`actuality_and_culture`] (`VI.78–147`, `[M321–M348]`): **VI.B Intro,
//!    VI.B.1 Intro, and VI.B.1.a Culture and Its Realm of Actuality** — the
//!    dualized world of self-estranged Spirit, acculturation (*Bildung*) and
//!    Diderot's *espèce*, elemental apportionments, Good/Bad, State Power vs.
//!    Wealth, Noble vs. Base consciousness, Heroism of Service and Counsel,
//!    **Speech** (*Sprache*) as pure `I` existing by vanishing, Heroism of
//!    Flattery elevating the Monarch via his exclusive Name, inversion of Power
//!    into Wealth and Noble into Base, Wealth's arrogance vs. client
//!    indignation, and the **Language of Disruption / Torn Consciousness**
//!    (*Rameau's Nephew*) reducing the ingenuous mind to monosyllables.
//! 2. [`faith_and_pure_insight`] (`VI.148–169`, `[M349–M355]`): **VI.B.1.b
//!    Faith and Pure Insight** — Faith's flight from actuality contrasted with
//!    earlier shapes (Stoicism, Virtue, Law-testing, Unhappy Consciousness,
//!    Ethical Nether World), Faith's representational triad, and **Pure
//!    Insight** (*reine Einsicht*) issuing its universal summons to be
//!    reasonable.
//! 3. [`enlightenment`] (`VI.170–240`, `[M356–M385]`): **VI.B.2 Enlightenment**
//!    — formal synopsis of Culture's wit, **2.a Struggle with Superstition**
//!    (silent infection shattering the idol, critique of priestly deception and
//!    Frederick the Great's 1778 question, triple distortion and legitimate
//!    exposure of Faith's double standard, plundered heaven yielding
//!    Enlightenment Unsatisfied), and **2.b The Truth of Enlightenment**
//!    (Deism vs. Materialism collapsing via Cartesian metaphysics into
//!    **Utility** / *Nützlichkeit*, transplanting heaven to the earth below).
//! 4. [`total_freedom_and_terror`] (`VI.241–269`, `[M385–M394]`): **VI.B.3
//!    Total Freedom and Terror** (*Die absolute Freiheit und der Schrecken*) —
//!    the General Will ascending the throne of the world, dissolution of all
//!    estates, impossibility of positive work yielding the **Frenzy of
//!    Eradication**, the **Reign of Terror** (inherently culpable Faction
//!    government, suspicion = guilt, coldest death like chopping cabbage or
//!    downing a gulp of water), and the dialectical reversal of surrogate-less
//!    negativity into **pure knowing and pure willing** (**Moral Spirit**).

pub mod actuality_and_culture;
pub mod enlightenment;
pub mod faith_and_pure_insight;
pub mod total_freedom_and_terror;

pub use actuality_and_culture::{
    Acculturation, ActualSpiritualPower, ConsciousnessOrientation, CultureActualityOutcome,
    DoubleWorldOfEstrangement, ESPECE_EPITHET, ElementalSpiritualApportionment, EstrangedRealm,
    ExternalizationMedium, FlatteryReversalContradiction, HeroismOfFlattery, HeroismOfService,
    IndividualityStatus, IngenuousDefenseMove, IngenuousRefutation, JudgmentCriterion,
    MonarchName, NaturalCharacter, PowerJudgment, PureThoughtValue, RAMEAU_THIRTY_ARIAS,
    ServiceContradiction, SpeechAsPureSelf, TornConsciousness, TotalCulturalInversion,
    VanityOfAllThingsContradiction, WealthAlienationContradiction, WealthDependencyDialectic,
};
pub use enlightenment::{
    CARTESIAN_IDENTITY_PROPOSITION, CampSchismContradiction, CulturalWitSynopsis, DeceptionDomain,
    DominionOfErrorFront, EnlightenmentCamp, EnlightenmentPositiveDoctrine, EnlightenmentSchism,
    EnlightenmentStruggle, EnlightenmentStruggleContradiction, EnlightenmentTruthOutcome,
    FaithMoment, FaithMomentTrial, InfectionStage, PlunderedFaithOutcome, PriestlyDeceptionVerdict,
    SHATTERED_IDOL_QUOTE, SilentInfection, UtilityObjectFormContradiction, UtilityTurnover,
    UtilityWorld,
};
pub use faith_and_pure_insight::{
    CulturalIdiosyncrasy, EarlierThoughtOrReligionShape, FaithConsciousness,
    FaithContradiction, FaithContrastDiagnosis, FaithRepresentationalTriad, PURE_INSIGHT_CALL,
    PureConsciousnessAspect, PureConsciousnessAsymmetry, PureConsciousnessPolarity,
    PureInsightConsciousness, PureInsightContradiction,
};
pub use total_freedom_and_terror::{
    COLDEST_STARKEST_DEATH_QUOTE, DissolvedSocialSphere, FactionGovernment,
    NO_REPRESENTATIVE_PROXY_MAXIM, PositiveWorkAttempt, PositiveWorkImpossibility, ReignOfTerror,
    RevolutionaryTribunalVerdict, SUSPICION_EQUALS_GUILT_MAXIM, SurrogateOfEarlierCulture,
    TerrorContradiction, TotalFreedomContradiction, TotalFreedomThrone,
};

use dialectic::{
    AbsoluteFreedomOutcome, LegalStatusOutcome, PhenomenologicalTrace, SectionCoverage,
};

/// Executes the complete dialectical movement of **VI.B Self-Estranged Spirit:
/// Culture, Enlightenment, and Total Freedom & Terror** (`VI.78–269`,
/// `[M321–M394]`), transforming [`LegalStatusOutcome`] into
/// [`AbsoluteFreedomOutcome`] via move-enforced *Aufhebung*.
pub fn run(
    input: LegalStatusOutcome,
    trace: &mut PhenomenologicalTrace,
) -> AbsoluteFreedomOutcome {
    let culture_actuality = actuality_and_culture::run(input, trace);
    let polarity = faith_and_pure_insight::run(culture_actuality, trace);
    let enlightenment_truth = enlightenment::run(polarity, trace);
    total_freedom_and_terror::run(enlightenment_truth, trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.78–269` (`[M321–M394]`)
/// with 100% contiguous paragraph coverage and zero gaps.
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = actuality_and_culture::sections();
    all.extend(faith_and_pure_insight::sections());
    all.extend(enlightenment::sections());
    all.extend(total_freedom_and_terror::sections());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, EthicalSubstance, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment,
        PhenomenologicalTrace, PrefaceResult, RationalCertainty, ShapeOfConsciousness,
        UnconditionedUniversal,
    };

    /// Builds a realistic [`LegalStatusOutcome`] fixture handed off from VI.A.
    fn sample_legal_status() -> LegalStatusOutcome {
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
        let ethical = EthicalSubstance {
            rational_certainty: Moment::preserve("RationalCertainty", rational),
            infinite_judgment_sublated: true,
            formal_law_testing_overcome: true,
            living_ethical_substance: AnUndFuerSich::new(
                "Immediate ethical substance of a people".to_string(),
            ),
        };

        LegalStatusOutcome {
            ethical_substance: Moment::preserve("EthicalSubstance", ethical),
            atomic_personhood_alienated: true,
            lord_of_the_world_excess: "Titanic capricious excess of the Roman Master of the World"
                .to_string(),
        }
    }

    #[test]
    fn culture_sections_cover_vi_78_to_269_contiguously_with_zero_gaps() {
        let secs = sections();
        assert!(!secs.is_empty());

        let mut covered = vec![0usize; 270];
        let mut expected_next_start = 78u16;
        let mut prev_meiner_end = 321u16;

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
                sec.citation.meiner_start >= prev_meiner_end
                    || sec.citation.meiner_start + 1 >= prev_meiner_end,
                "Non-monotonic Meiner start in '{}'",
                sec.heading
            );
            assert!(!sec.core_concepts.is_empty());

            for p in sec.citation.para_start..=sec.citation.para_end {
                covered[p as usize] += 1;
            }
            expected_next_start = sec.citation.para_end + 1;
            prev_meiner_end = sec.citation.meiner_end;
        }

        assert_eq!(expected_next_start, 270, "Must end cleanly at VI.269");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 321);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 394);

        for (p, count) in covered.iter().enumerate().take(270).skip(78) {
            assert_eq!(
                *count, 1,
                "Paragraph VI.{p} must be covered exactly once, found {count}"
            );
        }
    }

    #[test]
    fn full_culture_pipeline_transforms_legal_status_into_moral_spirit_handoff() {
        let mut trace = PhenomenologicalTrace::new();
        let outcome = run(sample_legal_status(), &mut trace);

        assert!(outcome.terror_dissolved_fixed_masses);
        assert!(outcome.legal_status.get().atomic_personhood_alienated);
        assert!(outcome
            .moral_self_certain_will
            .explicit()
            .contains("Pure knowing and pure willing"));

        let events = trace.events_for(BookPart::Ch6Spirit);
        assert!(
            events.len() >= 12,
            "Expected rich phenomenological trace across VI.78–269, got {}",
            events.len()
        );
        assert_eq!(events.first().unwrap().citation.para_start, 78);
        assert_eq!(events.last().unwrap().citation.para_end, 269);
    }

    #[test]
    fn bildung_espece_and_twofold_judgment_reversals_execute_accurately() {
        let raw = AnSich::new(NaturalCharacter {
            natural_quirk: "stubborn uncultivated whim".to_string(),
            native_will_intensity: 9,
        });
        assert_eq!(
            Acculturation::evaluate_uncultivated(&raw),
            IndividualityStatus::IntendedEspece {
                epithet: ESPECE_EPITHET,
                has_staying_power: false,
            }
        );

        let cultivated = Acculturation::cultivate(raw, 10);
        assert_eq!(
            *cultivated.mediated(),
            IndividualityStatus::CultivatedUniversal {
                degree_of_cultivation: 10,
                equals_reality_and_power: true,
            }
        );

        // Twofold judgment reverses Good and Bad between Being-for-self and Being-in-itself (VI.104–105).
        assert_eq!(
            PowerJudgment::judge(ActualSpiritualPower::StatePower, JudgmentCriterion::BeingForSelf)
                .verdict,
            PureThoughtValue::Bad
        );
        assert_eq!(
            PowerJudgment::judge(ActualSpiritualPower::Wealth, JudgmentCriterion::BeingForSelf)
                .verdict,
            PureThoughtValue::Good
        );
        assert_eq!(
            PowerJudgment::judge(
                ActualSpiritualPower::StatePower,
                JudgmentCriterion::BeingInItself
            )
            .verdict,
            PureThoughtValue::Good
        );
        assert_eq!(
            PowerJudgment::judge(ActualSpiritualPower::Wealth, JudgmentCriterion::BeingInItself)
                .verdict,
            PureThoughtValue::Bad
        );
        assert!(ActualSpiritualPower::Wealth.is_inherently_universal());
        assert!(ConsciousnessOrientation::Noble.views_consonantly(ActualSpiritualPower::StatePower));
        assert!(ConsciousnessOrientation::Noble.views_consonantly(ActualSpiritualPower::Wealth));
        assert!(!ConsciousnessOrientation::Base.views_consonantly(ActualSpiritualPower::StatePower));
    }

    #[test]
    fn service_speech_flattery_monarch_wealth_and_rameaus_nephew_disruption() {
        let mut trace = PhenomenologicalTrace::new();
        let double_world =
            DoubleWorldOfEstrangement::arise_from_legal_status(sample_legal_status(), &mut trace);
        assert!(!double_world.indwelling_spirit_present);
        assert!(double_world.pure_consciousness_is_flight_not_religion);

        let service = HeroismOfService::enter(double_world);
        assert!(matches!(service.examine(), Comparison::Contradiction(_)));
        let (counsel_kind, _) = service.offer_counsel("Preserve the estates");
        assert!(counsel_kind.contains("Ambiguous"));
        assert!(!SpeechAsPureSelf::captures_pure_i(
            ExternalizationMedium::ActionOrPhysiognomy
        ));
        assert!(SpeechAsPureSelf::captures_pure_i(
            ExternalizationMedium::Speech
        ));

        let flattery = service.experience(&mut trace);
        assert!(flattery.monarch.exclusive_peerless_atom);
        assert!(flattery.monarch.throne_ringed_by_nobles_as_diadem);
        assert_eq!(
            flattery.enact_power_to_wealth_inversion(),
            (ActualSpiritualPower::Wealth, ConsciousnessOrientation::Base)
        );
        assert!(matches!(
            flattery.examine(),
            Comparison::Contradiction(FlatteryReversalContradiction {
                monarch_reduced_to_empty_title: true,
                state_power_inverted_into_wealth: true,
                noble_collapsed_into_base: true,
                ..
            })
        ));

        let wealth = flattery.experience(&mut trace);
        assert!(matches!(
            wealth.examine(),
            Comparison::Contradiction(WealthAlienationContradiction {
                pure_person_is_nonperson: true,
                benefactor_arrogance_buys_self_for_a_meal: true,
                ..
            })
        ));

        let torn = wealth.experience(&mut trace);
        assert_eq!(torn.polyphonic_arias, RAMEAU_THIRTY_ARIAS);
        assert_eq!(torn.inversion.good_becomes, PureThoughtValue::Bad);
        assert_eq!(torn.inversion.noble_becomes, ConsciousnessOrientation::Base);
        assert!(torn.inversion.self_alienation_is_self_preservation);

        // Torn Consciousness refutes all 4 moves of the staid ingenuous consciousness (VI.142–143).
        for move_kind in [
            IngenuousDefenseMove::MonosyllabicEpithets,
            IngenuousDefenseMove::BadAsNecessaryConditionOfGood,
            IngenuousDefenseMove::AnecdotalCounterexample,
            IngenuousDefenseMove::RetreatToDiogenesOrStateOfNature,
        ] {
            let refutation = torn.refute_ingenuous_consciousness(move_kind);
            assert!(refutation.outshone_by_torn_consciousness);
        }

        let culture_out = torn.experience(&mut trace);
        assert!(culture_out.pure_consciousness_opened);
    }

    #[test]
    fn faith_vs_pure_insight_infection_priestly_deception_and_deism_materialism_into_utility() {
        // Faith distinguished from all 5 earlier shapes (VI.149–151).
        for earlier in [
            EarlierThoughtOrReligionShape::Stoicism,
            EarlierThoughtOrReligionShape::VirtuousConsciousness,
            EarlierThoughtOrReligionShape::LawGivingAndLawTestingReason,
            EarlierThoughtOrReligionShape::UnhappyConsciousness,
            EarlierThoughtOrReligionShape::EthicalNetherWorld,
        ] {
            let diag = FaithContrastDiagnosis::contrast(earlier);
            assert!(diag.faith_has_enriched_substance);
            assert!(diag.faith_is_flight_from_actual_world);
            assert!(!diag.faith_is_true_religion_in_and_for_itself);
        }

        let asym = PureConsciousnessAsymmetry::initial();
        assert!(asym.faith_has_substantive_content && !asym.faith_has_conceptual_insight);
        assert!(!asym.pure_insight_has_initial_content && asym.pure_insight_has_pure_self_as_object);

        // Silent infection progression (VI.177–181).
        assert!(DominionOfErrorFront::GuilelessMasses.directly_engageable_by_pure_insight());
        assert!(!DominionOfErrorFront::InsidiousPriesthood.directly_engageable_by_pure_insight());
        assert!(!DominionOfErrorFront::ColludingDespotism.directly_engageable_by_pure_insight());

        let mut inf = SilentInfection::begin();
        assert_eq!(inf.stage, InfectionStage::FragranceDiffusion);
        inf = inf.permeate_vital_marrow();
        assert_eq!(inf.stage, InfectionStage::VitalMarrowPermeated);
        let msg = inf.attempt_resistance();
        assert!(msg.contains("aggravates"));
        inf = inf.nudge_comrade_and_shatter_idol();
        assert_eq!(inf.stage, InfectionStage::IdolShatteredPainlessly);
        assert_eq!(inf.idol_quote, SHATTERED_IDOL_QUOTE);

        // Critique of priestly deception & Frederick the Great's 1778 question (VI.190–191).
        let sensuous_lie = PriestlyDeceptionVerdict::evaluate(DeceptionDomain::ContingentSensuousFacts);
        assert!(sensuous_lie.deception_possible);
        let essential_deception =
            PriestlyDeceptionVerdict::evaluate(DeceptionDomain::EssentialSelfCertaintyOfAPeople);
        assert!(!essential_deception.deception_possible);
        assert!(essential_deception.enlightenment_self_contradictory);

        // Triple trial of Faith's moments (VI.192–221).
        for moment in [
            FaithMoment::AbsoluteDivineObject,
            FaithMoment::GroundOfKnowledge,
            FaithMoment::ActionAndSacrifice,
        ] {
            let trial = FaithMomentTrial::examine(moment);
            assert!(!trial.enlightenment_calumny.is_empty());
            assert!(!trial.faith_rebuttal.is_empty());
            assert!(!trial.enlightenment_legitimate_exposure.is_empty());
        }

        // Deism vs. Materialism collapse via Cartesian identity into Utility (VI.225–240).
        let mut trace = PhenomenologicalTrace::new();
        let culture_out = actuality_and_culture::run(sample_legal_status(), &mut trace);
        let polarity = faith_and_pure_insight::run(culture_out, &mut trace);
        assert_eq!(polarity.rational_summons, PURE_INSIGHT_CALL);

        let struggle = EnlightenmentStruggle::engage(polarity);
        assert!(struggle.plundered_faith.faith_becomes_enlightenment_unsatisfied);
        let schism = struggle.experience(&mut trace);
        assert!(schism.prove_identity_of_deism_and_materialism());
        assert_eq!(
            EnlightenmentCamp::DeismPureThought.underlying_abstraction(),
            EnlightenmentCamp::MaterialismPureMatter.underlying_abstraction()
        );
        assert!(matches!(
            schism.examine(),
            Comparison::Contradiction(CampSchismContradiction {
                deism_equals_materialism: true,
                cartesian_identity: CARTESIAN_IDENTITY_PROPOSITION,
                ..
            })
        ));

        let utility = schism.experience(&mut trace);
        assert!(utility.heaven_transplanted_to_earth);
        assert!(utility.turnover.still_in_form_of_object);
        let truth_out = utility.experience(&mut trace);
        assert!(truth_out.object_veil_ready_to_collapse);
    }

    #[test]
    fn total_freedom_impossibility_of_positive_work_faction_suspicion_and_terror_reversal() {
        let mut trace = PhenomenologicalTrace::new();
        let culture_out = actuality_and_culture::run(sample_legal_status(), &mut trace);
        let polarity = faith_and_pure_insight::run(culture_out, &mut trace);
        let enlightenment_out = enlightenment::run(polarity, &mut trace);

        let throne = TotalFreedomThrone::ascend_from_utility(enlightenment_out);
        assert!(!throne.accepts_representative_proxy);
        assert_eq!(throne.dissolved_spheres.len(), 4);

        // Every positive constitutional / representative / executive attempt fails immanently (VI.250–253).
        for proposal in [
            PositiveWorkAttempt::ConstitutionalSeparationOfPowers,
            PositiveWorkAttempt::RepresentativeAssembly,
            PositiveWorkAttempt::ExecutiveDecree {
                acting_head: "Robespierre / Committee".to_string(),
            },
        ] {
            let err = throne
                .attempt_positive_work(proposal)
                .expect_err("Positive work must fail under Total Freedom");
            assert!(err.violates_undivided_general_will);
            assert!(err.reduces_to_frenzy_of_eradication);
        }

        let terror = throne.experience(&mut trace);
        assert!(terror.government.is_automatically_culpable_as_faction());

        let suspect_verdict = terror.government.judge_citizen("Citizen Danton", true);
        assert!(suspect_verdict.deemed_guilty);
        assert!(!suspect_verdict.overt_crime_required);
        assert_eq!(suspect_verdict.sentence, COLDEST_STARKEST_DEATH_QUOTE);
        assert_eq!(suspect_verdict.maxim, SUSPICION_EQUALS_GUILT_MAXIM);

        for surrogate in [
            SurrogateOfEarlierCulture::HonorAndWealth,
            SurrogateOfEarlierCulture::ArticulateWitOfTornConsciousness,
            SurrogateOfEarlierCulture::BelieversHeaven,
            SurrogateOfEarlierCulture::EnlightenmentUtility,
        ] {
            assert!(ReignOfTerror::strips_all_positive_surrogates(surrogate));
        }

        let freedom_outcome = terror.experience(&mut trace);
        assert!(freedom_outcome.terror_dissolved_fixed_masses);
        assert!(freedom_outcome
            .moral_self_certain_will
            .explicit()
            .contains("Moral Spirit"));
    }
}

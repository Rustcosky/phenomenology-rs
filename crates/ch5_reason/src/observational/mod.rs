//! Chapter V Introduction & **V.A Observational Reason** (`V.1–185`, `[M158–M233]`).
//!
//! Translates the first half of Chapter V (*Reason: Its Certainty and Its Truth*,
//! Fuss & Dobbins 2019; Felix Meiner `[M158–M233]`) into executable,
//! move-checked Rust shapes of consciousness:
//!
//! 1. [`idealism_and_category`] (`V.1–21`, `[M158–M166]`): Chapter V Introduction —
//!    Reason's certainty of being all reality, critique of empty/dogmatic
//!    Idealism and Kant's empirical table of categories, collapse of vacuous
//!    Idealism into radical empiricism, and the turn to Observational Reason.
//! 2. [`nature`] (`V.22–104`, `[M166–M201]`): **V.A.a Observation of Nature** —
//!    description and taxonomy, empirical laws and experiment refining matter
//!    into pure concepts, organic teleology (*Zweckmäßigkeit*), critique of
//!    quantitative sensibility/irritability/reproduction pseudo-laws and
//!    anatomical localization, number vs. life, specific gravity & cohesion,
//!    and the Genus–Earth syllogism showing organic nature has no history.
//! 3. [`logical_psychological`] (`V.105–118`, `[M201–M206]`): **V.A.b Logical
//!    and Psychological Laws** — critique of formal laws of thought as inert
//!    "laws of being" deprived of Form, and critique of observational
//!    psychology's faculty sack and environmental determinism.
//! 4. [`physiognomy_phrenology`] (`V.119–185`, `[M206–M233]`): **V.A.c
//!    Physiognomy and Phrenology** — embodied organs ("too much and too
//!    little"), Lavater's physiognomy refuted by Lichtenberg's box on the ear
//!    and the primacy of the Deed (*Tat*), Gall's phrenology and the ossified
//!    skull-bone (`CaputMortuum`), culminating in the **Infinite Judgment**
//!    (**"The being of Spirit is a bone"**) and the reversal of passive
//!    Observation into Active Self-Actualization ([`ObservationalOutcome`]).

pub mod idealism_and_category;
pub mod logical_psychological;
pub mod nature;
pub mod physiognomy_phrenology;

use dialectic::{
    ObservationalOutcome, PhenomenologicalTrace, RationalCertainty, SectionCoverage,
};

/// Executes the complete dialectical movement of Chapter V Introduction & V.A
/// Observational Reason (`V.1–185`, `[M158–M233]`), transforming
/// [`RationalCertainty`] into [`ObservationalOutcome`] via affine move
/// transitions and recording every reversal in `trace`.
pub fn run(input: RationalCertainty, trace: &mut PhenomenologicalTrace) -> ObservationalOutcome {
    let nature_ready = idealism_and_category::run(input, trace);
    let self_consciousness_ready = nature::run(nature_ready, trace);
    let embodied_ready = logical_psychological::run(self_consciousness_ready, trace);
    physiognomy_phrenology::run(embodied_ready, trace)
}

/// Returns the complete contiguous paragraph-coverage manifest for Chapter V
/// Introduction & V.A Observational Reason (`V.1..=185`, `[M158–M233]`).
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = idealism_and_category::sections();
    all.extend(nature::sections());
    all.extend(logical_psychological::sections());
    all.extend(physiognomy_phrenology::sections());
    all
}

#[cfg(test)]
mod tests {
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, FuerSich, InfinityAndSelfRelation,
        MediatedUniversalThis, MethodOfExperience, Moment, PhenomenologicalTrace, PrefaceResult,
        RationalCertainty, ShapeOfConsciousness, TransitionKind, UnconditionedUniversal,
    };

    use super::idealism_and_category::{
        CategoryDerivation, CategoryDerivationVerdict, ConsciousnessRole, EmptyIdealism,
        ExtraneousReality, RelationToOtherness, SimpleCategory,
    };
    use super::logical_psychological::{
        IndividualResponseMode, LawsOfThoughtObservation, MentalFacultySack,
    };
    use super::nature::{
        AcidBaseStatus, AnatomicalSystem, BadLatinCritique, DescriptiveTaxonomy,
        EarthGenusSyllogism, ElectricityDetermination, ElementalFactor, ElementalLawVerdict,
        ImmanentTeleology, NaturalKingdom, ObservationCandidate, OrganicProperty, OrganicStructure,
        QuantitativeLawRefutation, QuantitativePseudoLaw, SpecificGravityCohesionCritique,
        test_elemental_organic_law,
    };
    use super::physiognomy_phrenology::{
        CaputMortuum, Deed, EmbodiedBodyObservation, InfiniteJudgmentReading,
        InfiniteJudgmentSpiritIsBone, LichtenbergRefutation, NatureOrganConjunction,
        OrganOfEnactment, PossibilityKind,
    };
    use super::{run, sections};

    /// Constructs a canonical [`RationalCertainty`] token handed off from Chapter IV.
    fn fixture_rational_certainty() -> RationalCertainty {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve("TruthIsTheWhole", "The True is the whole".into())],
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
            unified_properties: vec!["white".into(), "tart".into(), "cubical".into()],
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
            category_certainty_of_all_reality: FuerSich::new("Certainty of being all reality".into()),
        }
    }

    #[test]
    fn contiguous_paragraph_coverage_v1_through_v185_with_zero_gaps() {
        let secs = sections();
        assert!(!secs.is_empty());

        let mut expected_next_para: u16 = 1;
        let mut prev_meiner_start: u16 = 158;

        for sec in &secs {
            assert_eq!(sec.citation.part, BookPart::Ch5Reason);
            assert_eq!(
                sec.citation.para_start, expected_next_para,
                "Gap or overlap before section '{}'",
                sec.heading
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            assert!(
                sec.citation.meiner_start >= prev_meiner_start,
                "Meiner pages went backwards in '{}'",
                sec.heading
            );
            assert!(sec.citation.meiner_end >= sec.citation.meiner_start);
            assert!(!sec.core_concepts.is_empty());

            expected_next_para = sec.citation.para_end + 1;
            prev_meiner_start = sec.citation.meiner_start;
        }

        assert_eq!(expected_next_para - 1, 185, "Must end exactly at V.185");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 158);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 233);
    }

    #[test]
    fn full_observational_pipeline_executes_and_inverts_into_active_reason() {
        let mut trace = PhenomenologicalTrace::new();
        let outcome = run(fixture_rational_certainty(), &mut trace);

        assert_eq!(
            outcome.infinite_judgment_spirit_is_bone,
            "The being of Spirit is a bone"
        );
        assert!(
            outcome
                .observation_inverted_into_action
                .explicit()
                .contains("Active Self-Actualization")
        );
        assert!(outcome.rational_certainty.get().singular_will_surrendered);

        // Ensure every major phase of V.1-185 left a dialectical trace event
        let ch5_events = trace.events_for(BookPart::Ch5Reason);
        assert!(
            ch5_events.len() >= 14,
            "Expected at least 14 dialectical events across V.1-185, got {}",
            ch5_events.len()
        );
        assert_eq!(
            ch5_events.last().unwrap().kind,
            TransitionKind::Reversal,
            "Final movement of V.A must be Reversal into active self-actualization"
        );
    }

    #[test]
    fn idealism_critique_kant_table_and_vacuous_empiricism_collapse() {
        let mut trace = PhenomenologicalTrace::new();
        let empty = EmptyIdealism::from_chapter_four(fixture_rational_certainty());
        assert_eq!(
            empty.reconciliation().relation_to_world,
            RelationToOtherness::Positive
        );
        assert!(empty.forgotten_path().otherness_in_itself_vanished);
        assert!(empty.forgotten_path().otherness_for_consciousness_vanished);

        // Bare assurance sanctions an equal-and-opposite counter-assurance (V.5-6)
        match empty.examine() {
            Comparison::Contradiction(deadlock) => {
                assert!(deadlock.to_string().contains("rival assurance"));
            }
            Comparison::Corresponds => panic!("Empty Idealism must contradict itself"),
        }

        // Kant's empirically found categories vs. genuine negative unity (V.9-11)
        assert!(matches!(
            SimpleCategory::evaluate_derivation(
                CategoryDerivation::EmpiricallyCollectedFromJudgments { asserted_count: 12 }
            ),
            CategoryDerivationVerdict::ScientificOutrage(_)
        ));
        assert!(matches!(
            SimpleCategory::evaluate_derivation(CategoryDerivation::ImmanentNegativeUnity),
            CategoryDerivationVerdict::NecessaryUnfolding { .. }
        ));

        // Double role switching (V.13) and vacuous Idealism collapsing into empiricism (V.14-16)
        let mut cat_dial = empty.experience(&mut trace);
        assert_eq!(cat_dial.consciousness_role, ConsciousnessRole::SereneUnity);
        cat_dial.switch_roles();
        assert_eq!(cat_dial.consciousness_role, ConsciousnessRole::BustlingPursuit);
        assert_eq!(cat_dial.object_role, ConsciousnessRole::SereneUnity);

        let vacuous = cat_dial
            .into_vacuous_idealism(&mut trace)
            .with_extraneous_label(ExtraneousReality::ThingInItself);
        assert!(vacuous.collapses_into_radical_empiricism());
        assert_eq!(
            ExtraneousReality::ExternalStimulus.conceptual_reduction(),
            ExtraneousReality::ThingInItself.conceptual_reduction()
        );
        assert!(matches!(vacuous.examine(), Comparison::Contradiction(_)));

        let _actual = vacuous.experience(&mut trace);
    }

    #[test]
    fn nature_observation_teleology_and_quantitative_pseudo_law_refutation() {
        // V.22: Rejects bare singular perception
        let penknife = ObservationCandidate::BareSingularPerception(
            "This penknife is lying next to a tobacco pouch",
        );
        assert!(!DescriptiveTaxonomy::accepts_as_observation(&penknife));
        let animal = ObservationCandidate::UniversalObservation {
            domain: NaturalKingdom::Animal {
                self_differentiating_weapons: "claws and teeth",
            },
            distinguishing_mark: "claws and teeth",
        };
        assert!(DescriptiveTaxonomy::accepts_as_observation(&animal));
        assert!(NaturalKingdom::Animal {
            self_differentiating_weapons: "claws and teeth"
        }
        .sustains_self_in_relation());
        assert!(!NaturalKingdom::ChemicalInorganic.sustains_self_in_relation());

        // V.40-41: Climate pseudo-laws reduce to "major influence"
        let north_pelt = test_elemental_organic_law(
            ElementalFactor::NorthernLatitude,
            OrganicStructure::ThickHairyPelt,
        );
        assert!(matches!(
            north_pelt,
            ElementalLawVerdict::SuperficialMajorInfluence {
                counterexample_possible: true,
                ..
            }
        ));

        // V.43-46: Immanent teleology is self-reintegrative & isomorphic to self-consciousness
        let telos = ImmanentTeleology::self_preserving_organism();
        assert!(telos.end_equals_beginning());
        assert!(telos.isomorphic_to_self_consciousness);

        // V.62-67: Refutation of Kielmeyer/Schelling quantitative pseudo-laws
        let inverse = QuantitativePseudoLaw::InverseProportionSensibilityIrritability {
            sensibility_level: 9,
            irritability_level: 1,
        };
        match inverse.refute() {
            QuantitativeLawRefutation::HoleAndFillingTautologyAndPolarityParity {
                tautology,
                unified_magnitude,
                ..
            } => {
                assert!(tautology.contains("hole"));
                assert_eq!(unified_magnitude, 9);
            }
            other => panic!("Unexpected refutation variant: {:?}", other),
        }

        assert!(matches!(
            QuantitativePseudoLaw::IntensionExtensionSwap.refute(),
            QuantitativeLawRefutation::VacuousFormalGame(_)
        ));
        assert!(matches!(
            QuantitativePseudoLaw::ReproductionContrast(OrganicProperty::Irritability).refute(),
            QuantitativeLawRefutation::NoPolarOppositionPossible(_)
        ));

        // V.78 & V.87-93: Bad Latin critique and specific gravity/cohesion failure
        let bad_latin = BadLatinCritique::hegelian_examples();
        assert!(bad_latin.iter().all(|b| !b.conceptual_advance));
        let sg = SpecificGravityCohesionCritique::evaluate();
        assert!(!sg.dynamic_resistance_holds);
        assert!(!sg.parallel_numerical_series_holds);
    }

    #[test]
    fn logical_laws_and_psychological_determinism_collapse() {
        let mut trace = PhenomenologicalTrace::new();
        let nature_ready = super::idealism_and_category::run(fixture_rational_certainty(), &mut trace);
        let self_ready = super::nature::run(nature_ready, &mut trace);

        // V.106-109: Formal logical laws lack Form (not content!)
        let logic_obs = LawsOfThoughtObservation::begin(self_ready);
        match logic_obs.examine() {
            Comparison::Contradiction(c) => {
                assert!(!c.lacks_content, "V.108: fixed laws do NOT lack content");
                assert!(
                    c.lacks_form_of_self_consciousness,
                    "V.108: fixed laws lack Form (negative unity of self-consciousness)"
                );
            }
            Comparison::Corresponds => panic!("Static logical laws must contradict thought's unity"),
        }
        assert_eq!(logic_obs.dissolve_into_fluid_moments().len(), 3);

        // V.112-118: Faculty sack & collapse of environmental determinism
        let sack = MentalFacultySack::standard_inventory();
        assert!(!sack.reconciles_with_unity_of_self_consciousness());

        let psych = logic_obs.experience(&mut trace);
        let tests = psych.evaluate_environmental_determinism();
        assert_eq!(tests.len(), 4);
        for t in &tests {
            assert!(!t.double_gallery_holds);
            assert!(!t.psychological_necessity_holds);
        }
        assert!(tests
            .iter()
            .any(|t| t.response_mode == IndividualResponseMode::SubvertAndRedirectStream));
        assert!(tests
            .iter()
            .any(|t| t.response_mode == IndividualResponseMode::CompleteIndifference));
    }

    #[test]
    fn physiognomy_lichtenberg_refutation_and_phrenology_infinite_judgment() {
        // V.123: Active organs express both too much and too little
        let paradox = EmbodiedBodyObservation::evaluate_organ(OrganOfEnactment::LaboringHand);
        assert!(paradox.to_string().contains("too much"));
        assert!(paradox.to_string().contains("too little"));

        // V.140-141: Lichtenberg's refutation ("box on the ear") & Primacy of the Deed
        let refutation = LichtenbergRefutation::refute_physiognomist(Deed::HonestConduct);
        assert!(refutation.palpable_retort.contains("box on the ear"));
        assert!(refutation.true_being_thesis.contains("deed"));
        assert!(Deed::CourageousAct.is_genuine_being_of_individual());

        // V.153-168: Caput mortuum, imaginary vs conceptual possibility, propensity evasion
        let skull = CaputMortuum::ossified_skull();
        assert!(!skull.is_organ_of_action);
        assert!(!skull.is_speaking_sign);
        assert!(skull.hamlet_yorick_note.contains("Hamlet"));
        assert!(skull.conceptual_connection_to_spirit(PossibilityKind::ImaginaryPossibility));
        assert!(!skull.conceptual_connection_to_spirit(PossibilityKind::ConceptualPossibility));
        let evasion = skull.evade_counterexample("theft");
        assert!(!evasion.observed_in_actuality);
        assert!(evasion.self_cancelling_utterance.contains("doesn't"));

        // V.178-185: Infinite judgment, speculative recoil, and V.185 high/low analogy
        let mut trace = PhenomenologicalTrace::new();
        let nr = super::idealism_and_category::run(fixture_rational_certainty(), &mut trace);
        let sr = super::nature::run(nr, &mut trace);
        let er = super::logical_psychological::run(sr, &mut trace);
        let body = EmbodiedBodyObservation::begin(er);
        let phys = body.experience(&mut trace);
        let phren = phys.experience(&mut trace);
        let inf_judgment: InfiniteJudgmentSpiritIsBone = phren.experience(&mut trace);

        assert_eq!(
            inf_judgment.proposition.sentence,
            "The being of Spirit is a bone"
        );
        assert_eq!(inf_judgment.german_original, "Das Sein des Geistes ist ein Knochen");
        assert_eq!(inf_judgment.retrospect.stages.len(), 5);

        match inf_judgment.representational_reading() {
            InfiniteJudgmentReading::RepresentationalFixation {
                nature_analogy,
                hegel_verdict,
                ..
            } => {
                assert_eq!(nature_analogy, NatureOrganConjunction::OrganOfUrination);
                assert!(hegel_verdict.contains("pissing"));
            }
            _ => panic!("Expected RepresentationalFixation"),
        }

        match inf_judgment.speculative_reading() {
            InfiniteJudgmentReading::SpeculativeSelfSublation {
                nature_analogy,
                recoiled_truth,
                ..
            } => {
                assert_eq!(nature_analogy, NatureOrganConjunction::OrganOfGeneration);
                assert!(recoiled_truth.contains("Thinghood IS Self-Consciousness"));
            }
            _ => panic!("Expected SpeculativeSelfSublation"),
        }

        let outcome = inf_judgment.experience(&mut trace);
        assert_eq!(
            outcome.infinite_judgment_spirit_is_bone,
            "The being of Spirit is a bone"
        );
    }

    #[test]
    fn empirical_experiment_purification_anatomy_and_earth_syllogism() {
        let mut trace = PhenomenologicalTrace::new();
        let nr = super::idealism_and_category::run(fixture_rational_certainty(), &mut trace);
        let tax = DescriptiveTaxonomy::begin(nr);
        let mut emp = tax.experience(&mut trace);

        // V.30-32: Rejects unobservable "ought", analogical probability never yields truth
        assert!(!emp.validates_unobservable_ought());
        assert!(!emp.falling_stones.analogy_yields_truth());
        assert!(emp.falling_stones.true_conceptual_law().contains("gravity"));

        // V.33-36: Experiment refines electricity & acid/base into Forms of Materiality
        assert_eq!(emp.electricity, ElectricityDetermination::ResinAndGlassAttached);
        assert_eq!(emp.acid_base, AcidBaseStatus::IsolatedBodyProperty);
        emp.refine_by_experiment();
        assert_eq!(emp.electricity, ElectricityDetermination::PurePositiveAndNegative);
        assert_eq!(
            emp.acid_base,
            AcidBaseStatus::SublativeUniversalPolarity {
                neutralizes_into_salt: true
            }
        );
        assert_eq!(emp.purified_materialities.len(), 3);

        // V.58: Purported anatomical correlates
        assert_eq!(
            OrganicProperty::Sensibility.purported_anatomical_correlate(),
            AnatomicalSystem::NervousSystem
        );
        assert_eq!(
            OrganicProperty::Irritability.purported_anatomical_correlate(),
            AnatomicalSystem::MuscularSystem
        );
        assert_eq!(
            OrganicProperty::Reproduction.purported_anatomical_correlate(),
            AnatomicalSystem::VisceralSystem
        );

        // V.100-102: Genus — Species/Singular — Universal Individual (Earth)
        let earth_syll = EarthGenusSyllogism::construct();
        assert!(earth_syll.earth_disrupts_genus_order);
        assert!(!earth_syll.organic_nature_has_history);
        let mediated = earth_syll
            .syllogism
            .mediate(|u, p, s| format!("{u} / {p} / {s}"));
        assert!(mediated.contains("Earth"));
    }

    #[test]
    fn physiognomy_deed_primacy_and_phrenology_reversal_details() {
        let mut trace = PhenomenologicalTrace::new();
        let nr = super::idealism_and_category::run(fixture_rational_certainty(), &mut trace);
        let sr = super::nature::run(nr, &mut trace);
        let er = super::logical_psychological::run(sr, &mut trace);
        let body = EmbodiedBodyObservation::begin(er);
        let phys = body.experience(&mut trace);
        assert!(phys.deed_supersedes_mien());
        assert!(phys.hand_architect_motto.contains("living architect"));

        let phren = phys.experience(&mut trace);
        match phren.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.causality_failure.mechanical_push_direction_undecidable);
                assert!(c.causality_failure.grape_shape_vs_wine_taste_independence);
                assert!(c
                    .causality_failure
                    .stimulus_swells_or_shrivels_undecidable
                    .contains("cantharides"));
                assert!(c.sand_grains_arbitrariness.contains("grain of sand"));
                assert!(c.palpable_retort.contains("Bashing in the skull"));
                assert!(c.threshold_of_reversal.contains("greater the opposition"));
            }
            Comparison::Corresponds => panic!("Phrenology must collapse in contradiction"),
        }
    }
}

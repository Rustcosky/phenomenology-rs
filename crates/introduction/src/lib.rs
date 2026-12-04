//! # Introduction (`In.1–28`, `[M58–M69]`)
//!
//! Executable, type-checked Rust translation of the **Introduction** to
//! G. W. F. Hegel's *The Phenomenology of Spirit* (Fuss & Dobbins 2019
//! translation; Felix Meiner 1988 pagination `[M58–M69]`).
//!
//! ## Philosophical Architecture
//!
//! The Introduction dismantles representational epistemology and establishes
//! the **immanent method of phenomenological experience** (*Methode der
//! Erfahrung*) through five move-chained stages:
//!
//! 1. [`epistemology_critique`] (`In.1–5`, `[M58–M60]`): Dismantles cognition
//!    conceived as an active **Instrument** (*Werkzeug*) or passive **Medium**
//!    (*Medium*), shows that subtracting the instrument restores the ungrasped
//!    beginning while subtracting refraction leaves only a **blank spot**
//!    (*leerer Ort*), and exposes **fear of error** as **fear of the truth**
//!    (*Furcht vor der Wahrheit*).
//! 2. [`appearing_science`] (`In.6–8`, `[M60–M61]`): Shows why incipient
//!    science, appearing alongside untrue knowing, cannot rely on **bare
//!    assurance** (*ein trockenes Versichern gilt gerade soviel als ein
//!    anderes*) or **portents** (*Ahnung*), and must undertake the **exposition
//!    of emerging knowledge** (*Darstellung des erscheinenden Wissens*) — both
//!    the odyssey of natural consciousness and the journey of the soul.
//! 3. [`path_of_despair`] (`In.9–14`, `[M61–M64]`): Traces the **Path of Doubt
//!    and Despair** (*Weg des Zweifels / Weg der Verzweiflung*), contrasting
//!    shallow doubt, the conceit of personal conviction, and sterile
//!    `AbstractNegation` against **thoroughgoing skepticism** and
//!    **Determinate Negation** (*bestimmte Negation*), the self-transcendence
//!    of conceptual consciousness, and the collapse of all three flights from
//!    truth.
//! 4. [`immanent_criterion`] (`In.15–22`, `[M64–M66]`): Dissolves the
//!    perplexity of the **Criterion** (*Maßstab*) by showing that Knowing
//!    (*für es*) and Truth (*an sich*) both fall inside consciousness, proving
//!    the symmetry of **Concept** (*Begriff*) and **Object** (*Gegenstand*),
//!    establishing **Pure Looking On** (*reines Zusehen*), and showing that
//!    altering knowing simultaneously alters the object and tests the
//!    **criterion itself** (*Prüfung des Maßstabs*).
//! 5. [`experience_reversal`] (`In.23–28`, `[M66–M69]`): Enacts **Dialectical
//!    Experience** (*Erfahrung*), the **Two Objects** of consciousness, and the
//!    **Reversal of Consciousness** (*Umkehrung des Bewußtseins*) unfolding
//!    **behind consciousness's back** (*hinter seinem Rücken*) for us —
//!    establishing the **Science of the Experience of Consciousness** pressing
//!    toward **Absolute Knowledge** where appearance equals essence.

pub mod appearing_science;
pub mod epistemology_critique;
pub mod experience_reversal;
pub mod immanent_criterion;
pub mod path_of_despair;

use dialectic::{
    BookPart, ChapterManifest, Citation, Comparison, MethodOfExperience, Moment,
    PhenomenologicalTrace, PrefaceResult, SectionCoverage, ShapeOfConsciousness, Sublate,
};

pub use appearing_science::{
    AssuranceComparison, BareAssurance, ExpositionOfAppearingKnowledge, ExpositionPerspective,
    IncipientScience, IncipientScienceContradiction, PortentAppealFailure, UntrueKnowing,
    evaluate_portent_appeal, weigh_assurances,
};
pub use epistemology_critique::{
    AbsoluteProximity, AbsoluteTruth, AlteredRepresentation, BlankSpot, CantCritique,
    CognitionModel, CognitiveInstrument, CriticalMistrust, DualTruthCollapse,
    EpistemologicalPresupposition, FearOfErrorContradiction, FearOfErrorDiagnosis,
    LimeTwigArtifice, LimeTwigVerdict, PointlessReturn, RefractedRay, RefractiveMedium,
    UnityOfAbsoluteAndTruth,
};
pub use experience_reversal::{
    AbsoluteKnowledgeTelos, BehindTheBackTransition, DialecticalExperience, EmergentShapeGenesis,
    ExperienceContradiction, ExperienceView, FirstObject, ForConsciousnessView, ForUsView,
    NewTrueObject, ScienceOfExperience, SecondObject, SupersededShapeState,
};
pub use immanent_criterion::{
    ConsciousnessStructure, CriterionContradiction, CriterionFraming, CriterionPerplexity,
    DoubleAlterationOutcome, ExternalStandardFailure, ImmanentDiscrepancy, PureLookingOn,
    PureObservationReport, apply_external_criterion,
};
pub use path_of_despair::{
    AppearingForm, ConceptualConsciousness, Death, EpistemicBasis, FlightFromTruth, FlightOutcome,
    GoalOfKnowledge, NaturalConsciousnessOnPath, NaturalLife, NaturalOpinion,
    PathOfDespairContradiction, SelfTranscendence, SkepticismKind, SpecificNullity,
    confront_flight, ordinary_doubt_cycle,
};

/// Executes the complete dialectical movement of the **Introduction**
/// (`In.1–28`, `[M58–M69]`): consumes the [`PrefaceResult`] by move, traverses
/// every methodological critique and reversal while recording each transition
/// in `trace` (*für uns*), and returns the [`MethodOfExperience`] handoff
/// inaugurating Chapter I (Sense-Certainty).
pub fn run(input: PrefaceResult, trace: &mut PhenomenologicalTrace) -> MethodOfExperience {
    let preface_moment = Moment::preserve("Preface", input);

    // Stage 1 (In.1–5, [M58–M60]): Critique of Cognition as Instrument or Medium & Fear of Truth
    let critical_mistrust = CriticalMistrust::new(
        preface_moment,
        EpistemologicalPresupposition::natural_supposition(CognitionModel::Instrument),
    );
    debug_assert!(matches!(
        critical_mistrust.examine(),
        Comparison::Contradiction(_)
    ));
    let incipient_science = critical_mistrust.experience(trace);

    // Stage 2 (In.6–8, [M60–M61]): Appearing Science & Exposition of Emerging Knowledge
    debug_assert!(matches!(
        incipient_science.examine(),
        Comparison::Contradiction(_)
    ));
    let exposition = incipient_science.experience(trace);
    let natural_consciousness = exposition.sublate(trace);

    // Stage 3 (In.9–14, [M61–M64]): Path of Despair, Thoroughgoing Skepticism & Determinate Negation
    debug_assert!(matches!(
        natural_consciousness.examine(),
        Comparison::Contradiction(_)
    ));
    let criterion_perplexity = natural_consciousness.experience(trace);

    // Stage 4 (In.15–22, [M64–M66]): Immanent Criterion, Pure Looking On & Double Alteration
    debug_assert!(matches!(
        criterion_perplexity.examine(),
        Comparison::Contradiction(_)
    ));
    let dialectical_experience = criterion_perplexity.experience(trace);

    // Stage 5 (In.23–28, [M66–M69]): Dialectical Experience, Reversal & Science of Experience
    debug_assert!(matches!(
        dialectical_experience.examine(),
        Comparison::Contradiction(_)
    ));
    dialectical_experience.experience(trace)
}

/// Complete paragraph-coverage manifest for the **Introduction**
/// (`In.1–28`, `[M58–M69]`), guaranteeing 100% contiguous coverage with zero
/// gaps across all 28 Fuss & Dobbins paragraphs.
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Introduction,
        crate_name: "introduction",
        sections: vec![
            SectionCoverage {
                heading: "Critique of Cognition as Instrument or Medium; Fear of Error as Fear of Truth",
                rust_module: "epistemology_critique",
                citation: Citation::new(BookPart::Introduction, 1, 5, 58, 60),
                core_concepts: &[
                    "Instrument (Werkzeug)",
                    "Passive Medium (Medium)",
                    "Lime Twig Artifice (Leimrute)",
                    "Law of Refraction",
                    "Blank Spot (leerer Ort)",
                    "Fear of Error as Fear of Truth (Furcht vor der Wahrheit)",
                    "Absolute Alone Is True",
                    "Unexamined Cant",
                ],
            },
            SectionCoverage {
                heading: "Appearing Science, Impotence of Bare Assurance, and Exposition of Emerging Knowledge",
                rust_module: "appearing_science",
                citation: Citation::new(BookPart::Introduction, 6, 8, 60, 61),
                core_concepts: &[
                    "Appearing Science (Erscheinung)",
                    "Bare Assurance (trockenes Versichern)",
                    "Appeal to Portents (Ahnung)",
                    "Exposition of Appearing Knowledge (Darstellung des erscheinenden Wissens)",
                    "Odyssey of Natural Consciousness",
                    "Journey of the Soul (Weg der Seele)",
                ],
            },
            SectionCoverage {
                heading: "Path of Doubt and Despair, Thoroughgoing Skepticism, Determinate Negation, and Self-Transcendence",
                rust_module: "path_of_despair",
                citation: Citation::new(BookPart::Introduction, 9, 14, 61, 64),
                core_concepts: &[
                    "Path of Doubt (Weg des Zweifels)",
                    "Passage to Despair (Weg der Verzweiflung)",
                    "Thoroughgoing Skepticism (sich vollbringender Skeptizismus)",
                    "Education to Science (Bildung)",
                    "Conceit of Personal Conviction (Eitelkeit)",
                    "Abstract Skepticism vs. Determinate Negation (bestimmte Negation)",
                    "Goal: Concept = Object",
                    "Self-Transcendence of Consciousness",
                    "Three Flights from Truth (Indolence, Sentimentality, Vanity)",
                ],
            },
            SectionCoverage {
                heading: "The Immanent Criterion, Symmetry of Concept and Object, Pure Looking On, and Self-Testing of the Standard",
                rust_module: "immanent_criterion",
                citation: Citation::new(BookPart::Introduction, 15, 22, 64, 66),
                core_concepts: &[
                    "Perplexity of the Criterion (Maßstab)",
                    "Knowing (Wissen / für es)",
                    "Truth (Wahrheit / an sich)",
                    "Immanent Criterion",
                    "Symmetry of Concept (Begriff) and Object (Gegenstand)",
                    "Pure Looking On (reines Zusehen)",
                    "Double Alteration of Knowing and Object",
                    "Testing of the Criterion Itself (Prüfung des Maßstabs)",
                ],
            },
            SectionCoverage {
                heading: "Dialectical Experience, the Two Objects, Reversal Behind Consciousness's Back, and Science of Experience",
                rust_module: "experience_reversal",
                citation: Citation::new(BookPart::Introduction, 23, 28, 66, 69),
                core_concepts: &[
                    "Experience (Erfahrung)",
                    "Two Objects of Consciousness",
                    "New True Object Containing Nullity of the First",
                    "Reversal of Consciousness (Umkehrung des Bewußtseins)",
                    "Our Contribution (unsere Zutat)",
                    "Behind Consciousness's Back (hinter seinem Rücken)",
                    "For Consciousness vs. For Us (Bewegung und Werden)",
                    "Science of the Experience of Consciousness",
                    "Appearance Equals Essence in Absolute Knowledge",
                ],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{AbstractNegation, DeterminateNegation, FuerAnderes};

    fn sample_preface() -> PrefaceResult {
        PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve(
                "TruthIsTheWhole",
                "Das Wahre ist das Ganze".to_string(),
            )],
        }
    }

    #[test]
    fn manifest_covers_all_28_paragraphs_contiguously_with_exact_meiner_span() {
        let m = manifest();
        let audit = m.audit();
        assert!(audit.is_complete(), "Missing paragraphs: {:?}", audit.missing_paragraphs);
        assert_eq!(audit.part, BookPart::Introduction);
        assert_eq!(audit.expected_paragraphs, 28);
        assert_eq!(audit.covered_paragraphs, 28);
        assert!(audit.missing_paragraphs.is_empty());
        assert!(audit.out_of_range_paragraphs.is_empty());

        // Verify exact Meiner span (58..=69) and zero gaps/overlaps between consecutive sections.
        let (expected_m_start, expected_m_end) = BookPart::Introduction.expected_meiner_span();
        assert_eq!(m.sections.first().unwrap().citation.meiner_start, expected_m_start);
        assert_eq!(m.sections.last().unwrap().citation.meiner_end, expected_m_end);
        for pair in m.sections.windows(2) {
            assert_eq!(
                pair[0].citation.para_end + 1,
                pair[1].citation.para_start,
                "Sections '{}' and '{}' must be strictly contiguous",
                pair[0].heading,
                pair[1].heading
            );
        }
    }

    #[test]
    fn instrument_subtraction_returns_to_before_state_and_lime_twig_fails() {
        let instrument = CognitiveInstrument::new("Critical Intellect", "imposes finite forms");
        let original = AbsoluteTruth::new("What in truth is");
        let altered = instrument.apply(original.clone());
        assert!(altered.mediated_form().mediated().contains("altered by"));

        let returned = instrument.subtract_instrument(altered);
        assert_eq!(returned.restored_before_state, original);
        assert!(!returned.cognitive_gain);

        assert_eq!(
            LimeTwigArtifice::evaluate(AbsoluteProximity::DistantTarget),
            LimeTwigVerdict::LaughableArtifice
        );
        assert_eq!(
            LimeTwigArtifice::evaluate(AbsoluteProximity::AlreadyByOurSide),
            LimeTwigVerdict::RedundantElaborationOfDirectRelation
        );
    }

    #[test]
    fn medium_refraction_subtraction_destroys_ray_leaving_blank_spot() {
        let medium = RefractiveMedium::new("Finite Sensibility", "refraction law");
        let ray = medium.transmit(AbsoluteTruth::new("Light of Truth"));
        assert_eq!(ray.refraction_law(), "refraction law");
        assert_eq!(*ray.mediated_truth().mediated(), "Light of Truth");

        let blank = medium.subtract_refraction(ray);
        assert!(!blank.remaining_truth_content);
        assert!(blank.sheer_direction.contains("leerer Ort"));
    }

    #[test]
    fn fear_of_error_exposes_itself_as_fear_of_truth_and_dual_truth_collapses() {
        let presup = EpistemologicalPresupposition::natural_supposition(CognitionModel::PassiveMedium);
        let mistrust = CriticalMistrust::new(Moment::preserve("Preface", sample_preface()), presup);

        assert_eq!(
            mistrust.examine(),
            Comparison::Contradiction(FearOfErrorContradiction::FearOfErrorIsFearOfTruth)
        );
        let diagnosis = mistrust.mistrust_the_mistrust();
        assert!(diagnosis.dread_of_error_is_itself_error);
        assert!(diagnosis.actually_is.contains("fear of the truth"));

        let dual_truth_err = UnityOfAbsoluteAndTruth::CANONICAL
            .refute_other_kind_of_truth("finite relative truth")
            .unwrap_err();
        assert!(dual_truth_err.verdict.contains("murky distinction"));

        let cant = mistrust.expose_cant();
        assert!(!cant.concept_provided);
        assert!(cant.evaporates_when_science_emerges);
        assert!(cant.presumed_familiar_terms.contains(&"absolute"));
        assert!(cant.presumed_familiar_terms.contains(&"cognition"));
        assert!(mistrust.absolute_already_with_us().actual().contains("schon bei uns"));

        // Verify each individual collapse mode when isolated.
        let dual_only = CriticalMistrust::new(
            Moment::preserve("Preface", sample_preface()),
            EpistemologicalPresupposition {
                model: CognitionModel::Instrument,
                intellect_distinct_from_ourselves: true,
                barrier_separating_absolute_and_intellect: false,
                separated_intellect_assumed_reliable: false,
                claims_non_absolute_other_truth: true,
                relies_on_unexamined_cant: vec![],
            },
        );
        assert_eq!(
            dual_only.examine(),
            Comparison::Contradiction(FearOfErrorContradiction::MurkyDualTruthEvasion)
        );

        let cant_only = CriticalMistrust::new(
            Moment::preserve("Preface", sample_preface()),
            EpistemologicalPresupposition {
                model: CognitionModel::Instrument,
                intellect_distinct_from_ourselves: false,
                barrier_separating_absolute_and_intellect: false,
                separated_intellect_assumed_reliable: false,
                claims_non_absolute_other_truth: false,
                relies_on_unexamined_cant: vec!["objective", "subjective"],
            },
        );
        assert_eq!(
            cant_only.examine(),
            Comparison::Contradiction(FearOfErrorContradiction::UnconceptualizedCant(vec![
                "objective",
                "subjective"
            ]))
        );

        let means_only = CriticalMistrust::new(
            Moment::preserve("Preface", sample_preface()),
            EpistemologicalPresupposition {
                model: CognitionModel::PassiveMedium,
                intellect_distinct_from_ourselves: false,
                barrier_separating_absolute_and_intellect: false,
                separated_intellect_assumed_reliable: false,
                claims_non_absolute_other_truth: false,
                relies_on_unexamined_cant: vec![],
            },
        );
        assert_eq!(
            means_only.examine(),
            Comparison::Contradiction(FearOfErrorContradiction::MeansDefeatsItsPurpose(
                CognitionModel::PassiveMedium
            ))
        );
    }

    #[test]
    fn bare_assurances_are_of_equal_worth_and_portent_appeal_fails() {
        let science_claim = BareAssurance::new("Incipient Science");
        let vulgar_claim = BareAssurance::new("Untrue Knowing");
        assert_eq!(
            weigh_assurances(&science_claim, &vulgar_claim),
            AssuranceComparison::EqualWorth
        );

        let rival = UntrueKnowing {
            standpoint: "Common-sense opinion",
            putative_better_aspects: "vague intimation of science",
        };
        let failure = evaluate_portent_appeal(&rival);
        assert!(failure.still_appeals_to_sheer_existence);
        assert!(failure.appeals_to_defective_appearance);
    }

    #[test]
    fn ordinary_doubt_and_personal_conviction_fail_while_determinate_negation_advances() {
        // Ordinary doubt (In.9): returns unchanged to supposed truth.
        assert_eq!(ordinary_doubt_cycle("untested dogma"), "untested dogma");

        // Personal conviction (In.11): content & error unchanged; adds only conceit.
        let by_authority = NaturalOpinion::from_authority("false prejudice", true);
        let by_conviction = by_authority.adopt_as_own_conviction();
        assert_eq!(by_conviction.content, "false prejudice");
        assert!(by_conviction.is_error);
        assert_eq!(by_conviction.basis, EpistemicBasis::OwnConviction);
        assert!(by_conviction.conceit);

        // Abstract negation stalls at (); determinate negation generates contentful new form (In.12).
        let form_a = AppearingForm::new(
            "Sense-Immediacy",
            "pure immediacy",
            "richest real knowledge",
            "This turns out to be a universal",
            "Mediated sensuous universality",
        );
        let void_result: () = AbstractNegation::annihilate(form_a.clone());
        assert_eq!(void_result, ());

        let negated = form_a.determinate_negate();
        assert_eq!(negated.negated_antecedent.get(), "Sense-Immediacy");
        assert_eq!(negated.new_form_content, "Mediated sensuous universality");
    }

    #[test]
    fn natural_life_dies_when_uprooted_while_consciousness_transcends_self_and_refutes_flights() {
        // Natural life vs conceptual consciousness (In.13).
        let death = NaturalLife::new("animal niche").uproot_externally("climate upheaval");
        assert_eq!(death.uprooted_mode, "animal niche");

        let transcendence =
            ConceptualConsciousness::delimit("delimited space", "adjacent space beyond")
                .transcend_self();
        assert!(transcendence.self_inflicted_violence);
        assert_eq!(transcendence.surpassed_limit.get(), "delimited space");
        assert_eq!(transcendence.new_horizon, "adjacent space beyond");

        // Goal requires Concept == Object and Object == Concept (In.13).
        let satisfied_goal = GoalOfKnowledge {
            concept_equals_object: true,
            object_equals_concept: true,
            no_further_beyond_needed: true,
        };
        assert!(satisfied_goal.is_satisfied());

        // Three flights from truth (In.14).
        assert_eq!(
            confront_flight(&FlightFromTruth::ThoughtlessIndolence),
            FlightOutcome::RousedByOwnUnrest
        );
        assert_eq!(
            confront_flight(&FlightFromTruth::Sentimentality {
                assurance: "everything is good in its own way",
            }),
            FlightOutcome::RefutedByReason
        );
        assert_eq!(
            confront_flight(&FlightFromTruth::HyperZealousVanity {
                clever_façade: "barren ego eviscerating every idea",
            }),
            FlightOutcome::LeftToItsOwnDevices
        );
    }

    #[test]
    fn immanent_criterion_symmetry_pure_looking_on_and_double_alteration() {
        // External criterion fails (In.15, 17).
        let external_std = FuerAnderes::new("imported axiom");
        let failure = apply_external_criterion(&"examined knowing", &external_std);
        assert!(failure.asserted_standard_is_merely_for_us);
        assert!(!failure.examined_knowing_must_recognize);

        // Internal bipolar structure & strict Concept/Object symmetry (In.16, 18-19).
        let cs = ConsciousnessStructure::new("pure singular This", "universal mediated Thing");
        assert!(cs.differentiation_already_in_hand());
        let c_vs_o = cs.compare_self(CriterionFraming::ConceptAgainstObject, |k, t| k == t);
        let o_vs_c = cs.compare_self(CriterionFraming::ObjectAgainstConcept, |k, t| k == t);
        assert!(matches!(c_vs_o, Comparison::Contradiction(_)));
        assert!(matches!(o_vs_c, Comparison::Contradiction(_)));

        // Both framings also agree when Concept and Object correspond (In.13, 19).
        let aligned = ConsciousnessStructure::new("Concept", "Concept");
        assert_eq!(
            aligned.compare_self(CriterionFraming::ConceptAgainstObject, |k, t| k == t),
            Comparison::Corresponds
        );
        assert_eq!(
            aligned.compare_self(CriterionFraming::ObjectAgainstConcept, |k, t| k == t),
            Comparison::Corresponds
        );

        // Pure Looking On imports zero criteria (In.20).
        let report = PureLookingOn::observe(&cs, |k, t| k == t);
        assert!(!report.imported_external_criteria);
        assert!(report.consciousness_performed_own_comparison);
        assert!(matches!(report.result, Comparison::Contradiction(_)));

        // Double alteration tests and changes the criterion itself (In.21-22).
        let outcome = cs.alter_knowing_and_object(
            |_old_k| "perceptual knowing",
            |_new_k, _old_t| "thing of many properties",
        );
        assert!(outcome.criterion_itself_tested_and_changed);
        assert_eq!(
            *outcome.former_in_itself_as_for_consciousness.get(),
            "universal mediated Thing"
        );
        assert_eq!(
            *outcome.altered_consciousness.truth_in_itself.implicit(),
            "thing of many properties"
        );
    }

    #[test]
    fn two_objects_reversal_behind_consciousnesses_back_and_science_of_experience() {
        // Two objects -> NewTrueObject contains nullity of the first (In.23).
        let first = FirstObject::new("Immediate This".to_string());
        let second = first.reflect_as_for_consciousness();
        assert!(second.appears_initially_as_mere_reflection);
        let new_obj = second.become_new_true_object(|former| {
            format!("Being-for-consciousness of '{former}' becomes the new universal essence")
        });
        assert_eq!(new_obj.nullity_of_first.get(), "Immediate This");
        assert!(new_obj.arose_by_turnabout_of_consciousness);

        // Determinate negation + Behind-the-Back split (In.24-26).
        let state = SupersededShapeState {
            shape_name: "Sense-Certainty".to_string(),
            first_object: FirstObject::new("Immediate This".to_string()),
            retained_truth: "Universal mediated This".to_string(),
        };
        let genesis = state.determinate_negate();
        let split = BehindTheBackTransition::from_genesis(&genesis);
        assert!(!split.for_consciousness.knows_how_new_object_arose);
        assert!(split.for_us.occurs_behind_consciousnesses_back);
        assert!(split.for_us.necessity_grasped);
        assert_eq!(
            split.for_consciousness.present_only_as_object,
            split.for_us.substantive_content
        );

        // Science of Experience & Absolute Knowledge telos (In.27-28).
        let science = ScienceOfExperience::establish();
        assert!(science.road_to_science_is_science_already);
        assert!(science.moments_as_shapes_of_consciousness);
        let telos = science.telos.implicit();
        assert!(telos.alienness_illusion_shed);
        assert!(telos.appearance_equals_essence);
        assert!(telos.coincides_with_science_of_spirit_proper);
        assert!(telos.discloses_absolute_knowledge);
    }

    #[test]
    fn end_to_end_run_produces_method_of_experience_and_full_trace() {
        let mut trace = PhenomenologicalTrace::new();
        let method = run(sample_preface(), &mut trace);

        assert!(method.immanent_criterion_established);
        assert!(method.determinate_negation_active);
        assert!(method.path_of_despair_commenced);
        assert!(method.preface.get().substance_is_subject);
        assert!(method.preface.get().speculative_method_ready);

        let intro_events = trace.events_for(BookPart::Introduction);
        assert_eq!(intro_events.len(), 10);

        // Verify the trace spans from In.1 [M58] all the way to In.28 [M69] in strict order.
        assert_eq!(intro_events.first().unwrap().citation.para_start, 1);
        assert_eq!(intro_events.first().unwrap().citation.meiner_start, 58);
        assert_eq!(intro_events.last().unwrap().citation.para_end, 28);
        assert_eq!(intro_events.last().unwrap().citation.meiner_end, 69);

        // Verify every single paragraph 1..=28 is covered in the live trace too.
        let mut trace_seen = [false; 29];
        for ev in &intro_events {
            for p in ev.citation.para_start..=ev.citation.para_end {
                trace_seen[p as usize] = true;
            }
        }
        for (p, covered) in trace_seen.iter().enumerate().skip(1) {
            assert!(covered, "Paragraph In.{p} missing from PhenomenologicalTrace");
        }
    }
}

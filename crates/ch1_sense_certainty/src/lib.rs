//! # Chapter I: Sense-Certainty — The This and Meaning (`I.1–24`, `[M70–M79]`)
//!
//! Executable, type-checked Rust translation of Chapter I of G. W. F. Hegel's
//! *Phenomenology of Spirit* (Fuss & Dobbins translation, 2019; Felix Meiner
//! pagination `[M70–M79]`).
//!
//! ## Dialectical Architecture
//!
//! Sense-certainty enters as the supposedly richest, most immediate knowledge —
//! pure receptive apprehending of `"It is"` — yet proves through its own
//! internal criterion to be the poorest, most abstract truth whose essence is
//! not immediate singularity, but **mediated universality** (*das Allgemeine*).
//!
//! Rust's affine move semantics statically enforce *Aufhebung* across all five
//! shapes (`ShapeOfConsciousness`) of the chapter:
//!
//! 1. [`ImmediateSenseCertainty`] (`I.1–5`, `[M70]`): apparent infinite wealth
//!    collapses into bare `"It is"` and splits into two mutually mediating
//!    *This*es (`I` and `Object` as *Beispiel*), positing the Object as essence.
//! 2. [`ObjectAsEssence`] (`I.6–11`, `[M70–M72]`): tests the twofold `This` in
//!    the Object — writing down *"Now is night"* (gone stale at noon), turning
//!    around from *"Here is a tree"* to *"Here is a house"*, and witnessing
//!    language (*die Sprache ist das Wahrhaftere*) directly refute *Meinen*.
//! 3. [`MeaningInTheI`] (`I.12–14`, `[M72–M73]`): certainty reverses into *my*
//!    (`meinem`) object and firsthand seeing, yet rival `I`s vanish into each
//!    other, exposing `I` itself as a universal and silencing the challenge to
//!    deduce *"this thing"* *a priori*.
//! 4. [`WholeOfSenseCertainty`] (`I.15–20`, `[M73–M76]`): retreats into pure,
//!    silent intuition; we step into its exact spatiotemporal point and let it
//!    **point out** (*aufzeigen*), uncovering the 3-step dialectical movement of
//!    `Now` (`Day -> Hours -> Minutes`) and the 6-directional spatial complex of
//!    `Here` (`before/behind, above/below, right/left`).
//! 5. [`SensuousHistoryAndCritique`] (`I.21–24`, `[M76–M79]`): critiques
//!    dogmatic sensuous realism and Skepticism via universal experience, the
//!    **Eleusinian Mysteries of Ceres and Bacchus**, **animal wisdom** eating up
//!    sensuous things, the crumbling **"this piece of paper"**, the exposure of
//!    the **"inexpressible"**, and language's **divine nature**, sublating
//!    immediate knowing into **Perception** (*Wahr-nehmen* / taking-truly):
//!    [`MediatedUniversalThis`].

pub mod critique_and_perception;
pub mod immediacy;
pub mod meaning_in_i;
pub mod object_truth;
pub mod ostensive_pointing;

use dialectic::{
    BookPart, ChapterManifest, Citation, MediatedUniversalThis, MethodOfExperience,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness,
};

pub use critique_and_perception::{
    AnimalWisdom, CrumbledPaperOutcome, EleusinianMysteries, InexpressibleAndDivineLanguage,
    InvertedSpeechRefutation, NullityEnacted, SenseCertaintyHistory, SensuousHistoryAndCritique,
    SensuousRealismContradiction, SensuousRealismDogma, SensuousThing, ThisPieceOfPaperChallenge,
};
pub use immediacy::{
    ApparentWealth, EssenceSplit, ExampleIncongruity, ImmediacyContradiction,
    ImmediateSenseCertainty, ReceptiveApproach, SheerBeing, ThisAsI, ThisAsObject,
};
pub use meaning_in_i::{
    AprioriDeductionChallenge, Authentication, ChallengerImpossibility, IClash, IClashOutcome,
    IContradiction, MeaningInTheI, MutualVanishing, PrivateMeaningPosture, SingleI, UniversalI,
};
pub use object_truth::{
    HereTestOutcome, ImmediateHere, ImmediateNow, MediatedPureBeing, NowTestOutcome,
    ObjectAsEssence, ObjectContradiction, RefutedMeaning, SpatialContent, StaleTruth,
    TemporalContent, Universal, UniversalHere, UniversalNow, UniversalWord, UtteranceAttempt,
    WrittenNowTruth,
};
pub use ostensive_pointing::{
    ObserverEntry, PointedNowStep1, PointedNowStep2, PointedNowStep3, PointedUniversalTruth,
    PointingContradiction, PureIntuition, ReflectedHereComplex, ReflectedNowPlurality,
    SpatialDirection, SpatialPoint, ThreeStepPointingRecord, WholeOfSenseCertainty,
};

/// Returns the complete structural coverage manifest for Chapter I
/// (`BookPart::Ch1SenseCertainty`, paragraphs `1..=24`, Meiner `[M70–M79]`).
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Ch1SenseCertainty,
        crate_name: "ch1_sense_certainty",
        sections: vec![
            SectionCoverage {
                heading: "Immediate Sense-Certainty: Apparent Riches, Abstract Poverty, and the Two Thises",
                rust_module: "immediacy",
                citation: Citation::new(BookPart::Ch1SenseCertainty, 1, 5, 70, 70),
                core_concepts: &[
                    "Receptive Apprehension (Auffassen)",
                    "Apparent Wealth vs. Bare 'It is'",
                    "Example (Beispiel)",
                    "Two Thises (I and Object)",
                    "Essential Object vs. Unessential Knowing",
                ],
            },
            SectionCoverage {
                heading: "Stage 1 — Truth in the Object: Now, Here, and Language's Refutation of Meaning",
                rust_module: "object_truth",
                citation: Citation::new(BookPart::Ch1SenseCertainty, 6, 11, 70, 72),
                core_concepts: &[
                    "Now is Night -> Gone Stale at Noon",
                    "Mediated Simplicity (Universal)",
                    "Language as the More Truthful (die Sprache ist das Wahrhaftere)",
                    "Here is a Tree -> Turn Around -> House",
                    "Mediated Pure Being vs. Private Meinen",
                ],
            },
            SectionCoverage {
                heading: "Stage 2 — Reversal into the I: Firsthand Seeing, the I-Clash, and the Universal I",
                rust_module: "meaning_in_i",
                citation: Citation::new(BookPart::Ch1SenseCertainty, 12, 14, 72, 73),
                core_concepts: &[
                    "Reversal of Object and Knowing (Umkehrung)",
                    "My (meinem) Object / Meaning (Meinen)",
                    "Firsthand Seeing & I-Clash",
                    "Universal I (Simplex Seeing)",
                    "Rejoinder to A Priori Deduction of 'This Thing'",
                ],
            },
            SectionCoverage {
                heading: "Stage 3 — The Integral Whole of Sense-Certainty and Ostensive Pointing (Aufzeigen)",
                rust_module: "ostensive_pointing",
                citation: Citation::new(BookPart::Ch1SenseCertainty, 15, 20, 73, 76),
                core_concepts: &[
                    "Integral Whole of Sense-Certainty",
                    "Pure Intuition (Reines Anschauen)",
                    "Entering the Exact Point of Time and Space",
                    "Three-Step Ostensive Pointing to Now (Day / Hours / Minutes)",
                    "Ostensive Pointing to Here (Before/Behind, Above/Below, Right/Left)",
                ],
            },
            SectionCoverage {
                heading: "History of Sense-Certainty, Eleusinian Mysteries, This Piece of Paper, and Transition to Perception",
                rust_module: "critique_and_perception",
                citation: Citation::new(BookPart::Ch1SenseCertainty, 21, 24, 76, 79),
                core_concepts: &[
                    "History & Forgetting Cycle of Natural Consciousness",
                    "Critique of Sensuous Realism & Skepticism",
                    "Eleusinian Mysteries of Ceres and Bacchus",
                    "Animal Wisdom Eating Sensuous Things",
                    "Crumbling 'This Piece of Paper'",
                    "The 'Inexpressible' as Untrue & Language's Divine Nature",
                    "Taking-Truly (Wahr-nehmen / Perception)",
                ],
            },
        ],
    }
}

/// Executes the entire dialectic of **Chapter I: Sense-Certainty** (`I.1–24`,
/// `[M70–M79]`), consuming [`MethodOfExperience`] by move through every
/// sublated shape and producing [`MediatedUniversalThis`] for Chapter II
/// (Perception).
pub fn run(
    input: MethodOfExperience,
    trace: &mut PhenomenologicalTrace,
) -> MediatedUniversalThis {
    let immediate = ImmediateSenseCertainty::begin(input);
    let object_stage = immediate.experience(trace);
    let i_stage = object_stage.experience(trace);
    let pointing_stage = i_stage.experience(trace);
    let critique_stage = pointing_stage.experience(trace);
    critique_stage.experience(trace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, Comparison, DeterminateNegation, Moment, PrefaceResult, Sublate, TransitionKind,
    };

    fn sample_method_of_experience() -> MethodOfExperience {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve(
                "TruthIsTheWhole",
                String::from("The True is the whole; Substance is equally Subject."),
            )],
        };
        MethodOfExperience {
            preface: Moment::preserve("PrefaceResult", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        }
    }

    #[test]
    fn manifest_covers_all_24_paragraphs_and_meiner_70_to_79_with_zero_gaps() {
        let m = manifest();
        assert_eq!(m.part, BookPart::Ch1SenseCertainty);
        assert_eq!(m.crate_name, "ch1_sense_certainty");

        let audit = m.audit();
        assert!(
            audit.is_complete(),
            "Manifest audit failed: missing={:?}, out_of_range={:?}",
            audit.missing_paragraphs,
            audit.out_of_range_paragraphs
        );
        assert_eq!(audit.expected_paragraphs, 24);
        assert_eq!(audit.covered_paragraphs, 24);

        // Verify strict contiguity (no overlaps) and full Meiner [M70-M79] coverage
        let mut expected_next = 1u16;
        let mut min_meiner = u16::MAX;
        let mut max_meiner = 0u16;
        for sec in &m.sections {
            assert_eq!(sec.citation.para_start, expected_next);
            assert!(sec.citation.para_end >= sec.citation.para_start);
            expected_next = sec.citation.para_end + 1;
            min_meiner = min_meiner.min(sec.citation.meiner_start);
            max_meiner = max_meiner.max(sec.citation.meiner_end);
        }
        assert_eq!(expected_next, 25);
        assert_eq!((min_meiner, max_meiner), BookPart::Ch1SenseCertainty.expected_meiner_span());
    }

    #[test]
    fn immediacy_apparent_wealth_collapses_into_bare_being_and_two_thises() {
        let shape = ImmediateSenseCertainty::begin(sample_method_of_experience());
        assert!(shape.approach().apprehending_only);
        assert!(shape.approach().conceptualizing_withheld);
        assert!(shape.apparent_wealth().infinite_space_time_plenum);
        assert_eq!(shape.certainty().utterance, "It is");
        assert!(shape.certainty().is_most_paltry_and_abstract());

        let example = shape.observe_example_incongruity();
        assert!(example.both_are_mediated());
        assert!(example.i_mediated_by_object.mediated().label.contains("matter at hand"));
        assert!(example.object_mediated_by_i.mediated().label.contains("via the I"));

        let split = shape.internal_essence_split();
        assert!(split.object_exists_without_knowing());
        assert!(!split.knowing_exists_without_object());

        assert!(matches!(shape.examine(), Comparison::Contradiction(_)));
    }

    #[test]
    fn stage1_now_written_down_at_night_goes_stale_at_noon_yielding_universal_now() {
        let now_night = ImmediateNow::new(TemporalContent::Night);
        let written = now_night.write_down();
        assert!(written.preserved_intact);
        assert_eq!(written.recorded, TemporalContent::Night);

        let outcome = written.inspect_at(TemporalContent::Noon);
        match outcome {
            NowTestOutcome::GoneStale(stale) => {
                assert_eq!(stale.recorded, TemporalContent::Night);
                assert_eq!(stale.observed_at, TemporalContent::Noon);
                assert!(stale.universal_now.is_neither_yet_indifferently_both());
                assert!(stale.to_string().contains("schal geworden"));
            }
            NowTestOutcome::StillTemporarilyMatches { .. } => {
                panic!("Expected 'Now is night' inspected at noon to have gone stale");
            }
        }

        // Also test via DeterminateNegation trait
        let universal = ImmediateNow::new(TemporalContent::Night).determinate_negate();
        assert!(universal.is_neither_yet_indifferently_both());
        assert_eq!(
            universal.negated_instances,
            vec![TemporalContent::Night, TemporalContent::Noon]
        );
    }

    #[test]
    fn stage1_here_tree_turns_around_into_house_yielding_universal_here() {
        let here_tree = ImmediateHere::new(SpatialContent::Tree);
        match here_tree.turn_around(SpatialContent::House) {
            HereTestOutcome::TurnedIntoContrary {
                vanished,
                contrary,
                universal_here,
            } => {
                assert_eq!(vanished, SpatialContent::Tree);
                assert_eq!(contrary, SpatialContent::House);
                assert!(universal_here.abides_indifferently());
            }
            HereTestOutcome::UnchangedView { .. } => {
                panic!("Turning around from tree to house must produce a contrary");
            }
        }

        let universal = ImmediateHere::new(SpatialContent::Tree).determinate_negate();
        assert!(universal.abides_indifferently());
    }

    #[test]
    fn stage1_language_directly_refutes_private_meaning() {
        let refuted_this =
            UtteranceAttempt::new("this singular leaf", UniversalWord::This).speak();
        assert!(refuted_this.meaning_refuted_by_language());
        assert_eq!(refuted_this.spoken_lexeme, "this");
        assert!(refuted_this.expressed_universal.contains("universal This"));

        let refuted_being =
            UtteranceAttempt::new("this singular being", UniversalWord::ItIs).speak();
        assert!(refuted_being.meaning_refuted_by_language());
        assert!(refuted_being.expressed_universal.contains("being at large"));
    }

    #[test]
    fn stage2_i_clash_mutual_vanishing_and_universal_i_plus_apriori_rejoinder() {
        let i_one = SingleI::seeing("This I", TemporalContent::Day, SpatialContent::Tree);
        let i_two = SingleI::seeing("Another I", TemporalContent::Day, SpatialContent::House);
        assert!(i_one.spatial_assertion().contains("a tree"));
        assert!(i_two.spatial_assertion().contains("a house"));

        let clash = IClash::new(i_one, i_two);
        match clash.confront() {
            IClashOutcome::MutualVanishing(vanishing) => {
                assert_eq!(
                    vanishing.shared_authentication,
                    Authentication::FirsthandSeeing
                );
                assert!(vanishing.universal_i.speaks_all_is());
                assert!(
                    vanishing
                        .universal_i
                        .spoken_i_refutation
                        .expressed_universal
                        .contains("all I's")
                );
            }
            IClashOutcome::TemporarilyCoinciding { .. } => {
                panic!("Competing I's seeing tree vs house must vanish in one another");
            }
        }

        let rejoinder =
            AprioriDeductionChallenge::new("Herr Krug's pen ('this' thing)")
                .demand_challenger_say_which();
        assert!(rejoinder.impossible_to_say);
        assert!(rejoinder.to_string().contains("impossible"));
    }

    #[test]
    fn stage3_ostensive_pointing_three_step_now_and_six_direction_here() {
        let intuition = PureIntuition::frozen_relation();
        assert!(intuition.refuses_to_turn_around);
        assert!(intuition.ignores_other_is);
        assert!(intuition.refuses_speech);

        let entry = ObserverEntry::enter_same_point(&intuition);
        assert!(entry.entered_exact_point_of_time);
        assert!(entry.entered_exact_point_of_space);
        assert!(entry.became_this_knowing_i);

        // Step-by-step affine move chain via DeterminateNegation:
        let step1 = entry.let_it_point_now();
        assert_eq!(step1.exclamation, "Now!");
        let step2 = step1.determinate_negate();
        assert!(step2.first_truth_sublated);
        assert!(!step2.what_has_been_has_being);
        let step3 = step2.determinate_negate();
        assert!(step3.second_truth_sublated);
        assert!(!step3.same_as_initial_immediate_now);
        let reflected_now = step3.determinate_negate();
        assert!(reflected_now.is_reflected_universal());
        assert_eq!(reflected_now.temporal_syllogism.universal, "Day");
        assert_eq!(reflected_now.temporal_syllogism.particular, "Hours");
        assert_eq!(reflected_now.temporal_syllogism.singular, "Minutes");

        // Pointing to Here: bare point has no existence -> 6 directions + nested manifold
        let point = entry.let_it_point_here();
        assert!(!point.exists_as_isolated_point());
        let reflected_here = point.determinate_negate();
        assert!(reflected_here.is_simplex_complex_of_many_heres());
        assert_eq!(reflected_here.directions, SpatialDirection::ALL);
        assert!(reflected_here.nested_above_manifold.len() >= 2);
    }

    #[test]
    fn critique_eleusinian_mysteries_animals_eating_bread_and_wine_and_crumbling_paper() {
        let mut history = SenseCertaintyHistory::new(1);
        history.forget_and_restart();
        assert_eq!(history.cycles_forgotten_and_restarted, 2);

        let refutation = SensuousRealismDogma::canonical().refute_by_universal_experience();
        assert!(
            refutation
                .speculative_inversion
                .subject
                .contains("Universal")
        );

        // Eleusinian initiates & animals consume bread of Ceres and wine of Bacchus
        let bread_nullity =
            EleusinianMysteries::initiate_consumes(AnSich::new(SensuousThing::BreadOfCeres));
        assert!(bread_nullity.despair_of_sensuous_being);
        assert!(bread_nullity.reality_annulled_in_practice);

        let wine_nullity =
            EleusinianMysteries::initiate_consumes(AnSich::new(SensuousThing::WineOfBacchus));
        assert_eq!(wine_nullity.consumed_thing, SensuousThing::WineOfBacchus);

        let animal = AnimalWisdom::initiated_animal("Hungry animal");
        assert!(!animal.stands_in_awe_of_sensuous_things);
        let eaten_bread = animal.fall_to_and_eat(AnSich::new(SensuousThing::BreadOfCeres));
        let drunk_wine = animal.fall_to_and_eat(AnSich::new(SensuousThing::WineOfBacchus));
        assert!(eaten_bread.reality_annulled_in_practice);
        assert!(drunk_wine.reality_annulled_in_practice);

        let nature_celebration =
            EleusinianMysteries::all_of_nature_celebrates(AnSich::new(SensuousThing::Other("grain")));
        assert!(nature_celebration.reality_annulled_in_practice);

        // Saying "this piece of paper" -> crumbles away before completion
        let paper = ThisPieceOfPaperChallenge::canonical().attempt_to_say();
        assert!(paper.inaccessible_to_language);
        assert!(paper.crumbled_away_before_completion);
        assert!(paper.spoken_predicates_all_universal.contains(&"this piece of paper"));

        // Verdict on the "inexpressible" and divine nature of language
        let verdict = InexpressibleAndDivineLanguage::verdict();
        assert!(verdict.inexpressible_verdict.contains("untrue"));
        assert!(verdict.divine_nature_of_language.contains("divine nature"));
        assert!(verdict.transition_to_perception.contains("perceive"));
    }

    #[test]
    fn full_chapter1_run_produces_mediated_universal_this_and_complete_trace() {
        let mut trace = PhenomenologicalTrace::new();
        let result = run(sample_method_of_experience(), &mut trace);

        assert!(result.method.get().immanent_criterion_established);
        assert!(result.method.get().determinate_negation_active);
        assert!(result.universal_now.contains("Day"));
        assert!(result.universal_now.contains("Hours"));
        assert!(result.universal_now.contains("Minutes"));
        assert!(result.universal_here.contains("before/behind"));
        assert!(result.universal_here.contains("above/below"));
        assert!(result.universal_here.contains("right/left"));
        assert!(result.universal_i.contains("Universal<I>"));
        assert!(result.negated_immediacy.implicit().contains("Wahr-nehmen"));

        let events = trace.events_for(BookPart::Ch1SenseCertainty);
        assert_eq!(events.len(), 12);

        // Check transition diversity across Chapter I
        assert!(events.iter().any(|e| e.kind == TransitionKind::DeterminateNegation));
        assert!(events.iter().any(|e| e.kind == TransitionKind::Critique));
        assert!(events.iter().any(|e| e.kind == TransitionKind::Reversal));
        assert!(events.iter().any(|e| e.kind == TransitionKind::Sublation));
        assert!(events.iter().any(|e| e.kind == TransitionKind::Inversion));

        // Check full paragraph and Meiner coverage inside the recorded trace
        let min_p = events.iter().map(|e| e.citation.para_start).min().unwrap();
        let max_p = events.iter().map(|e| e.citation.para_end).max().unwrap();
        let min_m = events.iter().map(|e| e.citation.meiner_start).min().unwrap();
        let max_m = events.iter().map(|e| e.citation.meiner_end).max().unwrap();
        assert_eq!((min_p, max_p), (1, 24));
        assert_eq!((min_m, max_m), (70, 79));
    }

    #[test]
    fn sublate_trait_chain_matches_run_output() {
        let mut trace_run = PhenomenologicalTrace::new();
        let out_run = run(sample_method_of_experience(), &mut trace_run);

        let mut trace_sublate = PhenomenologicalTrace::new();
        let out_sublate = ImmediateSenseCertainty::begin(sample_method_of_experience())
            .sublate(&mut trace_sublate)
            .sublate(&mut trace_sublate)
            .sublate(&mut trace_sublate)
            .sublate(&mut trace_sublate)
            .sublate(&mut trace_sublate);

        assert_eq!(out_run, out_sublate);
        assert_eq!(trace_run.len(), trace_sublate.len());
    }

    #[test]
    fn every_shape_of_consciousness_exposes_its_immanent_contradiction_via_examine() {
        let mut trace = PhenomenologicalTrace::new();

        let s0 = ImmediateSenseCertainty::begin(sample_method_of_experience());
        assert!(matches!(s0.examine(), Comparison::Contradiction(_)));
        let s1 = s0.experience(&mut trace);

        assert!(matches!(s1.examine(), Comparison::Contradiction(_)));
        let s2 = s1.experience(&mut trace);

        assert!(matches!(s2.examine(), Comparison::Contradiction(_)));
        let s3 = s2.experience(&mut trace);

        assert!(matches!(s3.examine(), Comparison::Contradiction(_)));
        let s4 = s3.experience(&mut trace);

        assert!(matches!(s4.examine(), Comparison::Contradiction(_)));
        let handoff = s4.experience(&mut trace);
        assert!(handoff.negated_immediacy.implicit().contains("Perception"));
    }
}

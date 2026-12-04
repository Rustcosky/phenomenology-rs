//! # Chapter II: Perception — Things and Illusoriness (`II.¶1–28`, `[M80–M93]`)
//!
//! Executable, type-checked Rust translation of **Chapter II** (*Die Wahrnehmung;
//! oder das Ding, und die Täuschung*) of G. W. F. Hegel's *Phenomenology of Spirit*
//! (Fuss & Dobbins 2019 translation; Felix Meiner pagination `[M80–M93]`).
//!
//! ## Dialectical Architecture
//!
//! Perception (*Wahrnehmen*) inherits the **mediated sensuous universal**
//! ([`dialectic::MediatedUniversalThis`]) produced by Chapter I's collapse of
//! Sense-Certainty and unfolds through five interconnected movements:
//!
//! 1. **[`thing`] (`II.¶1–9`, `[M80–M83]`)**: Establishes the perceptual principle
//!    (universality mediated by negation), the dual sense of *Aufhebung* (negate
//!    and retain), Hegel's canonical **Salt** (*white*, *tangy*, *cubical*,
//!    *specific density*), the structural tension of [`UniversalMedium`] (`Also`)
//!    vs [`ExclusiveOne`] (`One`) mediated by [`Property`]s, and consciousness's
//!    criterion of **self-sameness** with the possibility of **deception**
//!    (*Täuschung*).
//! 2. **[`first_cycle`] (`II.¶10–11`, `[M83–M84]`)**: Pure apprehending collapses
//!    through five self-blaming reversals (`One` → `Community` → `Exclusive One`
//!    → `Common Medium` → `Isolated Property` / bare sensuous `Being` and
//!    `Meaning`), forcing consciousness to reflect into itself.
//! 3. **[`second_cycle`] (`II.¶12–16`, `[M84–M87]`)**: Consciousness tries to
//!    separate pure apprehension from its own distorting reflection by splitting
//!    `One` and `Also` between Thing and itself — first making the Thing `One`
//!    and *our eyes/tongue/touch* the `Also`, then reversing so the Thing is an
//!    `Also` of "free materialities" while consciousness assumes the `One` via
//!    **`"insofar as"` (*insofern*)** — until it discovers both sides have
//!    alternately played both roles.
//! 4. **[`third_cycle`] (`II.¶17–23`, `[M87–M89]`)**: Consciousness splits the
//!    contradiction across **different things** (`für sich` vs `für anderes`,
//!    `essential character` vs `necessary yet unessential` manifold), only to see
//!    the thing **undone by its own essential property**, absolute negation
//!    self-sublate, the verbal split implode, and the **last `"insofar"`** collapse
//!    into the speculative identity of `FuerSich` and `FuerAnderes` in one and
//!    the same respect.
//! 5. **[`common_sense_critique`] (`II.¶24–28`, `[M90–M93]`)**: Exposes the
//!    sophistry of perceptual **"sound common sense"** (*gesunder
//!    Menschenverstand*), poorest where it imagines itself richest, swept into
//!    a maelstrom (*Wirbel*) of empty abstractions where it gives itself the lie
//!    — culminating in [`dialectic::UnconditionedUniversal`] and entry into
//!    Chapter III (**Force and Understanding**).

pub mod common_sense_critique;
pub mod first_cycle;
pub mod second_cycle;
pub mod thing;
pub mod third_cycle;

pub use common_sense_critique::{
    AttitudeTowardPureEssences, CommonSenseContradiction, EmptyAbstractionPair,
    SophisticalExpedient, SophistryBackfire, SoundCommonSense,
};
pub use first_cycle::{
    ApprehendedAsCommonMedium, ApprehendedAsCommunity, ApprehendedAsExclusiveOne,
    ApprehendedAsOne, DeceptionBlame, DeceptionBlameLog, FirstCycleContradiction,
    RelapseToSensuousBeing,
};
pub use second_cycle::{
    FreeMaterialities, InsofarGuard, RoleAssignment, SecondCycleContradiction,
    SelfReflectivePerception, SenseOrganDispersion, ThingAsAlsoConsciousnessAsOne,
    ThingAsOneConsciousnessAsAlso,
};
pub use thing::{
    ExclusiveOne, ImmediateSensuousThis, PerceptualPrinciple, PerceptualRole, Property,
    SenseModality, SublatedThis, Thing, UniversalMedium,
};
pub use third_cycle::{
    CollapsedInsofarUnity, DualInsofarOfUnequalImport, EssentialVsUnessentialSplit,
    EssentialityStatus, SplitAcrossDifferentThings, ThirdCycleContradiction, ValuedProperty,
};

use dialectic::{
    BookPart, ChapterManifest, Citation, MediatedUniversalThis, PhenomenologicalTrace,
    SectionCoverage, ShapeOfConsciousness, Sublate, UnconditionedUniversal,
};

/// Returns the complete structural coverage manifest for **Chapter II: Perception**
/// (`II.¶1–28`, `[M80–M93]`), accounting for all 28 Fuss & Dobbins paragraphs
/// contiguously with zero gaps.
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Ch2Perception,
        crate_name: "ch2_perception",
        sections: vec![
            SectionCoverage {
                heading: "Perceptual Principle, Sublated This, and the Thing of Multiple Properties (Salt)",
                rust_module: "thing",
                citation: Citation::new(BookPart::Ch2Perception, 1, 9, 80, 83),
                core_concepts: &[
                    "Wahrnehmen (Perception)",
                    "Aufheben (negate and retain)",
                    "Thing of Multiple Properties (Salt)",
                    "Universal Medium (Also / Auch / Dingheit)",
                    "Exclusive One (Eins)",
                    "Property (Eigenschaft)",
                    "Pure Apprehension & Deception (Täuschung)",
                ],
            },
            SectionCoverage {
                heading: "First Cycle of Perceptual Experience and Deception (Täuschung)",
                rust_module: "first_cycle",
                citation: Citation::new(BookPart::Ch2Perception, 10, 11, 83, 84),
                core_concepts: &[
                    "One -> Community -> Exclusive One -> Common Medium",
                    "Self-Blaming Deception (Täuschung)",
                    "Isolated Property -> Bare Sensuous Being",
                    "Relapse to Meaning (Meinen) & Involution",
                ],
            },
            SectionCoverage {
                heading: "Second Cycle: Splitting Unity (One) and Diversity (Also) Between Thing and Consciousness",
                rust_module: "second_cycle",
                citation: Citation::new(BookPart::Ch2Perception, 12, 16, 84, 87),
                core_concepts: &[
                    "Reflection into Self (Reflexion in sich)",
                    "Sense-Organ Fragmentation (Eyes, Tongue, Touch)",
                    "Bare Oneness Makes Things Alike",
                    "Free Materialities (freie Materien) & Outer Wrapping",
                    "First 'Insofar As' (Insofern)",
                    "Contrary Truth in the Thing Itself",
                ],
            },
            SectionCoverage {
                heading: "Third Cycle: Splitting Across Different Things (Für sich vs Für anderes, Essential vs Unessential)",
                rust_module: "third_cycle",
                citation: Citation::new(BookPart::Ch2Perception, 17, 23, 87, 89),
                core_concepts: &[
                    "Different Things (verschiedene Dinge)",
                    "Dual 'Insofar' of Unequal Import",
                    "Undone by Its Own Essential Property",
                    "Self-Sublating Absolute Negation",
                    "Sheerly Verbal 'Necessary Yet Unessential'",
                    "Collapse of Last 'Insofar' (Für sich <-> Für anderes)",
                    "Unconditioned Absolute Universality",
                ],
            },
            SectionCoverage {
                heading: "Critique of Perceptual 'Sound Common Sense' Sophistry and Entry into Understanding",
                rust_module: "common_sense_critique",
                citation: Citation::new(BookPart::Ch2Perception, 24, 28, 90, 93),
                core_concepts: &[
                    "Sophistical Perception ('Respects', 'Also', 'Insofar')",
                    "Sound Common Sense (gesunder Menschenverstand)",
                    "Poorest Where Imagining Itself Richest",
                    "Philosophical Mastery over Pure Essences",
                    "Maelstrom (Wirbel) of Empty Abstractions",
                    "Giving Itself the Lie (gibt sich selbst die Lüge)",
                ],
            },
        ],
    }
}

/// Executes the complete dialectical movement of **Chapter II: Perception**
/// (`II.¶1–28`, `[M80–M93]`):
///
/// Consumes Chapter I's [`MediatedUniversalThis`] by move, drives perceiving
/// consciousness through all three experiential cycles and the immanent critique
/// of "sound common sense," records every reversal and sublation in `trace`,
/// and yields [`UnconditionedUniversal`] for Chapter III (**Force and
/// Understanding**).
pub fn run(
    input: MediatedUniversalThis,
    trace: &mut PhenomenologicalTrace,
) -> UnconditionedUniversal {
    // II.¶1–9: Establish the Perceptual Principle and Hegel's Salt Thing.
    let principle: PerceptualPrinciple = input.sublate(trace);

    // II.¶10–11: First Cycle of Pure Apprehension and Self-Blaming Deception (Täuschung).
    let stage1_one = ApprehendedAsOne::begin(principle);
    let stage2_community = stage1_one.experience(trace);
    let stage3_exclusive_one = stage2_community.experience(trace);
    let stage4_common_medium = stage3_exclusive_one.experience(trace);
    let stage5_relapse = stage4_common_medium.experience(trace);

    // II.¶12–16: Second Cycle — Splitting One and Also Between Thing and Consciousness.
    let self_reflective = stage5_relapse.experience(trace);
    let thing_one_self_also = self_reflective.experience(trace);
    let thing_also_self_one = thing_one_self_also.experience(trace);

    // II.¶17–23: Third Cycle — Splitting Across Different Things & Collapse of Last 'Insofar'.
    let split_different_things = thing_also_self_one.experience(trace);
    let essential_vs_unessential = split_different_things.experience(trace);
    let collapsed_insofar = essential_vs_unessential.experience(trace);

    // II.¶24–28: Immanent Critique of "Sound Common Sense" & Sublation to Understanding.
    let sound_common_sense = collapsed_insofar.experience(trace);
    sound_common_sense.experience(trace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, Comparison, DeterminateNegation, MethodOfExperience, Moment, PrefaceResult,
    };

    /// Helper building a realistic Chapter I handoff (`MediatedUniversalThis`).
    fn sample_sense_certainty_handoff() -> MediatedUniversalThis {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve("TruthIsTheWhole", "The True is the whole".to_string())],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("PrefaceResult", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        MediatedUniversalThis {
            method: Moment::preserve("MethodOfExperience", method),
            universal_now: "mediated universal Now".to_string(),
            universal_here: "this simplex Here (tabletop)".to_string(),
            universal_i: "universal I".to_string(),
            negated_immediacy: AnSich::new("sublated immediate This".to_string()),
        }
    }

    #[test]
    fn manifest_covers_all_28_paragraphs_contiguously_with_exact_meiner_span() {
        let m = manifest();
        let audit = m.audit();
        assert!(
            audit.is_complete(),
            "Chapter II manifest must be 100% complete; missing={:?}, out_of_range={:?}",
            audit.missing_paragraphs,
            audit.out_of_range_paragraphs
        );
        assert_eq!(audit.expected_paragraphs, 28);
        assert_eq!(audit.covered_paragraphs, 28);
        assert!(audit.missing_paragraphs.is_empty());
        assert!(audit.out_of_range_paragraphs.is_empty());

        // Verify strict contiguity and zero overlaps across sections, plus Meiner span [M80–M93].
        let mut next_expected_para = 1u16;
        for sec in &m.sections {
            assert_eq!(sec.citation.para_start, next_expected_para);
            assert!(sec.citation.para_end >= sec.citation.para_start);
            next_expected_para = sec.citation.para_end + 1;
        }
        assert_eq!(next_expected_para, 29);
        assert_eq!(m.sections.first().unwrap().citation.meiner_start, 80);
        assert_eq!(m.sections.last().unwrap().citation.meiner_end, 93);
    }

    #[test]
    fn salt_anatomy_unites_indifferent_also_and_exclusive_one_via_properties() {
        let salt = Thing::salt("this simplex Here");
        assert_eq!(
            salt.property_names(),
            vec!["white", "tangy", "cubical", "specific_density"]
        );

        // II.¶6: All properties coexist in one simplex Here without affecting each other.
        assert!(salt.verify_indifferent_interpenetration());
        assert_eq!(
            salt.medium.also_conjunction(),
            "white and also tangy and also cubical and also specific_density"
        );

        // II.¶7: Each property is specific and excludes its contrary outside Salt's Also.
        assert!(salt.verify_exclusive_specificity());
        let black = Property::new("black", "white", SenseModality::Sight);
        let sweet = Property::new("sweet", "tangy", SenseModality::Taste);
        let spherical = Property::new("spherical", "cubical", SenseModality::Touch);
        assert!(salt.excludes_property(&black));
        assert!(salt.excludes_property(&sweet));
        assert!(salt.excludes_property(&spherical));

        // II.¶4: Dual meaning of Aufheben (negate immediacy, retain sensuous content as universal).
        let raw = ImmediateSensuousThis {
            raw_content: "white".to_string(),
            contrary_determination: "black".to_string(),
            modality: SenseModality::Sight,
        };
        let sublated = raw.determinate_negate();
        assert!(sublated.negated_immediacy);
        assert_eq!(sublated.retained_sensuous_content, "white");
        let prop = sublated.determinate_negate();
        assert!(prop.is_universal);
        assert!(prop.is_specific());

        // II.¶8: Thing forms a dialectical Syllogism (Also, Properties, One).
        let summary = salt.as_syllogism().mediate(|medium, props, one| {
            format!(
                "{} radiates {} properties across '{}'",
                one.singular_label,
                props.len(),
                medium.simplex_here
            )
        });
        assert!(summary.contains("salt radiates 4 properties"));
    }

    #[test]
    fn first_cycle_traverses_all_five_self_blaming_reversals_and_relapses_to_meinen() {
        let mut trace = PhenomenologicalTrace::new();
        let principle = sample_sense_certainty_handoff().sublate(&mut trace);
        assert!(principle.attribute_dissimilarity_to_deception("One", "Also"));

        // Stage 1: One -> universal property exceeds singularity
        let s1 = ApprehendedAsOne::begin(principle);
        assert!(matches!(
            s1.examine(),
            Comparison::Contradiction(FirstCycleContradiction::UniversalPropertyExceedsSingularity { .. })
        ));
        let s2 = s1.experience(&mut trace);

        // Stage 2: Community -> specific property disrupts continuum
        assert!(matches!(
            s2.examine(),
            Comparison::Contradiction(FirstCycleContradiction::SpecificPropertyDisruptsContinuum { .. })
        ));
        let s3 = s2.experience(&mut trace);

        // Stage 3: Exclusive One -> indifferent properties coexist inside One
        assert!(matches!(
            s3.examine(),
            Comparison::Contradiction(FirstCycleContradiction::IndifferentPropertiesCoexistInOne { .. })
        ));
        let s4 = s3.experience(&mut trace);

        // Stage 4: Common Medium -> dissolves into isolated property
        assert!(matches!(
            s4.examine(),
            Comparison::Contradiction(FirstCycleContradiction::MediumDissolvesIntoIsolatedProperty { .. })
        ));
        let s5 = s4.experience(&mut trace);

        // Stage 5: Relapse into bare sensuous being / Meinen lacking negativity
        assert!(!s5.retains_negativity());
        assert_eq!(s5.blame_log.len(), 4);
        assert!(matches!(
            s5.examine(),
            Comparison::Contradiction(
                FirstCycleContradiction::SensuousMeaningMutatesBackIntoPerception { .. }
            )
        ));

        let self_reflective = s5.experience(&mut trace);
        assert_eq!(self_reflective.first_cycle_blames.get().len(), 4);
    }

    #[test]
    fn second_cycle_inverts_thing_and_consciousness_between_one_and_also() {
        let mut trace = PhenomenologicalTrace::new();
        let principle = sample_sense_certainty_handoff().sublate(&mut trace);
        let self_reflective = ApprehendedAsOne::begin(principle)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace);

        assert!(matches!(
            self_reflective.examine(),
            Comparison::Contradiction(SecondCycleContradiction::ReflectionInterferesWithPureApprehension { .. })
        ));

        // Strategy 1 (II.¶13–14): Thing is One, Consciousness is Also (eyes, tongue, touch).
        let strat1 = self_reflective.experience(&mut trace);
        let organ_desc = strat1
            .consciousness_as_medium
            .explicit()
            .describe_fragmentation();
        assert!(organ_desc.contains("white only to our eyes"));
        assert!(organ_desc.contains("tangy only to our tongue"));
        assert!(organ_desc.contains("cubical only to our touch"));

        // Bare oneness makes all things alike — refuting Strategy 1!
        let other_one = ExclusiveOne {
            singular_label: "sugar".to_string(),
            excluded_contraries: vec![],
        };
        assert!(!strat1
            .thing_in_itself
            .implicit()
            .distinguishes_by_bare_oneness(&other_one));
        assert!(matches!(
            strat1.examine(),
            Comparison::Contradiction(SecondCycleContradiction::MereOnenessCannotDifferentiateThings { .. })
        ));

        // Strategy 2 (II.¶15–16): Thing is Also (free materialities), Consciousness is One ('insofar as').
        let strat2 = strat1.experience(&mut trace);
        assert!(strat2.roles_have_inverted());
        assert!(strat2
            .consciousness_unifying
            .explicit()
            .clauses
            .iter()
            .any(|c| c.contains("insofar as")));
        assert_eq!(strat2.thing_wrapping.implicit().material_modes.len(), 4);
        assert!(matches!(
            strat2.examine(),
            Comparison::Contradiction(
                SecondCycleContradiction::BothConsciousnessAndThingAlternateOneAndAlso { .. }
            )
        ));
    }

    #[test]
    fn third_cycle_undoes_essential_property_and_collapses_last_insofar() {
        let mut trace = PhenomenologicalTrace::new();
        let principle = sample_sense_certainty_handoff().sublate(&mut trace);
        let split_things = ApprehendedAsOne::begin(principle)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace);

        assert!(matches!(
            split_things.examine(),
            Comparison::Contradiction(ThirdCycleContradiction::ContrarietyReentersEachSeparateThing { .. })
        ));

        // II.¶18–21: Essential Character ('tangy') vs Necessary-Yet-Unessential (3 other properties).
        let ess_split = split_things.experience(&mut trace);
        assert_eq!(ess_split.essential_character.explicit().property.name, "tangy");
        let undone_by = ess_split.undone_by_essential_property();
        assert!(
            undone_by.as_deref().unwrap_or("").contains("sweet"),
            "Salt's essential 'tangy' must be undone via its relation to 'sweet' sugar"
        );
        assert_eq!(ess_split.verbal_contradiction_count(), 3);
        assert!(matches!(
            ess_split.examine(),
            Comparison::Contradiction(
                ThirdCycleContradiction::UndoneByOwnEssentialPropertyAndVerbalSplit {
                    verbal_contradiction_count: 3,
                    ..
                }
            )
        ));

        // II.¶22–23: Collapse of the last 'insofar' — speculative recoil unites FuerSich and FuerAnderes!
        let collapsed = ess_split.experience(&mut trace);
        assert!(collapsed.dual_insofar_collapsed);
        assert!(matches!(
            collapsed.examine(),
            Comparison::Contradiction(ThirdCycleContradiction::SelfRelationAndOtherRelationCoincide { .. })
        ));

        // II.¶24–28: Critique of Sound Common Sense — every expedient backfires!
        let common_sense = collapsed.experience(&mut trace);
        assert!(common_sense.attitude.poorest_where_imagining_richest());
        assert!(!common_sense.attitude.is_master_of_abstractions());
        assert!(AttitudeTowardPureEssences::PhilosophicalMastery.is_master_of_abstractions());

        let backfires = common_sense.evaluate_all_expedients();
        assert_eq!(backfires.len(), SophisticalExpedient::ALL.len());
        assert!(backfires.iter().all(|b| b.gives_itself_the_lie));
        assert!(matches!(
            common_sense.examine(),
            Comparison::Contradiction(CommonSenseContradiction::GivesItselfTheLieInMaelstrom {
                backfired_expedients: 6,
                coalescing_abstractions: 4,
            })
        ));
    }

    #[test]
    fn full_chapter_run_produces_unconditioned_universal_and_complete_trace() {
        let mut trace = PhenomenologicalTrace::new();
        let input = sample_sense_certainty_handoff();
        let expected_here = input.universal_here.clone();

        let output: UnconditionedUniversal = run(input, &mut trace);

        // Original Chapter I truth preserved as a Moment inside UnconditionedUniversal.
        assert_eq!(output.sense_truth.get().universal_here, expected_here);

        // Salt's four properties preserved in sublated unity.
        assert_eq!(
            output.unified_properties,
            vec!["white", "tangy", "cubical", "specific_density"]
        );

        // Being-for-self and being-for-other reconciled in mediated actuality (AnUndFuerSich).
        let actuality = output.being_for_self_and_other_united.actual();
        assert!(actuality.contains("Unconditioned Universal"));
        assert!(actuality.contains("being-for-itself"));
        assert!(actuality.contains("self-sublates"));

        // Phenomenological trace recorded every major stage across Chapter II.
        let ch2_events = trace.events_for(BookPart::Ch2Perception);
        assert!(
            ch2_events.len() >= 15,
            "Expected comprehensive trace of all Chapter II transitions, got {}",
            ch2_events.len()
        );
        assert!(ch2_events
            .iter()
            .any(|e| e.citation.para_start == 1 && e.citation.meiner_start == 80));
        assert!(ch2_events
            .iter()
            .any(|e| e.citation.para_end == 28 && e.citation.meiner_end == 93));
    }

    #[test]
    fn sound_common_sense_sublate_trait_and_display_representations_work() {
        let mut trace = PhenomenologicalTrace::new();
        let principle = sample_sense_certainty_handoff().sublate(&mut trace);
        let common_sense: SoundCommonSense = ApprehendedAsOne::begin(principle)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace);

        // Verify Display outputs for expedients, empty abstractions, and contradictions.
        for expedient in SophisticalExpedient::ALL {
            assert!(!expedient.to_string().is_empty());
        }
        for pair in EmptyAbstractionPair::ALL {
            assert!(!pair.to_string().is_empty());
        }
        if let Comparison::Contradiction(c) = common_sense.examine() {
            assert!(c.to_string().contains("maelstrom"));
            assert!(c.to_string().contains("gives itself the lie"));
        } else {
            panic!("SoundCommonSense must exhibit its maelstrom contradiction");
        }

        // Exercise Sublate<UnconditionedUniversal> directly.
        let result: UnconditionedUniversal = common_sense.sublate(&mut trace);
        assert_eq!(result.unified_properties.len(), 4);
        assert!(result
            .being_for_self_and_other_united
            .actual()
            .contains("Unconditioned Universal"));
    }
}

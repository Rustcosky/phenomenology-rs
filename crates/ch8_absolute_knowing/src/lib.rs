//! # Chapter VIII: Absolute Knowing (`VIII.¶1–44`, `[M517–M531]`)
//!
//! Executable, type-checked Rust translation of the culmination of G. W. F.
//! Hegel's *Phenomenology of Spirit* (Fuss & Dobbins 2019 translation; Felix
//! Meiner pagination `[M517–M531]`).
//!
//! ## Architecture & Dialectical Arc
//!
//! 1. [`reconciliation`] (`VIII.¶1–24`, `[M517–M523]`):
//!    - Surmounting Manifest Religion's bare form of representation (*Vorstellung*)
//!      and objectivity (`VIII.¶1–5`).
//!    - Gathering the three prior permutations of consciousness across the object's
//!      triadic syllogism (`VIII.¶6–11`): **Observational Reason** (*"The being of
//!      the I is a thing"*), **Pure Insight & Enlightenment** (*"The thing is I"* —
//!      Utility), and **Moral Self-Consciousness, Conscience & Forgiveness** (`I = I`).
//!    - Bilateral reconciliation of Manifest Religion (*an sich*, substantive content)
//!      and Self-Certain Conscience (*für sich*, form of self) via the **Beautiful
//!      Soul**, **Evil & Good**, and **Mutual Confession & Forgiveness** into
//!      `Subject = Substance` (`VIII.¶12–20`).
//!    - Attainment of **Absolute Knowing** (*absolutes Wissen*) and the pure element
//!      of **Science** (*Wissenschaft*), where Truth and Self-Certainty finally
//!      correspond (`VIII.¶21–24`).
//! 2. [`time_and_history_of_thought`] (`VIII.¶25–36`, `[M523–M528]`):
//!    - Priority of undeveloped noetic substance over conceptual form in actual
//!      reality (`VIII.¶25–27`).
//!    - **"Time is the Concept itself that is there"** (*Die Zeit ist der Begriff
//!      selbst, der da ist*), the sublation/annulment of Time (*Tilgung der Zeit*),
//!      Experience (*"Nothing is known that isn't in experience"*), and World-Spirit
//!      (`VIII.¶28–30`).
//!    - Historical-philosophical recollection of modern philosophy (`VIII.¶31–36`):
//!      crude religious community -> **Descartes & Spinoza** (thought & extension,
//!      selfless Oriental substance) -> **Leibniz** (individuality recoiling in horror)
//!      -> **Culture, Utility, Kant & Fichte** (`I = I`, thought & time) -> critique
//!      of **Schelling**'s abyss of the absolute (`A = A`) -> **True Spirit's strength**
//!      staying self-same in self-distantiation.
//! 3. [`science_release_and_calvary`] (`VIII.¶37–44`, `[M528–M531]`):
//!    - The pure ether of **Science** (*Science of Logic*) and its exact structural
//!      correspondence with the shapes of manifest Spirit (`VIII.¶37–38`).
//!    - Supereminent freedom returning into immediate **sense-consciousness**, knowing
//!      one's limit as knowingly **sacrificing oneself** (*Entäußerung*), and
//!      externalizing into **Space (Nature)** (`VIII.¶39–40`).
//!    - Externalization into **Time (History)** — the slow **gallery of portraits**,
//!      the **night of self-consciousness**, inwardizing **Recollection**
//!      (*Er-Innerung*), and the succession of the **realm of spirits** (`VIII.¶41–43`).
//!    - **Comprehended History** (*begriffene Geschichte*), the **Calvary of Absolute
//!      Spirit** (*die Schädelstätte des absoluten Geistes*), the **Schiller chalice**
//!      finale, and closing the circle back to the Preface (`VIII.¶44`).

pub mod reconciliation;
pub mod science_release_and_calvary;
pub mod time_and_history_of_thought;

use dialectic::{
    AbsoluteKnowledge, BookPart, ChapterManifest, Citation, ManifestSpiritInRepresentation,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate,
};

pub use reconciliation::{
    AbsoluteKnowingStandpoint, BeautifulSoulFate, BeautifulSoulInStasis, BilateralReconciliation,
    EnlightenmentUtility, EtherealStasisContradiction, GatheredConsciousnessMoments,
    ManifestReligionThreshold, MoralConscienceMoment, NoPhenomenologicalDiscrepancy,
    ObjectSyllogism, ObservationalThinghood, PracticalConceptionDialectic,
    SelfExternalizationImport, SyllogismDirection, UnitedSubjectSubstance, UniversalSingularI,
    VorstellungFormContradiction,
};
pub use science_release_and_calvary::{
    CalvaryOfAbsoluteSpirit, ComprehendedHistory, DualExternalization, EtherOfScience,
    HistoryInTime, KnowingOnesLimit, LogicalShapeCorrespondence, NatureInSpace,
    NightOfSelfConsciousness, SCHILLER_CHALICE, ScientificElement, SenseCertaintyReturn,
    SpiritPortrait,
};
pub use time_and_history_of_thought::{
    AbyssalAbsoluteContradiction, CrudeReligiousCommunity, DescartesAndSpinoza, ExperienceCycle,
    KantFichteIEqualsI, LeibnizianIndividuality, ModernPhilosophyRecollection,
    SchellingAbyssCritique, SublatedTime, SubstancePriorToConcept, TemporalDestinyContradiction,
    TimeAsExistingConcept, TrueSelfDistantiatingSpirit, WholeVsMomentsOrder,
    WorldSpiritConsummation,
};

/// Executes the complete dialectical movement of **Chapter VIII: Absolute Knowing**
/// (`VIII.¶1–44`, `[M517–M531]`), consuming [`ManifestSpiritInRepresentation`] from
/// Chapter VII, recording every sublation, critique, externalization, and
/// recollection in `trace`, and yielding [`AbsoluteKnowledge`].
pub fn run(
    input: ManifestSpiritInRepresentation,
    trace: &mut PhenomenologicalTrace,
) -> AbsoluteKnowledge {
    // Part I (VIII.¶1–24, [M517–M523]): Surmounting Vorstellung -> Gathering
    // Thinghood, Utility & Forgiveness -> Beautiful Soul -> Confession/Forgiveness
    // -> Subject = Substance -> Absolute Knowing & Pure Element of Science.
    let threshold = ManifestReligionThreshold::from_handoff(input);
    let gathered = threshold.experience(trace);
    let bilateral = gathered.into_bilateral_reconciliation(trace);
    let beautiful_soul = bilateral.enter_beautiful_soul();
    let practical = beautiful_soul.experience(trace);
    let subject_substance = practical.mutually_relinquish(trace);
    let absolute_knowing = subject_substance.sublate(trace).experience(trace);

    // Part II (VIII.¶25–36, [M523–M528]): Priority of Substance -> Time as
    // Existing Concept -> Sublation of Time -> Experience & World-Spirit ->
    // Recollection of Modern Philosophy (Descartes, Spinoza, Leibniz, Kant,
    // Fichte, Schelling -> True Spirit's Strength).
    let time_concept = SubstancePriorToConcept::new().confront_time(absolute_knowing, trace);
    let sublated_time = time_concept.experience(trace);
    let modern_philosophy = sublated_time.recollect_modern_philosophy(trace);

    // Part III (VIII.¶37–44, [M528–M531]): Ether of Science (Logic <->
    // Phenomenology) -> Free Release to Sense-Certainty & Knowing One's Limit ->
    // Sacrifice into Nature (Space) & History (Time / Gallery / Er-Innerung) ->
    // Comprehended History, Calvary of Absolute Spirit & Schiller Chalice.
    let ether = EtherOfScience::enter(modern_philosophy, trace);
    let limit = ether.recognize_limit_and_freedom();
    let externalized = limit.sacrifice_into_externalization(trace);
    let comprehended = externalized.comprehend_history(trace);

    comprehended.sublate(trace)
}

/// Returns the complete structural coverage manifest for **Chapter VIII: Absolute
/// Knowing**, contiguously accounting for all 44 Fuss & Dobbins paragraphs
/// (`VIII.¶1–44`) across Felix Meiner pages `[M517–M531]` with zero gaps.
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Ch8AbsoluteKnowing,
        crate_name: "ch8_absolute_knowing",
        sections: vec![
            SectionCoverage {
                heading: "Overcoming Representational Form (Vorstellung) & Object as Syllogism",
                rust_module: "reconciliation::ManifestReligionThreshold",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 1, 5, 517, 517),
                core_concepts: &[
                    "Manifest Religion in Vorstellung",
                    "Negative & Positive Self-Externalization",
                    "Object as Triadic Syllogism",
                ],
            },
            SectionCoverage {
                heading: "Gathering the Three Moments of Consciousness (Thinghood, Utility, Conscience/Forgiveness)",
                rust_module: "reconciliation::GatheredConsciousnessMoments",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 6, 11, 517, 519),
                core_concepts: &[
                    "Observational Reason (The being of the I is a thing)",
                    "Enlightenment Utility (The thing is I)",
                    "Moral Conscience, Action & Forgiveness (I = I)",
                ],
            },
            SectionCoverage {
                heading: "Bilateral Reconciliation, Beautiful Soul, Good & Evil, Confession & Forgiveness, Subject = Substance",
                rust_module: "reconciliation::BilateralReconciliation",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 12, 20, 519, 523),
                core_concepts: &[
                    "Religion (An-Sich) vs. Conscience (Für-Sich)",
                    "Beautiful Soul in Conceptual Stasis",
                    "Evil (Acting) vs. Good (Judging)",
                    "Mutual Relinquishment & Subject = Substance",
                ],
            },
            SectionCoverage {
                heading: "Absolute Knowing & the Pure Element of Science",
                rust_module: "reconciliation::AbsoluteKnowingStandpoint",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 21, 24, 523, 523),
                core_concepts: &[
                    "Absolute Knowing (Absolutes Wissen)",
                    "Truth Equal to Self-Certainty",
                    "Science (Wissenschaft)",
                    "Universal-Singular I",
                ],
            },
            SectionCoverage {
                heading: "Priority of Substance, Time as the Existing Concept, Sublation of Time & World-Spirit",
                rust_module: "time_and_history_of_thought::TimeAsExistingConcept",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 25, 30, 523, 526),
                core_concepts: &[
                    "Noetic Substance Prior to Concept",
                    "Time is the Concept Itself (Die Zeit ist der Begriff selbst)",
                    "Annulment/Sublation of Time (Tilgung der Zeit)",
                    "Nothing Known Outside Experience",
                    "World-Spirit (Weltgeist)",
                ],
            },
            SectionCoverage {
                heading: "Actual History & Philosophical Recollection of Modern Philosophy",
                rust_module: "time_and_history_of_thought::ModernPhilosophyRecollection",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 31, 36, 526, 528),
                core_concepts: &[
                    "Crude Religious Community",
                    "Descartes & Spinoza (Thought/Extension, Oriental Substance)",
                    "Leibniz (Individuality Recoiling in Horror)",
                    "Kant & Fichte (I = I, Thought & Time)",
                    "Schelling Critique (Abyss of the Absolute)",
                    "Spirit's Strength in Self-Distantiation",
                ],
            },
            SectionCoverage {
                heading: "The Pure Ether of Science (Science of Logic vs. Phenomenology of Spirit)",
                rust_module: "science_release_and_calvary::EtherOfScience",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 37, 38, 528, 529),
                core_concepts: &[
                    "Ether of Pure Conception",
                    "Science of Logic vs. Phenomenology",
                    "Correspondence of Logical Moments and Shapes of Spirit",
                ],
            },
            SectionCoverage {
                heading: "Supereminent Freedom, Knowing One's Limit, Sacrifice & Nature (Space)",
                rust_module: "science_release_and_calvary::KnowingOnesLimit",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 39, 40, 529, 530),
                core_concepts: &[
                    "Free Release back to Sense-Certainty",
                    "Knowing One's Limit as Self-Sacrifice (Entäußerung)",
                    "Nature as Externalization in Space",
                ],
            },
            SectionCoverage {
                heading: "History (Time), Gallery of Portraits, Night of Self-Consciousness & Er-Innerung",
                rust_module: "science_release_and_calvary::HistoryInTime",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 41, 43, 530, 530),
                core_concepts: &[
                    "History as Externalization in Time",
                    "Gallery of Portraits (Galerie von Bildern)",
                    "Night of Self-Consciousness & Recollection (Er-Innerung)",
                    "Realm of Spirits Disclosing Conceptual Depth",
                ],
            },
            SectionCoverage {
                heading: "Comprehended History, Calvary of Absolute Spirit & Schiller Chalice Finale",
                rust_module: "science_release_and_calvary::ComprehendedHistory",
                citation: Citation::new(BookPart::Ch8AbsoluteKnowing, 44, 44, 530, 531),
                core_concepts: &[
                    "Comprehended History (begriffene Geschichte)",
                    "Calvary of Absolute Spirit (Schädelstätte)",
                    "Contrast with Lifeless Isolation (das leblose Einsame)",
                    "Schiller Chalice Finale",
                ],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, AnUndFuerSich, Comparison, DeterminateNegation, EthicalSubstance, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment, PrefaceResult,
        RationalCertainty, ReconciledSpirit, TransitionKind, UnconditionedUniversal,
    };

    /// Builds a valid Chapter VII -> Chapter VIII handoff carrying the entire
    /// preserved lineage from Preface through Manifest Religion.
    fn sample_chapter_vii_handoff() -> ManifestSpiritInRepresentation {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve(
                "TruthIsTheWhole",
                "The True is the whole".to_string(),
            )],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("Introduction", method),
            universal_now: "Universal Now".to_string(),
            universal_here: "Universal Here".to_string(),
            universal_i: "Universal I".to_string(),
            negated_immediacy: AnSich::new("Mediated sensuous universal".to_string()),
        };
        let perception = UnconditionedUniversal {
            sense_truth: Moment::preserve("SenseCertainty", sense),
            unified_properties: vec!["white".to_string(), "tart".to_string(), "cubical".to_string()],
            being_for_self_and_other_united: AnUndFuerSich::new(
                "Unconditioned universality".to_string(),
            ),
        };
        let understanding = InfinityAndSelfRelation {
            perceptual_truth: Moment::preserve("Perception", perception),
            law_of_inversion_grasped: true,
            curtain_drawn_back: true,
            infinite_self_distinction: FuerSich::new("Infinity".to_string()),
        };
        let self_consciousness = RationalCertainty {
            understanding_truth: Moment::preserve("Understanding", understanding),
            labor_formed_selfhood: true,
            singular_will_surrendered: true,
            category_certainty_of_all_reality: FuerSich::new(
                "Certainty of being all reality".to_string(),
            ),
        };
        let reason = EthicalSubstance {
            rational_certainty: Moment::preserve("SelfConsciousness", self_consciousness),
            infinite_judgment_sublated: true,
            formal_law_testing_overcome: true,
            living_ethical_substance: AnUndFuerSich::new("Living Ethical Substance".to_string()),
        };
        let spirit = ReconciledSpirit {
            ethical_truth: Moment::preserve("Reason", reason),
            confession_and_forgiveness_achieved: true,
            reconciliatory_yes: AnUndFuerSich::new(
                "The reconciliatory Yes: appearing God amidst pure knowing".to_string(),
            ),
        };
        ManifestSpiritInRepresentation {
            reconciled_spirit: Moment::preserve("Spirit", spirit),
            community_spirit_actualized: true,
            representation_form_remaining: true,
            absolute_content_in_vorstellung: AnSich::new(
                "Absolute Spirit in the spiritual community (Gemeinde), still under pictorial Vorstellung"
                    .to_string(),
            ),
        }
    }

    #[test]
    fn manifest_covers_all_44_paragraphs_contiguously_with_exact_meiner_span() {
        let m = manifest();
        let audit = m.audit();
        assert!(audit.is_complete(), "Missing: {:?}", audit.missing_paragraphs);
        assert_eq!(audit.expected_paragraphs, 44);
        assert_eq!(audit.covered_paragraphs, 44);
        assert!(audit.out_of_range_paragraphs.is_empty());

        // Check strict contiguity (no overlaps, no gaps)
        let mut next_para = 1u16;
        let mut min_meiner = u16::MAX;
        let mut max_meiner = 0u16;
        for sec in &m.sections {
            assert_eq!(
                sec.citation.para_start, next_para,
                "Expected paragraph {} at '{}'",
                next_para, sec.heading
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            next_para = sec.citation.para_end + 1;
            min_meiner = min_meiner.min(sec.citation.meiner_start);
            max_meiner = max_meiner.max(sec.citation.meiner_end);
        }
        assert_eq!(next_para, 45);
        assert_eq!(
            (min_meiner, max_meiner),
            BookPart::Ch8AbsoluteKnowing.expected_meiner_span()
        );
    }

    #[test]
    fn gathering_thinghood_utility_forgiveness_and_manifest_religion() {
        let mut trace = PhenomenologicalTrace::new();
        let threshold = ManifestReligionThreshold::from_handoff(sample_chapter_vii_handoff());

        // Manifest Religion still exhibits the contradiction of representational form
        assert!(matches!(threshold.examine(), Comparison::Contradiction(_)));

        // Object syllogism traverses in both directions (VIII.¶4)
        let down = threshold
            .object_syllogism
            .traverse(SyllogismDirection::UniversalToIndividual);
        let up = threshold
            .object_syllogism
            .traverse(SyllogismDirection::IndividualToUniversal);
        assert!(down.implicit().contains("Immediate Being"));
        assert!(up.implicit().contains("sublated individuality"));

        // Gather the three moments of consciousness (VIII.¶6–11)
        let gathered = threshold.experience(&mut trace);
        assert_eq!(
            gathered
                .observational_thinghood
                .get()
                .infinite_judgment
                .sentence,
            "The being of the I is a thing"
        );
        assert_eq!(
            gathered
                .enlightenment_utility
                .get()
                .reversed_judgment
                .sentence,
            "The thing is I"
        );
        assert!(gathered.moral_conscience.get().consolidates_all_moments());

        // Direct test of the speculative recoil from Observational Thinghood -> Utility -> Conscience
        let obs = ObservationalThinghood::new();
        let util = obs.determinate_negate();
        assert!(util.self_relatedness_is_fleeting_moment);
        let conscience = util.determinate_negate();
        assert!(conscience.forgiveness_relented_resistance);

        // Bilateral reconciliation -> Beautiful Soul -> Practical Good/Evil -> Subject = Substance -> Absolute Knowing
        let bilateral = gathered.into_bilateral_reconciliation(&mut trace);
        let beautiful_soul = bilateral.enter_beautiful_soul();
        assert!(matches!(
            beautiful_soul.examine(),
            Comparison::Contradiction(_)
        ));

        // Test the negative ethereal-vapor fate of the Beautiful Soul (VIII.¶14)
        let ethereal = beautiful_soul.clone().refuse_realization();
        assert!(matches!(
            ethereal,
            BeautifulSoulFate::PinesAwayEthereally(_)
        ));

        // Positive move -> Mutual relinquishment -> Absolute Knowing
        let practical = beautiful_soul.experience(&mut trace);
        assert!(practical.both_mediated_by_negativity);
        let united = practical.mutually_relinquish(&mut trace);
        assert!(united
            .subject_is_substance
            .sentence
            .contains("subject is the substance"));

        let ak = united.sublate(&mut trace);
        // Uniquely in Absolute Knowing, Certainty and Truth correspond!
        assert_eq!(ak.examine(), Comparison::Corresponds);
        assert!(ak.truth_equals_certainty);
        assert!(ak.element_is_science);
    }

    #[test]
    fn sublation_of_time_and_modern_philosophy_critiques() {
        let mut trace = PhenomenologicalTrace::new();
        let threshold = ManifestReligionThreshold::from_handoff(sample_chapter_vii_handoff());
        let ak = threshold
            .experience(&mut trace)
            .into_bilateral_reconciliation(&mut trace)
            .enter_beautiful_soul()
            .experience(&mut trace)
            .mutually_relinquish(&mut trace)
            .sublate(&mut trace)
            .experience(&mut trace);

        let substance_priority = SubstancePriorToConcept::new();
        assert!(substance_priority.representation_is_concealment);
        assert_eq!(
            substance_priority.consciousness_order,
            WholeVsMomentsOrder::WholeBeforeMomentsInConsciousness
        );
        assert_eq!(
            substance_priority.conceptual_order,
            WholeVsMomentsOrder::MomentsBeforeWholeInConcept
        );

        let time_concept = substance_priority.confront_time(ak, &mut trace);
        assert!(time_concept
            .certainty()
            .contains("Time is the Concept itself"));
        assert!(matches!(
            time_concept.examine(),
            Comparison::Contradiction(_)
        ));

        // Sublating Time annuls alien temporal destiny into comprehended intuition
        let sublated_time = time_concept.experience(&mut trace);
        assert!(sublated_time.time_annulled_by_concept);
        assert!(sublated_time.experience_cycle.reaches_beginning_only_at_end);
        assert!(sublated_time.world_spirit.religion_precedes_science_in_time);
        assert!(sublated_time.world_spirit.science_alone_truly_knows_spirit);

        // Modern Philosophy Recollection: Descartes/Spinoza -> Leibniz -> Kant/Fichte -> Schelling -> True Spirit
        let modern = sublated_time.recollect_modern_philosophy(&mut trace);
        assert!(modern.descartes_spinoza.get().revives_oriental_substance);
        assert!(modern.descartes_spinoza.get().lacks_self_consciousness);
        assert!(modern.leibniz_individuality.get().recoil_from_selfless_substance);
        assert!(modern
            .true_spirit
            .kant_fichte_preserved
            .get()
            .new_unity_thought_time
            .contains("time"));

        // Verify Schelling's abyssal absolute triggers immanent critique contradiction
        let schelling = DescartesAndSpinoza::new()
            .determinate_negate()
            .determinate_negate()
            .confront_schelling_identity();
        assert!(matches!(
            schelling.examine(),
            Comparison::Contradiction(_)
        ));
    }

    #[test]
    fn full_chapter_viii_pipeline_nature_history_schiller_and_close_the_circle() {
        let mut trace = PhenomenologicalTrace::new();
        let handoff = sample_chapter_vii_handoff();

        let absolute_knowledge = run(handoff, &mut trace);

        // Core flags on AbsoluteKnowledge
        assert!(absolute_knowledge.representation_sublated_into_concept);
        assert!(absolute_knowledge.time_sublated_by_concept);
        assert!(absolute_knowledge.nature_and_history_released);
        assert!(absolute_knowledge
            .pure_concept
            .actual()
            .contains("begriffene Geschichte"));
        assert!(absolute_knowledge
            .pure_concept
            .actual()
            .contains("Schädelstätte"));
        assert_eq!(absolute_knowledge.schiller_chalice, SCHILLER_CHALICE);
        assert!(absolute_knowledge
            .schiller_chalice
            .contains("from the chalice of this realm of spirits"));
        assert!(absolute_knowledge
            .schiller_chalice
            .contains("does there foam forth to Geist its infinity."));

        // Verify rich PhenomenologicalTrace coverage across all TransitionKinds used
        let ch8_events = trace.events_for(BookPart::Ch8AbsoluteKnowing);
        assert!(
            ch8_events.len() >= 15,
            "Expected at least 15 dialectical events in Ch. VIII, got {}",
            ch8_events.len()
        );
        assert!(ch8_events
            .iter()
            .any(|e| e.kind == TransitionKind::Externalization));
        assert!(ch8_events
            .iter()
            .any(|e| e.kind == TransitionKind::Recollection));
        assert!(ch8_events
            .iter()
            .any(|e| e.kind == TransitionKind::Reconciliation));
        assert!(ch8_events
            .iter()
            .any(|e| e.kind == TransitionKind::Critique));

        // Verify Ether of Science, Nature/History release, and Night of Self-Consciousness
        let mut isolated_trace = PhenomenologicalTrace::new();
        let ether = EtherOfScience::enter(
            SubstancePriorToConcept::new()
                .confront_time(
                    ManifestReligionThreshold::from_handoff(sample_chapter_vii_handoff())
                        .experience(&mut isolated_trace)
                        .into_bilateral_reconciliation(&mut isolated_trace)
                        .enter_beautiful_soul()
                        .experience(&mut isolated_trace)
                        .mutually_relinquish(&mut isolated_trace)
                        .sublate(&mut isolated_trace)
                        .experience(&mut isolated_trace),
                    &mut isolated_trace,
                )
                .experience(&mut isolated_trace)
                .recollect_modern_philosophy(&mut isolated_trace),
            &mut isolated_trace,
        );
        assert!(ether.spirit_and_science_content_equal());
        let dual = ether
            .recognize_limit_and_freedom()
            .sacrifice_into_externalization(&mut isolated_trace);
        assert!(dual.nature_in_space.living_immediate_becoming);
        assert!(dual.nature_in_space.generates_the_subject);
        assert!(dual.history_in_time.all_reborn_stages_elevated());
        assert!(dual
            .sense_certainty_return
            .get()
            .supereminent_freedom_and_surety);
        let comprehended = dual.comprehend_history(&mut isolated_trace);
        assert!(comprehended.calvary.reality_truth_and_certainty_of_throne);
        assert!(comprehended.calvary.avoids_lifeless_isolation);

        // Close the Hegelian circle back to PrefaceResult!
        let closed_circle = absolute_knowledge.close_the_circle();
        assert!(closed_circle.substance_is_subject);
        assert!(closed_circle.speculative_method_ready);
        assert_eq!(closed_circle.preserved_insights.len(), 2);
        assert_eq!(
            closed_circle.preserved_insights[0].label(),
            "AbsoluteConcept"
        );
        assert_eq!(
            closed_circle.preserved_insights[1].label(),
            "CalvaryOfAbsoluteSpirit"
        );
        assert!(closed_circle.preserved_insights[1]
            .get()
            .contains("chalice of this realm of spirits"));
    }

    #[test]
    fn runtime_trace_covers_every_paragraph_1_through_44_and_all_logic_correspondences() {
        let mut trace = PhenomenologicalTrace::new();
        let _ak = run(sample_chapter_vii_handoff(), &mut trace);

        let events = trace.events_for(BookPart::Ch8AbsoluteKnowing);
        let mut seen = [false; 45];
        for ev in &events {
            for p in ev.citation.para_start..=ev.citation.para_end {
                seen[p as usize] = true;
            }
        }
        for (p, covered) in seen.iter().enumerate().skip(1) {
            assert!(
                *covered,
                "Paragraph VIII.¶{p} was not recorded in runtime PhenomenologicalTrace"
            );
        }

        // Verify speculative recoil of Observational Thinghood swaps subject and predicate
        let recoiled = ObservationalThinghood::new().recoil_into_utility();
        assert_eq!(recoiled.subject, "a sensuous immediate thing (a bone)");
        assert_eq!(recoiled.predicate, "The being of the I");

        // Verify contradiction Display formatting and NightOfSelfConsciousness elevation
        let portrait = SpiritPortrait {
            title: "Test World",
            stage_depth: 3,
            substance_digested: "digested wealth",
        };
        let night = NightOfSelfConsciousness::inwardize_and_reborn(&portrait);
        assert!(night.starts_at_higher_stage());
        assert_eq!(night.reborn_stage, 4);
        assert!(night
            .preserved_in_recollection
            .explicit()
            .contains("Er-Innerung"));
    }
}

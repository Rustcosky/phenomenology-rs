//! # Preface (`P.1–100`, `[M3–M57]`) — Scientific Cognition, Substance as Subject, and the Speculative Proposition
//!
//! Executable, type-checked Rust translation of the **Preface** (*Vorrede*) to
//! G. W. F. Hegel's *Phenomenology of Spirit* (Fuss & Dobbins translation, 2019;
//! Felix Meiner German pagination `[M3–M57]`).
//!
//! ## Architectural Structure
//! The Preface unfolds across six focused submodules corresponding directly to Hegel's
//! own structural divisions in `P.1–100`:
//!
//! 1. [`science_and_formalism`] (`P.1–19`, `[M3–M13]`): Critique of prefatory summaries,
//!    bud/blossom/fruit organic unity, edifying intuitionism vs. Science, birth-time of a
//!    new era & acorn-to-oak, exoteric intelligibility, and monochromatic formalism ("the
//!    night in which all cows are black").
//! 2. [`substance_as_subject`] (`P.20–30`, `[M14–M19]`): Substance coequally as Subject,
//!    the gravity/pains/patience/toil of the negative, Truth as the whole and result,
//!    Aristotle's telic self-movement, anticipating the Absolute as subject, immanent
//!    refutation of principles, and Spirit knowing itself as Spirit = Science.
//! 3. [`bildung_and_negativity`] (`P.31–48`, `[M19–M29]`): The aether of Science and the
//!    ladder of self-certainty ("walking on one's head", against "shot out of a pistol"),
//!    World-Spirit's cultivation (*Bildung*) & inorganic nature, the familiar (*bekannt*)
//!    vs. truly known (*erkannt*), the awesome power of the negative / Understanding
//!    (enduring death), liquefying fixed thoughts into fluid Concepts, consciousness,
//!    experience (*Erfahrung*), and the threshold of Logic.
//! 4. [`cognition_and_method`] (`P.49–79`, `[M29–M43]`): Dissolving rigid True vs. False
//!    ("minted coin", oil & water), historical vs. mathematical cognition (Pythagorean
//!    theorem, external construction, quantity, dead space & paralyzed time / numerical unit),
//!    the **Bacchanalian revel**, formalistic schematism (Kantian triplicity, two-color
//!    palette, skeleton & grocer's tins) vs. self-specifying conception, Being as Thinking
//!    (*Nous*, *eidos* = species), cunning of noetic activity, and speculative rhythm.
//! 5. [`speculative_proposition`] (`P.80–92`, `[M43–M49]`): Strenuous work of conception,
//!    representational & ratiocinative (*räsonnierendes*) thinking vs. conceptual thinking,
//!    the **Speculative Proposition** (*spekulativer Satz* — recoil *Gegenstoß*, meter/accent
//!    rhythm, `"God is being"`, `"The real is the universal"`, rereading, plasticity), and
//!    dialectical self-movement superseding formal proof.
//! 6. [`ethos_of_science`] (`P.93–100`, `[M49–M57]`): Critique of unreasoning smugness
//!    (shoe-and-foot prejudice), "natural philosophizing" (genius / chicory for coffee &
//!    common sense / bestial oracle within trampling the roots of humanity), the false
//!    "royal road", Plato's *Parmenides*, Spirit's slow organic maturation, and individual
//!    self-forgetting — culminating in [`dialectic::PrefaceResult`].

pub mod bildung_and_negativity;
pub mod cognition_and_method;
pub mod ethos_of_science;
pub mod science_and_formalism;
pub mod speculative_proposition;
pub mod substance_as_subject;

use dialectic::{
    BookPart, ChapterManifest, Citation, PhenomenologicalTrace, PrefaceResult, SectionCoverage,
};

/// Executes the complete dialectical movement of Hegel's **Preface** (`P.1–100`, `[M3–M57]`),
/// recording every critique, reversal, inversion, and sublation in `trace` and yielding the
/// strongly typed inter-chapter handoff [`PrefaceResult`] consumed by the Introduction.
pub fn run(trace: &mut PhenomenologicalTrace) -> PrefaceResult {
    let science_threshold = science_and_formalism::execute(trace);
    let self_knowing_spirit = substance_as_subject::execute(science_threshold, trace);
    let logic_bridge = bildung_and_negativity::execute(self_knowing_spirit, trace);
    let being_as_thinking = cognition_and_method::execute(logic_bridge, trace);
    let speculative_method = speculative_proposition::execute(being_as_thinking, trace);
    ethos_of_science::execute(speculative_method, trace)
}

/// Returns the complete, gap-free structural manifest for [`BookPart::Preface`] covering
/// every single paragraph `P.1–100` (`[M3–M57]`) with zero gaps and zero overlaps.
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Preface,
        crate_name: "preface",
        sections: vec![
            SectionCoverage {
                heading: "Critique of Prefatory Summaries, Bud/Blossom/Fruit Organic Unity, and Philosophy Becoming Actual Knowing",
                rust_module: "science_and_formalism",
                citation: Citation::new(BookPart::Preface, 1, 7, 3, 6),
                core_concepts: &[
                    "PrefatoryStandpoint",
                    "BareResultAsCorpse",
                    "BudBlossomFruit",
                    "EngagementDifficulty",
                    "ActualKnowing",
                ],
            },
            SectionCoverage {
                heading: "Critique of Edifying Intuitionism, Prophetic Murk, and Vacant Depth",
                rust_module: "science_and_formalism",
                citation: Citation::new(BookPart::Preface, 8, 12, 6, 9),
                core_concepts: &[
                    "EdifyingIntuitionism",
                    "HistoricalGazeShift",
                    "Horos",
                    "VacantDepth",
                    "WisdomInSleepAsDreams",
                ],
            },
            SectionCoverage {
                heading: "Birth-Time of a New Era, Acorn vs. Oak, Exoteric Science, and Monochromatic Formalism",
                rust_module: "science_and_formalism",
                citation: Citation::new(BookPart::Preface, 13, 19, 9, 13),
                core_concepts: &[
                    "EpochalBirthTransition",
                    "QualitativeLeap",
                    "AcornVsMightyOak",
                    "ExotericIntelligibility",
                    "NightInWhichAllCowsAreBlack",
                ],
            },
            SectionCoverage {
                heading: "Substance Coequally as Subject, Labor of the Negative, and Truth as Integral Whole",
                rust_module: "substance_as_subject",
                citation: Citation::new(BookPart::Preface, 20, 24, 14, 16),
                core_concepts: &[
                    "InertSubstanceStandpoint",
                    "LivingSubstanceAsSubject",
                    "LaborOfTheNegative",
                    "TruthAsWhole",
                    "EmbryoToCultivatedReason",
                ],
            },
            SectionCoverage {
                heading: "Aristotle's Telic Self-Movement, Anticipatory Predication, Immanent Refutation, and Spirit as Science",
                rust_module: "substance_as_subject",
                citation: Citation::new(BookPart::Preface, 25, 30, 16, 19),
                core_concepts: &[
                    "TelicSelfMovement",
                    "AnticipatorySubjectProposition",
                    "ImmanentPrincipleRefutation",
                    "SpiritualSubstance",
                    "SelfKnowingSpiritAsScience",
                ],
            },
            SectionCoverage {
                heading: "The Aether of Science, the Ladder of Self-Certainty, Against 'Shot Out of a Pistol', and World-Spirit's Bildung",
                rust_module: "bildung_and_negativity",
                citation: Citation::new(BookPart::Preface, 31, 38, 19, 24),
                core_concepts: &[
                    "AetherOfScience",
                    "WalkingOnOnesHead",
                    "ShotOutOfAPistol",
                    "IndividualCultivation",
                    "InorganicNature",
                ],
            },
            SectionCoverage {
                heading: "The Familiar vs. Truly Known, Awesome Power of the Negative / Understanding, and Liquefying Fixed Thoughts",
                rust_module: "bildung_and_negativity",
                citation: Citation::new(BookPart::Preface, 39, 44, 24, 27),
                core_concepts: &[
                    "BekanntNichtErkannt",
                    "AnalyticUnderstanding",
                    "TarryingWithTheNegative",
                    "Zauberkraft",
                    "LiquefyingFixedThoughts",
                ],
            },
            SectionCoverage {
                heading: "Consciousness, Experience (Erfahrung), Disparity as Mover, and Transition from Phenomenology to Logic",
                rust_module: "bildung_and_negativity",
                citation: Citation::new(BookPart::Preface, 45, 48, 27, 29),
                core_concepts: &[
                    "ConsciousnessDisparity",
                    "ExperienceMovement",
                    "DemocritusVoidSurpassedAsSelf",
                    "PhenomenologyToLogicBridge",
                ],
            },
            SectionCoverage {
                heading: "Dissolving Rigid True vs. False ('Minted Coin', Oil and Water) and Historical Truths",
                rust_module: "cognition_and_method",
                citation: Citation::new(BookPart::Preface, 49, 53, 29, 31),
                core_concepts: &[
                    "RigidTrueFalseDualism",
                    "MintedCoin",
                    "OilAndWaterMixture",
                    "HistoricalTruth",
                ],
            },
            SectionCoverage {
                heading: "Critique of Mathematical Cognition (Pythagorean Theorem, External Construction, Dead Space & Paralyzed Time)",
                rust_module: "cognition_and_method",
                citation: Citation::new(BookPart::Preface, 54, 61, 31, 34),
                core_concepts: &[
                    "PythagoreanProofAnalysis",
                    "DualProcessiveBecoming",
                    "DeadSpace",
                    "ParalyzedTimeNumericalUnit",
                    "IncommensurabilityLimit",
                ],
            },
            SectionCoverage {
                heading: "Philosophical Actuality, the Bacchanalian Revel, and Scientific Method as Logic",
                rust_module: "cognition_and_method",
                citation: Citation::new(BookPart::Preface, 62, 66, 34, 37),
                core_concepts: &[
                    "BacchanalianRevel",
                    "PlacidPellucidRepose",
                    "MethodAsLogic",
                    "HunchAndHurrahRejected",
                ],
            },
            SectionCoverage {
                heading: "Critique of Formalistic Schematism (Kantian Triplicity, Two-Color Palette, Skeleton & Grocer's Tins) vs. Self-Specifying Conception",
                rust_module: "cognition_and_method",
                citation: Citation::new(BookPart::Preface, 67, 73, 37, 40),
                core_concepts: &[
                    "FormalisticSchematism",
                    "TwoColorPalette",
                    "SunClearCosmicChart",
                    "TabularUnderstanding",
                    "SelfSpecifyingConcept",
                ],
            },
            SectionCoverage {
                heading: "Being as Thinking, Quality, Anaxagoras's Nous, Eidos as Species, Cunning of Noetic Activity, and Speculative Rhythm",
                rust_module: "cognition_and_method",
                citation: Citation::new(BookPart::Preface, 74, 79, 40, 43),
                core_concepts: &[
                    "BeingAsThinking",
                    "AnaxagorasNous",
                    "EidosEqualsSpecies",
                    "CunningOfNoeticActivity",
                    "SpeculativeRhythm",
                ],
            },
            SectionCoverage {
                heading: "Strenuous Work of Conception; Representational & Ratiocinative Thinking vs. Conceptual Thinking",
                rust_module: "speculative_proposition",
                citation: Citation::new(BookPart::Preface, 80, 85, 43, 46),
                core_concepts: &[
                    "RatiocinativeThinking",
                    "NegativeVanityOfEmptyI",
                    "FixedSubjectFounders",
                    "Restraint",
                ],
            },
            SectionCoverage {
                heading: "The Speculative Proposition (Gegenstoß Recoil, Meter/Accent Rhythm, 'God Is Being', 'The Real Is the Universal', Dialectical Self-Movement)",
                rust_module: "speculative_proposition",
                citation: Citation::new(BookPart::Preface, 86, 92, 46, 49),
                core_concepts: &[
                    "SpeculativeProposition",
                    "GegenstossRecoil",
                    "MeterAccentRhythm",
                    "PlasticExposition",
                    "DialecticalMovementVsProof",
                ],
            },
            SectionCoverage {
                heading: "Critique of Unreasoning Smugness (Shoe and Foot), Natural Philosophizing (Genius & Common Sense), and the False Royal Road",
                rust_module: "ethos_of_science",
                citation: Citation::new(BookPart::Preface, 93, 97, 49, 52),
                core_concepts: &[
                    "ShoeAndFootPrejudice",
                    "NaturalPhilosophizing",
                    "GeniusRevelationChicory",
                    "TramplesRootsOfHumanity",
                    "RoyalRoadCritique",
                ],
            },
            SectionCoverage {
                heading: "Plato's Parmenides, Spirit's Organic Maturation, Public vs. Spokespersons, and Individual Self-Forgetting",
                rust_module: "ethos_of_science",
                citation: Citation::new(BookPart::Preface, 98, 100, 52, 57),
                core_concepts: &[
                    "PlatosParmenides",
                    "PublicVsSpokespersons",
                    "TruthAppearsWhenRipe",
                    "IndividualSelfForgetting",
                    "PrefaceResult",
                ],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{AnSich, Comparison, DeterminateNegation, Moment, ShapeOfConsciousness};

    use crate::bildung_and_negativity::{
        AetherLadderContradiction, AnalyticUnderstanding, AttitudeTowardDeath, ExperienceMovement,
        FamiliarRepresentation, FixedThoughtDeterminations, HistoricalStudyMode,
        NaturalConsciousnessAtAether,
    };
    use crate::cognition_and_method::{
        BacchanalianRevel, DualProcessiveBecoming, FormalisticSchematism, HistoricalTruth,
        MathematicalProofCritique, RigidTrueFalseDualism, TrueFalseMisconception,
    };
    use crate::ethos_of_science::{
        NaturalPhilosophizing, NaturalPhilosophizingContradiction, ShoeAndFootPrejudice,
    };
    use crate::science_and_formalism::{
        Bud, DepthMeasurement, EdifyingIntuitionism, EngagementDifficulty, EpochalBirthTransition,
        FormalismContradiction, HistoricalGazeShift, MonochromaticFormalism, OrganicUnfolding,
        PrefatoryStandpoint, PrefatorySummary,
    };
    use crate::speculative_proposition::{
        ExecutedSpeculativeExample, FormalProofRegress, LinguisticDesignation, MeterAccentRhythm,
        PlasticExposition, RatiocinativeContradiction, RatiocinativeThinking,
        SpeculativeMethodEstablished, SpeculativePropositionAnalysis,
    };
    use crate::substance_as_subject::{
        cultivate_embryo_into_reason, AnticipatorySubjectProposition, AxiomaticPrinciple, Embryo,
        InertSubstanceStandpoint, LaborOfTheNegative, LivingSubstanceAsSubject,
        OneSidedSubstanceMode, SelfKnowingSpirit, TelicSelfMovement,
    };

    // -----------------------------------------------------------------------
    // Manifest & Paragraph Coverage Invariants (P.1–100, [M3–M57])
    // -----------------------------------------------------------------------

    #[test]
    fn manifest_covers_all_100_paragraphs_contiguously_with_exact_meiner_span() {
        let m = manifest();
        assert_eq!(m.part, BookPart::Preface);
        assert_eq!(m.crate_name, "preface");

        let audit = m.audit();
        assert!(audit.is_complete(), "Audit failed: {audit:?}");
        assert_eq!(audit.expected_paragraphs, 100);
        assert_eq!(audit.covered_paragraphs, 100);
        assert!(audit.missing_paragraphs.is_empty());
        assert!(audit.out_of_range_paragraphs.is_empty());

        // Enforce strict contiguity (no overlaps and no gaps) and exact Meiner bounds (3..=57).
        let mut expected_next_para = 1u16;
        for sec in &m.sections {
            assert_eq!(
                sec.citation.para_start, expected_next_para,
                "Gap or overlap at section '{}'",
                sec.heading
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            assert!(sec.citation.meiner_end >= sec.citation.meiner_start);
            expected_next_para = sec.citation.para_end + 1;
        }
        assert_eq!(expected_next_para, 101);
        assert_eq!(m.sections.first().unwrap().citation.meiner_start, 3);
        assert_eq!(m.sections.last().unwrap().citation.meiner_end, 57);
    }

    // -----------------------------------------------------------------------
    // Full End-to-End Pipeline Execution & Trace Verification
    // -----------------------------------------------------------------------

    #[test]
    fn full_preface_pipeline_runs_and_produces_complete_result_and_trace() {
        let mut trace = PhenomenologicalTrace::new();
        let result = run(&mut trace);

        assert!(result.substance_is_subject);
        assert!(result.speculative_method_ready);
        assert_eq!(result.preserved_insights.len(), 6);

        let preface_events = trace.events_for(BookPart::Preface);
        assert!(
            preface_events.len() >= 15,
            "Expected rich trace covering all movements, got {}",
            preface_events.len()
        );
        for ev in preface_events {
            assert!(ev.citation.para_start >= 1 && ev.citation.para_end <= 100);
            assert!(ev.citation.meiner_start >= 3 && ev.citation.meiner_end <= 57);
            assert!(!ev.shape.is_empty());
            assert!(!ev.certainty_claim.is_empty());
            assert!(!ev.contradiction.is_empty());
            assert!(!ev.determinate_result.is_empty());
        }
    }

    // -----------------------------------------------------------------------
    // Movement 1 (P.1–19): Prefatory Critique, Bud/Blossom/Fruit, Edification, Formalism
    // -----------------------------------------------------------------------

    #[test]
    fn movement_1_bud_blossom_fruit_and_prefatory_critique() {
        assert!(EngagementDifficulty::PassingJudgment < EngagementDifficulty::Comprehending);
        assert!(EngagementDifficulty::Comprehending < EngagementDifficulty::Explication);
        assert!(PrefatoryStandpoint::rank_activity(EngagementDifficulty::Explication)
            .contains("hardest"));

        let bud = Bud {
            latent_vitality: "initial systemic principle",
        };
        let blossom = bud.determinate_negate();
        let fruit = blossom.determinate_negate();
        assert_eq!(fruit.superseded_bud.label(), "Bud");
        assert_eq!(fruit.superseded_blossom.label(), "Blossom");

        let misguided = PrefatoryStandpoint::new(PrefatorySummary {
            bare_purpose: "Outline".into(),
            unrealized_impetus: "Bent".into(),
            bare_result: "Corpse".into(),
            rival_variance: "Rival".into(),
            mistaken_for_actual_knowing: true,
        });
        assert!(matches!(misguided.examine(), Comparison::Contradiction(_)));

        let modest = PrefatoryStandpoint::new(PrefatorySummary {
            bare_purpose: "Introductory orientation".into(),
            unrealized_impetus: "Beginning of cultivation".into(),
            bare_result: "Provisional sketch".into(),
            rival_variance: "Context".into(),
            mistaken_for_actual_knowing: false,
        });
        assert_eq!(modest.examine(), Comparison::Corresponds);
    }

    #[test]
    fn movement_1_edifying_intuitionism_oak_acorn_and_night_of_black_cows() {
        let mut trace = PhenomenologicalTrace::new();
        let organic = OrganicUnfolding::from_bud(Moment::preserve("Cultivation", "Start".into()));
        assert_eq!(organic.equally_necessary_moments().len(), 3);

        let vacant = DepthMeasurement {
            respects_horos: false,
            disclosure_scope: 0,
        };
        assert!(vacant.is_vacant_depth());

        let edifying = EdifyingIntuitionism::new(
            Moment::preserve("Goal", organic),
            HistoricalGazeShift::DestituteDesertWanderer,
            false,
        );
        assert!(matches!(edifying.examine(), Comparison::Contradiction(_)));

        let birth: EpochalBirthTransition = edifying.experience(&mut trace);
        assert!(birth.symptoms.frivolousness && birth.symptoms.boredom);
        let (oak, formalism): (_, MonochromaticFormalism) = birth.elaborate_acorn_into_oak(&mut trace);
        assert!(oak.actual().exoteric_intelligibility);

        let coated = formalism.coat_externally();
        assert_eq!(coated.len(), 3);
        assert!(coated[0].contains("A = A"));
        assert!(matches!(
            formalism.examine(),
            Comparison::Contradiction(FormalismContradiction::NightInWhichAllCowsAreBlack { .. })
        ));
    }

    // -----------------------------------------------------------------------
    // Movement 2 (P.20–30): Substance as Subject, Negative Labor, Telos, Spirit
    // -----------------------------------------------------------------------

    #[test]
    fn movement_2_substance_subject_labor_embryo_telos_and_refutation() {
        for mode in [
            OneSidedSubstanceMode::SpinozisticOneSubstance,
            OneSidedSubstanceMode::AbstractThoughtUniversality,
            OneSidedSubstanceMode::ImmediateIntellectualIntuition,
        ] {
            assert!(!InertSubstanceStandpoint::diagnose(mode).is_empty());
        }

        let play = LaborOfTheNegative::love_at_play_without_negative();
        assert!(play.lapses_into_edification());
        let full = LaborOfTheNegative::full();
        assert!(!full.lapses_into_edification());

        let cultivated = cultivate_embryo_into_reason(AnSich::new(Embryo {
            implicit_humanity: "embryo (an sich)",
        }));
        assert!(cultivated.actual().reconciled_with_opposition);

        let mut trace = PhenomenologicalTrace::new();
        let threshold = science_and_formalism::execute(&mut trace);
        let living = LivingSubstanceAsSubject::instantiate(Moment::preserve("Threshold", threshold));
        assert!(living.bears_labor_of_negative());

        let telic = TelicSelfMovement::from_living_substance(living);
        assert!(telic.result_equals_telic_beginning());

        let anticipatory = AnticipatorySubjectProposition::new(
            Moment::preserve("Telos", telic),
            "God",
            vec!["eternal", "love"],
        );
        assert!(matches!(anticipatory.examine(), Comparison::Contradiction(_)));

        let principle = AxiomaticPrinciple {
            statement: "Mere principle",
            is_only_beginning: true,
        };
        let developed = principle.determinate_negate();
        assert!(developed.positive_development_of_content.contains("systemic"));
    }

    // -----------------------------------------------------------------------
    // Movement 3 (P.31–48): Aether/Ladder, Bildung, Bekannt/Erkannt, Death, Fluidity
    // -----------------------------------------------------------------------

    #[test]
    fn movement_3_aether_ladder_pistol_bekannt_death_and_liquefying_thoughts() {
        let mut trace = PhenomenologicalTrace::new();
        let threshold = science_and_formalism::execute(&mut trace);
        let spirit: SelfKnowingSpirit = substance_as_subject::execute(threshold, &mut trace);

        let without_ladder =
            NaturalConsciousnessAtAether::without_ladder(Moment::preserve("Spirit", spirit.clone()));
        assert!(matches!(
            without_ladder.examine(),
            Comparison::Contradiction(AetherLadderContradiction::WalkingOnOnesHead { .. })
        ));

        let pistol =
            NaturalConsciousnessAtAether::shot_out_of_a_pistol(Moment::preserve("Spirit", spirit));
        assert!(matches!(
            pistol.examine(),
            Comparison::Contradiction(AetherLadderContradiction::ShotOutOfAPistol)
        ));

        let cult = without_ladder.experience(&mut trace);
        let familiar: FamiliarRepresentation = cult.assimilate_inorganic_nature(&mut trace);
        assert!(matches!(familiar.examine(), Comparison::Contradiction(_)));

        let understanding: AnalyticUnderstanding = familiar.experience(&mut trace);
        assert!(understanding.wields_magical_power_of_negative());
        assert!(AnalyticUnderstanding::critique_attitude(AttitudeTowardDeath::EffeteBeautyShrinking)
            .contains("hates the Understanding"));

        let fixed = FixedThoughtDeterminations {
            science_horizon: understanding.science_horizon,
            study_mode: HistoricalStudyMode::ModernLiquefyingFixedThoughts,
            rigid_thoughts: understanding.detached_thought_determinations,
            i_clings_to_rigidity: true,
        };
        let fluid = fixed.determinate_negate();
        assert!(fluid.self_moving_spiritual_entities);
        assert_eq!(fluid.liquefied_concepts.len(), 6);

        let exp = ExperienceMovement::undergo("immediate sense-being");
        assert!(exp.returned_actuality.actual().contains("possession of consciousness"));
    }

    // -----------------------------------------------------------------------
    // Movement 4 (P.49–79): True/False, Math Critique, Bacchanalian Revel, Schematism, Nous
    // -----------------------------------------------------------------------

    #[test]
    fn movement_4_true_false_math_revel_schematism_and_nous() {
        for m in [
            TrueFalseMisconception::MintedCoin,
            TrueFalseMisconception::DrossFromPureMetal,
            TrueFalseMisconception::OilAndWaterMixture,
            TrueFalseMisconception::HypostatizedFalsityAndEvil,
        ] {
            assert!(!RigidTrueFalseDualism::diagnose(m).is_empty());
        }

        let hist = HistoricalTruth::canonical_examples();
        assert_eq!(hist.len(), 2);
        assert!(hist[0].question.contains("Caesar"));
        assert!(hist[1].question.contains("furlong"));

        let dual = DualProcessiveBecoming::unify("Concept");
        assert!(dual.integrated_whole.actual().contains("Dually processive"));

        let mut trace = PhenomenologicalTrace::new();
        let t = science_and_formalism::execute(&mut trace);
        let s = substance_as_subject::execute(t, &mut trace);
        let bridge = bildung_and_negativity::execute(s, &mut trace);

        let math = MathematicalProofCritique::pythagorean_example(
            Moment::preserve("Bridge", bridge),
            hist,
        );
        assert!(matches!(math.examine(), Comparison::Contradiction(_)));

        let revel: BacchanalianRevel = math.experience(&mut trace);
        assert!(revel.all_participants_intoxicated());
        assert!(revel.placid_pellucid_repose);
        assert_eq!(revel.recollected_shapes().len(), 4);
        assert!(revel.participants[0].fate().contains("dissolves straightaway"));

        let schematism = FormalisticSchematism::canonical_caricature(Moment::preserve("Revel", revel));
        assert!(schematism.paint_with_two_colors(true, "Rome").contains("red"));
        assert!(schematism.paint_with_two_colors(false, "Alps").contains("green"));
        assert!(matches!(schematism.examine(), Comparison::Contradiction(_)));

        let self_spec = schematism.experience(&mut trace);
        assert!(self_spec.immersed_in_objects_inner_necessity);
        let being_thinking = dialectic::Sublate::sublate(self_spec, &mut trace);
        assert!(being_thinking.eidos_equals_species);
        assert!(being_thinking.cunning_of_noetic_activity);
    }

    // -----------------------------------------------------------------------
    // Movement 5 (P.80–92): Ratiocination vs. Speculative Proposition (Gegenstoß)
    // -----------------------------------------------------------------------

    #[test]
    fn movement_5_ratiocination_and_speculative_proposition_recoil() {
        let god_being = ExecutedSpeculativeExample::enact("God", "being", "God is being");
        assert_eq!(god_being.initial_subject, "God");
        assert_eq!(god_being.substantive_predicate, "being");
        assert_eq!(god_being.recoiled_subject, "being");
        assert_eq!(god_being.recoiled_predicate, "God");
        assert!(god_being.requires_rereading);

        let real_univ = ExecutedSpeculativeExample::enact(
            "The real",
            "the universal",
            "The real is the universal",
        );
        assert_eq!(real_univ.recoiled_subject, "the universal");
        assert_eq!(real_univ.recoiled_predicate, "The real");

        let rhythm = MeterAccentRhythm::harmonize("God is being");
        assert!(rhythm.resulting_harmony.contains("Rhythmic harmony"));

        assert!(PlasticExposition {
            mixes_speculative_and_conventional: false
        }
        .achieves_plasticity());
        assert!(!PlasticExposition {
            mixes_speculative_and_conventional: true
        }
        .achieves_plasticity());

        assert!(!LinguisticDesignation::BareName("God").is_directly_conceptual());
        assert!(LinguisticDesignation::PureConcept("being").is_directly_conceptual());

        let moved = FormalProofRegress {
            unexpressed_speculative_content: "Bottled up",
            appeals_to_inner_intuition: false,
        }
        .determinate_negate();
        assert!(moved
            .preferred_pure_concepts
            .iter()
            .all(|d| d.is_directly_conceptual()));

        // Verify both negative-vanity and fixed-subject contradictions in RatiocinativeThinking
        let mut trace = PhenomenologicalTrace::new();
        let t = science_and_formalism::execute(&mut trace);
        let s = substance_as_subject::execute(t, &mut trace);
        let b = bildung_and_negativity::execute(s, &mut trace);
        let bt = cognition_and_method::execute(b, &mut trace);

        let neg = RatiocinativeThinking::negative_vanity(Moment::preserve("BT", bt.clone()), "Truth");
        assert!(matches!(
            neg.examine(),
            Comparison::Contradiction(RatiocinativeContradiction::NegativeVanityOfEmptyI { .. })
        ));

        let pos = RatiocinativeThinking::positive_predication(
            Moment::preserve("BT", bt),
            "God",
            "being",
        );
        assert!(matches!(
            pos.examine(),
            Comparison::Contradiction(
                RatiocinativeContradiction::FixedSubjectFoundersUnderCounterblow { .. }
            )
        ));
    }

    // -----------------------------------------------------------------------
    // Movement 6 (P.93–100): Shoe-and-Foot, Natural Philosophizing, Royal Road, Maturation
    // -----------------------------------------------------------------------

    #[test]
    fn movement_6_natural_philosophizing_humanity_and_organic_maturation() {
        let mut trace = PhenomenologicalTrace::new();
        let t = science_and_formalism::execute(&mut trace);
        let s = substance_as_subject::execute(t, &mut trace);
        let b = bildung_and_negativity::execute(s, &mut trace);
        let bt = cognition_and_method::execute(b, &mut trace);
        let analysis = SpeculativePropositionAnalysis::execute_canonical_examples(
            Moment::preserve("BT", bt),
        );
        let method = SpeculativeMethodEstablished {
            speculative_proposition: Moment::preserve("SpecProp", analysis),
            dialectical_form_retained: true,
        };

        let shoe = ShoeAndFootPrejudice::new(Moment::preserve("Method", method.clone()));
        assert!(matches!(shoe.examine(), Comparison::Contradiction(_)));

        let genius = NaturalPhilosophizing::genius_revelation(Moment::preserve("Method", method.clone()));
        assert!(matches!(
            genius.examine(),
            Comparison::Contradiction(NaturalPhilosophizingContradiction::NeitherFishNorFowl { .. })
        ));

        let common_sense =
            NaturalPhilosophizing::sound_common_sense(Moment::preserve("Method", method));
        assert!(matches!(
            common_sense.examine(),
            Comparison::Contradiction(
                NaturalPhilosophizingContradiction::TramplesRootsOfHumanity { .. }
            )
        ));

        let royal = common_sense.experience(&mut trace);
        let vindication = dialectic::Sublate::sublate(royal, &mut trace);
        assert!(vindication.ancient_solace.platos_parmenides.contains("Parmenides"));
        assert!(vindication.public_and_time.truth_appears_only_when_ripe);
        assert!(vindication.individual_ethos.individual_forgets_self);

        let result = dialectic::Sublate::sublate(vindication, &mut trace);
        assert!(result.substance_is_subject);
        assert!(result.speculative_method_ready);
    }
}

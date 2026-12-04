//! # Chapter IV: Self-Certainty's Truth (`IV.¶1–95`, `[M121–M157]`)
//!
//! Executable, type-checked Rust translation of Chapter IV of G. W. F. Hegel's
//! *The Phenomenology of Spirit* (Fuss & Dobbins 2019 translation, Felix Meiner
//! pagination `[M121–M157]`).
//!
//! ## Dialectical Architecture
//!
//! Chapter IV consumes Chapter III's [`InfinityAndSelfRelation`] by move and
//! drives self-consciousness across three major submodules until **Reason**
//! ([`RationalCertainty`]) dawns at `IV.¶95 [M157]`:
//!
//! 1. [`desire_and_life`] (`IV.¶1–22`, `[M121–M127]`):
//!    - [`ImmediateSelfConsciousness`]: entering the homeland of truth; the
//!      static tautology `"I am I"` (*Ich bin Ich*) vs. subsisting otherness.
//!    - [`Life`] & [`SimplexGenus`]: the fluid universal medium dividing into
//!      living shapes, consuming inorganic nature, reversing consumption into
//!      dissolution and dissolution into individuation.
//!    - [`Desire`] (*Begierde*): fails to win lasting satisfaction by destroying
//!      mere living objects; satisfaction comes **only in another
//!      self-consciousness** -> [`ConceptOfSpirit`] (*"an I that is a we and a
//!      we that is an I"*).
//! 2. [`mastery_and_servitude`] — **IV.A** (`IV.¶23–46`, `[M127–M136]`):
//!    - [`PureRecognition`]: double movement of recognition (*Anerkennung*)
//!      where unilateral action is useless.
//!    - [`LifeAndDeathStruggle`]: risking life vs. mere personhood vs. lethal
//!      murder (abstract negation destroying recognition) -> asymmetric split
//!      into [`Master`] (*Herr*) and [`Servant`] (*Knecht*).
//!    - [`MasterAndServant`]: Master's two syllogisms and dialectical reversal
//!      into dependence; Servant's liberation through **Absolute Fear**,
//!      **Service**, and **Formative Labor** (contrasted with **Contumacy /
//!      Stubbornness**, *Eigensinn*, when absolute fear is absent) ->
//!      [`FormativeSelfhood`].
//! 3. [`freedom_of_self_consciousness`] — **IV.B** (`IV.¶47–95`, `[M136–M157]`):
//!    - [`ThinkingSelfConsciousness`]: Concept (*Begriff*) vs. Representation
//!      (*Vorstellung*).
//!    - [`Stoicism`]: freedom in pure thought (*on the throne or in chains*),
//!      collapsing into tautological `"reasonableness"` and tedium (*Langeweile*).
//!    - [`Skepticism`]: actualized negativity collapsing into performative
//!      self-contradiction and the oscillation of **squabbling children**.
//!    - [`UnhappyConsciousness`] (*Das unglückliche Bewußtsein*): internalizing
//!      the split into Unchangeable vs. Changeable across three concrete phases:
//!      - **Phase 1**: [`Devotion`] (*Andacht* / *"musical mentation"*) -> the
//!        **empty grave**.
//!      - **Phase 2**: [`SanctifiedWorkAndGratitude`] (*Danksagung*) -> irony of
//!        giving thanks asserting stubborn particularity.
//!      - **Phase 3**: [`AsceticSelfMortification`] & [`Mediator`] (*Vermittler*)
//!        syllogism -> concrete fourfold sacrifice turning singular will into
//!        universal will -> [`RationalCertainty`].

pub mod desire_and_life;
pub mod freedom_of_self_consciousness;
pub mod mastery_and_servitude;

pub use desire_and_life::{
    ConceptOfSpirit, ConsumptionOutcome, Desire, DesireContradiction, DualObject,
    ImmediateSelfConsciousness, ImmediateSelfContradiction, Life, LifeCirculationReport,
    LivingShape, ObjectNegationMode, PreservedConsciousnessMoments, SimplexGenus,
};
pub use freedom_of_self_consciousness::{
    AsceticContradiction, AsceticLoopResult, AsceticSelfMortification, CognitiveMode, Devotion,
    DevotionContradiction, DevotionSearchResult, GratitudeContradiction, GratitudeIrony,
    IncarnationParadox, MediationOutcome, Mediator, SanctifiedWorkAndGratitude, SanctifiedWorld,
    SelfRenunciation, SkepticalContradiction, SkepticalPerformativeAct, Skepticism, SocialStation,
    SquabblePole, SquabblingChildren, StoicContradiction, StoicCriterionAnswer, Stoicism,
    ThinkingSelfConsciousness, UnhappyBifurcationContradiction, UnhappyConsciousness, UnhappyPole,
    VictoryIsDefeat,
};
pub use mastery_and_servitude::{
    Combatant, FearExperience, FormativeLabor, FormativeSelfhood, IndependentThing,
    LifeAndDeathStruggle, Master, MasterAndServant, MasteryReversal, MasteryServitudeReversal,
    PureRecognition, RecognitionActor, RecognitionStatus, Servant, ServiceDiscipline,
    ServitudeOutcome, StruggleContradiction, StruggleOutcome, simulate_struggle,
};

use dialectic::{
    BookPart, ChapterManifest, Citation, InfinityAndSelfRelation, PhenomenologicalTrace,
    RationalCertainty, SectionCoverage, ShapeOfConsciousness, Sublate,
};

/// Executes the complete dialectical movement of **Chapter IV: Self-Certainty's
/// Truth** (`IV.¶1–95`, `[M121–M157]`).
///
/// Consumes Chapter III's [`InfinityAndSelfRelation`] by move, records every
/// immanent contradiction, reversal, inversion, and sublation into `trace`,
/// and yields Chapter V's starting standpoint: [`RationalCertainty`].
pub fn run(
    input: InfinityAndSelfRelation,
    trace: &mut PhenomenologicalTrace,
) -> RationalCertainty {
    // IV.¶1–22 [M121–M127]: Homeland of Truth -> Desire & Life -> Concept of Spirit
    let immediate = ImmediateSelfConsciousness::enter_homeland_of_truth(input);
    let desire = immediate.experience(trace);
    let spirit_concept = desire.experience(trace);

    // IV.A (IV.¶23–46 [M127–M136]): Recognition -> Life-and-Death Struggle -> Mastery & Servitude
    let struggle = spirit_concept.sublate(trace);
    let master_and_servant = struggle.experience(trace);
    let formative_selfhood = master_and_servant.experience(trace);

    // IV.B (IV.¶47–95 [M136–M157]): Thinking -> Stoicism -> Skepticism -> Unhappy Consciousness (3 phases) -> Reason
    let thinking = formative_selfhood.sublate(trace);
    let stoicism = thinking.sublate(trace);
    let skepticism = stoicism.experience(trace);
    let unhappy = skepticism.experience(trace);
    let devotion = unhappy.experience(trace);
    let sanctified_work = devotion.experience(trace);
    let ascetic_and_mediator = sanctified_work.experience(trace);

    ascetic_and_mediator.experience(trace)
}

/// Returns the complete paragraph-coverage manifest for **Chapter IV**
/// (`IV.¶1–95`, `[M121–M157]`), mapping all 95 Fuss & Dobbins paragraphs
/// contiguously with zero gaps across its three submodules.
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Ch4SelfConsciousness,
        crate_name: "ch4_self_consciousness",
        sections: vec![
            SectionCoverage {
                heading: "Homeland of Truth: From Static Tautology ('I am I') to Desire",
                rust_module: "desire_and_life",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 1, 7, 121, 122),
                core_concepts: &[
                    "Self-Consciousness",
                    "Homeland of Truth",
                    "I = I Tautology",
                    "Dual Object",
                    "Desire (Begierde)",
                ],
            },
            SectionCoverage {
                heading: "Life, Independent Life-Forms, Process of Life, and the Simplex Genus",
                rust_module: "desire_and_life",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 8, 15, 122, 125),
                core_concepts: &[
                    "Life (Leben)",
                    "Fluid Universal Medium",
                    "Living Shape",
                    "Life as Process",
                    "Double Reversal",
                    "Simplex Genus (Gattung)",
                ],
            },
            SectionCoverage {
                heading: "Experience of Desire, Dual Reflection, and the Concept of Spirit",
                rust_module: "desire_and_life",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 16, 22, 125, 127),
                core_concepts: &[
                    "Endless Loop of Desire",
                    "Self-Negating Object",
                    "Dual Reflection",
                    "Concept of Spirit",
                    "I that is We and We that is I",
                    "Daylight of Spirit's Presence",
                ],
            },
            SectionCoverage {
                heading: "IV.A Pure Concept of Mutual Recognition (Anerkennung)",
                rust_module: "mastery_and_servitude",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 23, 29, 127, 129),
                core_concepts: &[
                    "Recognition (Anerkennung)",
                    "Double Movement",
                    "Futility of Unilateral Action",
                    "Letting the Other Go Free",
                    "Interplay of Forces in Self-Consciousness",
                ],
            },
            SectionCoverage {
                heading: "IV.A Unequal Extremes, Life-and-Death Struggle, and Abstract Negation of Death",
                rust_module: "mastery_and_servitude",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 30, 36, 129, 132),
                core_concepts: &[
                    "Unequal Extremes",
                    "Risking Life",
                    "Mere Personhood",
                    "Life-and-Death Struggle",
                    "Abstract Negation by Death",
                    "Essentiality of Life",
                ],
            },
            SectionCoverage {
                heading: "IV.A Mastery (Herrschaft), Enjoyment, and Its Dialectical Reversal",
                rust_module: "mastery_and_servitude",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 37, 41, 132, 134),
                core_concepts: &[
                    "Master (Herr)",
                    "Two Syllogisms of Mastery",
                    "Enjoyment (Genuss)",
                    "One-Sided Recognition",
                    "Dialectical Reversal of Mastery",
                ],
            },
            SectionCoverage {
                heading: "IV.A Servitude (Knechtschaft): Absolute Fear, Service, Formative Labor, and Contumacy",
                rust_module: "mastery_and_servitude",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 42, 46, 134, 136),
                core_concepts: &[
                    "Servant (Knecht)",
                    "Absolute Fear of Death",
                    "Service (Dienst)",
                    "Formative Labor (Arbeit / Bilden)",
                    "Desire Held in Check",
                    "Contumacy / Stubbornness (Eigensinn)",
                ],
            },
            SectionCoverage {
                heading: "IV.B Emergence of Thinking Self-Consciousness: Concept vs. Representation",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 47, 49, 136, 138),
                core_concepts: &[
                    "Thinking (Denken)",
                    "Concept (Begriff)",
                    "Representation (Vorstellung)",
                    "Unity of Form and Presence-to-Self",
                ],
            },
            SectionCoverage {
                heading: "IV.B Stoicism: Freedom in Pure Thought and Perplexity Over the Criterion",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 50, 54, 138, 140),
                core_concepts: &[
                    "Stoicism",
                    "On the Throne or in Chains",
                    "Impassivity",
                    "Contentless Reasonableness",
                    "Tedious Edification (Langeweile)",
                ],
            },
            SectionCoverage {
                heading: "IV.B Skepticism: Actualized Negativity and Performative Self-Contradiction",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 55, 62, 140, 144),
                core_concepts: &[
                    "Skepticism",
                    "Ataraxia",
                    "Dialectical Tumult",
                    "Performative Self-Contradiction",
                    "Squabbling Contrarious Brats",
                ],
            },
            SectionCoverage {
                heading: "IV.B The Unhappy Consciousness: Bifurcation and the Incarnate Beyond",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 63, 72, 144, 147),
                core_concepts: &[
                    "Unhappy Consciousness",
                    "Unchangeable vs. Changeable",
                    "Victory Is Defeat",
                    "Incarnate Immutable",
                    "Time Long Ago and Place Far Away",
                ],
            },
            SectionCoverage {
                heading: "IV.B Unhappy Consciousness I: Devotion ('Musical Mentation') and the Empty Grave",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 73, 77, 147, 150),
                core_concepts: &[
                    "Devotion (Andacht)",
                    "Musical Mentation",
                    "Infinite Longing",
                    "Empty Grave (Grab seines Lebens)",
                ],
            },
            SectionCoverage {
                heading: "IV.B Unhappy Consciousness II: Sanctified Work, Gift from Afar, and Giving Thanks",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 78, 83, 150, 152),
                core_concepts: &[
                    "Sanctified World (Geheiligte Welt)",
                    "Gift from Afar",
                    "Giving Thanks (Danksagung)",
                    "Irony of Stubborn Particularity",
                ],
            },
            SectionCoverage {
                heading: "IV.B Unhappy Consciousness III: Asceticism, the Mediator Syllogism, and the Dawn of Reason",
                rust_module: "freedom_of_self_consciousness",
                citation: Citation::new(BookPart::Ch4SelfConsciousness, 84, 95, 152, 157),
                core_concepts: &[
                    "Animal Functions",
                    "Brooding Impoverished Personality",
                    "Syllogism of the Mediator (Vermittler)",
                    "Fourfold Concrete Self-Renunciation",
                    "Universal Will",
                    "Reason as All Reality",
                ],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, AnUndFuerSich, Comparison, DeterminateNegation, FuerSich, MediatedUniversalThis,
        MethodOfExperience, Moment, PrefaceResult, UnconditionedUniversal,
    };

    fn sample_chapter_iii_handoff() -> InfinityAndSelfRelation {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve("Truth", "Truth is the whole".to_string())],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("Method", method),
            universal_now: "Mediated Now".to_string(),
            universal_here: "Mediated Here".to_string(),
            universal_i: "Mediated I".to_string(),
            negated_immediacy: AnSich::new("Sensuous universal".to_string()),
        };
        let perception = UnconditionedUniversal {
            sense_truth: Moment::preserve("SenseCertainty", sense),
            unified_properties: vec!["white".to_string(), "tart".to_string(), "cubical".to_string()],
            being_for_self_and_other_united: AnUndFuerSich::new(
                "Unconditioned universal".to_string(),
            ),
        };
        InfinityAndSelfRelation {
            perceptual_truth: Moment::preserve("Perception", perception),
            law_of_inversion_grasped: true,
            curtain_drawn_back: true,
            infinite_self_distinction: FuerSich::new(
                "Self-repelling infinity: consciousness gazing at itself behind the curtain"
                    .to_string(),
            ),
        }
    }

    #[test]
    fn manifest_achieves_complete_100_percent_contiguous_coverage() {
        let m = manifest();
        let audit = m.audit();
        assert!(audit.is_complete(), "Audit failed: {audit:?}");
        assert_eq!(audit.expected_paragraphs, 95);
        assert_eq!(audit.covered_paragraphs, 95);
        assert!(audit.missing_paragraphs.is_empty());
        assert!(audit.out_of_range_paragraphs.is_empty());

        // Verify strict contiguity (no gaps and no overlapping paragraph numbers)
        // and exact Meiner span [M121–M157].
        let mut expected_next = 1u16;
        for sec in &m.sections {
            assert_eq!(
                sec.citation.para_start, expected_next,
                "Non-contiguous start at section '{}'",
                sec.heading
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            expected_next = sec.citation.para_end + 1;
        }
        assert_eq!(expected_next, 96);

        let first = m.sections.first().expect("non-empty sections");
        let last = m.sections.last().expect("non-empty sections");
        assert_eq!(
            (first.citation.meiner_start, last.citation.meiner_end),
            BookPart::Ch4SelfConsciousness.expected_meiner_span()
        );
    }

    #[test]
    fn desire_endless_loop_and_concept_of_spirit() {
        let mut trace = PhenomenologicalTrace::new();
        let immediate = ImmediateSelfConsciousness::enter_homeland_of_truth(sample_chapter_iii_handoff());
        assert!(immediate.certainty_matches_truth_in_principle());
        assert_eq!(immediate.static_tautology().sentence, "I am I (Ich bin Ich)");
        assert!(matches!(
            immediate.examine(),
            Comparison::Contradiction(ImmediateSelfContradiction::MotionlessTautology { .. })
        ));

        let mut desire = immediate.experience(&mut trace);

        // Consuming mere living objects reproduces BOTH object and desire indefinitely!
        let mut next_target = "living-shape-1".to_string();
        for cycle in 1..=5 {
            let outcome = desire.consume_living_object(&next_target);
            assert!(outcome.desire_reproduced);
            assert!(!outcome.lasting_satisfaction);
            assert!(!desire.satisfaction_achieved);
            assert_eq!(desire.desire_cycles, cycle);
            next_target = outcome.regenerated_object;
        }

        // Satisfaction is impossible via external consumption; ONLY in another self-consciousness!
        assert!(!Desire::can_attain_satisfaction_with(
            ObjectNegationMode::ExternalConsumption
        ));
        assert!(Desire::can_attain_satisfaction_with(
            ObjectNegationMode::SelfNegationInIndependence
        ));

        // Life's circulation & determinate negation yields SimplexGenus relegated to consciousness.
        let mut life = Life::new_fluid_medium();
        let report = life.circulate();
        assert_eq!(report.formed_shapes, 2);
        assert_eq!(report.consumed_by_process, 2);
        assert_eq!(report.regenerated_individuals, 2);
        assert!(report.whole_sustains_itself);
        let genus = life.determinate_negate();
        assert!(!genus.present_to_itself_as_genus);
        assert!(genus.relegated_to_consciousness);

        let spirit = desire.experience(&mut trace);
        assert!(spirit.three_moments_realized());
        let prop = spirit.spirit_proposition();
        assert_eq!(prop.subject, "I");
        assert_eq!(prop.predicate, "We");
        assert_eq!(prop.sentence, "an I that is a we and a we that is an I");
        let recoiled = prop.recoil();
        assert_eq!(recoiled.subject, "We");
        assert_eq!(recoiled.predicate, "I");
    }

    #[test]
    fn recognition_and_life_and_death_struggle_vs_murder() {
        // Pure concept of recognition: unilateral action is useless; asymmetric yields unequal; mutual double movement succeeds.
        assert_eq!(
            PureRecognition::evaluate(
                &RecognitionActor::unilateral("A"),
                &RecognitionActor::unilateral("B"),
            ),
            RecognitionStatus::UselessUnilateralAction
        );
        assert_eq!(
            PureRecognition::evaluate(
                &RecognitionActor::unilateral("Master"),
                &RecognitionActor::reciprocal("Servant"),
            ),
            RecognitionStatus::UnequalOneSided {
                recognized: "Master".to_string(),
                recognizing: "Servant".to_string(),
            }
        );
        assert_eq!(
            PureRecognition::evaluate(
                &RecognitionActor::reciprocal("A"),
                &RecognitionActor::reciprocal("B"),
            ),
            RecognitionStatus::MutualRecognition
        );

        // Branch 1: Risking nothing yields only legal "personhood", not independent truth (IV.¶34).
        let personhood = simulate_struggle(
            Combatant::risk_averse("Cautious-1"),
            Combatant::risk_averse("Cautious-2"),
        );
        assert!(matches!(
            personhood,
            StruggleOutcome::MerePersonhood {
                truth_of_independence_attained: false,
                ..
            }
        ));

        // Branch 2: Fight to actual death commits Abstract Negation and destroys recognition (IV.¶35).
        let murder = simulate_struggle(
            Combatant::uncompromising("Duelist-1"),
            Combatant::uncompromising("Duelist-2"),
        );
        assert!(matches!(
            murder,
            StruggleOutcome::AbstractNegationByDeath {
                recognition_achieved: false,
                ..
            }
        ));

        // Branch 3: Asymmetric survival splits into Master and Servant (IV.¶36).
        let asymmetric = simulate_struggle(
            Combatant::uncompromising("Future-Master"),
            Combatant::yielding_for_life("Future-Servant"),
        );
        assert_eq!(
            asymmetric,
            StruggleOutcome::AsymmetricEmergence {
                master_label: "Future-Master".to_string(),
                servant_label: "Future-Servant".to_string(),
                life_proved_essential: true,
            }
        );
    }

    #[test]
    fn mastery_reversal_and_servitude_moments_including_stubbornness() {
        // Master's reversal: one-sided recognition makes dependent servant the truth of the Master.
        let master = Master {
            name: "Master".to_string(),
            recognized_by: "Servant".to_string(),
            enjoys_prepared_thing: true,
            does_to_self_what_he_does_to_other: false,
        };
        let reversal = master.examine_mastery_reversal();
        assert!(reversal.recognition_is_one_sided);
        assert!(reversal.truth_of_master_is_dependent_servant);
        assert!(reversal.enjoys_fleetingly_without_objective_duration);

        let formed_work = FormativeLabor::FormedWork {
            artifact: "Crafted Vessel".to_string(),
            inhibited_desire: true,
            arrested_ephemerality: true,
        };

        // Case 1: Formative labor WITHOUT absolute fear (none or mere partial anxiety)
        // yields ONLY Contumacy / Stubbornness (Eigensinn) — IV.¶46 [M136]!
        let stubborn_no_fear = Servant {
            name: "Untested-Worker".to_string(),
            fear: FearExperience::None,
            service: ServiceDiscipline::DutifulService,
            labor: formed_work.clone(),
        };
        assert!(matches!(
            stubborn_no_fear.evaluate_selfhood(),
            ServitudeOutcome::Contumacy { .. }
        ));

        let stubborn_partial_anxiety = Servant {
            name: "Anxious-Worker".to_string(),
            fear: FearExperience::PartialAnxiety,
            service: ServiceDiscipline::DutifulService,
            labor: formed_work.clone(),
        };
        assert!(matches!(
            stubborn_partial_anxiety.evaluate_selfhood(),
            ServitudeOutcome::Contumacy { .. }
        ));

        // Case 2: Absolute fear WITHOUT service -> FormulaicFear (IV.¶46).
        let formulaic = Servant {
            name: "Undisciplined".to_string(),
            fear: FearExperience::AbsoluteFearOfDeath,
            service: ServiceDiscipline::None,
            labor: formed_work.clone(),
        };
        assert_eq!(formulaic.evaluate_selfhood(), ServitudeOutcome::FormulaicFear);

        // Case 3: Absolute fear + Service WITHOUT formative labor -> InwardMuteFear (IV.¶46).
        let mute = Servant {
            name: "Unforming".to_string(),
            fear: FearExperience::AbsoluteFearOfDeath,
            service: ServiceDiscipline::DutifulService,
            labor: FormativeLabor::None,
        };
        assert_eq!(mute.evaluate_selfhood(), ServitudeOutcome::InwardMuteFear);

        // Case 4: ALL THREE moments (Absolute Fear + Dutiful Service + Formative Labor)
        // -> TrueIndependentSelfhood (IV.¶42–46)!
        let liberated = Servant {
            name: "Liberated-Servant".to_string(),
            fear: FearExperience::AbsoluteFearOfDeath,
            service: ServiceDiscipline::DutifulService,
            labor: formed_work,
        };
        assert!(matches!(
            liberated.evaluate_selfhood(),
            ServitudeOutcome::TrueIndependentSelfhood { .. }
        ));

        // Verify the two Syllogisms of Mastery (IV.¶37–38).
        let mut trace = PhenomenologicalTrace::new();
        let immediate =
            ImmediateSelfConsciousness::enter_homeland_of_truth(sample_chapter_iii_handoff());
        let ms = immediate
            .experience(&mut trace)
            .experience(&mut trace)
            .sublate(&mut trace)
            .experience(&mut trace);
        assert!(ms
            .syllogism_master_holds_servant_via_thing()
            .contains("sovereign over"));
        assert!(ms
            .syllogism_master_enjoys_thing_via_servant()
            .contains("Enjoyment (Genuss)"));
    }

    #[test]
    fn stoicism_contentlessness_and_skepticism_performative_contradiction() {
        assert!(!ThinkingSelfConsciousness::is_immediately_at_home_with_self(
            CognitiveMode::Representation
        ));
        assert!(ThinkingSelfConsciousness::is_immediately_at_home_with_self(
            CognitiveMode::Concept
        ));

        let mut trace = PhenomenologicalTrace::new();
        let immediate = ImmediateSelfConsciousness::enter_homeland_of_truth(sample_chapter_iii_handoff());
        let spirit = immediate.experience(&mut trace).experience(&mut trace);
        let formative = spirit
            .sublate(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace);
        let stoicism = formative.sublate(&mut trace).sublate(&mut trace);

        // Stoicism claims impassive freedom whether on the throne or in chains.
        assert!(stoicism.claims_impassive_freedom_in(SocialStation::OnTheThrone));
        assert!(stoicism.claims_impassive_freedom_in(SocialStation::InChains));
        assert!(stoicism.natural_existence_left_free);

        // Asked for a criterion of the true and the good -> contentless tautology & tedium!
        let answer = stoicism.ask_criterion("What, then, is good and true?");
        assert!(!answer.has_determinate_content);
        assert!(answer.becomes_tedious);
        assert!(answer.tautological_formula.contains("reasonableness"));
        assert!(matches!(
            stoicism.examine(),
            Comparison::Contradiction(StoicContradiction::ContentlessAbstractionAndTedium {
                negation_of_otherness_complete: false,
                ..
            })
        ));

        // Transition to Skepticism: performative contradictions + squabbling children.
        let skepticism = stoicism.experience(&mut trace);
        assert!(skepticism.claims_ataraxia);
        assert!(skepticism.all_acts_performative_contradictions());
        assert!(skepticism.performative_acts.len() >= 3);

        let mut children = SquabblingChildren::new();
        let rounds = children.oscillate(4);
        assert_eq!(
            rounds,
            vec![
                (SquabblePole::A, SquabblePole::B),
                (SquabblePole::B, SquabblePole::A),
                (SquabblePole::A, SquabblePole::B),
                (SquabblePole::B, SquabblePole::A),
            ]
        );
        assert_eq!(children.self_contradictions_committed, 4);

        assert!(matches!(
            skepticism.examine(),
            Comparison::Contradiction(SkepticalContradiction::PerformativeSelfContradiction {
                contradictions_documented: 3,
                ..
            })
        ));
    }

    #[test]
    fn unhappy_consciousness_three_phases_and_mediator_syllogism() {
        let mut trace = PhenomenologicalTrace::new();
        let immediate = ImmediateSelfConsciousness::enter_homeland_of_truth(sample_chapter_iii_handoff());
        let unhappy = immediate
            .experience(&mut trace)
            .experience(&mut trace)
            .sublate(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace)
            .sublate(&mut trace)
            .sublate(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace);

        // Bifurcation: victory is defeat, and incarnation makes the beyond vanish in time/space.
        let battle = UnhappyConsciousness::struggle_for(UnhappyPole::Unchangeable);
        assert!(!battle.peace_attained);
        assert_eq!(battle.opposing_pole_regenerated, UnhappyPole::Changeable);

        let paradox = unhappy.incarnate_beyond();
        assert!(paradox.opaquely_sensuous_and_intransigent);
        assert!(!paradox.hope_fulfilled_in_present);

        // Phase 1: Devotion ("musical mentation") reaches only the Empty Grave!
        let devotion = unhappy.experience(&mut trace);
        assert!(devotion.musical_mentation);
        assert!(!devotion.reaches_concept);
        assert_eq!(
            devotion.seek_incarnate_immutable(),
            DevotionSearchResult::EmptyGrave {
                essence_has_already_flown: true,
                grave_can_be_permanently_possessed: false,
                ready_to_seek_universal_individuality: true,
            }
        );

        // Phase 2: Sanctified Work & Giving Thanks — thanking exposes stubborn particularity!
        let mut work_phase = devotion.experience(&mut trace);
        assert!(work_phase.capabilities_as_gift_from_afar);
        let irony = work_phase.labor_and_give_thanks("Harvesting the sanctified field");
        assert!(irony.renunciation_claimed_by_thanks);
        assert!(irony.consciousness_actually_willed_and_enjoyed);
        assert!(irony.thanking_asserts_stubborn_particularity);
        assert!(irony.self_deception_exposed);

        // Phase 3: Ascetic Self-Mortification & Mediator Syllogism -> RationalCertainty!
        let mut ascetic = work_phase.experience(&mut trace);
        let loop_res = ascetic.mortify_animal_function("digestion and appetite");
        assert!(loop_res.becomes_what_matters_most);
        assert!(loop_res.enemy_regenerated);
        assert!(loop_res.feels_forever_defiled);

        // Verbal-only renunciation fails to overcome self-deception (IV.¶91).
        let deceptive = SelfRenunciation::deceptive_verbal_only();
        assert!(!deceptive.is_authentic_sacrifice());
        assert!(matches!(
            ascetic.surrender_through_mediator(&deceptive),
            MediationOutcome::DeceptiveRenunciationRemaining { .. }
        ));

        // Authentic fourfold sacrifice succeeds via the Mediator syllogism (IV.¶90–95)!
        let authentic = SelfRenunciation::complete_sacrifice();
        assert!(authentic.is_authentic_sacrifice());
        assert!(matches!(
            ascetic.surrender_through_mediator(&authentic),
            MediationOutcome::AbsolutionAndUniversalWill {
                i_alienated_into_thing: true,
                universal_will_affirmed: true,
                action_is_individual_and_universal: true,
                ..
            }
        ));

        let reason = ascetic.experience(&mut trace);
        assert!(reason.labor_formed_selfhood);
        assert!(reason.singular_will_surrendered);
        assert!(reason
            .category_certainty_of_all_reality
            .explicit()
            .contains("all reality"));
    }

    #[test]
    fn full_chapter_iv_pipeline_runs_from_infinity_to_rational_certainty() {
        let mut trace = PhenomenologicalTrace::new();
        let handoff = sample_chapter_iii_handoff();

        let reason = run(handoff, &mut trace);

        assert!(reason.labor_formed_selfhood);
        assert!(reason.singular_will_surrendered);
        assert!(reason.understanding_truth.get().curtain_drawn_back);
        assert!(reason
            .category_certainty_of_all_reality
            .explicit()
            .contains("Reason"));

        let ch4_events = trace.events_for(BookPart::Ch4SelfConsciousness);
        // Should record every major movement across Intro/Life/Desire, IV.A, and IV.B!
        assert!(
            ch4_events.len() >= 12,
            "Expected at least 12 dialectical events in Chapter IV trace, got {}",
            ch4_events.len()
        );
        assert_eq!(ch4_events.first().unwrap().citation.para_start, 1);
        assert_eq!(ch4_events.last().unwrap().citation.para_end, 95);
    }
}

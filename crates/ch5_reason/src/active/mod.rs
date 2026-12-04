//! **V.B The Self-Actualization of Rational Self-Consciousness**
//! (*Die Verwirklichung des vernünftigen Selbstbewußtseins durch sich selbst*,
//! `V.186–258`, `[M234–M259]`).
//!
//! Translates the entire second division of Chapter V (Fuss & Dobbins 2019,
//! exact span `V.186–258`, Felix Meiner `[M234–M259]`) into move-checked,
//! executable Rust shapes of consciousness:
//!
//! 1. [`ethical_anticipation`] (`V.186–203`, `[M234–M240]`): **V.B Intro** —
//!    transition from phrenological thinghood to active self-actualization,
//!    anticipation of the **Ethical Realm** (*Sittlichkeit*, the free people
//!    as starlight of autonomous citizens), the twofold perspective (lost
//!    ethical vitality vs. not-yet-attained ethos), and launch in pursuit of
//!    individual happiness.
//! 2. [`pleasure_and_necessity`] (`V.204–217`, `[M240–M244]`): **V.B.a
//!    Pleasure and Necessity** (*Die Lust und die Notwendigkeit*) — Goethe's
//!    *Faust*, snatching life like ripe fruit, dissolution of singular
//!    enjoyment into bare categorical modalities and blind alien **Necessity /
//!    Fate**, embracing death in taking life, and inwardizing survival.
//! 3. [`law_of_the_heart`] (`V.218–236`, `[M244–M251]`): **V.B.b The Law of
//!    the Heart and Arrogance Run Amok** (*Das Gesetz des Herzens und der
//!    Wahnsinn des Eigendünkels*) — Schiller's *Karl Moor* / romantic
//!    philanthropist, double reversal of enactment into an alien public
//!    ordinance abhorred by all other hearts, self-conscious inner
//!    derangement blaming *"fanatical priests and depraved despots"*, pandemic
//!    strife (*Weltlauf*), and emergence of Virtue.
//! 4. [`virtue_and_way_of_world`] (`V.237–258`, `[M251–M259]`): **V.B.c
//!    Virtue and the Way of the World** (*Die Tugend und der Weltlauf*) —
//!    Knight of Virtue vs. Way of the World, shared living weapons (*gifts,
//!    capabilities, powers*), mock struggle & vain ambush from behind,
//!    collapse of modern boring rhetoric vs. ancient virtue, and double
//!    sublation vindicating active individuality ([`ActiveReasonOutcome`]).

pub mod ethical_anticipation;
pub mod law_of_the_heart;
pub mod pleasure_and_necessity;
pub mod virtue_and_way_of_world;

use dialectic::{
    ActiveReasonOutcome, ObservationalOutcome, PhenomenologicalTrace, SectionCoverage,
    ShapeOfConsciousness,
};

use ethical_anticipation::SelfActualizationGround;

/// Executes the complete dialectical movement of **V.B The Self-Actualization
/// of Rational Self-Consciousness** (`V.186–258`, `[M234–M259]`), transforming
/// [`ObservationalOutcome`] into [`ActiveReasonOutcome`] via affine move
/// transitions and recording every reversal in `trace`.
pub fn run(input: ObservationalOutcome, trace: &mut PhenomenologicalTrace) -> ActiveReasonOutcome {
    let ground = SelfActualizationGround::from_observation(input);
    let pleasure = ground.experience(trace);
    let heart = pleasure.experience(trace);
    let virtue = heart.experience(trace);
    virtue.experience(trace)
}

/// Returns the complete contiguous paragraph-coverage manifest for **V.B**
/// (`V.186..=258`, `[M234–M259]`).
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = ethical_anticipation::sections();
    all.extend(pleasure_and_necessity::sections());
    all.extend(law_of_the_heart::sections());
    all.extend(virtue_and_way_of_world::sections());
    all
}

#[cfg(test)]
mod tests {
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, DeterminateNegation, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment,
        ObservationalOutcome, PhenomenologicalTrace, PrefaceResult, RationalCertainty,
        ShapeOfConsciousness, TransitionKind, UnconditionedUniversal,
    };

    use super::ethical_anticipation::{
        CitizenInEthos, EthicalRealmAnticipation, SelfActualizationGround,
        StandpointRelativeToEthos, TwofoldPerspectiveComparison,
    };
    use super::law_of_the_heart::{DerangementKind, HeartLawConsciousness, WorldOrder};
    use super::pleasure_and_necessity::{
        DesireMode, PureEssenceModalities, ReconciliationMedium,
    };
    use super::virtue_and_way_of_world::{AmbushOutcome, VirtueKind};
    use super::{run, sections};

    fn fixture_observational_outcome() -> ObservationalOutcome {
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
        let rational = RationalCertainty {
            understanding_truth: Moment::preserve("Understanding", understanding),
            labor_formed_selfhood: true,
            singular_will_surrendered: true,
            category_certainty_of_all_reality: FuerSich::new("All reality".into()),
        };
        ObservationalOutcome {
            rational_certainty: Moment::preserve("RationalCertainty", rational),
            infinite_judgment_spirit_is_bone: "The being of Spirit is a bone",
            observation_inverted_into_action: FuerSich::new(
                "Active Self-Actualization of Rational Self-Consciousness".into(),
            ),
        }
    }

    #[test]
    fn contiguous_paragraph_coverage_v186_through_v258_with_zero_gaps() {
        let secs = sections();
        assert_eq!(secs.len(), 8);

        let mut expected_next: u16 = 186;
        let mut prev_meiner_start: u16 = 234;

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

        assert_eq!(expected_next - 1, 258, "V.B ends at V.258 [M259]");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 234);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 259);
    }

    #[test]
    fn ethical_anticipation_starlight_labor_and_twofold_perspective() {
        let ethos = EthicalRealmAnticipation::free_people();
        assert!(ethos.starlight_simile.contains("starlight"));
        assert!(ethos.ancient_wisdom.contains("customs and mores"));
        assert!(ethos.requires_transcendence_into_cognizance());

        let citizen = CitizenInEthos::new("Weaver");
        let labor = citizen.perform_labor("clothing");
        assert!(labor.satisfies_others_needs);
        assert!(labor.mediated_by_others_labor);
        assert!(labor
            .self_externalization_returns_as_selfhood
            .actual()
            .contains("I see them as me, myself as them"));

        let comp = TwofoldPerspectiveComparison::evaluate();
        assert!(comp.only_self_oriented_side_of_morality);
        assert!(matches!(
            comp.before_ethos,
            StandpointRelativeToEthos::NotYetAttainedEthos {
                pursuing_happiness: true,
                ..
            }
        ));
        assert!(matches!(
            comp.after_lost_ethos,
            StandpointRelativeToEthos::LostEthicalVitality {
                immediate_trust_lost: true,
                ..
            }
        ));
    }

    #[test]
    fn pleasure_and_necessity_faust_modalities_and_taking_life_reversal() {
        let mut trace = PhenomenologicalTrace::new();
        let ground = SelfActualizationGround::from_observation(fixture_observational_outcome());
        let pleasure = ground.experience(&mut trace);

        assert!(pleasure.faustian_stance.goethe_faust_verse.contains("devil"));
        assert!(pleasure.faustian_stance.ripe_fruit_image.contains("ripe fruit"));

        assert!(DesireMode::ImmediateAppetitiveDesire.destroys_object_entirely());
        assert!(!DesireMode::RationalPleasureDesire.destroys_object_entirely());
        assert!(DesireMode::RationalPleasureDesire
            .sustaining_element()
            .contains("Category"));

        let blind_nec = PureEssenceModalities::abstract_cycle().determinate_negate();
        assert!(!blind_nec.has_positive_content);
        assert!(blind_nec.sole_accomplishment.contains("Nullification"));

        assert!(!ReconciliationMedium::Feeling.reconciles_purpose_and_fate());
        assert!(ReconciliationMedium::Thinking.reconciles_purpose_and_fate());

        match pleasure.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.taking_life_ambiguity.epigram.contains("embraced death"));
                assert!(c.taking_life_ambiguity.consciousness_is_riddle_to_itself);
            }
            Comparison::Corresponds => panic!("Pleasure must collapse into blind Necessity"),
        }

        let _heart: HeartLawConsciousness = pleasure.experience(&mut trace);
    }

    #[test]
    fn law_of_the_heart_enactment_reversal_derangement_and_scapegoating() {
        let mut trace = PhenomenologicalTrace::new();
        let ground = SelfActualizationGround::from_observation(fixture_observational_outcome());
        let heart = ground.experience(&mut trace).experience(&mut trace);

        assert!(!heart.certainty().heart.disciplined_by_mediation);
        assert!(heart.certainty().heart.insists_on_self_satisfaction);
        assert!(matches!(
            heart.opposing_order,
            WorldOrder::BrutalAlienOrder {
                inherited_from_necessity_behind_its_back: true
            }
        ));

        let objective_delusion = DerangementKind::ObjectiveDelusion {
            object_mistaken_as_real: "phantom crown",
        };
        assert!(!objective_delusion.is_consciousness_itself_deranged());

        match heart.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.enactment.ceased_to_be_law_of_heart);
                assert!(c.enactment.de_facto_recognized_universal_order);
                assert_eq!(c.enactment.resulting_order, WorldOrder::PulsatingLawOfAllHearts);
                assert!(c.derangement.is_consciousness_itself_deranged());
                assert!(c.projection.blamed_culprits.contains(&"fanatical priests"));
                assert!(c.projection.blamed_culprits.contains(&"depraved despots"));
                assert!(c
                    .projection
                    .true_source_of_perversity
                    .contains("internally perverted and perverting"));
                assert!(c.order_duality.yields_virtue_vs_way_of_world);
            }
            Comparison::Corresponds => panic!("Law of the Heart must fall into derangement"),
        }
    }

    #[test]
    fn virtue_mock_struggle_ambush_ancient_contrast_and_way_of_world_vindication() {
        let mut trace = PhenomenologicalTrace::new();
        let ground = SelfActualizationGround::from_observation(fixture_observational_outcome());
        let virtue = ground
            .experience(&mut trace)
            .experience(&mut trace)
            .experience(&mut trace);

        let ancient = VirtueKind::AncientVirtue {
            rooted_in_peoples_substance: true,
            purpose_already_actual: true,
        };
        let modern = VirtueKind::ModernRhetoricalVirtue {
            swells_heart_leaves_head_empty: true,
            produces_boredom: true,
        };
        assert!(ancient.demand_meaning_of_phrases().contains("people"));
        assert!(modern.demand_meaning_of_phrases().contains("boredom"));

        match virtue.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.combat_verdict.weapons_identical);
                assert!(c.combat_verdict.must_keep_own_sword_clean);
                assert!(c.combat_verdict.must_safeguard_enemy_weapons);
                assert!(c.combat_verdict.enemy_can_risk_everything);
                assert!(c.combat_verdict.way_of_world_prevails);
                assert!(matches!(
                    c.combat_verdict.ambush_outcome,
                    AmbushOutcome::VainAgainstAllSidedFront { .. }
                ));
                assert!(c.cynicism_also_sublated.better_than_it_means_to_be);
                assert!(c.cynicism_also_sublated.unmasking_cynicism_vanishes);
            }
            Comparison::Corresponds => panic!("Modern rhetorical virtue must collapse"),
        }

        let outcome = virtue.experience(&mut trace);
        assert!(outcome.way_of_the_world_vindicated);
        assert!(outcome
            .individuality_real_for_itself
            .explicit()
            .contains("actual reality of the universal"));
    }

    #[test]
    fn full_active_reason_pipeline_records_all_movements() {
        let mut trace = PhenomenologicalTrace::new();
        let outcome = run(fixture_observational_outcome(), &mut trace);

        assert!(outcome.way_of_the_world_vindicated);
        assert_eq!(
            outcome.observational.get().infinite_judgment_spirit_is_bone,
            "The being of Spirit is a bone"
        );

        let events = trace.events_for(BookPart::Ch5Reason);
        assert_eq!(events.len(), 8);
        assert_eq!(events.last().unwrap().kind, TransitionKind::Sublation);
    }
}

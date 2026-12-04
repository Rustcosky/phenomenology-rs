//! Chapter VI Introduction & **VI.A. Pristine Spirit: The Ethical Way of Life**
//! (`VI.1–77`, `[M289–M320]`).
//!
//! Translates the opening movement of Chapter VI (*Spirit / Geist*) from the
//! Fuss & Dobbins (2019) translation with Felix Meiner pagination into an
//! executable, move-checked typestate dialectic:
//!
//! 1. [`spirit_intro`] (`VI.1–11`, `[M289–M292]`): Reason raised to Spirit as
//!    an actual **World** (*Welt*), ethical substance as both unmoved ground
//!    and collective self-sacrificial achievement (*Werk Aller und Jeder*),
//!    preview of Spirit's three worlds, and pristine Spirit's self-sundering.
//! 2. [`ethical_world`] (`VI.12–41`, `[M292–M304]`): **VI.A.a The Ethical
//!    World** — Human Law (Polis, Governance, War against ossification) and
//!    Divine Law (Family, Penates, Burial of the Dead), the three family
//!    relationships culminating in Brother–Sister recognition, Justice
//!    (*Dike*), and Marriage uniting the male and female syllogisms.
//! 3. [`ethical_action`] (`VI.42–68`, `[M304–M316]`): **VI.A.b Ethical
//!    Action** — the Deed (*Tat*) shattering harmony, Character & Guilt vs the
//!    inaction of a stone, Oedipus (unwitting crime), Antigone (conscious
//!    crime & Sophoclean confession), equal downfall under Fate (*Schicksal*),
//!    Eteocles & Polyneices, womankind as the *"eternal irony of the
//!    community"*, and war's roll of the dice collapsing the Greek polis into
//!    myriad atomic points.
//! 4. [`legal_status`] (`VI.69–77`, `[M316–M320]`): **VI.A.c Legal Status**
//!    (*Rechtszustand*) — Roman atomic **Persons** (*Personen*), world-level
//!    parallels to Stoicism, Skepticism, and Unhappy Consciousness, `"person"`
//!    as an expression of contempt, and the **Master of the World** (*Herr der
//!    Welt* — Roman Caesar) whose colossal excess alienates every self from
//!    its own substance, handing off [`dialectic::LegalStatusOutcome`] to VI.B.

pub mod ethical_action;
pub mod ethical_world;
pub mod legal_status;
pub mod spirit_intro;

pub use ethical_action::{
    AbyssalDestiny, AntigoneDeed, BrothersContention, CharacterDownfall, CollapseByWarAndFortune,
    CollisionTypology, CreonDeed, CrimeMode, EthicalActionArena, EthicalCharacter, EthicalStance,
    EternalIronyOfTheCommunity, IronicSubversion, OedipusDeed, PolisReversalByOtherCommunities,
    SOPHOCLES_ANTIGONE_CONFESSION, TragicGuilt,
};
pub use ethical_world::{
    BurialRite, BuriedKinsman, CivicAssociation, DeceasedKinsman, EthicalJustice, EthicalLaw,
    EthicalWorld, FamilyActivityCandidate, FamilyDutyVerdict, FamilyMember,
    FamilyRecognitionDiagnosis, FamilyRelationship, Governance, PolisCommunity,
    ReasonFulfilledInEthos, SexualLawApportionment, UnconsciousNaturalThreat,
    UnitedEthicalSyllogism, WarReintegrationOutcome,
};
pub use legal_status::{
    ChapterFourWorldParallels, DevastationReport, LegalPerson, LegalStatusWorld, MasterOfTheWorld,
    PropertyFormalityDiagnosis, PureIOfSelfConsciousness, StadiumOfThePowerless,
};
pub use spirit_intro::{
    AbstractMomentOfSpirit, EthicalMediationSyllogism, PristineEthicalSpirit, SpiritWorldStage,
    SubstanceActionPolarity,
};

use dialectic::{
    EthicalSubstance, LegalStatusOutcome, PhenomenologicalTrace, SectionCoverage,
    ShapeOfConsciousness,
};

/// Executes the complete dialectical movement of Chapter VI Introduction and
/// VI.A Pristine Spirit: The Ethical Way of Life (`VI.1–77`, `[M289–M320]`),
/// transforming [`EthicalSubstance`] into [`LegalStatusOutcome`] via
/// move-enforced *Aufhebung*.
pub fn run(input: EthicalSubstance, trace: &mut PhenomenologicalTrace) -> LegalStatusOutcome {
    let pristine = PristineEthicalSpirit::emerge_from_reason(input, trace);
    let ethical_world = pristine.experience(trace);
    let action_arena = ethical_world.experience(trace);
    let legal_status = action_arena.experience(trace);
    legal_status.experience(trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.1–77` (`[M289–M320]`) with
/// 100% contiguous paragraph coverage and zero gaps.
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = spirit_intro::sections();
    all.extend(ethical_world::sections());
    all.extend(ethical_action::sections());
    all.extend(legal_status::sections());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, DeterminateNegation, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment, PrefaceResult,
        RationalCertainty, UnconditionedUniversal,
    };

    /// Builds a realistic Chapter V [`EthicalSubstance`] handoff fixture for tests.
    fn sample_ethical_substance() -> EthicalSubstance {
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

        EthicalSubstance {
            rational_certainty: Moment::preserve("RationalCertainty", rational),
            infinite_judgment_sublated: true,
            formal_law_testing_overcome: true,
            living_ethical_substance: AnUndFuerSich::new(
                "Immediate ethical substance of a people".to_string(),
            ),
        }
    }

    #[test]
    fn ethical_sections_have_100_percent_contiguous_coverage_of_vi_1_to_77() {
        let secs = sections();
        assert!(!secs.is_empty());

        let mut covered = vec![0usize; 78];
        let mut prev_end = 0u16;

        for sec in &secs {
            assert_eq!(sec.citation.part, BookPart::Ch6Spirit);
            assert!(
                sec.citation.para_start <= sec.citation.para_end,
                "Invalid paragraph span in {}",
                sec.heading
            );
            assert_eq!(
                sec.citation.para_start,
                prev_end + 1,
                "Non-contiguous paragraph boundary before '{}': expected {}, got {}",
                sec.heading,
                prev_end + 1,
                sec.citation.para_start
            );
            assert!(sec.citation.meiner_start >= 289 && sec.citation.meiner_end <= 320);
            assert!(sec.citation.meiner_start <= sec.citation.meiner_end);

            for p in sec.citation.para_start..=sec.citation.para_end {
                covered[p as usize] += 1;
            }
            prev_end = sec.citation.para_end;
        }

        assert_eq!(prev_end, 77, "Coverage must terminate at VI.77");
        for (p, &count) in covered.iter().enumerate().skip(1) {
            assert_eq!(
                count, 1,
                "Paragraph VI.{p} must be covered exactly once (got {count})"
            );
        }

        assert_eq!(secs.first().unwrap().citation.meiner_start, 289);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 320);
    }

    #[test]
    fn ethical_spirit_intro_raises_reason_into_vibrant_world_and_sunders() {
        let mut trace = PhenomenologicalTrace::new();
        let pristine = PristineEthicalSpirit::emerge_from_reason(
            sample_ethical_substance(),
            &mut trace,
        );

        assert!(pristine.polarity().is_vibrantly_real());
        assert_eq!(pristine.recollected_abstractions().len(), 3);
        assert_eq!(pristine.three_worlds_preview().len(), 3);
        assert!(pristine.certainty().aware_of_world_as_self);

        match pristine.examine() {
            Comparison::Contradiction(c) => {
                assert!(c.to_string().contains("Human Law"));
                assert!(c.to_string().contains("Divine Law"));
            }
            Comparison::Corresponds => panic!("Pristine Spirit must sunder upon taking action"),
        }

        let world = pristine.experience(&mut trace);
        assert_eq!(trace.events_for(BookPart::Ch6Spirit).len(), 2);
        assert!(world.certainty().unblemished_equilibrium);
    }

    #[test]
    fn ethical_burial_duty_is_unique_positive_duty_of_divine_law() {
        let rejected = [
            FamilyActivityCandidate::NaturalSentimentOrLove,
            FamilyActivityCandidate::AcquiringWealthAndPower,
            FamilyActivityCandidate::IncidentalFavor,
            FamilyActivityCandidate::EducativeTasks,
            FamilyActivityCandidate::ContingentRescueInNeed,
        ];

        for candidate in rejected {
            assert!(
                matches!(
                    candidate.evaluate_as_divine_duty(),
                    FamilyDutyVerdict::NotPureFamilyDuty { .. }
                ),
                "{candidate:?} must NOT qualify as pure positive family duty"
            );
        }

        assert!(matches!(
            FamilyActivityCandidate::BurialOfDeceasedKinsman.evaluate_as_divine_duty(),
            FamilyDutyVerdict::PurePositiveDivineDuty(_)
        ));

        let non_citizen = FamilyMember {
            name: "Private Kinsman",
            is_citizen: false,
        };
        assert!(non_citizen.is_marrowless_shade());

        let deceased = DeceasedKinsman::new("Polyneices");
        let buried = BurialRite::inter(deceased, "Antigone");
        assert!(buried.rescued_from_nature);
        assert!(buried
            .wedded_to_earth_individuum
            .actual()
            .contains("elementary imperishable individuum"));
    }

    #[test]
    fn ethical_war_prevents_civic_ossification_and_confronts_with_lord_death() {
        let mut trace = PhenomenologicalTrace::new();
        let mut gov = Governance::new("Athens / Thebes");
        assert!(gov
            .civic_associations
            .iter()
            .all(|a| a.ossified_in_separateness));

        let war = gov.wage_war_against_ossification(&mut trace);
        assert_eq!(war.shocked_associations, 2);
        assert!(war.orderly_arrangements_disrupted);
        assert!(war.lord_and_master_death_tasted);
        assert!(war.prevented_natural_degeneration);
        assert!(war.validated_in_nether_realm);
        assert!(gov
            .civic_associations
            .iter()
            .all(|a| !a.ossified_in_separateness));
    }

    #[test]
    fn ethical_brother_sister_is_purest_unmixed_recognition() {
        let hw = FamilyRelationship::HusbandAndWife.diagnose_recognition();
        assert!(!hw.pure_unmixed_recognition);
        assert!(!hw.free_of_desire_and_concupiscence);

        let pc = FamilyRelationship::ParentsAndChildren.diagnose_recognition();
        assert!(!pc.pure_unmixed_recognition);
        assert!(pc.realized_outside_self_in_generations);

        let bs = FamilyRelationship::BrotherAndSister.diagnose_recognition();
        assert!(bs.pure_unmixed_recognition);
        assert!(bs.free_of_desire_and_concupiscence);
        assert!(!bs.realized_outside_self_in_generations);
        assert!(bs.loss_is_irreparable);
        assert!(bs.highest_duty_for_sister);

        let apportionment = SexualLawApportionment::ethical_apportionment();
        assert_eq!(apportionment.masculine_law, EthicalLaw::HumanLaw);
        assert_eq!(apportionment.feminine_law, EthicalLaw::DivineLaw);
        assert!(apportionment.supersedes_original_determinative_nature);

        let syllogism = UnitedEthicalSyllogism::unify_in_marriage();
        assert!(syllogism
            .unified_equilibrium
            .actual()
            .contains("Human Law"));
        assert!(syllogism
            .unified_equilibrium
            .actual()
            .contains("Divine Law"));
    }

    #[test]
    fn ethical_action_collision_oedipus_antigone_creon_guilt_and_fate() {
        assert!(!CollisionTypology::PassionVsDuty.is_authentic_tragedy());
        assert!(!CollisionTypology::DutyVsDuty.is_authentic_tragedy());
        assert!(CollisionTypology::SubstantivePowersInAction.is_authentic_tragedy());

        // Only inaction like a stone is guiltless (VI.51).
        assert!(EthicalStance::InactionLikeAStone.is_guiltless());
        let act = EthicalStance::DecisiveAction {
            character: EthicalCharacter::antigone(),
            deed_description: "Burying Polyneices",
        };
        assert!(!act.is_guiltless());

        // Mutual characterization of opposing laws (VI.45).
        assert!(EthicalCharacter::antigone()
            .view_of_opposing_law()
            .contains("human brutality"));
        assert!(EthicalCharacter::creon()
            .view_of_opposing_law()
            .contains("Stubbornness"));

        // Oedipus: unwitting crime ambushed by hidden reality (VI.55).
        let oedipus_guilt = OedipusDeed::new().venture_into_sunlight();
        assert_eq!(oedipus_guilt.mode, CrimeMode::UnwittingAmbush);
        assert!(!oedipus_guilt.exculpation_possible);
        assert!(oedipus_guilt.revealed_truth.contains("Laius"));
        assert!(oedipus_guilt.revealed_truth.contains("Jocasta"));

        // Antigone & Creon: conscious crime, confession, and equal downfall under Fate (VI.56–58).
        let destiny = AbyssalDestiny::consume_both(
            CreonDeed::forbid_polyneices_burial(),
            AntigoneDeed::bury_polyneices_in_defiance(),
        );
        assert_eq!(
            destiny.antigone_downfall.confession,
            SOPHOCLES_ANTIGONE_CONFESSION
        );
        assert_eq!(
            destiny.antigone_downfall.guilt.mode,
            CrimeMode::ConsciousDefiance
        );
        assert!(destiny.antigone_downfall.pathos_destroyed);
        assert!(destiny.creon_downfall.pathos_destroyed);
        assert!(destiny.single_sided_victory_illegitimate);
        assert!(destiny.equal_subjection_achieves_unqualified_right);

        // Two brothers & vengeance of other communities (VI.59–63).
        let brothers = BrothersContention::eteocles_and_polyneices();
        assert!(brothers.birth_order_ethically_irrelevant);
        assert!(brothers.mutual_fratricide_equally_wrong);

        let reversal = PolisReversalByOtherCommunities::avenge_unburied_brother(
            DeceasedKinsman::new("Polyneices"),
        );
        assert!(reversal.chthonic_oath_root_undermined);
        assert!(reversal.altars_defiled_by_dogs_and_birds);
        assert!(reversal.supreme_right_inverted_into_egregious_wrong);

        // Eternal irony of the community & war's roll of the dice (VI.64–68).
        let irony = EternalIronyOfTheCommunity::emerge_within_polis();
        assert!(irony.turned_into_enemy_within);
        assert_eq!(irony.subversions.len(), 5);

        let collapse = CollapseByWarAndFortune::seal_collapse();
        assert!(collapse.decided_by_natural_strength_and_roll_of_dice);
        assert!(collapse.solidarity_burst_into_myriad_points);
    }

    #[test]
    fn ethical_legal_status_contempt_and_master_of_the_world_excess() {
        let atom = LegalPerson::new("Quintus", "Country Villa", "Hollow conformity");
        let diagnosis = atom.evaluate_property_formality();
        assert!(diagnosis.content_governed_by_happenstance_and_whim);
        assert!(diagnosis.calling_someone_a_person_is_contempt);

        let parallels = ChapterFourWorldParallels::articulated();
        assert!(parallels.stoicism_to_legal_status.contains("Stoicism"));
        assert!(parallels
            .skepticism_to_property_dissolution
            .contains("Skepticism"));
        assert!(parallels
            .unhappy_consciousness_to_self_estrangement
            .contains("Unhappy Consciousness"));

        let caesar = MasterOfTheWorld::congeal_from_multitude(
            StadiumOfThePowerless::roman_multitude(),
        );
        assert!(caesar.has_actual_power_amidst_multitude());
        assert!(!MasterOfTheWorld::has_actual_power_in_isolation());

        let devastation = caesar.unleash_colossal_excess();
        assert!(devastation.knows_himself_as_a_god);
        assert!(devastation.colossal_excess_unleashed);
        assert!(devastation.sustains_continuity_only_by_destroying_personhood);
        assert!(devastation.self_is_devastation_beside_itself);
    }

    #[test]
    fn ethical_action_determinate_negation_yields_legal_status() {
        let mut trace = PhenomenologicalTrace::new();
        let pristine = PristineEthicalSpirit::emerge_from_reason(
            sample_ethical_substance(),
            &mut trace,
        );
        let world = pristine.experience(&mut trace);
        let action_arena = world.experience(&mut trace);

        let legal_world = action_arena.determinate_negate();
        assert!(!legal_world.pure_i.dissolved_in_ethical_substance);
        assert!(matches!(
            legal_world.examine(),
            Comparison::Contradiction(_)
        ));
    }

    #[test]
    fn ethical_full_pipeline_produces_alienated_legal_status_outcome() {
        let original = sample_ethical_substance();
        let mut trace = PhenomenologicalTrace::new();

        let outcome = run(original.clone(), &mut trace);

        assert_eq!(outcome.ethical_substance.get(), &original);
        assert!(outcome.atomic_personhood_alienated);
        assert!(outcome.lord_of_the_world_excess.contains("Master of the World"));
        assert!(outcome.lord_of_the_world_excess.contains("colossal excess"));

        let ch6_events = trace.events_for(BookPart::Ch6Spirit);
        assert!(
            ch6_events.len() >= 10,
            "Expected comprehensive trace across VI.1–77, got {} events",
            ch6_events.len()
        );
        assert_eq!(ch6_events.first().unwrap().citation.para_start, 1);
        assert_eq!(ch6_events.last().unwrap().citation.para_end, 77);
    }
}

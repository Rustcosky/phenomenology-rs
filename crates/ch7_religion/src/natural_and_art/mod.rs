//! Chapter VII Introduction, VII.A Natural Religion & VII.B Art-Religion
//! (`VII.1–119`, `[M444–M488]`).
//!
//! Organizes the first two-thirds of Chapter VII into four dialectical modules:
//!
//! 1. [`religion_intro`] (`VII.1–21`, `[M444–M450]`): survey of implicit
//!    religion in prior shapes, the knot binding the four parallel totalities
//!    (Consciousness, Self-Consciousness, Reason, Spirit), and the triadic
//!    architecture of Religion.
//! 2. [`natural_religion`] (**VII.A Natural Religion**, `VII.22–42`,
//!    `[M450–M458]`): *The Divine Light* (*Lichtwesen*), *Plant and Animal*
//!    (flower religion & warring animal folk-spirits), and *The Artificer*
//!    (*Werkmeister*: pyramids, plant-architecture, hieroglyphs, Memnon &
//!    black stone, Sphinx) yielding [`dialectic::NaturalReligionOutcome`].
//! 3. [`abstract_and_living_art`] (**VII.B Intro, VII.B.a Abstract Artwork &
//!    VII.B.b Living Artwork**, `VII.43–84`, `[M458–M474]`): free ethical
//!    people & night of betrayed substance; Statue & Temple, Hymn & Oracle,
//!    Cult & Sacrifice; Mysteries of Ceres & Bacchus (bread, wine, Bacchic
//!    frenzy) and the Olympic Athlete / Resplendent Warrior.
//! 4. [`spiritual_artwork`] (**VII.B.c Spiritual Artwork**, `VII.85–119`,
//!    `[M474–M488]`): *Epic* (Homer's Bard, *mnēmosýnē*, Syllogism, Fate),
//!    *Tragedy* (Mask/Actor, Chorus, Apollo vs Furies, Oedipus/Orestes/Macbeth/
//!    Hamlet, Lethe, depopulation of heaven), and *Comedy* (Aristophanes'
//!    *Knights* & *Clouds*, dropping the mask, `"The self is a being that is
//!    absolute"`) yielding [`ArtReligionOutcome`].

pub mod abstract_and_living_art;
pub mod natural_religion;
pub mod religion_intro;
pub mod spiritual_artwork;

use dialectic::{
    ArtReligionOutcome, PhenomenologicalTrace, ReconciledSpirit, SectionCoverage, Sublate,
};

use religion_intro::ReligionConcept;

/// Executes the complete dialectical movement from Chapter VII Introduction
/// through **VII.A Natural Religion** and **VII.B Art-Religion**
/// (`VII.1–119`, `[M444–M488]`), transforming [`ReconciledSpirit`] into
/// [`ArtReligionOutcome`].
pub fn run(input: ReconciledSpirit, trace: &mut PhenomenologicalTrace) -> ArtReligionOutcome {
    let intro = ReligionConcept::emerge_from(input);
    let immediate_religious_spirit = intro.sublate(trace);
    let natural_outcome = natural_religion::run(immediate_religious_spirit, trace);
    let living_art_outcome = abstract_and_living_art::run(natural_outcome, trace);
    spiritual_artwork::run(living_art_outcome, trace)
}

/// Returns the complete, contiguous paragraph-coverage entries for
/// `VII.1..=119` (`[M444–M488]`) across all four submodules.
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = religion_intro::sections();
    all.extend(natural_religion::sections());
    all.extend(abstract_and_living_art::sections());
    all.extend(spiritual_artwork::sections());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use abstract_and_living_art::{
        ArtReligionBirth, CommunalSpiritType, OracleSource, TitanElement,
    };
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, EthicalSubstance, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment, PrefaceResult,
        RationalCertainty, ShapeOfConsciousness, UnconditionedUniversal,
    };
    use natural_religion::{
        ArtificerContradiction, DivineLight, DivineLightContradiction, NaturalSpiritPhase,
        PlantAnimalContradiction, ReligiousEmbodimentCriterion,
    };
    use religion_intro::{ImplicitReligionPrecursor, ReligionIntroContradiction, ReligiousStage};
    use spiritual_artwork::{
        ComicMaskState, EpicArtwork, OracleVerdict, TragicHeroParadigm,
    };

    fn fixture_reconciled_spirit() -> ReconciledSpirit {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve("TruthIsWhole", "Whole".to_string())],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("Method", method),
            universal_now: "Now".to_string(),
            universal_here: "Here".to_string(),
            universal_i: "I".to_string(),
            negated_immediacy: AnSich::new("Mediated This".to_string()),
        };
        let perception = UnconditionedUniversal {
            sense_truth: Moment::preserve("Sense", sense),
            unified_properties: vec!["White".to_string(), "Cubical".to_string()],
            being_for_self_and_other_united: AnUndFuerSich::new("Force".to_string()),
        };
        let understanding = InfinityAndSelfRelation {
            perceptual_truth: Moment::preserve("Perception", perception),
            law_of_inversion_grasped: true,
            curtain_drawn_back: true,
            infinite_self_distinction: FuerSich::new("Infinity".to_string()),
        };
        let rational = RationalCertainty {
            understanding_truth: Moment::preserve("Understanding", understanding),
            labor_formed_selfhood: true,
            singular_will_surrendered: true,
            category_certainty_of_all_reality: FuerSich::new("All Reality".to_string()),
        };
        let ethical = EthicalSubstance {
            rational_certainty: Moment::preserve("Reason", rational),
            infinite_judgment_sublated: true,
            formal_law_testing_overcome: true,
            living_ethical_substance: AnUndFuerSich::new("Ethical Life".to_string()),
        };
        ReconciledSpirit {
            ethical_truth: Moment::preserve("EthicalSubstance", ethical),
            confession_and_forgiveness_achieved: true,
            reconciliatory_yes: AnUndFuerSich::new(
                "The appearing God in the midst of pure knowing".to_string(),
            ),
        }
    }

    #[test]
    fn contiguous_coverage_of_paragraphs_1_through_119() {
        let secs = sections();
        assert!(!secs.is_empty());

        let mut covered = vec![0u16; 120];
        let mut expected_next_para = 1u16;

        for sec in &secs {
            assert_eq!(sec.citation.part, BookPart::Ch7Religion);
            assert_eq!(
                sec.citation.para_start, expected_next_para,
                "Gap or overlap before section '{}': expected VII.{}, got VII.{}",
                sec.heading, expected_next_para, sec.citation.para_start
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            assert!(sec.citation.meiner_start >= 444);
            assert!(sec.citation.meiner_end <= 488);
            assert!(sec.citation.meiner_end >= sec.citation.meiner_start);
            assert!(!sec.core_concepts.is_empty());

            for p in sec.citation.para_start..=sec.citation.para_end {
                covered[p as usize] += 1;
            }
            expected_next_para = sec.citation.para_end + 1;
        }

        assert_eq!(expected_next_para, 120, "Must end cleanly at VII.119");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 444);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 488);

        for (p, &count) in covered.iter().enumerate().skip(1) {
            assert_eq!(count, 1, "Paragraph VII.{p} must be covered exactly once");
        }
    }

    #[test]
    fn religion_intro_surveys_precursors_and_binds_four_totalities() {
        let concept = ReligionConcept::emerge_from(fixture_reconciled_spirit());
        assert_eq!(concept.count_implicit_religious_precursors(), 5);
        assert!(!ImplicitReligionPrecursor::DirectReason.has_religious_aspect());
        assert!(ImplicitReligionPrecursor::ALL
            .iter()
            .all(|p| !p.is_explicit_self_knowing_spirit()));
        assert!(concept.knot.only_whole_exists_in_time());
        assert_eq!(concept.knot.axes().len(), 4);
        assert!(concept
            .planned_stages
            .iter()
            .all(|s| s.retains_representation_form()));
        assert_eq!(
            concept.planned_stages,
            [
                ReligiousStage::NaturalReligion,
                ReligiousStage::ArtReligion,
                ReligiousStage::ManifestReligion,
            ]
        );

        assert!(matches!(
            concept.examine(),
            Comparison::Contradiction(
                ReligionIntroContradiction::SplitBetweenReligiousRepresentationAndWorldlyActuality {
                    representation_treats_reality_as_raiment: true,
                    immediacy_form_is_being: true,
                }
            )
        ));

        let mut trace = PhenomenologicalTrace::new();
        let immediate = concept.sublate(&mut trace);
        assert!(immediate
            .immediate_being_form
            .implicit()
            .contains("Natural Religion"));
        assert_eq!(trace.len(), 3);
    }

    #[test]
    fn natural_religion_traverses_divine_light_plant_animal_and_artificer() {
        let oriental = ReligiousEmbodimentCriterion::oriental_incarnation_example();
        assert!(!oriental.has_actual_truth());

        let mut trace = PhenomenologicalTrace::new();
        let immediate = ReligionConcept::emerge_from(fixture_reconciled_spirit()).sublate(&mut trace);

        // VII.A.a Divine Light
        let light = DivineLight::from_immediate_spirit(immediate);
        assert!(light.emanation.fire_streams_dissolve_shape);
        assert!(light.emanation.ever_dawning_without_setting);
        assert!(matches!(
            light.examine(),
            Comparison::Contradiction(
                DivineLightContradiction::FormlessSublimityDissolvesDeterminacy {
                    substance_never_sets_into_subject: true,
                    ..
                }
            )
        ));

        // VII.A.b Plant and Animal (Flower -> Animal warfare)
        let mut plant_animal = light.sublate(&mut trace);
        assert!(matches!(
            plant_animal.phase,
            NaturalSpiritPhase::FlowerReligion {
                selfless_innocence: true,
                ..
            }
        ));
        assert!(matches!(
            plant_animal.examine(),
            Comparison::Contradiction(PlantAnimalContradiction::InnocentFloraOverwhelmedByDeath)
        ));
        plant_animal.escalate_to_animal_warfare();
        assert!(matches!(
            plant_animal.examine(),
            Comparison::Contradiction(
                PlantAnimalContradiction::MutualAnnihilationOfWarringTotems { warring_count: 4 }
            )
        ));

        // VII.A.c The Artificer (Pyramids -> Plant -> Hieroglyphs -> Memnon/Black Stone -> Sphinx)
        let mut artificer = plant_animal.sublate(&mut trace);
        assert!(artificer.instinctive_like_bees);
        artificer.forge_full_progression();
        assert_eq!(artificer.completed_works.len(), 5);
        assert!(artificer.memnon_lacks_inner_speech());
        assert!(artificer.has_forged_sphinx());
        assert!(matches!(
            artificer.examine(),
            Comparison::Contradiction(
                ArtificerContradiction::InstinctiveSplitBetweenOuterShellAndInnerSpeech {
                    stages_forged: 5,
                    memnon_lacked_inner_speech: true,
                    sphinx_remained_ambiguous_riddle: true,
                }
            )
        ));

        let nat_outcome = artificer.sublate(&mut trace);
        assert!(nat_outcome.artificer_instinctual_work.contains("Sphinx"));
        assert!(nat_outcome
            .emergence_of_self_conscious_artist
            .explicit()
            .contains("Spirit is artist"));
    }

    #[test]
    fn abstract_and_living_artwork_traverse_statue_hymn_cult_mysteries_and_athlete() {
        assert!(!CommunalSpiritType::DespoticDivineLight.sustains_art_religion());
        assert!(!CommunalSpiritType::HostileDevastatingPeoples.sustains_art_religion());
        assert!(!CommunalSpiritType::CasteBoundPeoples.sustains_art_religion());
        assert!(CommunalSpiritType::FreeEthicalPeople.sustains_art_religion());

        let mut trace = PhenomenologicalTrace::new();
        let immediate = ReligionConcept::emerge_from(fixture_reconciled_spirit()).sublate(&mut trace);
        let nat = natural_religion::run(immediate, &mut trace);

        // VII.B Intro
        let birth = ArtReligionBirth::emerge_from(nat);
        assert!(birth.communal_spirit.sustains_art_religion());
        assert!(birth.pathos.night_of_betrayed_substance.contains("betrayed"));

        // VII.B.a (1) Statue & Temple
        let statue = birth.sublate(&mut trace);
        assert!(statue.temple.incommensurable_relations_preserved);
        assert!(statue.statue.animality_reduced_to_bare_sign);
        assert!(statue
            .statue
            .vanquished_titans
            .contains(&TitanElement::TyphonicEarthlyFire));
        assert!(statue.artist_split.artist_knows_mastery_over_statue);

        // VII.B.a (2) Hymn & Oracle
        let hymn_oracle = statue.sublate(&mut trace);
        assert!(hymn_oracle.hymn.general_contagion_of_selves);
        assert!(hymn_oracle.hymn.vanishes_like_time);
        assert!(hymn_oracle.oracle.unwritten_law_known_by_cultivated_self);
        assert!(OracleSource::ConsciousPersonalDeliberation.is_superior_deliberative_oracle());
        assert!(!OracleSource::ThrowOfDice.is_superior_deliberative_oracle());

        // VII.B.a (3) Cult & Sacrifice
        let cult = hymn_oracle.sublate(&mut trace);
        assert!(!cult.purification.self_knows_itself_as_evil);
        assert!(cult.presupposes_divine_self_sacrifice());
        assert!(cult.temple_building.halls_and_treasures_for_human_use);

        // VII.B.b (1) Mysteries of Ceres & Bacchus
        let mysteries = cult.sublate(&mut trace);
        assert!(mysteries.mystery_is_open_enjoyment);
        assert!(!mysteries.is_mystery_of_flesh_and_blood);
        assert!(mysteries.earth_spirit.bacchic_frenzy_roaming_females);

        // VII.B.b (2) Olympic Athlete
        let athlete = mysteries.sublate(&mut trace);
        assert!(athlete.festival_in_humankinds_own_honor);
        assert!(athlete.resplendent_warrior_awarded_garland);
        assert!(athlete.local_national_accents_shed);

        let living = athlete.sublate(&mut trace);
        assert!(living
            .universal_speech_element
            .actual()
            .contains("universal speech"));
    }

    #[test]
    fn spiritual_artwork_traverses_epic_tragedy_and_comedy_dropping_mask() {
        let mut trace = PhenomenologicalTrace::new();
        let immediate = ReligionConcept::emerge_from(fixture_reconciled_spirit()).sublate(&mut trace);
        let nat = natural_religion::run(immediate, &mut trace);
        let living = abstract_and_living_art::run(nat, &mut trace);

        // VII.B.c (1) Epic
        let epic = EpicArtwork::emerge_from(living);
        assert!(epic.describe_syllogism().contains("mnēmosýnē=true"));
        assert!(epic
            .double_agency
            .gods_laughably_irrelevant_and_mortals_futile);
        assert!(epic.necessity.hero_gloomily_expects_early_death);

        // VII.B.c (2) Tragedy
        let tragedy = epic.sublate(&mut trace);
        assert!(tragedy.actor_and_mask.actor_essential_to_mask);
        assert!(tragedy.chorus.benumbing_fear);
        assert!(tragedy.chorus.ineffectual_compassion);
        assert!(tragedy.heaven_depopulated);
        assert!(tragedy.absolution_preserves_guilt());
        assert_eq!(
            TragicHeroParadigm::Oedipus.oracle_verdict(),
            OracleVerdict::DeceivedByEquivocalRevelation
        );
        assert_eq!(
            TragicHeroParadigm::Orestes.oracle_verdict(),
            OracleVerdict::DeceivedByEquivocalRevelation
        );
        assert_eq!(
            TragicHeroParadigm::Macbeth.oracle_verdict(),
            OracleVerdict::DeceivedByEquivocalRevelation
        );
        assert_eq!(
            TragicHeroParadigm::Hamlet.oracle_verdict(),
            OracleVerdict::CircumspectMistrustDemandsProof
        );

        // VII.B.c (3) Comedy
        let mut comedy = tragedy.sublate(&mut trace);
        assert_eq!(comedy.mask_state, ComicMaskState::WornIronically);
        assert!(!comedy.is_mask_dropped());
        assert!(comedy.demos_satire.aristophanes_knights_demos_dupes_itself);
        assert!(comedy.clouds_satire.aristophanes_clouds_gods_become_vapors);
        comedy.drop_the_mask();
        assert!(comedy.is_mask_dropped());

        let art_outcome = comedy.sublate(&mut trace);
        assert!(art_outcome.comic_mask_dropped);
        assert_eq!(
            art_outcome.proposition_self_is_absolute_essence,
            "The self is a being that is absolute"
        );
    }

    #[test]
    fn full_pipeline_run_produces_art_religion_outcome_and_rich_trace() {
        let mut trace = PhenomenologicalTrace::new();
        let outcome = run(fixture_reconciled_spirit(), &mut trace);

        assert!(outcome.comic_mask_dropped);
        assert_eq!(
            outcome.proposition_self_is_absolute_essence,
            "The self is a being that is absolute"
        );
        let nat = outcome.natural_religion.into_inner();
        assert!(nat
            .reconciled_spirit
            .get()
            .confession_and_forgiveness_achieved);

        let ch7_events = trace.events_for(BookPart::Ch7Religion);
        assert!(
            ch7_events.len() >= 15,
            "Expected rich dialectical trace across VII.1..=119, got {}",
            ch7_events.len()
        );
        assert_eq!(ch7_events.first().unwrap().citation.para_start, 1);
        assert_eq!(ch7_events.last().unwrap().citation.para_end, 119);
    }
}

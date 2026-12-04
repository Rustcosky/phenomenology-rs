//! VII.C Manifest Religion (`VII.120–190`, `[M489–M516]`).
//!
//! Organizes the culmination of Chapter VII: Religion into four dialectical
//! submodules embodying the full movement from Art-Religion's comic collapse to
//! the Spiritual Community (*Gemeinde*) and its handoff to Chapter VIII:
//!
//! 1. [`birth_and_convergence`] (`VII.120–131`, `[M489–M494]`): converse
//!    speculative propositions (*"The self is a being that is absolute"* vs
//!    self-sacrificial Substance-as-Subject), Legal Status -> Stoicism ->
//!    Skepticism -> **Unhappy Consciousness** (*"God is dead"*), **The Maiden
//!    with Plucked Fruit** (*Er-Innerung*), the birthplace tableau, and the
//!    **Double Convergence** (*actual mother* / *implicit father*) rejecting
//!    turbid allegorical reverie.
//! 2. [`incarnation_and_elements`] (`VII.132–155`, `[M494–M503]`): **Immediate
//!    Incarnation**, why this religion is *manifest* (*offenbar*), **"Lowest is
//!    highest"**, speculative knowing of God, sensuous passing into **"having
//!    been"** (*Gewesensein*), critique of historicist genealogy, the **Three
//!    Elements of Spirit**, and the **First Element (Pure Thought / Immanent
//!    Trinity & Spoken Word)** with Hegel's critique of natural-kinship
//!    metaphors (*Father / Son / begetting*), instinctual Enlightenment
//!    dismissal, and the non-antithetic *"play of love"*.
//! 3. [`creation_fall_and_evil`] (`VII.156–174`, `[M503–M509]`): **Second
//!    Element (Representation Proper)** — **Creation**, innocence (*"the garden
//!    in which the animals live"*) vs **The Fall** (Tree of Knowledge of Good
//!    and Evil), **First-born Son of Light (Lucifer)** & uselessness of
//!    counting (*Triune / Quadr-une / Quint-une*), Kenosis, Böhme's *"wrath"*,
//!    failure of external struggle, self-sacrifice (*"To die thus is to rise up
//!    as spirit"*), the **Speculative Proposition** recoil of *"Evil is Good"*
//!    vs *"Good and Evil are NOT the same"*, and critique of the static copula
//!    `'is'`.
//! 4. [`community_and_representation_limit`] (`VII.175–190`, `[M509–M516]`):
//!    **Third Element — Spiritual Community (*Gemeinde*)** — dying to sin,
//!    transfiguration of death into Spirit dying and rising each day, **Death
//!    of the Abstract Beyond** (*"God himself has died"* -> deepest night of
//!    `I = I` -> Substance animated into Subject), recall of Chapter VI's
//!    Forgiveness (*"Yes!"*), and the **Final Limit of Representation**
//!    (*Vorstellung*: devotional dualism, distant past & distant future,
//!    inverted parentage with felt *"eternal love"*, worldly vs religious
//!    split), returning [`ManifestSpiritInRepresentation`] for **Chapter VIII:
//!    Absolute Knowing**.

pub mod birth_and_convergence;
pub mod community_and_representation_limit;
pub mod creation_fall_and_evil;
pub mod incarnation_and_elements;

use dialectic::{
    ArtReligionOutcome, ManifestSpiritInRepresentation, PhenomenologicalTrace, SectionCoverage,
};

/// Executes the complete dialectical movement of **VII.C Manifest Religion**
/// (`VII.120–190`, `[M489–M516]`), transforming [`ArtReligionOutcome`] into
/// [`ManifestSpiritInRepresentation`].
pub fn run(
    input: ArtReligionOutcome,
    trace: &mut PhenomenologicalTrace,
) -> ManifestSpiritInRepresentation {
    let incarnation_emergence = birth_and_convergence::run(input, trace);
    let pure_thought_externalized = incarnation_and_elements::run(incarnation_emergence, trace);
    let returned_to_self_consciousness =
        creation_fall_and_evil::run(pure_thought_externalized, trace);
    community_and_representation_limit::run(returned_to_self_consciousness, trace)
}

/// Returns the complete, contiguous paragraph-coverage entries for
/// `VII.120..=190` (`[M489–M516]`) across all four submodules.
pub fn sections() -> Vec<SectionCoverage> {
    let mut all = birth_and_convergence::sections();
    all.extend(incarnation_and_elements::sections());
    all.extend(creation_fall_and_evil::sections());
    all.extend(community_and_representation_limit::sections());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use birth_and_convergence::{
        AbsoluteTerm, AllegoricalReverieCritique, BirthOfManifestReligion,
        BirthOfManifestReligionContradiction, MaidenWithPluckedFruit, RelationToPluckedFruit,
        WorldlyDissolutionStage,
    };
    use community_and_representation_limit::{
        CommunityResidualFormContradiction, DeathSignificance, RepresentationLimitContradiction,
        SpiritualCommunity, TemporalBeyondHorizon,
    };
    use creation_fall_and_evil::{
        CreationAndFall, CreationAndFallContradiction, FiniteSelfMoralState,
        GoodEvilSpeculativeDialectic, MomentEnumeration, MoralPole, StaticCopulaContradiction,
    };
    use dialectic::{
        AnSich, AnUndFuerSich, BookPart, Comparison, EthicalSubstance, FuerSich,
        InfinityAndSelfRelation, MediatedUniversalThis, MethodOfExperience, Moment,
        NaturalReligionOutcome, PrefaceResult, RationalCertainty, ReconciledSpirit,
        ShapeOfConsciousness, Sublate, UnconditionedUniversal,
    };
    use incarnation_and_elements::{
        DeityPresentationMode, ImmediateIncarnation, IncarnationImmediacyContradiction,
        PureThoughtAbstractionContradiction, ReligiousContentStandpoint, TrinityMisunderstanding,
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

    fn fixture_art_religion_outcome() -> ArtReligionOutcome {
        let nat = NaturalReligionOutcome {
            reconciled_spirit: Moment::preserve("ReconciledSpirit", fixture_reconciled_spirit()),
            artificer_instinctual_work: "Sphinx".to_string(),
            emergence_of_self_conscious_artist: FuerSich::new("Spirit is artist".to_string()),
        };
        ArtReligionOutcome {
            natural_religion: Moment::preserve("NaturalReligion", nat),
            comic_mask_dropped: true,
            proposition_self_is_absolute_essence: "The self is a being that is absolute",
        }
    }

    #[test]
    fn contiguous_coverage_of_paragraphs_120_through_190_and_full_ch7_audit() {
        let secs = sections();
        assert!(!secs.is_empty());

        let mut covered = vec![0u16; 191];
        let mut expected_next_para = 120u16;

        for sec in &secs {
            assert_eq!(sec.citation.part, BookPart::Ch7Religion);
            assert_eq!(
                sec.citation.para_start, expected_next_para,
                "Gap or overlap before section '{}': expected VII.{}, got VII.{}",
                sec.heading, expected_next_para, sec.citation.para_start
            );
            assert!(sec.citation.para_end >= sec.citation.para_start);
            assert!(sec.citation.meiner_start >= 489);
            assert!(sec.citation.meiner_end <= 516);
            assert!(sec.citation.meiner_end >= sec.citation.meiner_start);
            assert!(!sec.core_concepts.is_empty());

            for p in sec.citation.para_start..=sec.citation.para_end {
                covered[p as usize] += 1;
            }
            expected_next_para = sec.citation.para_end + 1;
        }

        assert_eq!(expected_next_para, 191, "Must end cleanly at VII.190");
        assert_eq!(secs.first().unwrap().citation.meiner_start, 489);
        assert_eq!(secs.last().unwrap().citation.meiner_end, 516);

        for (p, &count) in covered.iter().enumerate().skip(120) {
            assert_eq!(count, 1, "Paragraph VII.{p} must be covered exactly once");
        }

        // Verify the entire Chapter VII manifest (VII.1..=190, [M444–M516]) passes audit!
        let ch7_audit = crate::manifest().audit();
        assert!(
            ch7_audit.is_complete(),
            "Full Ch. VII audit failed: missing={:?}, out_of_range={:?}",
            ch7_audit.missing_paragraphs,
            ch7_audit.out_of_range_paragraphs
        );
        assert_eq!(ch7_audit.covered_paragraphs, 190);
        assert_eq!(ch7_audit.expected_paragraphs, 190);
    }

    #[test]
    fn birth_of_manifest_religion_god_is_dead_maiden_fruit_and_double_convergence() {
        // Test Maiden with Plucked Fruit before vs after self-conscious eye elevation (VII.125–126)
        let mut maiden = MaidenWithPluckedFruit::plucked_by_fate();
        assert!(maiden.bereaved_relics.all_ancient_vessels_emptied());
        assert_eq!(maiden.vanished_living_conditions.len(), 4);
        assert!(!maiden.is_recollectively_internalized());
        assert!(matches!(
            maiden.relation,
            RelationToPluckedFruit::ExternalHistoricalScaffold {
                wipes_rain_and_dust: true,
                imagines_rather_than_lives: true,
            }
        ));
        maiden.elevate_via_self_conscious_eye();
        assert!(maiden.is_recollectively_internalized());

        // Test critique of turbid allegorical reverie (VII.129)
        let reverie = AllegoricalReverieCritique::turbid_night_reverie();
        assert!(!reverie.is_genuine_manifestation());

        // Full BirthOfManifestReligion shape (VII.120–131)
        let birth = BirthOfManifestReligion::emerge_from(fixture_art_religion_outcome());
        assert_eq!(
            birth.converse_propositions.comic_proposition.subject,
            AbsoluteTerm::IndividualSelf
        );
        assert_eq!(
            birth.converse_propositions.comic_proposition.predicate,
            AbsoluteTerm::AbsoluteSubstance
        );
        assert_eq!(
            birth.converse_propositions.sacrificial_converse.subject,
            AbsoluteTerm::AbsoluteSubstance
        );
        assert_eq!(
            birth.converse_propositions.sacrificial_converse.predicate,
            AbsoluteTerm::IndividualSelf
        );
        assert!(birth.converse_propositions.effected_by_self_consciousness);

        assert_eq!(
            birth.unhappy_consciousness.progression_traversed,
            WorldlyDissolutionStage::PROGRESSION
        );
        assert!(birth.unhappy_consciousness.counterpart_of_happy_comedy);
        assert_eq!(birth.unhappy_consciousness.hard_words, "God is dead");
        assert_eq!(birth.birthplace.art_externalizations.len(), 5);
        assert_eq!(birth.birthplace.legal_and_skeptical_chaos.len(), 3);

        // Double convergence: actual mother (self-consciousness) & implicit father (substance)
        assert!(birth
            .convergence
            .parentage
            .actual_mother
            .explicit()
            .contains("self-consciousness"));
        assert!(birth
            .convergence
            .parentage
            .implicit_father
            .implicit()
            .contains("substance"));
        assert!(birth.convergence.factual_and_noetic_necessity_united);
        assert!(birth.convergence.proceeds_from_directly_present_human);

        assert!(matches!(
            birth.examine(),
            Comparison::Contradiction(
                BirthOfManifestReligionContradiction::EmptyHeavenAndBereavedSelfMustConverge {
                    god_is_dead_cried: true,
                    ancient_vessels_emptied: true,
                    maiden_recollection_achieved: true,
                }
            )
        ));

        let mut trace = PhenomenologicalTrace::new();
        let emergence = birth.sublate(&mut trace);
        assert!(emergence
            .preserved_interpenetration
            .get()
            .actual()
            .contains("Interpenetration of Substance and Subject"));
        assert_eq!(trace.len(), 3);
    }

    #[test]
    fn incarnation_manifestness_sensuous_passing_and_immanent_trinity_critique() {
        assert!(!DeityPresentationMode::NaturalEnvisionedInRepresentation
            .is_immediately_self_conscious_deity());
        assert!(!DeityPresentationMode::ArtCreativelyProduced
            .is_immediately_self_conscious_deity());
        assert!(DeityPresentationMode::ManifestDirectlyIntuitedActualHuman
            .is_immediately_self_conscious_deity());

        assert!(!ReligiousContentStandpoint::UnhappyConsciousnessYearning
            .possesses_own_substance_as_certainty());
        assert!(!ReligiousContentStandpoint::BelievingConsciousnessFlightFromActuality
            .possesses_own_substance_as_certainty());
        assert!(ReligiousContentStandpoint::CommunitySubstantiveSelfCertainty
            .possesses_own_substance_as_certainty());

        assert!(TrinityMisunderstanding::NaturalKinshipPictureThinking
            .imports_biological_kinship_metaphors());
        assert!(!TrinityMisunderstanding::NaturalKinshipPictureThinking
            .preserves_living_spiritual_content());
        assert!(!TrinityMisunderstanding::InstinctualEnlightenmentDismissal
            .preserves_living_spiritual_content());
        assert!(TrinityMisunderstanding::ConceptualComprehension
            .preserves_living_spiritual_content());

        let mut trace = PhenomenologicalTrace::new();
        let emergence = birth_and_convergence::run(fixture_art_religion_outcome(), &mut trace);

        // Shape 2: Immediate Incarnation (VII.132–139)
        let incarnation = ImmediateIncarnation::emerge_from(emergence);
        assert!(incarnation.manifestness.nothing_hidden_from_consciousness);
        assert!(incarnation.manifestness.divine_nature_equals_human_nature);
        assert!(!incarnation.manifestness.predicates_alone_make_subject_manifest());
        assert!(incarnation.lowest_is_highest.surface_manifestation_is_deepest_essence);
        assert!(incarnation.speculative_knowing.attainable_solely_in_speculative_knowing);
        assert!(matches!(
            incarnation.examine(),
            Comparison::Contradiction(
                IncarnationImmediacyContradiction::ExclusiveSensuousIndividualMustPassIntoHavingBeen {
                    remains_sensuous_other_for_believers: true,
                    sensuous_presence_passes_into_having_been: true,
                }
            )
        ));

        // Shape 3: Sensuous Passing, Three Elements & Immanent Trinity (VII.140–155)
        let trinity = incarnation.sublate(&mut trace);
        assert!(trinity.sensuous_passing.passed_from_seeing_to_having_seen);
        assert!(trinity.sensuous_passing.arisen_in_spirit);
        assert!(trinity.sensuous_passing.mediated_via_long_ago_and_far_away);
        assert!(!trinity.historicist_critique.elicits_living_concept());
        assert!(trinity.three_elements.representation_spans_all_three);
        assert!(trinity.immanent_trinity.spoken_word.empties_speaker_when_spoken);
        assert!(trinity.immanent_trinity.spoken_word.exists_solely_in_being_heard);
        assert!(trinity.immanent_trinity.describe_cycling().contains("Word"));
        assert!(matches!(
            trinity.examine(),
            Comparison::Contradiction(
                PureThoughtAbstractionContradiction::PlayOfLoveLacksRealOtherness {
                    natural_kinship_separates_moments: true,
                    pure_thought_otherness_is_non_antithetic: true,
                }
            )
        ));

        let externalized = trinity.sublate(&mut trace);
        assert!(externalized
            .externalized_into_representation
            .mediated()
            .contains("Representation Proper"));
    }

    #[test]
    fn creation_fall_lucifer_counting_critique_and_good_evil_speculative_recoil() {
        assert!(!FiniteSelfMoralState::InnocentParadiseImmediacy.is_truly_good());
        assert!(!FiniteSelfMoralState::InnocentParadiseImmediacy
            .has_entered_thought_and_spirit_process());
        assert!(FiniteSelfMoralState::InvolutedKnowledgeOfGoodAndEvil
            .has_entered_thought_and_spirit_process());

        for count in [
            MomentEnumeration::Triune(3),
            MomentEnumeration::QuadrUne(4),
            MomentEnumeration::QuintUne(5),
        ] {
            assert!(!count.conveys_conceptual_truth());
            assert!(count.raw_count() >= 3 && count.raw_count() <= 5);
        }

        let mut trace = PhenomenologicalTrace::new();
        let emergence = birth_and_convergence::run(fixture_art_religion_outcome(), &mut trace);
        let externalized = incarnation_and_elements::run(emergence, &mut trace);

        // Shape 4: Creation, Fall, Lucifer & Self-Sacrifice (VII.156–167)
        let fall = CreationAndFall::emerge_from(externalized);
        assert_eq!(fall.creation.representational_word, "Create");
        assert!(fall.son_of_light.lucifer_relocated_into_primal_thought);
        assert!(fall.son_of_light.another_son_instantly_created_in_place);
        assert!(fall.son_of_light.counting_is_conceptually_useless);
        assert!(fall.alienation.divine_kenosis_humbling_itself);
        assert!(fall.alienation.wrath_as_conceptually_barren_effort);
        assert!(!fall.alienation.external_battle_resolves_opposition());
        assert_eq!(
            fall.self_sacrifice.maxim_dying_is_rising_as_spirit,
            "To die thus is to rise up as spirit"
        );
        assert!(matches!(
            fall.examine(),
            Comparison::Contradiction(
                CreationAndFallContradiction::ExternalAntithesisSublatedBySelfSacrifice {
                    external_battle_futile: true,
                    counting_moments_useless: true,
                    death_raises_into_universal_spirit: true,
                }
            )
        ));

        // Shape 5: Speculative Dialectic of Good & Evil & Copula 'Is' Critique (VII.168–174)
        let good_evil: GoodEvilSpeculativeDialectic = fall.sublate(&mut trace);
        assert!(good_evil.implicit_admissions.evil_not_inherently_alien_to_divine);
        assert_eq!(
            good_evil.speculative_pair.flat_identity_claim.subject,
            MoralPole::EvilInvolutedBeingForSelf
        );
        assert_eq!(
            good_evil.speculative_pair.flat_identity_claim.predicate,
            MoralPole::GoodSelflessSimplicity
        );
        let verdict = good_evil.speculative_pair.evaluate_static_propositions();
        assert!(!verdict.identity_claim_alone_adequate);
        assert!(!verdict.difference_claim_alone_adequate);
        assert!(verdict.both_equally_right_and_equally_wrong);
        assert!(verdict.truth_is_living_interaction_only);
        assert!(!good_evil
            .copula_critique
            .ordinary_copula_expresses_spiritual_unity());
        assert!(good_evil.copula_critique.clinging_to_is_forgets_thinking);
        assert!(matches!(
            good_evil.examine(),
            Comparison::Contradiction(
                StaticCopulaContradiction::StaticCopulaCannotExpressSpiritualMovement {
                    flat_identity_inadequate: true,
                    ordinary_copula_fails: true,
                }
            )
        ));

        let returned = good_evil.sublate(&mut trace);
        assert!(returned
            .sublated_good_evil_movement
            .get()
            .actual()
            .contains("Identity recoils"));
        assert!(returned
            .returned_to_community_self_consciousness
            .explicit()
            .contains("Community"));
    }

    #[test]
    fn community_death_of_abstract_beyond_and_representation_limit_handoff() {
        assert!(!DeathSignificance::NaturalAbstractNegativity
            .is_daily_dying_and_rising_in_community());
        assert!(DeathSignificance::NaturalAbstractNegativity
            .transfigure()
            .is_daily_dying_and_rising_in_community());

        let mut trace = PhenomenologicalTrace::new();
        let emergence = birth_and_convergence::run(fixture_art_religion_outcome(), &mut trace);
        let externalized = incarnation_and_elements::run(emergence, &mut trace);
        let returned = creation_fall_and_evil::run(externalized, &mut trace);

        // Shape 6: Spiritual Community (Gemeinde) (VII.175–184)
        let community = SpiritualCommunity::emerge_from(returned);
        assert!(community
            .dying_to_sin
            .knowledge_of_evil_is_first_moment_of_reconciliation);
        assert!(community
            .death_of_abstract_beyond
            .natural_death_transfigured
            .is_daily_dying_and_rising_in_community());
        assert!(community.death_of_abstract_beyond.abstractness_of_divine_being_dies);
        assert_eq!(
            community.death_of_abstract_beyond.hard_words_god_himself_is_dead,
            "God himself has died"
        );
        assert!(community.death_of_abstract_beyond.deepest_night_of_i_equals_i);
        assert!(community
            .self_knowing_spirit
            .forgiveness_reconciliatory_yes_intuited);
        assert!(matches!(
            community.examine(),
            Comparison::Contradiction(
                CommunityResidualFormContradiction::TrueContentRemainsInRepresentationalForm {
                    community_spirit_actualized_in_content: true,
                    still_beset_by_representational_dualism: true,
                }
            )
        ));

        // Shape 7: Limit of Representation (Vorstellung) (VII.185–190)
        let limit = community.sublate(&mut trace);
        assert!(!limit.devotional_dualism.sees_itself_openly_as_object);
        assert!(limit
            .devotional_dualism
            .treats_reconciliation_as_outside_intervention);
        assert!(!limit.temporal_beyond.is_presently_unified());
        assert_eq!(
            limit.temporal_beyond.mediator_reconciliation,
            TemporalBeyondHorizon::DistantPast
        );
        assert_eq!(
            limit.temporal_beyond.community_reconciliation,
            TemporalBeyondHorizon::DistantFuture
        );
        // Inversion of VII.128 parentage: actual father = action & knowledge; felt mother = eternal love
        assert!(limit
            .parentage_inversion
            .actual_father_action_and_knowledge
            .explicit()
            .contains("action and knowledge"));
        assert!(limit
            .parentage_inversion
            .felt_mother_eternal_love
            .implicit()
            .contains("Eternal love"));
        assert!(limit.parentage_inversion.reconciliation_in_heart_only);
        assert!(limit.parentage_inversion.actual_reality_riven);
        assert!(limit.worldly_religious_split.reconciled_in_principle_an_sich);
        assert!(limit
            .worldly_religious_split
            .worldly_separate_from_religious_consciousness);
        assert!(matches!(
            limit.examine(),
            Comparison::Contradiction(
                RepresentationLimitContradiction::AbsoluteContentSplitByVorstellungForm {
                    past_and_future_beyond: true,
                    reconciliation_merely_in_heart: true,
                    worldly_and_religious_split: true,
                }
            )
        ));

        // Final handoff to Chapter VIII: Absolute Knowing
        let handoff = limit.sublate(&mut trace);
        assert!(handoff.community_spirit_actualized);
        assert!(handoff.representation_form_remaining);
        assert!(handoff
            .reconciled_spirit
            .get()
            .confession_and_forgiveness_achieved);
        assert!(handoff
            .absolute_content_in_vorstellung
            .implicit()
            .contains("Vorstellung"));
    }

    #[test]
    fn full_ch7_end_to_end_pipeline_runs_from_natural_through_manifest_religion() {
        let mut trace = PhenomenologicalTrace::new();
        let outcome = crate::run(fixture_reconciled_spirit(), &mut trace);

        assert!(outcome.community_spirit_actualized);
        assert!(outcome.representation_form_remaining);
        assert!(outcome
            .reconciled_spirit
            .get()
            .confession_and_forgiveness_achieved);
        assert!(outcome
            .absolute_content_in_vorstellung
            .implicit()
            .contains("Chapter VIII"));

        let ch7_events = trace.events_for(BookPart::Ch7Religion);
        assert!(
            ch7_events.len() >= 25,
            "Expected rich dialectical trace across VII.1..=190, got {}",
            ch7_events.len()
        );
        assert_eq!(ch7_events.first().unwrap().citation.para_start, 1);
        assert_eq!(ch7_events.last().unwrap().citation.para_end, 190);
    }
}

//! # Chapter III: Force and Understanding, Appearance and the Supersensuous World
//! (`III.1–60`, `[M94–M120]`)
//!
//! Executable, type-checked Rust translation of Chapter III of G. W. F. Hegel's
//! *Phenomenology of Spirit* (Fuss & Dobbins 2019 translation; Felix Meiner
//! pagination `[M94–M120]`).
//!
//! ## Dialectical Pipeline
//!
//! Receiving Chapter II's [`UnconditionedUniversal`] by move, [`run`] drives
//! consciousness through six sublating shapes (*Gestalten*) — each implementing
//! [`dialectic::ShapeOfConsciousness`] and [`dialectic::Sublate`] — until
//! consciousness draws back the curtain of appearance and encounters itself as
//! **Self-Consciousness** ([`InfinityAndSelfRelation`]):
//!
//! 1. [`force`] (`III.1–10`, `[M94–M97]`): Unconditioned Universal, permeable
//!    interpenetration of generic medium and reflected unity, and the oscillation
//!    of **Force** (*Kraft*) between [`ForceDrivenBackIntoItself`] and
//!    [`ForceExpressed`].
//! 2. [`play_of_forces`] (`III.11–18`, `[M97–M101]`): **The Play of Forces**
//!    (*Spiel der Kräfte*) — [`SolicitingForce`] and [`SolicitedForce`]
//!    instantaneously swap both formal roles and content determinacies, proving
//!    that Force's realization is its loss of sensuous reality.
//! 3. [`appearance`] (`III.19–28`, `[M101–M105]`): **Appearance and the
//!    Supersensuous World** (*Erscheinung* & *übersinnliche Welt*) — the
//!    [`dialectic::Syllogism`] of `Understanding` — `Appearance` — `InnerWorld`,
//!    critique of the empty void beyond, the speculative proposition *"The
//!    supersensuous is appearance as appearance"*, and the **Law of Force**.
//! 4. [`laws_and_explanation`] (`III.29–42`, `[M105–M111]`): **The Calm Realm of
//!    Laws and Tautology of Explanation** (*ruhiges Reich von Gesetzen* &
//!    *Erklären*) — [`LawOfGravity`], [`LawOfMotion`], [`Electricity`], vacuous
//!    [`UniversalAttraction`], and the tautology of explaining lightning via
//!    electrical force, through which pure flux enters the supersensuous itself.
//! 5. [`inverted_world`] (`III.43–51`, `[M111–M115]`): **The Inverted World**
//!    (*verkehrte Welt*) — *"Unlike becomes like, and like becomes unlike"*,
//!    inverting sweet/sour, black/white, north/south, oxygen/hydrogen, and
//!    revenge/punishment into self-destruction/pardoning grace, before refuting
//!    naïve two-world doubling into overlapping **Self-Inversion**
//!    (*Verkehrung an sich selbst*) and pure **Internal Difference**.
//! 6. [`infinity`] (`III.52–60`, `[M116–M120]`): **Infinity** (*Unendlichkeit*)
//!    as the world-soul / universal life-blood (*allgemeines Blut*), dissolution
//!    of the unity-derivation pseudo-problem, irony of Understanding's
//!    explanatory soliloquy, and **drawing back the curtain of appearance**
//!    (*Vorhang*) into **Self-Consciousness** ([`InfinityAndSelfRelation`]).

pub mod appearance;
pub mod force;
pub mod infinity;
pub mod inverted_world;
pub mod laws_and_explanation;
pub mod play_of_forces;

pub use appearance::{
    AppearanceMean, DilemmaOfTheVoid, EmptyBeyondContradiction, EpistemicBlindnessAnalogy,
    InnerWorld, LawOfForce, SeemingVsAppearance, SupersensuousCertainty, SupersensuousSyllogism,
    UnderstandingExtreme, VoidBeyondCritique, VoidKnowledgeVerdict,
};
pub use force::{
    ForceCertainty, ForceConcept, ForceContradiction, ForceDrivenBackIntoItself, ForceExpressed,
    ForceTruth, InertEssenceRelapse, MaterialMode, OscillationWitness, StandpointSplit,
};
pub use infinity::{
    BehindTheCurtain, CurtainOfAppearance, CurtainOfAppearanceContradiction,
    ExplanationSelfDialogue, Infinity, InfinityCertainty, SelfDistinction, SelfSublatingMovement,
    UnityDerivationPseudoProblem, WorldSoulPulse,
};
pub use inverted_world::{
    ColorPole, ElectrodePole, InfiniteLawNecessity, InternalDifference, InvertedWorld,
    InvertedWorldCertainty, JusticePole, MagneticPole, NaiveTwoWorldsPicture, PolarityDomain,
    SecondSupersensuousLaw, SelfInvertingUnity, TastePole, TwoWorldsContradiction,
};
pub use laws_and_explanation::{
    CalmRealmCertainty, CalmRealmOfLaws, ElectricalPolarity, Electricity, Explanation,
    LawAndExplanationContradiction, LawFormulation, LawOfCelestialMotion, LawOfFallingBodies,
    LawOfGravity, LawOfMotion, NecessityVerdict, Phenomenon, PositedForceGround, PureFluxTruth,
    TautologyAudit, UniversalAttraction,
};
pub use play_of_forces::{
    ContentDeterminacy, FormalRole, PlayOfForces, PlayOfForcesCertainty,
    PlayOfForcesContradiction, PlayOfForcesTruth, SolicitationExchange, SolicitedForce,
    SolicitingForce,
};

use dialectic::{
    BookPart, ChapterManifest, Citation, InfinityAndSelfRelation, PhenomenologicalTrace,
    SectionCoverage, ShapeOfConsciousness, UnconditionedUniversal,
};

/// Executes the complete dialectical movement of **Chapter III: Force and
/// Understanding, Appearance and the Supersensuous World** (`III.1–60`,
/// `[M94–M120]`), consuming Chapter II's [`UnconditionedUniversal`] and yielding
/// Chapter IV's [`InfinityAndSelfRelation`] while recording every dialectical
/// transition *für uns* in `trace`.
pub fn run(
    input: UnconditionedUniversal,
    trace: &mut PhenomenologicalTrace,
) -> InfinityAndSelfRelation {
    let force_concept = ForceConcept::from_unconditioned(input);
    let play_of_forces = force_concept.experience(trace);
    let supersensuous_syllogism = play_of_forces.experience(trace);
    let calm_realm_of_laws = supersensuous_syllogism.experience(trace);
    let inverted_world = calm_realm_of_laws.experience(trace);
    let infinity = inverted_world.experience(trace);
    infinity.experience(trace)
}

/// Returns the complete structural coverage manifest for Chapter III,
/// mapping every single Fuss & Dobbins paragraph `III.1–60` (`[M94–M120]`)
/// with zero gaps.
pub fn manifest() -> ChapterManifest {
    ChapterManifest {
        part: BookPart::Ch3ForceAndUnderstanding,
        crate_name: "ch3_force_and_understanding",
        sections: vec![
            SectionCoverage {
                heading: "Unconditioned Universal and Concept of Force (Kraft)",
                rust_module: "force",
                citation: Citation::new(BookPart::Ch3ForceAndUnderstanding, 1, 10, 94, 97),
                core_concepts: &[
                    "Unconditioned Universal",
                    "Self-Relatedness & Other-Relatedness",
                    "Permeable Generic Medium",
                    "Force Expressed (Äußerung)",
                    "Force Driven Back Into Itself (eigentliche Kraft)",
                ],
            },
            SectionCoverage {
                heading: "The Play of Forces (Spiel der Kräfte)",
                rust_module: "play_of_forces",
                citation: Citation::new(BookPart::Ch3ForceAndUnderstanding, 11, 18, 97, 101),
                core_concepts: &[
                    "Dualization of Force",
                    "Soliciting vs. Solicited Force",
                    "Reciprocal Role Reversal",
                    "Collapse of Form and Content",
                    "Realization as Loss of Reality",
                ],
            },
            SectionCoverage {
                heading: "Appearance and the Supersensuous World (Erscheinung & übersinnliche Welt)",
                rust_module: "appearance",
                citation: Citation::new(BookPart::Ch3ForceAndUnderstanding, 19, 28, 101, 105),
                core_concepts: &[
                    "Seeming (Schein) vs. Appearance (Erscheinung)",
                    "Syllogism of Understanding, Appearance, and Inner World",
                    "Critique of the Empty Void Beyond",
                    "Supersensuous as Appearance as Appearance",
                    "Universal Difference & Law of Force",
                ],
            },
            SectionCoverage {
                heading: "The Calm Realm of Laws and Tautology of Explanation (Erklären)",
                rust_module: "laws_and_explanation",
                citation: Citation::new(BookPart::Ch3ForceAndUnderstanding, 29, 42, 105, 111),
                core_concepts: &[
                    "Calm Realm of Laws",
                    "Law of Gravity & Law of Motion",
                    "Electricity (+/- Polarity)",
                    "Universal Attraction",
                    "Tautology of Explanation (Lightning / Electrical Force)",
                ],
            },
            SectionCoverage {
                heading: "The Inverted World (verkehrte Welt) and Internal Difference",
                rust_module: "inverted_world",
                citation: Citation::new(BookPart::Ch3ForceAndUnderstanding, 43, 51, 111, 115),
                core_concepts: &[
                    "Second Law: Unlike Becomes Like, Like Becomes Unlike",
                    "Sweet/Sour, Black/White, North/South, Oxygen/Hydrogen",
                    "Revenge/Self-Destruction & Punishment/Pardoning Grace",
                    "Refutation of Two Separate Worlds",
                    "Self-Inversion (Verkehrung an sich selbst) & Internal Difference",
                ],
            },
            SectionCoverage {
                heading: "Infinity (Unendlichkeit) and Drawing Back the Curtain into Self-Consciousness",
                rust_module: "infinity",
                citation: Citation::new(BookPart::Ch3ForceAndUnderstanding, 52, 60, 116, 120),
                core_concepts: &[
                    "Simple Infinity as World-Soul / Universal Life-Blood",
                    "Self-Repelling Sameness & Self-Attracting Difference",
                    "Dissolution of Unity-Derivation Pseudo-Problem",
                    "Understanding's Explanatory Soliloquy",
                    "Drawing Back the Curtain (Vorhang) into Self-Consciousness",
                ],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dialectic::{
        AnSich, AnUndFuerSich, MediatedUniversalThis, MethodOfExperience, Moment, PrefaceResult,
        TransitionKind,
    };

    fn make_input() -> UnconditionedUniversal {
        let preface = PrefaceResult {
            substance_is_subject: true,
            speculative_method_ready: true,
            preserved_insights: vec![Moment::preserve(
                "SpeculativeMethod",
                "Substance is Subject".to_string(),
            )],
        };
        let method = MethodOfExperience {
            preface: Moment::preserve("Preface", preface),
            immanent_criterion_established: true,
            determinate_negation_active: true,
            path_of_despair_commenced: true,
        };
        let sense = MediatedUniversalThis {
            method: Moment::preserve("Method", method),
            universal_now: "mediated Now".to_string(),
            universal_here: "mediated Here".to_string(),
            universal_i: "universal I".to_string(),
            negated_immediacy: AnSich::new("sublated sense immediacy".to_string()),
        };
        UnconditionedUniversal {
            sense_truth: Moment::preserve("MediatedUniversalThis", sense),
            unified_properties: vec![
                "white".to_string(),
                "tart".to_string(),
                "cubical".to_string(),
                "specific-gravity".to_string(),
            ],
            being_for_self_and_other_united: AnUndFuerSich::new(
                "Unconditioned unity of Fürsichsein and Sein-für-Anderes".to_string(),
            ),
        }
    }

    #[test]
    fn manifest_achieves_100_percent_contiguous_paragraph_and_meiner_coverage() {
        let m = manifest();
        let audit = m.audit();

        assert!(
            audit.is_complete(),
            "Manifest must have 0 missing and 0 out-of-range paragraphs: {audit:?}"
        );
        assert_eq!(audit.expected_paragraphs, 60);
        assert_eq!(audit.covered_paragraphs, 60);
        assert!(audit.missing_paragraphs.is_empty());
        assert!(audit.out_of_range_paragraphs.is_empty());

        // Verify strict contiguity and Meiner span [M94–M120].
        let first = m.sections.first().expect("non-empty sections");
        let last = m.sections.last().expect("non-empty sections");
        assert_eq!(first.citation.para_start, 1);
        assert_eq!(last.citation.para_end, 60);
        assert_eq!(
            (first.citation.meiner_start, last.citation.meiner_end),
            BookPart::Ch3ForceAndUnderstanding.expected_meiner_span()
        );
        for window in m.sections.windows(2) {
            assert_eq!(
                window[0].citation.para_end + 1,
                window[1].citation.para_start,
                "Paragraph ranges must be strictly contiguous with no overlap or gap"
            );
        }
    }

    #[test]
    fn full_chapter_iii_pipeline_runs_from_unconditioned_universal_to_self_consciousness() {
        let mut trace = PhenomenologicalTrace::new();
        let outcome = run(make_input(), &mut trace);

        assert!(outcome.law_of_inversion_grasped);
        assert!(outcome.curtain_drawn_back);
        assert!(outcome
            .infinite_self_distinction
            .explicit()
            .contains("Self-Consciousness"));
        assert_eq!(
            outcome.perceptual_truth.get().unified_properties.len(),
            4
        );

        let ch3_events = trace.events_for(BookPart::Ch3ForceAndUnderstanding);
        assert_eq!(ch3_events.len(), 12);
        assert!(ch3_events
            .iter()
            .any(|e| e.kind == TransitionKind::Inversion));
        assert!(ch3_events
            .iter()
            .any(|e| e.kind == TransitionKind::Critique));
        assert!(ch3_events
            .iter()
            .any(|e| e.kind == TransitionKind::Reversal));
        assert!(ch3_events
            .iter()
            .any(|e| e.kind == TransitionKind::Recollection));
    }

    #[test]
    fn behavioral_play_of_forces_role_swap() {
        let soliciting = SolicitingForce::new("Force_2", ContentDeterminacy::GenericMedium);
        let solicited = SolicitedForce::new("Force_1", ContentDeterminacy::RepressedUnity);
        let exchange = SolicitationExchange::new(soliciting, solicited);

        let swapped = exchange.swap_roles();
        assert_eq!(swapped.soliciting.name, "Force_1");
        assert_eq!(swapped.solicited.name, "Force_2");
        assert_eq!(swapped.soliciting.role(), FormalRole::Soliciting);
        assert_eq!(swapped.solicited.role(), FormalRole::Solicited);
        assert!(swapped.form_and_content_collapse());
    }

    #[test]
    fn behavioral_explanation_tautology_and_flux_discovery() {
        let explanation = Explanation::lightning_example();
        let audit = explanation.audit_tautology();

        assert_eq!(
            explanation.law.constitution,
            explanation.posited_force.constitution
        );
        assert!(audit.law_and_force_constitutions_identical);
        assert!(!audit.yields_new_content_in_object);
        assert!(audit.distinction_retracts_itself);
        assert!(audit.reveals_pure_flux_in_understanding);
    }

    #[test]
    fn behavioral_inverted_world_polarity_flip_and_self_inversion() {
        let second_law = SecondSupersensuousLaw::default();
        let (sweet, sour) = second_law.repel_homogeneous(PolarityDomain::Taste(TastePole::Sweet));
        assert_eq!(sweet, PolarityDomain::Taste(TastePole::Sweet));
        assert_eq!(sour, PolarityDomain::Taste(TastePole::Sour));

        let internal_diff = second_law
            .attract_nonhomogeneous(sweet, sour)
            .expect("polar opposites must attract into internal difference");
        assert!(internal_diff.overlaps_first_world);
        assert!(internal_diff.inverted_in_itself);

        assert_eq!(
            PolarityDomain::Magnetism(MagneticPole::North).invert(),
            PolarityDomain::Magnetism(MagneticPole::South)
        );
        assert_eq!(
            PolarityDomain::VoltaicElectricity(ElectrodePole::Oxygen).invert(),
            PolarityDomain::VoltaicElectricity(ElectrodePole::Hydrogen)
        );
        assert_eq!(
            PolarityDomain::Justice(JusticePole::DisgracingPunishment).invert(),
            PolarityDomain::Justice(JusticePole::PardoningGrace)
        );
    }

    #[test]
    fn behavioral_infinity_self_repelling_unity_and_curtain_drawing_into_self_consciousness() {
        let pulse = WorldSoulPulse::pulse("WorldSoul");
        assert!(pulse.is_self_repelling_unity());

        let curtain = CurtainOfAppearance::default();
        assert_eq!(
            curtain.peek_without_stepping_behind(),
            BehindTheCurtain::NothingUnlessWeStepBehind
        );

        let behind = curtain.draw_back_and_step_behind();
        match behind {
            BehindTheCurtain::SelfConsciousGaze {
                self_distinction,
                preceding_labor_required,
            } => {
                assert!(self_distinction.is_distinguished);
                assert!(!self_distinction.is_genuinely_different);
                assert!(preceding_labor_required);
            }
            BehindTheCurtain::NothingUnlessWeStepBehind => {
                panic!("Drawing back the curtain and stepping behind must yield Self-Consciousness")
            }
        }
    }

    #[test]
    fn sublate_chain_covers_all_six_shapes_and_all_sixty_paragraphs_in_trace() {
        use dialectic::Sublate;

        let mut trace = PhenomenologicalTrace::new();
        let s1 = ForceConcept::from_unconditioned(make_input());
        let s2: PlayOfForces = s1.sublate(&mut trace);
        let s3: SupersensuousSyllogism = s2.sublate(&mut trace);
        let s4: CalmRealmOfLaws = s3.sublate(&mut trace);
        let s5: InvertedWorld = s4.sublate(&mut trace);
        let s6: Infinity = s5.sublate(&mut trace);
        let outcome: InfinityAndSelfRelation = s6.sublate(&mut trace);

        assert!(outcome.law_of_inversion_grasped);
        assert!(outcome.curtain_drawn_back);

        // Verify the recorded dialectical events cover every single paragraph III.1..=60.
        let mut seen = [false; 61];
        for ev in trace.events_for(BookPart::Ch3ForceAndUnderstanding) {
            for p in ev.citation.para_start..=ev.citation.para_end {
                seen[p as usize] = true;
            }
        }
        assert!(
            (1..=60).all(|p| seen[p]),
            "Every paragraph III.1–60 must appear in the phenomenological trace"
        );
    }
}

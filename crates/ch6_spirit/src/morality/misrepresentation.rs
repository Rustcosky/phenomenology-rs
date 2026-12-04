//! **VI.C.b Misrepresentation / Dissemblance** (*Die Verstellung*, `VI.304–327`,
//! `[M405–M415]`).
//!
//! Hegel's devastating immanent critique exposing the Moral World-View as (in
//! Kant's own phrase) a **"whole nest" of thoughtless contradictions**
//! (`VI.305 [M405]`): a bad-faith shell game (*Verstellung*) in which
//! consciousness fixates upon one moral moment, shifts to its opposite while
//! undermining the first, and then shifts back — unwittingly confessing that it
//! is *not serious about any of it*.
//!
//! Four interconnected cycles of dissemblance collapse the Moral World-View
//! from within:
//!
//! 1. **Action, Nature, and the "Highest Good"** (`VI.306–312`, `[M406–M408]`):
//!    Moral action *already* produces the harmony of duty and nature right now
//!    (including enjoyment/happiness); fleeing from singular deeds to the
//!    universal "highest good" produces the absurd result that *"the purpose of
//!    moral action is, without qualification, that it not take place at all"*
//!    (`VI.310 [M408]`).
//! 2. **Sensuality, Infinite Progress, and Envy** (`VI.313–317`, `[M408–M411]`):
//!    Sensuality cannot be extinguished because it is action's *instrument or
//!    organ*, yet conforming with natural drives would subvert pure duty;
//!    infinite progress is actually *regression* toward the nullification of
//!    morality and illicitly introduces *quantitative degrees* into indivisible
//!    duty; the complaint that the immoral thrive unmasks itself as **envy
//!    masquerading as morality** (`VI.317 [M411]`), contrasted with genuine
//!    comradery (*Freundschaft*).
//! 3. **The Holy Moral Lawgiver Unmasked** (`VI.318–322`, `[M411–M413]`):
//!    Nothing unholy to autonomous self-consciousness can be sanctified by
//!    another being (`VI.319`), and a holy being aloof from struggle with
//!    sensuality lacks the very negative relation declared indispensable to
//!    morality — so the Holy Lawgiver must be abandoned (`VI.321`).
//! 4. **Verbal Collapse, Horror at Hypocrisy, and Retreat into Conscience**
//!    (`VI.323–327`, `[M413–M415]`): No longer even verbally sustainable, the
//!    dualism reveals itself as **hypocrisy** (*Heuchelei*), driving pure moral
//!    consciousness in horror back into itself as **Pure Conscience**
//!    (*reines Gewissen*).

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, DeterminateNegation, Moment, PhenomenologicalTrace,
    SectionCoverage, ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::conscience_forgiveness::ConcreteConscience;
use super::moral_worldview::MoralWorldView;

/// Kant's own phrase turned back upon the Moral World-View (`VI.305 [M405]`).
pub const WHOLE_NEST_OF_CONTRADICTIONS: &str = "a \"whole nest\" of thoughtless contradictions";

/// Hegel's razor-sharp reduction of the Highest Good postulate (`VI.310 [M408]`).
pub const HIGHEST_GOOD_PARADOX_MAXIM: &str =
    "Since moral action is without any qualification morality's purpose, the purpose of moral \
     action is, without qualification, that it not take place at all.";

/// Unmasking of moralistic resentment toward the thriving "immoral" (`VI.317 [M411]`).
pub const ENVY_MASQUERADING_AS_MORALITY: &str = "envy masquerading as morality";

/// One evasive move in the bad-faith shell game of *Verstellung* (`VI.304–305`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DissemblanceShift {
    /// Moment currently fixated upon as essential.
    pub fixated_moment: &'static str,
    /// Counter-moment immediately undermined, then pivoted to in bad faith.
    pub undermined_counter_moment: &'static str,
    /// Contradiction exposed by the shift.
    pub exposed_insincerity: &'static str,
    /// Consciousness is genuinely serious about neither side (`VI.305`).
    pub is_serious_about_either: bool,
}

/// Verdict on attempting moral action inside a realized "Highest Good"
/// (`VI.310 [M407–M408]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HighestGoodActionVerdict {
    /// Because nature already conforms completely to moral law, acting would
    /// *sublate* the harmonious status quo and thereby violate moral law (`VI.310`).
    SuperfluousAndViolatesHarmoniousLaw,
}

/// **First Dissemblance Cycle (`VI.306–312`, `[M406–M408]`)**: Action,
/// external Nature, and the self-annulling **"Highest Good"** (*höchstes Gut*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionAndHighestGoodCritique {
    /// Action directly realizes harmony of inner purpose and actual reality *now*,
    /// complete with enjoyment/happiness (`VI.306–307`).
    pub action_already_realizes_harmony_and_happiness: bool,
    /// Dismissing individual action in favor of an all-encompassing world-aim leads
    /// to *"nothing good will get done"* (`VI.308`).
    pub world_aim_excuses_doing_nothing_good: bool,
    /// Yet pure duty is the sole entire purpose, so any single dutiful act fulfills
    /// the whole purpose (`VI.309`).
    pub single_dutiful_act_fulfills_whole_purpose: bool,
    /// Verdict when testing action inside a realized Highest Good (`VI.310`).
    pub highest_good_verdict: HighestGoodActionVerdict,
    /// Iconic paradox formula (`VI.310`).
    pub paradox_maxim: &'static str,
    /// Utmost secret wish of moralism: that the highest good be a *fait accompli*
    /// making moral action superfluous (`VI.312`).
    pub secretly_wishes_action_superfluous: bool,
    /// Recorded bad-faith shifts of the first cycle (`VI.311`).
    pub shifts: Vec<DissemblanceShift>,
}

impl ActionAndHighestGoodCritique {
    /// Executes the immanent exposure of the first postulate's shell game (`VI.306–312`).
    pub fn expose() -> Self {
        Self {
            action_already_realizes_harmony_and_happiness: true,
            world_aim_excuses_doing_nothing_good: true,
            single_dutiful_act_fulfills_whole_purpose: true,
            highest_good_verdict: Self::test_action_in_highest_good(),
            paradox_maxim: HIGHEST_GOOD_PARADOX_MAXIM,
            secretly_wishes_action_superfluous: true,
            shifts: vec![
                DissemblanceShift {
                    fixated_moment: "Disharmony of morality and nature (harmony only postulated)",
                    undermined_counter_moment: "Actual moral action realizing harmony and pleasure right now",
                    exposed_insincerity: "By acting, consciousness proves it does not take its \
                                          postulated disharmony seriously (VI.306–307).",
                    is_serious_about_either: false,
                },
                DissemblanceShift {
                    fixated_moment: "Universal ultimate aim of the entire world (Highest Good)",
                    undermined_counter_moment: "Merely singular and contingent individual moral deed",
                    exposed_insincerity: "Because what is supposed to be brought about is what is \
                                          best for everyone, nothing good gets done (VI.308).",
                    is_serious_about_either: false,
                },
                DissemblanceShift {
                    fixated_moment: "Nature completely conforming to moral law (Highest Good achieved)",
                    undermined_counter_moment: "Moral action requiring a negative state to sublate",
                    exposed_insincerity: "Achieving the highest good renders moral action \
                                          superfluous and turns action into a violation of law (VI.310–312).",
                    is_serious_about_either: false,
                },
            ],
        }
    }

    /// Tests what happens if moral consciousness tries to act once the Highest Good
    /// is realized (`VI.310 [M407–M408]`).
    pub const fn test_action_in_highest_good() -> HighestGoodActionVerdict {
        HighestGoodActionVerdict::SuperfluousAndViolatesHarmoniousLaw
    }
}

/// Refutation of the Kantian notion of **"moral progress"** (*unendlicher
/// Progreß*, `VI.315 [M410]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralProgressRefutation {
    /// Proposed quantitative degree or step of "progress" rejected by Hegel.
    pub rejected_quantitative_step: u8,
    /// Approaching the nullification of morality and moral awareness is *regression*,
    /// not progress (`VI.315`).
    pub is_actually_regression_toward_nullity: bool,
    /// Morality admits no quantitative variation (*Größenunterschied*): there is only
    /// one virtuousness, one pure duty, one morality (`VI.315`).
    pub quantitative_degrees_inapplicable_to_duty: bool,
    /// Validates only a *midway state of suspended completion* — i.e., amorality (`VI.315–316`).
    pub reduces_to_midway_state_of_amorality: bool,
}

/// True ground of wishing others good fortune contrasted against moralistic
/// resentment (`VI.317 [M411]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroundOfWishingFortune {
    /// Resentment demanding others be denied happiness under the arbitrary label
    /// `"immoral"` — *"envy masquerading as morality"* (`VI.317`).
    EnvyMasqueradingAsMorality,
    /// Authentic **comradery / friendship** (*Freundschaft*), freely granting and
    /// wishing good fortune to others and ourselves (`VI.317`).
    ComraderyAndFriendship,
}

/// Immanent critique of the famous complaint that *"the moral person fares poorly
/// while the immoral person thrives"* (`VI.316–317 [M410–M411]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvyDiagnosis {
    /// Incomplete morality is itself non-morality, making the epithet `"immoral"`
    /// arbitrary (`VI.317`).
    pub calling_others_immoral_is_arbitrary: bool,
    /// Longing for happiness as gratuitous grace exposes concern for happiness
    /// *for its own sake*, apart from morality (`VI.316`).
    pub real_concern_is_happiness_apart_from_morality: bool,
    /// Exposed motive behind moralistic resentment (`VI.317`).
    pub exposed_motive: GroundOfWishingFortune,
    /// Exact Fuss & Dobbins phrase (`VI.317`).
    pub exposed_label: &'static str,
    /// Authentic human ground for wishing others good fortune (`VI.317`).
    pub authentic_ground: GroundOfWishingFortune,
}

/// **Second Dissemblance Cycle (`VI.313–317`, `[M408–M411]`)**: Sensuality as
/// action's organ, infinite progress exposed as regression, midway amorality,
/// and **envy masquerading as morality**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensualityProgressAndEnvyCritique {
    /// Sensuality is actually the *instrument or organ* (*Werkzeug oder Organ*)
    /// through which self-consciousness actualizes duty (`VI.313`).
    pub sensuality_is_organ_of_actualization: bool,
    /// Because drives have natural determinacy, conforming with them would make
    /// *morality conform to drives* (`VI.313`).
    pub drives_have_independent_natural_determinacy: bool,
    /// Consummation abolishes moral struggle, proving moralism is not serious about
    /// attaining perfection (`VI.314`).
    pub consummation_eliminates_moral_struggle: bool,
    /// Double refutation of infinite moral progress (`VI.315`).
    pub progress_refutation: MoralProgressRefutation,
    /// Unmasking of moralistic complaint as envy (`VI.316–317`).
    pub envy_diagnosis: EnvyDiagnosis,
}

impl SensualityProgressAndEnvyCritique {
    /// Executes the immanent exposure of the second postulate (`VI.313–317`).
    pub const fn expose() -> Self {
        Self {
            sensuality_is_organ_of_actualization: true,
            drives_have_independent_natural_determinacy: true,
            consummation_eliminates_moral_struggle: true,
            progress_refutation: Self::evaluate_moral_progress(1),
            envy_diagnosis: Self::evaluate_complaint_that_immoral_thrives(),
        }
    }

    /// Tests any purported quantitative step of *"moral progress"* (`VI.315 [M410]`):
    /// always refuted both as *regression toward nullity* and as an illicit
    /// quantification of indivisible pure duty.
    pub const fn evaluate_moral_progress(proposed_degree_step: u8) -> MoralProgressRefutation {
        MoralProgressRefutation {
            rejected_quantitative_step: proposed_degree_step,
            is_actually_regression_toward_nullity: true,
            quantitative_degrees_inapplicable_to_duty: true,
            reduces_to_midway_state_of_amorality: true,
        }
    }

    /// Evaluates the moralistic complaint that the virtuous suffer while the wicked
    /// prosper (`VI.316–317 [M410–M411]`).
    pub const fn evaluate_complaint_that_immoral_thrives() -> EnvyDiagnosis {
        EnvyDiagnosis {
            calling_others_immoral_is_arbitrary: true,
            real_concern_is_happiness_apart_from_morality: true,
            exposed_motive: GroundOfWishingFortune::EnvyMasqueradingAsMorality,
            exposed_label: ENVY_MASQUERADING_AS_MORALITY,
            authentic_ground: GroundOfWishingFortune::ComraderyAndFriendship,
        }
    }
}

/// Verdict when auditing the **Holy Moral Lawgiver** by the Moral World-View's
/// own concept of morality (`VI.320–321 [M412–M413]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HolyBeingMoralityVerdict {
    /// Detached from nature and sensuality, the Holy Being has *no struggle*, which
    /// utterly vitiates the concept of morality — this being must be abandoned (`VI.321`).
    VitiatedAndLacksMorality,
    /// Positively tied to sensuality and nature — the very condition moral awareness
    /// just condemned as imperfect and immoral (`VI.321`).
    ImperfectAndImmoral,
}

/// **Third Dissemblance Cycle (`VI.318–322`, `[M411–M413]`)**: Unmasking the
/// **Holy Moral Lawgiver** via autonomy and the necessity of moral struggle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolyLawgiverCritique {
    /// Moral self-consciousness acknowledges as sacred *only* what is sacred to it
    /// in and through itself (`VI.319`).
    pub external_sanctification_impossible: bool,
    /// Audit verdict on a holy being aloof from struggle with sensuality (`VI.321`).
    pub holy_being_verdict: HolyBeingMoralityVerdict,
    /// Shuffling conflicting moral *"also's"* (*Auch*) without conceptual integration
    /// forces abandonment of the Holy Being and Moral World-View (`VI.322`).
    pub conflicting_moral_alsos_abandoned: bool,
}

impl HolyLawgiverCritique {
    /// Executes the immanent exposure of the third postulate (`VI.318–322`).
    pub const fn expose() -> Self {
        Self {
            external_sanctification_impossible: !Self::can_external_holy_being_sanctify(false),
            holy_being_verdict: Self::audit_holy_being_morality(false),
            conflicting_moral_alsos_abandoned: true,
        }
    }

    /// Autonomy principle (`VI.319 [M412]`): *"What isn't sacred to it isn't
    /// inherently sacred. And what isn't sacred can't be made sacred by some holy
    /// being."*
    pub const fn can_external_holy_being_sanctify(already_sacred_to_moral_self: bool) -> bool {
        already_sacred_to_moral_self
    }

    /// Tests whether a being exhibits morality under the Moral World-View's own
    /// criterion (`VI.321 [M412–M413]`): without struggle against sensuality,
    /// pure morality is utterly vitiated; with positive ties to sensuality, it is
    /// already condemned as imperfect/immoral!
    pub const fn audit_holy_being_morality(
        has_positive_relation_to_sensuality: bool,
    ) -> HolyBeingMoralityVerdict {
        if has_positive_relation_to_sensuality {
            HolyBeingMoralityVerdict::ImperfectAndImmoral
        } else {
            HolyBeingMoralityVerdict::VitiatedAndLacksMorality
        }
    }
}

/// Structural collapse of *Verstellung* (`VI.323–327 [M413–M415]`): concrete
/// duties proliferate like Perception's thing of many properties, the dualistic
/// distinction becomes verbally unsustainable, and consciousness flees **hypocrisy**
/// in horror into **Pure Conscience**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DissemblanceCollapse {
    /// Each concrete moral situation is a cluster of many moral interconnections —
    /// analogous to Perception's *thing of many properties* (`VI.323`).
    pub concrete_case_mirrors_perceptual_thing_of_many_properties: bool,
    /// One and the same actual reality is declared both null and genuinely real,
    /// while pure duty is declared both absolute essence and mind-only nothing (`VI.324–325`).
    pub distinction_no_longer_verbally_sustainable: bool,
    /// Persisting in this separation is recognized as **hypocrisy** (*Heuchelei*, `VI.326`).
    pub separation_recognized_as_hypocrisy: bool,
    /// Pure moral self-consciousness flees in horror back into itself as **Pure
    /// Conscience** (*reines Gewissen*, `VI.326`).
    pub flees_in_horror_to_pure_conscience: bool,
    /// Incisive warning (`VI.327`): if reversion into self remains a mere act/pose,
    /// its very disdain for dissembling becomes the prime manifestation of hypocrisy.
    pub disdain_risks_becoming_prime_hypocrisy: bool,
}

impl DissemblanceCollapse {
    /// Captures the collapse of *Verstellung* into Conscience (`VI.323–327`).
    pub const fn culminate() -> Self {
        Self {
            concrete_case_mirrors_perceptual_thing_of_many_properties: true,
            distinction_no_longer_verbally_sustainable: true,
            separation_recognized_as_hypocrisy: true,
            flees_in_horror_to_pure_conscience: true,
            disdain_risks_becoming_prime_hypocrisy: true,
        }
    }
}

/// Explicit certainty claimed by dissembling moral consciousness (`VI.304–305`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DissemblanceCertainty {
    /// Claims to preserve pure morality by shifting between moments whenever a
    /// contradiction looms (`VI.305`).
    pub preserves_morality_via_postulate_shifts: bool,
    /// Simultaneously engenders its moral object and casts it outside itself into
    /// a beyond (`VI.304`).
    pub engenders_and_externalizes_moral_object: bool,
}

/// Immanent contradiction of **VI.C.b Misrepresentation**: the **"whole nest" of
/// thoughtless contradictions** (`VI.305, 325–326`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WholeNestOfContradictions {
    /// Kant's phrase applied to the Moral World-View (`VI.305`).
    pub epithet: &'static str,
    /// Consciousness is not serious about any of its postulated moments (`VI.305, 325`).
    pub not_serious_about_any_moment: bool,
    /// Highest Good abolishes action; infinite progress is regression; Holy Lawgiver
    /// lacks morality (`VI.310, 315, 321`).
    pub all_three_postulates_self_destruct: bool,
    /// Verbal collapse exposes the entire posture as hypocrisy (`VI.325–326`).
    pub exposed_as_hypocrisy: bool,
}

impl fmt::Display for WholeNestOfContradictions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Misrepresentation / Verstellung (VI.304–327 [M405–M415]): {} — not serious about \
             action, infinite progress, or the Holy Lawgiver; collapses verbally into hypocrisy \
             and drives Spirit into Pure Conscience.",
            self.epithet
        )
    }
}

/// **VI.C.b Misrepresentation / Dissemblance** (*Die Verstellung*, `VI.304–327`,
/// `[M405–M415]`): immanent self-destruction of the Moral World-View's three
/// postulates and withdrawal into **Conscience**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralDissemblance {
    /// Preserved Moral World-View (`VI.273–303`).
    pub moral_worldview: Moment<MoralWorldView>,
    /// First dissemblance cycle: Action, Nature, and Highest Good (`VI.306–312`).
    pub first_cycle: ActionAndHighestGoodCritique,
    /// Second dissemblance cycle: Sensuality, Infinite Progress, and Envy (`VI.313–317`).
    pub second_cycle: SensualityProgressAndEnvyCritique,
    /// Third dissemblance cycle: The Holy Moral Lawgiver unmasked (`VI.318–322`).
    pub third_cycle: HolyLawgiverCritique,
    /// Verbal collapse, horror at hypocrisy, and flight into Conscience (`VI.323–327`).
    pub collapse: DissemblanceCollapse,
    /// Explicit certainty claimed before collapse.
    certainty: DissemblanceCertainty,
}

impl MoralDissemblance {
    /// Unmasks [`MoralWorldView`] by move, assembling all three dissemblance cycles
    /// and their verbal collapse (`VI.304–327`).
    pub fn unmask_worldview(worldview: MoralWorldView) -> Self {
        Self {
            moral_worldview: Moment::preserve("MoralWorldView", worldview),
            first_cycle: ActionAndHighestGoodCritique::expose(),
            second_cycle: SensualityProgressAndEnvyCritique::expose(),
            third_cycle: HolyLawgiverCritique::expose(),
            collapse: DissemblanceCollapse::culminate(),
            certainty: DissemblanceCertainty {
                preserves_morality_via_postulate_shifts: true,
                engenders_and_externalizes_moral_object: true,
            },
        }
    }
}

impl DeterminateNegation for MoralDissemblance {
    type Negated = ConcreteConscience;

    fn determinate_negate(self) -> Self::Negated {
        ConcreteConscience::awaken_from_dissemblance(self)
    }
}

impl Sublate<ConcreteConscience> for MoralDissemblance {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> ConcreteConscience {
        self.experience(trace)
    }
}

impl ShapeOfConsciousness for MoralDissemblance {
    const NAME: &'static str = "VI.C.b Misrepresentation / Dissemblance (Die Verstellung)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 304, 327, 405, 415);

    type Certainty = DissemblanceCertainty;
    type Truth = DissemblanceCollapse;
    type Contradiction = WholeNestOfContradictions;
    type Next = ConcreteConscience;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let all_collapsed = self.first_cycle.secretly_wishes_action_superfluous
            && self.second_cycle.progress_refutation.is_actually_regression_toward_nullity
            && self.third_cycle.conflicting_moral_alsos_abandoned
            && self.collapse.distinction_no_longer_verbally_sustainable;

        if all_collapsed {
            Comparison::Contradiction(WholeNestOfContradictions {
                epithet: WHOLE_NEST_OF_CONTRADICTIONS,
                not_serious_about_any_moment: true,
                all_three_postulates_self_destruct: true,
                exposed_as_hypocrisy: self.collapse.separation_recognized_as_hypocrisy,
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 304, 312, 405, 408),
            TransitionKind::Critique,
            "VI.C.b First Dissemblance: Action and the Highest Good",
            "Moral harmony with nature is only postulated in a beyond; individual deeds pale \
             beside the universal Highest Good.",
            "Action realizes harmony and pleasure right now; conversely, a realized Highest Good \
             makes moral action superfluous and turns action into a violation of moral law.",
            "Moralism exposed as not serious about moral action, secretly wishing the Highest \
             Good were already a fait accompli.",
        );

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 313, 317, 408, 411),
            TransitionKind::Inversion,
            "VI.C.b Second Dissemblance: Sensuality, Infinite Progress, and Envy",
            "Sensuality must be overcome via infinite moral progress, while the virtuous unjustly \
             suffer as the immoral prosper.",
            "Sensuality is the organ of action; approaching perfection is regression toward \
             morality's nullification and misapplies quantity to indivisible duty; resenting \
             others' fortune is envy masquerading as morality.",
            "Moralism exposed as caring for gratuitous happiness apart from morality; true ground \
             of wishing fortune is comradery (Freundschaft).",
        );

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 318, 322, 411, 413),
            TransitionKind::Critique,
            "VI.C.b Third Dissemblance: Unmasking the Holy Moral Lawgiver",
            "A Holy Moral Lawgiver beyond actuality sanctifies specific duties and embodies \
             pure, complete morality.",
            "Nothing unsacred to autonomous consciousness can be sanctified by another; and a \
             holy being free of struggle with sensuality utterly vitiates the concept of morality.",
            "The Holy Moral Lawgiver is abandoned together with the shuffling of conflicting \
             moral 'also's'.",
        );

        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => String::from("Unexpected correspondence"),
        };

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 323, 327, 413, 415),
            TransitionKind::Sublation,
            Self::NAME,
            "Pure duty and actual reality are held apart across shifting postulates.",
            contradiction,
            "Fleeing hypocrisy in horror, Spirit withdraws from the dualistic Moral World-View \
             into immediate inward self-certainty: VI.C.c Pure Conscience (Das Gewissen).",
        );

        self.determinate_negate()
    }
}

/// Returns exact contiguous [`SectionCoverage`] entries for `VI.304–327`
/// (`[M405–M415]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.C.b The Whole Nest of Thoughtless Contradictions (Verstellung)",
            rust_module: "morality::misrepresentation",
            citation: Citation::new(BookPart::Ch6Spirit, 304, 305, 405, 406),
            core_concepts: &[
                "Misrepresentation / Dissemblance (Die Verstellung)",
                "Whole Nest of Thoughtless Contradictions",
                "Bad-Faith Shifting Between Moments",
                "Lack of Seriousness",
            ],
        },
        SectionCoverage {
            heading: "VI.C.b First Dissemblance: Action, Nature, and the Paradox of the Highest Good",
            rust_module: "morality::misrepresentation",
            citation: Citation::new(BookPart::Ch6Spirit, 306, 312, 406, 408),
            core_concepts: &[
                "Action Realizes Harmony and Pleasure Now",
                "World-Aim vs. Singular Deed",
                "Highest Good Abolishes Moral Action",
                "Purpose of Action That Action Not Take Place",
            ],
        },
        SectionCoverage {
            heading: "VI.C.b Second Dissemblance: Sensuality, Infinite Progress as Regression & Envy",
            rust_module: "morality::misrepresentation",
            citation: Citation::new(BookPart::Ch6Spirit, 313, 317, 408, 411),
            core_concepts: &[
                "Sensuality as Organ of Actualization",
                "Infinite Progress Exposed as Regression",
                "No Quantitative Distinctions in Pure Duty",
                "Midway State of Amorality",
                "Envy Masquerading as Morality vs. Comradery (Freundschaft)",
            ],
        },
        SectionCoverage {
            heading: "VI.C.b Third Dissemblance: Unmasking the Holy Moral Lawgiver",
            rust_module: "morality::misrepresentation",
            citation: Citation::new(BookPart::Ch6Spirit, 318, 322, 411, 413),
            core_concepts: &[
                "Autonomy Refutes External Sanctification",
                "Holy Being Lacks Struggle with Sensuality",
                "Abandonment of Purely Moral Beyond",
                "Shuffling Conflicting Moral 'Also's'",
            ],
        },
        SectionCoverage {
            heading: "VI.C.b Verbal Collapse, Horror at Hypocrisy & Retreat into Pure Conscience",
            rust_module: "morality::misrepresentation",
            citation: Citation::new(BookPart::Ch6Spirit, 323, 327, 413, 415),
            core_concepts: &[
                "Cluster of Duties Like Thing of Many Properties",
                "Verbal Collapse of Moral Dualism",
                "Horror at Hypocrisy (Heuchelei)",
                "Retreat into Pure Conscience (Reines Gewissen)",
            ],
        },
    ]
}

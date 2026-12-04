//! # The Immanent Criterion & Pure Looking On (`In.15–22`, `[M64–M66]`)
//!
//! Having established the necessity and goal of the path of despair, Hegel
//! turns in `In.15` (`[M64]`) to the **method of execution** (*Methode der
//! Ausführung*). An immediate methodological perplexity arises: examining
//! appearing knowledge seems to require presupposing a **criterion / standard**
//! (*Maßstab*) accepted as inherently true (*an sich*). Yet because Science is
//! only making its first appearance, neither Science nor anything else has been
//! justified as inherently true (`In.15`). Importing a criterion from *our*
//! side fails immediately: its supposed *in-itself* would merely be what it is
//! *for us* (*für uns*), which the examined knowing has no obligation to
//! recognize (`In.17`, `[M65]`).
//!
//! Hegel dissolves this perplexity by uncovering the internal bipolar structure
//! of consciousness itself (`In.16, 18–20`, `[M64–M66]`):
//!
//! 1. **Knowing (*Wissen*) and Truth (*Wahrheit*) fall inside consciousness**
//!    (`In.16, 18`): consciousness simultaneously distinguishes something from
//!    itself and relates itself to it. Its being-for-consciousness
//!    ([`FuerAnderes`]) is *knowing*; its being posited outside that relation
//!    as *in itself* ([`AnSich`]) is *truth*. Thus consciousness provides its
//!    own criterion from within and compares *itself with itself*.
//! 2. **Symmetry of Concept (*Begriff*) and Object (*Gegenstand*)** (`In.19`,
//!    `[M65]`): whether we call knowing *Concept* and truth *Object* (testing
//!    Concept against Object), or call the object's in-itself *Concept* and the
//!    object-for-another *Object* (testing Object against Concept), **both come
//!    to the exact same thing**.
//! 3. **Pure Looking On (*reines Zusehen*)** (`In.20`, `[M65–M66]`): because
//!    consciousness is simultaneously conscious of the object (truth) and of
//!    its own knowing, consciousness *itself* performs the comparison; we add
//!    nothing and simply watch from the sidelines.
//! 4. **Refutation of the "Get Behind the Object" Objection & Self-Testing of
//!    the Criterion** (`In.21–22`, `[M66]`): consciousness does not need to
//!    "get behind" the object because the split between *in-itself* and
//!    *for-consciousness* is already present in knowing an object at all. When
//!    knowing fails to match the object and alters, **the object itself alters
//!    right along with it** — exposing the prior *in-itself* as merely
//!    *in-itself for consciousness*, and thereby testing and transforming the
//!    **criterion itself** (*Prüfung des Maßstabs*).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerAnderes, Moment, PhenomenologicalTrace,
    PrefaceResult, ShapeOfConsciousness, TransitionKind,
};

use crate::epistemology_critique::EpistemologicalPresupposition;
use crate::experience_reversal::DialecticalExperience;
use crate::path_of_despair::SpecificNullity;

/// Citation for the perplexity of the criterion, knowing/truth, symmetry, and pure looking on (`In.15–20`, `[M64–M66]`).
pub const CITATION_IMMANENT_CRITERION: Citation =
    Citation::new(BookPart::Introduction, 15, 20, 64, 66);

/// Citation for the "get behind the object" objection, double alteration, and testing the criterion (`In.21–22`, `[M66]`).
pub const CITATION_DOUBLE_ALTERATION: Citation =
    Citation::new(BookPart::Introduction, 21, 22, 66, 66);

/// Failure resulting when an investigator attempts to test a mode of knowing
/// against an externally imported standard (`In.15, 17`, `[M64–M65]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalStandardFailure {
    /// What we asserted as the standard's *in-itself* is merely *for us* (*für uns*).
    pub asserted_standard_is_merely_for_us: bool,
    /// The examined consciousness has no obligation to recognize an external criterion.
    pub examined_knowing_must_recognize: bool,
    pub diagnosis: &'static str,
}

/// Attempts to evaluate `knowing` using an external criterion supplied by the
/// observer (`In.15, 17`, `[M64–M65]`) — proves why external testing collapses.
pub fn apply_external_criterion<K, S>(
    _knowing: &K,
    _external_standard: &FuerAnderes<S>,
) -> ExternalStandardFailure {
    ExternalStandardFailure {
        asserted_standard_is_merely_for_us: true,
        examined_knowing_must_recognize: false,
        diagnosis: "Whatever we assert as essence is merely what it is for us; the examined knowing need not recognize an external criterion (In.17 [M65])",
    }
}

/// The two equivalent terminological framings of the immanent comparison
/// within consciousness (`In.19`, `[M65]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CriterionFraming {
    /// Knowing = **Concept** (*Begriff*), Essence/Truth = **Object** (*Gegenstand*):
    /// test whether Concept accords with Object.
    ConceptAgainstObject,
    /// Essence/*in-itself* = **Concept** (*Begriff*), Object-for-another = **Object** (*Gegenstand*):
    /// test whether Object accords with Concept.
    ObjectAgainstConcept,
}

/// Mismatch detected internally by consciousness when comparing its Knowing
/// against its Truth (`In.18–22`, `[M65–M66]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmanentDiscrepancy {
    pub framing: CriterionFraming,
    pub knowing_summary: String,
    pub truth_criterion_summary: String,
}

impl fmt::Display for ImmanentDiscrepancy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Immanent discrepancy ({:?}): knowing '{}' does not accord with truth-criterion '{}'",
            self.framing, self.knowing_summary, self.truth_criterion_summary
        )
    }
}

/// The internal bipolar structure of any consciousness (`In.16, 18–22`, `[M64–M66]`):
/// both **Knowing** (*Wissen*, being-for-consciousness) and **Truth** (*Wahrheit*,
/// being-in-itself posited outside the relation) fall *within* the very same
/// consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsciousnessStructure<K, T> {
    /// **Knowing** (*Wissen*): the being the object has *for* consciousness (`In.16`).
    pub knowing: FuerAnderes<K>,
    /// **Truth / Criterion** (*Wahrheit / Maßstab*): what consciousness posits as
    /// existing *in itself* (*an sich*) outside the relation (`In.16, 18`).
    pub truth_in_itself: AnSich<T>,
}

/// Result of the **double alteration** (`In.22`, `[M66]`): when knowing fails
/// its test and changes, the object and the **criterion itself** transform
/// right along with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoubleAlterationOutcome<K, T> {
    /// The former *in-itself* is preserved as having been *in-itself only for consciousness*.
    pub former_in_itself_as_for_consciousness: Moment<T>,
    /// The updated consciousness with both modified knowing and modified object/criterion.
    pub altered_consciousness: ConsciousnessStructure<K, T>,
    /// Proves `In.22`: this examination tests not only knowing, but the **criterion itself**.
    pub criterion_itself_tested_and_changed: bool,
}

impl<K, T> ConsciousnessStructure<K, T> {
    /// Constructs a consciousness containing both its knowing (*für es*) and
    /// its posited truth-criterion (*an sich*).
    pub const fn new(knowing: K, truth_in_itself: T) -> Self {
        Self {
            knowing: FuerAnderes::new(knowing),
            truth_in_itself: AnSich::new(truth_in_itself),
        }
    }

    /// Refutes the `In.21` objection ("cannot get behind the object"):
    /// simply in knowing of an object *at all*, the differentiation between
    /// being-in-itself and being-for-consciousness is already present inside
    /// consciousness (`In.22`, `[M66]`).
    pub const fn differentiation_already_in_hand(&self) -> bool {
        true
    }

    /// Compares consciousness with itself under either of the two symmetric
    /// framings in `In.19` (`[M65]`). Both evaluate the *exact same* internal
    /// relation between `knowing` and `truth_in_itself`.
    pub fn compare_self(
        &self,
        framing: CriterionFraming,
        corresponds: impl Fn(&K, &T) -> bool,
    ) -> Comparison<ImmanentDiscrepancy>
    where
        K: fmt::Display,
        T: fmt::Display,
    {
        let matches = match framing {
            CriterionFraming::ConceptAgainstObject => {
                corresponds(self.knowing.mediated(), self.truth_in_itself.implicit())
            }
            CriterionFraming::ObjectAgainstConcept => {
                corresponds(self.knowing.mediated(), self.truth_in_itself.implicit())
            }
        };
        if matches {
            Comparison::Corresponds
        } else {
            Comparison::Contradiction(ImmanentDiscrepancy {
                framing,
                knowing_summary: self.knowing.mediated().to_string(),
                truth_criterion_summary: self.truth_in_itself.implicit().to_string(),
            })
        }
    }

    /// Enacts the **double alteration** of `In.22` (`[M66]`):
    /// consumes the superseded consciousness by move; as knowing alters to fit
    /// the object, the **object itself alters** right along with the knowing,
    /// exposing the former *in-itself* as merely *in-itself for consciousness*
    /// and transforming the **criterion itself** (*Prüfung des Maßstabs*).
    pub fn alter_knowing_and_object(
        self,
        modify_knowing: impl FnOnce(K) -> K,
        resulting_object: impl FnOnce(&K, &T) -> T,
    ) -> DoubleAlterationOutcome<K, T> {
        let old_knowing = self.knowing.into_inner();
        let old_truth = self.truth_in_itself.into_inner();
        let new_knowing = modify_knowing(old_knowing);
        let new_truth = resulting_object(&new_knowing, &old_truth);

        DoubleAlterationOutcome {
            former_in_itself_as_for_consciousness: Moment::preserve(
                "FormerInItselfExposedAsForConsciousness",
                old_truth,
            ),
            altered_consciousness: ConsciousnessStructure::new(new_knowing, new_truth),
            criterion_itself_tested_and_changed: true,
        }
    }
}

/// Report witnessed through **Pure Looking On** (*reines Zusehen*, `In.20`, `[M65–M66]`):
/// we import no standards and perform no external test; we merely watch
/// consciousness examine itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureObservationReport {
    pub imported_external_criteria: bool,
    pub consciousness_performed_own_comparison: bool,
    pub result: Comparison<ImmanentDiscrepancy>,
}

/// **Pure Looking On** (*reines Zusehen*, `In.20`, `[M65–M66]`):
/// a zero-sized phenomenological witness that adds no external notions and
/// takes `&ConsciousnessStructure` purely by shared reference while
/// consciousness tests itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PureLookingOn;

impl PureLookingOn {
    /// Watches from the sidelines as consciousness compares its own knowing
    /// against its own posited truth (`In.20`).
    pub fn observe<K: fmt::Display, T: fmt::Display>(
        consciousness: &ConsciousnessStructure<K, T>,
        corresponds: impl Fn(&K, &T) -> bool,
    ) -> PureObservationReport {
        let result = consciousness.compare_self(CriterionFraming::ConceptAgainstObject, corresponds);
        PureObservationReport {
            imported_external_criteria: false,
            consciousness_performed_own_comparison: true,
            result,
        }
    }
}

/// The initial methodological perplexity of `In.15, 17, 21`: assuming an
/// external criterion is needed and worrying consciousness cannot "get behind"
/// its object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodologicalPerplexityCertainty {
    pub assumes_external_criterion_required: bool,
    pub fears_cannot_get_behind_object: bool,
    pub assumes_object_remains_fixed_when_knowing_changes: bool,
}

/// Contradiction dissolving [`CriterionPerplexity`] (`In.15–22`, `[M64–M66]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CriterionContradiction {
    /// External standards lack authority (*merely for us*), yet are wholly
    /// superfluous because consciousness contains both Knowing and Truth within
    /// itself and alters both knowing and object together (`In.17–22`).
    ExternalStandardUnwarrantedAndSuperfluous,
}

impl fmt::Display for CriterionContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExternalStandardUnwarrantedAndSuperfluous => write!(
                f,
                "An external standard is merely for us and unrecognized, yet superfluous: consciousness contains both Knowing and Truth within itself, examines itself under pure looking on, and transforms both object and criterion when knowing fails (In.15-22 [M64-M66])"
            ),
        }
    }
}

/// The methodological turning point (`In.15–22`, `[M64–M66]`): resolving the
/// perplexity of the **Criterion** (*Maßstab*) into immanent self-examination
/// and the double alteration of knowing, object, and standard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriterionPerplexity {
    preface: Moment<PrefaceResult>,
    dissolved_barrier: Moment<EpistemologicalPresupposition>,
    soul_inherent_nature: AnSich<&'static str>,
    determinate_negation: Moment<SpecificNullity>,
    certainty: MethodologicalPerplexityCertainty,
}

impl CriterionPerplexity {
    /// Enters the inquiry into the method of execution after establishing
    /// determinate negation.
    pub fn new(
        preface: Moment<PrefaceResult>,
        dissolved_barrier: Moment<EpistemologicalPresupposition>,
        soul_inherent_nature: AnSich<&'static str>,
        determinate_negation: Moment<SpecificNullity>,
    ) -> Self {
        Self {
            preface,
            dissolved_barrier,
            soul_inherent_nature,
            determinate_negation,
            certainty: MethodologicalPerplexityCertainty {
                assumes_external_criterion_required: true,
                fears_cannot_get_behind_object: true,
                assumes_object_remains_fixed_when_knowing_changes: true,
            },
        }
    }
}

impl ShapeOfConsciousness for CriterionPerplexity {
    const NAME: &'static str = "Perplexity of the Criterion (Maßstab) and Its Immanent Resolution";
    const CITATION: Citation = Citation::new(BookPart::Introduction, 15, 22, 64, 66);

    type Certainty = MethodologicalPerplexityCertainty;
    type Truth = DoubleAlterationOutcome<String, String>;
    type Contradiction = CriterionContradiction;
    type Next = DialecticalExperience;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.certainty.assumes_external_criterion_required
            || self.certainty.fears_cannot_get_behind_object
            || self.certainty.assumes_object_remains_fixed_when_knowing_changes
        {
            Comparison::Contradiction(
                CriterionContradiction::ExternalStandardUnwarrantedAndSuperfluous,
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // 1. Show failure of external criterion (In.15, 17).
        let ext_standard = FuerAnderes::new("presupposed scientific criterion");
        let ext_failure = apply_external_criterion(&"appearing knowing", &ext_standard);
        debug_assert!(!ext_failure.examined_knowing_must_recognize);

        // 2. Construct bipolar consciousness and demonstrate Concept/Object symmetry + Pure Looking On (In.16, 18-20).
        let consciousness = ConsciousnessStructure::new(
            "immediate knowing of object".to_string(),
            "supposed fixed object in itself".to_string(),
        );
        let cmp_a = consciousness.compare_self(CriterionFraming::ConceptAgainstObject, |k, t| k == t);
        let cmp_b = consciousness.compare_self(CriterionFraming::ObjectAgainstConcept, |k, t| k == t);
        debug_assert!(matches!(cmp_a, Comparison::Contradiction(_)));
        debug_assert!(matches!(cmp_b, Comparison::Contradiction(_)));

        let observation = PureLookingOn::observe(&consciousness, |k, t| k == t);
        debug_assert!(!observation.imported_external_criteria);
        debug_assert!(observation.consciousness_performed_own_comparison);

        trace.record(
            CITATION_IMMANENT_CRITERION,
            TransitionKind::Sublation,
            "Immanent Criterion (Maßstab) and Pure Looking On (reines Zusehen)",
            "Investigating appearing knowledge seems impossible without presupposing an external criterion accepted as inherently true",
            "An external standard would be merely for us and lack authority; yet consciousness already contains both Knowing (für es) and Truth (an sich) within itself, making Concept-vs-Object and Object-vs-Concept identical",
            "Consciousness supplies its own criterion and examines itself; we import nothing and merely watch from the sidelines (reines Zusehen)",
        );

        // 3. Refute the "get behind the object" objection & execute double alteration (In.21-22).
        debug_assert!(consciousness.differentiation_already_in_hand());
        let double_alteration = consciousness.alter_knowing_and_object(
            |_old_k| "revised knowing recognizing prior in-itself as merely for-consciousness".to_string(),
            |_new_k, _old_t| "new object/criterion arising from the altered knowing".to_string(),
        );
        debug_assert!(double_alteration.criterion_itself_tested_and_changed);

        trace.record(
            CITATION_DOUBLE_ALTERATION,
            TransitionKind::Sublation,
            "Double Alteration of Knowing, Object, and Criterion (In.21-22)",
            "It seems consciousness cannot get behind the object, or that when mismatch occurs only knowing alters while the object stays fixed",
            "The distinction of an-sich and für-es is already present in knowing any object; when knowing changes, the object belonging to it changes too, revealing the old in-itself was only in-itself for consciousness",
            "The examination tests not merely knowing, but the test's own criterion (Prüfung des Maßstabs), preparing the concept of dialectical Experience",
        );

        DialecticalExperience::new(
            self.preface,
            self.dissolved_barrier,
            self.soul_inherent_nature,
            self.determinate_negation,
            Moment::preserve("DoubleAlterationOfCriterion", double_alteration),
        )
    }
}

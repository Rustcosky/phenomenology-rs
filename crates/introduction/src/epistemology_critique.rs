//! # Critique of Cognition as Instrument or Medium (`In.1–5`, `[M58–M60]`)
//!
//! Hegel opens the *Introduction* by dismantling the "natural supposition"
//! (*natürliche Vorstellung*) of modern epistemology (Locke, Kant, Reinhold):
//! the belief that before actually knowing what in truth is (*das Absolute*),
//! philosophy must first examine the intellect (*das Erkennen*) as either:
//!
//! 1. an active **Instrument** (*Werkzeug*) with which to get hold of absolute
//!    truth (`In.1–2`, `[M58–M59]`), or
//! 2. a passive **Medium** (*Medium*) through which the light of truth reaches
//!    us (`In.1–2`, `[M58–M59]`).
//!
//! Both representations defeat their own purpose: subtracting the instrument's
//! distortion merely returns us to the ungrasped starting point; treating the
//! instrument as a bird-catching **lime twig** (*Leimrute*) makes cognition a
//! laughable artifice (*List*) unless the Absolute is already by our side
//! (*an und für sich schon bei uns*); and subtracting the medium's **law of
//! refraction** (*Gesetz seiner Strahlenbrechung*) destroys the refracted ray
//! of knowledge itself, leaving only a sheer direction — a **blank spot**
//! (*leerer Ort*).
//!
//! Consequently, Hegel turns critical skepticism against itself ("mistrust this
//! mistrust", `In.3`, `[M59]`): presupposing a barrier that separates the
//! intellect from the Absolute while still trusting that intellect to be true
//! exposes **fear of error** (*Furcht zu irren*) as **fear of the truth**
//! (*Furcht vor der Wahrheit*). Only the Absolute is true, and the truth alone
//! is absolute (`In.4`, `[M59–M60]`); hiding behind familiar-sounding cant
//! (*absolute*, *cognition*, *objective*, *subjective*) merely avoids providing
//! their Concept (`In.5`, `[M60]`).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, FuerAnderes, Moment,
    PhenomenologicalTrace, PrefaceResult, ShapeOfConsciousness, TransitionKind,
};

use crate::appearing_science::IncipientScience;

/// Citation for the critique of instrument/medium and subtraction remedies (`In.1–2`, `[M58–M59]`).
pub const CITATION_INSTRUMENT_MEDIUM: Citation =
    Citation::new(BookPart::Introduction, 1, 2, 58, 59);

/// Citation for fear of error as fear of truth, absolute truth, and cant (`In.3–5`, `[M59–M60]`).
pub const CITATION_FEAR_OF_TRUTH: Citation = Citation::new(BookPart::Introduction, 3, 5, 59, 60);

/// "What absolutely is" (*das Absolute*), initially posited by representational
/// epistemology as standing on one side of a barrier (`In.1–3`, `[M58–M59]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteTruth<T> {
    essence: AnSich<T>,
}

impl<T> AbsoluteTruth<T> {
    /// Posits an absolute content *in itself* (*an sich*).
    pub const fn new(content: T) -> Self {
        Self {
            essence: AnSich::new(content),
        }
    }

    /// Borrows the implicit content.
    pub const fn in_itself(&self) -> &AnSich<T> {
        &self.essence
    }

    /// Releases the underlying implicit determination.
    pub fn into_in_itself(self) -> AnSich<T> {
        self.essence
    }
}

/// Which representational metaphor the "natural supposition" assigns to the
/// intellect (`In.1`, `[M58]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CognitionModel {
    /// Active tool (*Werkzeug*) that alters the form of what it grasps.
    Instrument,
    /// Passive medium (*Medium*) that refracts the light of truth.
    PassiveMedium,
}

/// Representation obtained by applying an active [`CognitiveInstrument`] to
/// [`AbsoluteTruth`]: the object is no longer *in itself* but altered into a
/// mediated product (*Sein-für-Anderes*, `In.1–2`, `[M58–M59]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlteredRepresentation<T> {
    original: T,
    instrument_mark: &'static str,
    mediated_form: FuerAnderes<String>,
}

impl<T> AlteredRepresentation<T> {
    /// The mediated appearance produced by applying the instrument.
    pub fn mediated_form(&self) -> &FuerAnderes<String> {
        &self.mediated_form
    }

    /// The alteration contributed by the instrument.
    pub const fn instrument_mark(&self) -> &'static str {
        self.instrument_mark
    }
}

/// The exact ungrasped starting point returned when an instrument's contribution
/// is subtracted from an [`AlteredRepresentation`] (`In.2`, `[M58–M59]`):
/// "becomes for us exactly what it was before this consequently pointless effort."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointlessReturn<T> {
    /// The absolute truth restored to its prior, still-ungrasped *an sich* status.
    pub restored_before_state: AbsoluteTruth<T>,
    /// Confirmation that the labor yielded zero cognitive gain.
    pub cognitive_gain: bool,
}

/// The intellect conceived as an active **Instrument** (*Werkzeug*, `In.1–2`, `[M58–M59]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CognitiveInstrument {
    pub name: &'static str,
    pub alteration_effect: &'static str,
}

impl CognitiveInstrument {
    /// Creates an instrument model with a named reshaping effect.
    pub const fn new(name: &'static str, alteration_effect: &'static str) -> Self {
        Self {
            name,
            alteration_effect,
        }
    }

    /// Applying an instrument to [`AbsoluteTruth`] does not let the object be
    /// what it is in its own right; it actively alters its form (`In.1`, `[M58]`).
    pub fn apply<T: fmt::Display>(&self, absolute: AbsoluteTruth<T>) -> AlteredRepresentation<T> {
        let raw = absolute.into_in_itself().into_inner();
        let mediated = format!("{}[altered by {}: {}]", raw, self.name, self.alteration_effect);
        AlteredRepresentation {
            original: raw,
            instrument_mark: self.alteration_effect,
            mediated_form: FuerAnderes::new(mediated),
        }
    }

    /// Attempting to remedy alteration by figuring out how the instrument works
    /// and subtracting its contribution simply brings us back to where we were
    /// before (`In.2`, `[M58–M59]`).
    pub fn subtract_instrument<T>(&self, altered: AlteredRepresentation<T>) -> PointlessReturn<T> {
        PointlessReturn {
            restored_before_state: AbsoluteTruth::new(altered.original),
            cognitive_gain: false,
        }
    }
}

/// Whether the Absolute is conceived as already present with us by its own
/// nature (*an und für sich schon bei uns*) or trapped at a distance (`In.2`, `[M58–M59]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbsoluteProximity {
    /// Already by our side of its own accord (*an und für sich schon bei uns*).
    AlreadyByOurSide,
    /// Presupposed as distant and requiring capture by an external tool.
    DistantTarget,
}

/// Verdict on the **lime twig** (*Leimrute*) hypothesis (`In.2`, `[M58–M59]`):
/// supposing an instrument merely brings the Absolute closer without altering it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimeTwigVerdict {
    /// If the Absolute were not already with us, it would laugh at this artifice (*List*).
    LaughableArtifice,
    /// Because the Absolute is already by our side, elaborate capture is a
    /// pretentious detour mimicking a direct, effortless relation.
    RedundantElaborationOfDirectRelation,
}

/// Models Hegel's bird-caught-with-a-lime-twig (*Leimrute*) critique (`In.2`, `[M58–M59]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimeTwigArtifice;

impl LimeTwigArtifice {
    /// Evaluates the hypothesis that cognition is a non-altering capturing tool.
    pub const fn evaluate(proximity: AbsoluteProximity) -> LimeTwigVerdict {
        match proximity {
            AbsoluteProximity::DistantTarget => LimeTwigVerdict::LaughableArtifice,
            AbsoluteProximity::AlreadyByOurSide => {
                LimeTwigVerdict::RedundantElaborationOfDirectRelation
            }
        }
    }
}

/// The light of truth as received in and through a passive [`RefractiveMedium`]
/// (`In.1–2`, `[M58–M59]`).
///
/// Crucial Hegelian insight (`In.2`): knowledge is *not* an extraneous
/// deflection away from the ray through which truth reaches us — knowledge
/// **is** that refracted ray itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefractedRay<T> {
    truth_in_ray: FuerAnderes<T>,
    refraction_law: &'static str,
}

impl<T> RefractedRay<T> {
    /// Borrows the truth as mediated through the ray.
    pub const fn mediated_truth(&self) -> &FuerAnderes<T> {
        &self.truth_in_ray
    }

    /// Returns the putative "law of refraction" (*Gesetz der Strahlenbrechung*).
    pub const fn refraction_law(&self) -> &'static str {
        self.refraction_law
    }
}

/// What remains if the refraction of a passive medium is subtracted from the
/// ray of truth (`In.2`, `[M58–M59]`): no content `T` survives at all — only
/// "a sheer direction [namely that of our gaze] — in effect a blank spot"
/// (*reine Richtung oder leerer Ort*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlankSpot {
    pub sheer_direction: &'static str,
    pub remaining_truth_content: bool,
}

/// The intellect conceived as a passive **Medium** (*Medium*, `In.1–2`, `[M58–M59]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefractiveMedium {
    pub name: &'static str,
    pub refraction_law: &'static str,
}

impl RefractiveMedium {
    /// Creates a passive medium characterized by a supposed law of refraction.
    pub const fn new(name: &'static str, refraction_law: &'static str) -> Self {
        Self {
            name,
            refraction_law,
        }
    }

    /// Passes [`AbsoluteTruth`] through the medium, yielding truth only as
    /// mediated in and through it (`In.1`, `[M58]`).
    pub fn transmit<T>(&self, absolute: AbsoluteTruth<T>) -> RefractedRay<T> {
        RefractedRay {
            truth_in_ray: absolute.into_in_itself().externalize(|t| t),
            refraction_law: self.refraction_law,
        }
    }

    /// Ascertaining the "law of refraction" and subtracting it consumes the
    /// [`RefractedRay`] — destroying `T` altogether because cognition *is* the
    /// ray itself — leaving only a [`BlankSpot`] (*leerer Ort*, `In.2`, `[M58–M59]`).
    pub fn subtract_refraction<T>(&self, _ray: RefractedRay<T>) -> BlankSpot {
        BlankSpot {
            sheer_direction: "empty direction of gaze (leerer Ort)",
            remaining_truth_content: false,
        }
    }
}

/// The unexamined presuppositions tacitly assumed by critical mistrust
/// (`In.1–5`, `[M58–M60]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpistemologicalPresupposition {
    /// Whether the intellect is represented as an instrument or passive medium (`In.1, 3`).
    pub model: CognitionModel,
    /// Presupposes a distinction between ourselves and our intellect (`In.3`).
    pub intellect_distinct_from_ourselves: bool,
    /// Presupposes a fixed barrier separating the Absolute and the intellect (`In.1, 3`).
    pub barrier_separating_absolute_and_intellect: bool,
    /// Simultaneously assumes an intellect cut off from the Absolute is still reliable (`In.3`).
    pub separated_intellect_assumed_reliable: bool,
    /// Resorts to "truth of another sort" alongside absolute truth (`In.4`).
    pub claims_non_absolute_other_truth: bool,
    /// Relies on familiar-sounding terms without providing their Concept (`In.5`).
    pub relies_on_unexamined_cant: Vec<&'static str>,
}

impl EpistemologicalPresupposition {
    /// The canonical presuppositional bundle targeted by Hegel in `In.1–5`.
    pub fn natural_supposition(model: CognitionModel) -> Self {
        Self {
            model,
            intellect_distinct_from_ourselves: true,
            barrier_separating_absolute_and_intellect: true,
            separated_intellect_assumed_reliable: true,
            claims_non_absolute_other_truth: true,
            relies_on_unexamined_cant: vec!["absolute", "cognition", "objective", "subjective"],
        }
    }
}

/// The speculative ground of Hegel's critique (`In.4`, `[M59–M60]`):
/// *"only what is absolutely is true, that is, that the truth alone is what
/// absolutely is"* (*das Absolute allein wahr, oder das Wahre allein absolut ist*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnityOfAbsoluteAndTruth {
    pub principle: &'static str,
}

impl UnityOfAbsoluteAndTruth {
    /// Canonical formulation from `In.4`, `[M59–M60]`.
    pub const CANONICAL: Self = Self {
        principle: "Only what is absolutely is true, and the truth alone is what absolutely is",
    };

    /// Tests the sophistic evasion ("subtilizing" / "mealymouthing") claiming
    /// that an intellect cut off from the Absolute might still possess "truth of
    /// another sort" (`In.4`, `[M59–M60]`).
    pub fn refute_other_kind_of_truth(
        &self,
        claimed_other_truth: &'static str,
    ) -> Result<(), DualTruthCollapse> {
        Err(DualTruthCollapse {
            claimed_other_truth,
            verdict: "Produces only a murky distinction between absolute truth and some other kind of truth while leaving 'absolute' and 'intellect' unconceptualized",
        })
    }
}

/// Refutation of the sophistic split between "absolute truth" and "truth of
/// another sort" (`In.4`, `[M59–M60]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DualTruthCollapse {
    pub claimed_other_truth: &'static str,
    pub verdict: &'static str,
}

/// Critique of using familiar-sounding philosophical terms as **cant** (*Betrug*)
/// to avoid providing their Concept (`In.5`, `[M60]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CantCritique {
    pub presumed_familiar_terms: Vec<&'static str>,
    pub concept_provided: bool,
    pub evaporates_when_science_emerges: bool,
}

/// Diagnosis produced by "mistrusting this mistrust" (`In.3`, `[M59]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FearOfErrorDiagnosis {
    pub calls_itself: &'static str,
    pub actually_is: &'static str,
    pub dread_of_error_is_itself_error: bool,
}

/// Immanent contradictions exposed in [`CriticalMistrust`] (`In.1–5`, `[M58–M60]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FearOfErrorContradiction {
    /// Employing a means (instrument or medium) produces the direct opposite of
    /// its purpose (`In.1–2`, `[M58–M59]`).
    MeansDefeatsItsPurpose(CognitionModel),
    /// Presupposing an intellect cut off from the Absolute (and hence from truth)
    /// yet still reliable reveals fear of error to be **fear of the truth** (`In.3`, `[M59]`).
    FearOfErrorIsFearOfTruth,
    /// Appealing to "truth of another sort" yields only a murky, unconceptualized
    /// distinction (`In.4`, `[M59–M60]`).
    MurkyDualTruthEvasion,
    /// Using terms like *absolute*, *cognition*, *objective*, *subjective* as
    /// self-evident cant avoids providing their Concept (`In.5`, `[M60]`).
    UnconceptualizedCant(Vec<&'static str>),
}

impl fmt::Display for FearOfErrorContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MeansDefeatsItsPurpose(CognitionModel::Instrument) => write!(
                f,
                "Instrument alters the Absolute; subtracting its effect returns us to the ungrasped starting point (In.1-2 [M58-M59])"
            ),
            Self::MeansDefeatsItsPurpose(CognitionModel::PassiveMedium) => write!(
                f,
                "Passive medium refracts truth; subtracting refraction destroys the ray of knowledge, leaving a blank spot (In.1-2 [M58-M59])"
            ),
            Self::FearOfErrorIsFearOfTruth => write!(
                f,
                "Presupposing cognition separated from the Absolute yet still reliable exposes fear of error as fear of the truth (In.3 [M59])"
            ),
            Self::MurkyDualTruthEvasion => write!(
                f,
                "Subtilizing about 'truth of another sort' collapses against the unity of the Absolute and Truth (In.4 [M59-M60])"
            ),
            Self::UnconceptualizedCant(terms) => write!(
                f,
                "Presuming familiarity with {:?} is cant designed to avoid providing their Concept (In.5 [M60])",
                terms
            ),
        }
    }
}

/// The first shape examined in the Introduction: representational **Critical
/// Mistrust** (*Furcht zu irren*), which seeks to inspect the instrument or
/// medium of cognition before daring to know (`In.1–5`, `[M58–M60]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriticalMistrust {
    preface: Moment<PrefaceResult>,
    presupposition: EpistemologicalPresupposition,
}

impl CriticalMistrust {
    /// Constructs the natural epistemological standpoint with the Preface's
    /// scientific anticipation preserved in the background.
    pub fn new(
        preface: Moment<PrefaceResult>,
        presupposition: EpistemologicalPresupposition,
    ) -> Self {
        Self {
            preface,
            presupposition,
        }
    }

    /// Applies Hegel's reversal: "why shouldn't one instead mistrust this
    /// mistrust and be concerned as to whether dread of error isn't itself
    /// already an error?" (`In.3`, `[M59]`).
    pub fn mistrust_the_mistrust(&self) -> FearOfErrorDiagnosis {
        let self_contradictory_separation = self
            .presupposition
            .barrier_separating_absolute_and_intellect
            && self.presupposition.separated_intellect_assumed_reliable;
        FearOfErrorDiagnosis {
            calls_itself: "fear of error (Furcht zu irren)",
            actually_is: if self_contradictory_separation {
                "fear of the truth (Furcht vor der Wahrheit)"
            } else {
                "unexamined representational supposition"
            },
            dread_of_error_is_itself_error: self_contradictory_separation,
        }
    }

    /// Exposes the presupposed familiarity of philosophical cant terms (`In.5`, `[M60]`).
    pub fn expose_cant(&self) -> CantCritique {
        CantCritique {
            presumed_familiar_terms: self.presupposition.relies_on_unexamined_cant.clone(),
            concept_provided: false,
            evaporates_when_science_emerges: true,
        }
    }

    /// Demonstrates that once representational barriers are rejected, cognition
    /// and the Absolute are not externally separated (`In.2–5`).
    pub fn absolute_already_with_us(&self) -> AnUndFuerSich<&'static str> {
        AnUndFuerSich::new("The Absolute is by its very nature already by our side (an und für sich schon bei uns)")
    }
}

impl ShapeOfConsciousness for CriticalMistrust {
    const NAME: &'static str = "Critical Mistrust (Cognition as Instrument or Medium)";
    const CITATION: Citation = Citation::new(BookPart::Introduction, 1, 5, 58, 60);

    type Certainty = EpistemologicalPresupposition;
    type Truth = UnityOfAbsoluteAndTruth;
    type Contradiction = FearOfErrorContradiction;
    type Next = IncipientScience;

    fn certainty(&self) -> &Self::Certainty {
        &self.presupposition
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self
            .presupposition
            .barrier_separating_absolute_and_intellect
            && self.presupposition.separated_intellect_assumed_reliable
        {
            return Comparison::Contradiction(FearOfErrorContradiction::FearOfErrorIsFearOfTruth);
        }
        if self.presupposition.claims_non_absolute_other_truth {
            return Comparison::Contradiction(FearOfErrorContradiction::MurkyDualTruthEvasion);
        }
        if !self.presupposition.relies_on_unexamined_cant.is_empty() {
            return Comparison::Contradiction(FearOfErrorContradiction::UnconceptualizedCant(
                self.presupposition.relies_on_unexamined_cant.clone(),
            ));
        }
        Comparison::Contradiction(FearOfErrorContradiction::MeansDefeatsItsPurpose(
            self.presupposition.model,
        ))
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        // Enact both instrument and medium subtraction collapses (In.1–2).
        let instrument = CognitiveInstrument::new("Intellect-as-Tool", "reshapes form");
        let altered = instrument.apply(AbsoluteTruth::new("the Absolute"));
        let returned = instrument.subtract_instrument(altered);
        debug_assert!(!returned.cognitive_gain);

        let medium = RefractiveMedium::new("Intellect-as-Medium", "law of refraction");
        let ray = medium.transmit(AbsoluteTruth::new("light of truth"));
        let blank = medium.subtract_refraction(ray);
        debug_assert!(!blank.remaining_truth_content);

        let lime_verdict = LimeTwigArtifice::evaluate(AbsoluteProximity::DistantTarget);
        debug_assert_eq!(lime_verdict, LimeTwigVerdict::LaughableArtifice);

        trace.record(
            CITATION_INSTRUMENT_MEDIUM,
            TransitionKind::Critique,
            "Cognition as Instrument (Werkzeug) or Passive Medium (Medium)",
            "Before knowing what in truth is, we must first examine the intellect as an instrument or medium so as not to embrace clouds of error",
            "Applying an instrument alters the object and subtracting its work merely returns us to the ungrasped beginning (or makes it a laughable lime-twig artifice); subtracting a medium's refraction destroys the ray of knowledge itself, leaving only a blank spot (leerer Ort)",
            "The absurdity lies in employing a means at all; cognition is not a barrier between us and the Absolute",
        );

        let diagnosis = self.mistrust_the_mistrust();
        let cant = self.expose_cant();
        let _ = UnityOfAbsoluteAndTruth::CANONICAL.refute_other_kind_of_truth("finite non-absolute truth");

        trace.record(
            CITATION_FEAR_OF_TRUTH,
            TransitionKind::Critique,
            Self::NAME,
            format!(
                "{} presupposes a fixed gulf between Absolute and intellect while hiding behind familiar cant {:?}",
                diagnosis.calls_itself, cant.presumed_familiar_terms
            ),
            format!(
                "Mistrusting this mistrust reveals that {} — because only the Absolute is true and truth alone is absolute",
                diagnosis.actually_is
            ),
            "Vacuous representational evasions are set aside as Science itself emerges on the scene alongside appearing knowing",
        );

        IncipientScience::new(
            self.preface,
            Moment::preserve("DissolvedEpistemologicalBarrier", self.presupposition),
        )
    }
}

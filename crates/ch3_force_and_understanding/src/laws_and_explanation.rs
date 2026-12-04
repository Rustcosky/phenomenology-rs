//! # Section 4: The Calm Realm of Laws and the Tautology of Explanation (`III.29–42`, `[M105–M111]`)
//!
//! Through its relation to the simplicity of the Inner, the absolute flux of
//! appearance crystallizes into a **Calm / Serene Realm of Laws** (*ruhiges Reich
//! von Gesetzen*, `III.29 [M105]`): each **Law** (*Gesetz*) is the *constant
//! depiction of unstable appearance* (*das beständige Bild der unsteten Erscheinung*).
//!
//! Yet this initial truth of Understanding breaks down along four immanent faults:
//!
//! 1. **Incompleteness & Multiplicity of Laws** (`III.30 [M105]`):
//!    - Law does not exhaust empirical appearance, and its determinacy fractures
//!      into an indefinite multiplicity of specific laws (falling stones, celestial
//!      motion, electricity, etc.).
//! 2. **Vacuous Unification in Universal Attraction** (`III.31–33 [M105–M107]`):
//!    - Merging [`LawOfFallingBodies`] and [`LawOfCelestialMotion`] into
//!      [`UniversalAttraction`] (*allgemeine Attraktion*) strips them of all
//!      determinate specificity, leaving only the bare *concept of law itself*:
//!      *"everything varies in a constant manner relative to everything else."*
//!    - Its sole genuine merit (`III.32`) is polemical: combating thoughtless
//!      representation (*gedankenloses Vorstellen*) that sees only sheer contingency.
//! 3. **Indifference of Force (Concept) and Law (Being)** (`III.34–37 [M107–M109]`):
//!    - [`Electricity`]: positive and negative charges mutually imply each other,
//!      yet simple electrical force has no immanent necessity to dualize — it merely
//!      *"has"* this property, rendering necessity an **empty word** (*leeres Wort*,
//!      `III.35`). Appealing to *"by definition"* (`III.36`) still fails to
//!      necessitate its existence!
//!    - [`LawOfGravity`] & [`LawOfMotion`]: dividing motion into **time and space**
//!      (root and square, $s = \frac{1}{2}gt^2$) or **distance and velocity** fares
//!      even worse (`III.37`) — space, time, distance, and velocity are portrayed as
//!      mutually indifferent independent factors, not even polar opposites!
//! 4. **The Tautology of Explanation** (*Erklären*, `III.38–42 [M109–M111]`):
//!    - Understanding declares an underlying "Force" to be the ground of a "Law"
//!      (e.g., explaining **lightning** via an **electrical force** whose constitution
//!      is literally identical to the law of opposite electrical discharges, `III.40`).
//!    - This circular movement says nothing new about the thing — yet *precisely as
//!      a distinction that immediately retracts itself* (`III.41–42`), **pure flux**
//!      has penetrated into the supersensuous world itself and shifted our gaze onto
//!      the **Understanding's own movement**!

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, Comparison, FuerSich, Moment, PhenomenologicalTrace,
    ShapeOfConsciousness, Sublate, TransitionKind, UnconditionedUniversal,
};

use crate::appearance::LawOfForce;
use crate::inverted_world::InvertedWorld;

/// Exact citation for Section 4 (`III.29–42`, `[M105–M111]`).
pub const CITATION: Citation = Citation::new(BookPart::Ch3ForceAndUnderstanding, 29, 42, 105, 111);

/// Verdict when testing whether a law's components possess genuine immanent
/// necessity (`III.35–37 [M107–M109]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NecessityVerdict {
    /// "Necessity is here an empty word" (*leeres Wort*, `III.35–36`):
    /// force/concept is indifferent to its unfolded moments, or its moments are
    /// mutually indifferent independent quantities.
    EmptyWord {
        reason: String,
        relapses_into_multiplicity: bool,
    },
}

/// Terrestrial law of falling stones (`III.31, III.35 [M106–M107]`):
/// time expended (`t`) and space traversed (`s`) relate as **root and square**
/// ($s = \frac{1}{2} g t^2$).
#[derive(Debug, Clone, PartialEq)]
pub struct LawOfFallingBodies {
    pub gravitational_accel: f64,
    pub formulation: &'static str,
}

impl Default for LawOfFallingBodies {
    fn default() -> Self {
        Self {
            gravitational_accel: 9.81,
            formulation: "s = (1/2) * g * t^2 (time and space relate as root and square)",
        }
    }
}

impl LawOfFallingBodies {
    /// Computes space traversed `s` from elapsed time `t` according to the
    /// root-and-square relation (`III.35`).
    pub fn distance_for_time(&self, time_seconds: f64) -> f64 {
        0.5 * self.gravitational_accel * time_seconds * time_seconds
    }
}

/// Celestial law of planetary motion (`III.31 [M106]` — Keplerian orbits).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawOfCelestialMotion {
    pub formulation: &'static str,
}

impl Default for LawOfCelestialMotion {
    fn default() -> Self {
        Self {
            formulation: "T^2 proportional to a^3 (orbital period squared relates to semi-major axis cubed)",
        }
    }
}

/// **Universal Attraction** (*allgemeine Attraktion*, `III.31–33 [M105–M107]`):
/// Understanding's attempt to unify the multiplicity of specific laws into one
/// supreme law. Merging specific laws strips them of their determinate content,
/// leaving only the bare concept of law itself — though still valuable against
/// thoughtless contingency-ideation (`III.32`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversalAttraction {
    pub stripped_laws: Vec<&'static str>,
    pub residual_assertion: &'static str,
    pub preserves_specific_determinacy: bool,
    pub refutes_thoughtless_contingency: bool,
}

impl UniversalAttraction {
    /// Unifies terrestrial falling bodies and celestial motion (`III.31 [M106]`):
    /// the resulting single law expresses neither specific law, asserting only
    /// that *"everything varies in a constant manner relative to everything else."*
    pub fn unify(falling: LawOfFallingBodies, celestial: LawOfCelestialMotion) -> Self {
        Self {
            stripped_laws: vec![falling.formulation, celestial.formulation],
            residual_assertion: "Everything varies in a constant manner relative to everything else (all reality is inherently conformative to law)",
            preserves_specific_determinacy: false,
            refutes_thoughtless_contingency: true,
        }
    }
}

/// **Law of Gravity** (`III.35, III.37 [M107–M109]`):
/// contrasts simple force (`Gravity`) against the unfolded root-and-square
/// magnitudes of space and time.
#[derive(Debug, Clone, PartialEq)]
pub struct LawOfGravity {
    pub simple_force: &'static str,
    pub falling_law: LawOfFallingBodies,
}

impl Default for LawOfGravity {
    fn default() -> Self {
        Self {
            simple_force: "Gravity (simple attractive force)",
            falling_law: LawOfFallingBodies::default(),
        }
    }
}

impl LawOfGravity {
    /// Tests whether simple `Gravity` inherently necessitates its division into
    /// space and time (`III.37 [M109]`): gravity as a simple force contains no
    /// internal principle deriving space/time distinctions.
    pub fn test_immanent_necessity(&self) -> NecessityVerdict {
        NecessityVerdict::EmptyWord {
            reason: format!(
                "{} as a simplex force does not entail the division into mutually indifferent \
                 space and time (root and square: {}); concept and being remain indifferent (III.35, III.37).",
                self.simple_force, self.falling_law.formulation
            ),
            relapses_into_multiplicity: true,
        }
    }
}

/// **Law of Motion** (`III.37 [M108–M109]`):
/// dividing motion either into `(Space, Time)` or `(Distance, Velocity)`.
/// Unlike electrical polarity (`+`/`-`), these factors appear capable of existing
/// wholly without one another, reducing motion to an external superficial relation.
#[derive(Debug, Clone, PartialEq)]
pub struct LawOfMotion {
    pub space_meters: f64,
    pub time_seconds: f64,
    pub distance_meters: f64,
    pub velocity_m_per_s: f64,
}

impl LawOfMotion {
    /// Creates a concrete kinematic sample (`s = v * t`).
    pub fn new(velocity_m_per_s: f64, time_seconds: f64) -> Self {
        let distance = velocity_m_per_s * time_seconds;
        Self {
            space_meters: distance,
            time_seconds,
            distance_meters: distance,
            velocity_m_per_s,
        }
    }

    /// Evaluates whether space/time or distance/velocity exhibit intrinsic
    /// polar interdependence (`III.37`): they do not — space is pictured without
    /// time, time without space, distance without velocity!
    pub fn components_mutually_implicative(&self) -> bool {
        false
    }

    /// Diagnoses the procedural division of motion (`III.37 [M108–M109]`):
    /// motion is not grasped as a simple self-dividing essence, but as an
    /// external relation of already-separated independent components.
    pub fn test_immanent_necessity(&self) -> NecessityVerdict {
        NecessityVerdict::EmptyWord {
            reason: "Space and time (or distance and velocity) are represented as independent, \
                     mutually indifferent quantities rather than polar opposites; motion is \
                     reduced to their superficial external relation (III.37)."
                .to_string(),
            relapses_into_multiplicity: true,
        }
    }
}

/// Polar electrical charge (`III.35–36 [M107–M108]`):
/// positive and negative *do* mutually imply one another — yet simple electricity
/// as a force does not inherently necessitate dividing into them!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElectricalPolarity {
    Positive,
    Negative,
}

impl ElectricalPolarity {
    /// Positive necessarily implies negative, and negative necessarily implies
    /// positive (`III.35 [M107]`).
    pub const fn necessary_correlate(self) -> Self {
        match self {
            ElectricalPolarity::Positive => ElectricalPolarity::Negative,
            ElectricalPolarity::Negative => ElectricalPolarity::Positive,
        }
    }
}

/// **Electricity** as Simple Force vs. Polar Law (`III.35–36 [M107–M108]`):
/// models both Hegel's critique of saying electricity "has" the property of
/// dualizing (`III.35`) and the attempted escape via stipulative definition (`III.36`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Electricity {
    pub simple_force: &'static str,
    pub poles: (ElectricalPolarity, ElectricalPolarity),
}

impl Default for Electricity {
    fn default() -> Self {
        Self {
            simple_force: "Simple Electricity (simplex force)",
            poles: (ElectricalPolarity::Positive, ElectricalPolarity::Negative),
        }
    }
}

impl Electricity {
    /// Verifies `III.35`: given positive electricity, negative is necessarily
    /// implied (and vice versa).
    pub fn poles_imply_each_other(&self) -> bool {
        self.poles.0.necessary_correlate() == self.poles.1
            && self.poles.1.necessary_correlate() == self.poles.0
    }

    /// Critique of `III.35`: although `+` and `-` imply each other, simple
    /// electricity per se is unaffected by its dualization — it merely *"has"*
    /// this law, leaving necessity an empty word.
    pub fn test_force_to_law_necessity(&self) -> NecessityVerdict {
        NecessityVerdict::EmptyWord {
            reason: "Although positive and negative imply each other, simple Electricity is \
                     indifferent to dualizing into them — it merely 'has' this property, so \
                     necessity is an empty word (III.35)."
                .to_string(),
            relapses_into_multiplicity: false,
        }
    }

    /// Critique of `III.36 [M108]`: attempting to say *"by definition"* electricity
    /// is positive and negative still fails to necessitate its *existence* — either
    /// it is merely found empirically, or caused by external forces (relapsing
    /// straight back into the multiplicity of specific laws).
    pub fn test_by_definition_escape(&self) -> NecessityVerdict {
        NecessityVerdict::EmptyWord {
            reason: "Defining electricity 'by definition' as positive and negative fails to \
                     necessitate its existence: either it is merely found empirically or caused \
                     by outside forces, relapsing into the multiplicity of laws (III.36)."
                .to_string(),
            relapses_into_multiplicity: true,
        }
    }
}

/// An observable phenomenon selected for **Explanation** (*Erklären*, `III.40 [M109]`),
/// paradigmatically a flash of **Lightning** (*Blitz*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phenomenon {
    pub name: String,
    pub observed_pattern: String,
}

/// The law distilled from the phenomenon (`III.40`), e.g. the Law of Electricity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawFormulation {
    pub name: String,
    pub constitution: String,
}

/// The underlying "Force" posited by Explanation as the ground of the law (`III.40`):
/// its entire constitution is literally identical to the law it purports to explain!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositedForceGround {
    pub name: String,
    pub constitution: String,
}

/// Result of auditing an [`Explanation`] (*Erklären*, `III.39–42 [M109–M111]`):
/// exposes both its tautological emptiness regarding the object and its hidden
/// speculative breakthrough (pure self-canceling flux inside Understanding).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TautologyAudit {
    pub law_and_force_constitutions_identical: bool,
    pub yields_new_content_in_object: bool,
    pub distinction_retracts_itself: bool,
    pub reveals_pure_flux_in_understanding: bool,
    pub critique_summary: String,
}

/// **Explanation** (*Erklären*, `III.39–42 [M109–M111]`):
/// Understanding explains a phenomenon (such as **lightning**) by universalizing
/// it into a **law** (opposite electrical discharges annihilating each other) and
/// then positing a **force** (electrical force) whose constitution is copied verbatim
/// from the law — making a distinction that distinguishes nothing and immediately
/// retracts itself!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    pub phenomenon: Phenomenon,
    pub law: LawFormulation,
    pub posited_force: PositedForceGround,
}

impl Explanation {
    /// Performs Understanding's explanatory tautology (`III.40`): duplicates the
    /// law's exact constitution into a supposedly distinct explanatory `Force`.
    pub fn explain(
        phenomenon: Phenomenon,
        law: LawFormulation,
        force_name: impl Into<String>,
    ) -> Self {
        let posited_force = PositedForceGround {
            name: force_name.into(),
            // III.40: "the force is constituted exactly as is the law, and each is
            // then declared to be in no way distinct from the other."
            constitution: law.constitution.clone(),
        };
        Self {
            phenomenon,
            law,
            posited_force,
        }
    }

    /// Hegel's canonical `III.40 [M109]` example: explaining **Lightning** via
    /// the Law of Electricity and Electrical Force.
    pub fn lightning_example() -> Self {
        let lightning = Phenomenon {
            name: "Lightning (Blitz)".to_string(),
            observed_pattern: "Opposite electrical discharges erupt and annihilate into each other"
                .to_string(),
        };
        let law = LawFormulation {
            name: "Law of Electricity".to_string(),
            constitution:
                "Opposite electrical discharges (+ and -) manifest and disappear into each other"
                    .to_string(),
        };
        Self::explain(lightning, law, "Electrical Force")
    }

    /// Audits the explanation (`III.40–42 [M109–M111]`):
    /// proves that `law.constitution == posited_force.constitution`, so no new
    /// objective content is gained — yet precisely this self-retracting distinction
    /// introduces **pure flux** into the supersensuous world and reveals that the
    /// movement belongs to the **Understanding itself**!
    pub fn audit_tautology(&self) -> TautologyAudit {
        let identical = self.law.constitution == self.posited_force.constitution;
        TautologyAudit {
            law_and_force_constitutions_identical: identical,
            yields_new_content_in_object: !identical,
            distinction_retracts_itself: identical,
            reveals_pure_flux_in_understanding: identical,
            critique_summary: format!(
                "Explaining '{}' by positing '{}' behind '{}' merely repeats the identical \
                 constitution ('{}'): a distinction that distinguishes nothing and cancels itself \
                 (III.40–41), bringing pure flux into the supersensuous and revealing it as the \
                 Understanding's own movement (III.42).",
                self.phenomenon.name,
                self.posited_force.name,
                self.law.name,
                self.law.constitution
            ),
        }
    }
}

/// Immanent contradiction of the **Calm Realm of Laws & Explanation** (`III.30–42`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawAndExplanationContradiction {
    pub universal_attraction_empty: bool,
    pub necessity_is_empty_word: bool,
    pub explanation_is_tautological: bool,
    pub flux_entered_supersensuous: bool,
    pub summary: String,
}

impl fmt::Display for LawAndExplanationContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary)
    }
}

/// Understanding's certainty in Section 4 (`III.29, III.39`):
/// the supersensuous inner is a static, serene realm of self-sustaining laws
/// grounded and clarified by underlying forces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalmRealmCertainty {
    pub claim: &'static str,
    pub static_laws_assumed: bool,
}

/// Truth emerging from Explanation (`III.41–42 [M110–M111]`):
/// pure flux (*absoluter Wechsel*) — a distinction that cancels itself — has
/// entered the supersensuous world itself as Understanding's own movement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PureFluxTruth {
    pub supersensuous_flux: FuerSich<String>,
    pub first_calm_world: AnSich<String>,
}

/// **Shape 4 of Chapter III**: The Calm Realm of Laws & Tautology of Explanation
/// (*ruhiges Reich von Gesetzen* & *Erklären*, `III.29–42`, `[M105–M111]`).
#[derive(Debug, Clone, PartialEq)]
pub struct CalmRealmOfLaws {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub law_of_force: Moment<LawOfForce>,
    pub gravity: LawOfGravity,
    pub motion: LawOfMotion,
    pub electricity: Electricity,
    pub universal_attraction: UniversalAttraction,
    pub explanation: Explanation,
    pub certainty_view: CalmRealmCertainty,
}

impl CalmRealmOfLaws {
    /// Enters the Calm Realm of Laws from Section 3's [`LawOfForce`] (`III.28–29`).
    pub fn from_law_of_force(
        perceptual_truth: Moment<UnconditionedUniversal>,
        law_of_force: LawOfForce,
    ) -> Self {
        let gravity = LawOfGravity::default();
        let motion = LawOfMotion::new(10.0, 2.0);
        let electricity = Electricity::default();
        let universal_attraction = UniversalAttraction::unify(
            gravity.falling_law.clone(),
            LawOfCelestialMotion::default(),
        );
        let explanation = Explanation::lightning_example();

        Self {
            perceptual_truth,
            law_of_force: Moment::preserve("LawOfForce", law_of_force),
            gravity,
            motion,
            electricity,
            universal_attraction,
            explanation,
            certainty_view: CalmRealmCertainty {
                claim: "The supersensuous world is a calm realm of eternal, self-consistent laws explained by underlying forces",
                static_laws_assumed: true,
            },
        }
    }
}

impl ShapeOfConsciousness for CalmRealmOfLaws {
    const NAME: &'static str = "The Calm Realm of Laws and Tautology of Explanation (Erklären)";
    const CITATION: Citation = CITATION;

    type Certainty = CalmRealmCertainty;
    type Truth = PureFluxTruth;
    type Contradiction = LawAndExplanationContradiction;
    type Next = InvertedWorld;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let gravity_empty = matches!(
            self.gravity.test_immanent_necessity(),
            NecessityVerdict::EmptyWord { .. }
        );
        let motion_empty = matches!(
            self.motion.test_immanent_necessity(),
            NecessityVerdict::EmptyWord { .. }
        );
        let elec_empty = matches!(
            self.electricity.test_force_to_law_necessity(),
            NecessityVerdict::EmptyWord { .. }
        ) && matches!(
            self.electricity.test_by_definition_escape(),
            NecessityVerdict::EmptyWord {
                relapses_into_multiplicity: true,
                ..
            }
        );
        let audit = self.explanation.audit_tautology();

        Comparison::Contradiction(LawAndExplanationContradiction {
            universal_attraction_empty: !self.universal_attraction.preserves_specific_determinacy,
            necessity_is_empty_word: gravity_empty && motion_empty && elec_empty,
            explanation_is_tautological: audit.law_and_force_constitutions_identical
                && !audit.yields_new_content_in_object,
            flux_entered_supersensuous: audit.reveals_pure_flux_in_understanding,
            summary: format!(
                "Universal attraction strips specific laws of content (III.31); gravity, motion \
                 (space/time, distance/velocity), and electricity render necessity an empty word \
                 (III.35–37); and explanation is a self-retracting tautology — {}",
                audit.critique_summary
            ),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => unreachable!("CalmRealmOfLaws always exposes tautological flux"),
        };

        let gravity_verdict = self.gravity.test_immanent_necessity();
        let elec_def_verdict = self.electricity.test_by_definition_escape();

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 29, 37, 105, 109),
            TransitionKind::Critique,
            "Calm Realm of Laws (Gravity, Motion, Electricity, Universal Attraction)",
            self.certainty_view.claim,
            format!(
                "Multiplicity of laws collapses into vacuous Universal Attraction ('{}'); \
                 immanent necessity fails across Gravity ({:?}) and Electricity ({:?}); \
                 motion's components mutually implicative = {}",
                self.universal_attraction.residual_assertion,
                gravity_verdict,
                elec_def_verdict,
                self.motion.components_mutually_implicative()
            ),
            "Force (concept) and Law (being) remain mutually indifferent; necessity is an empty word",
        );

        let audit = self.explanation.audit_tautology();
        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 38, 42, 109, 111),
            TransitionKind::Reversal,
            "Tautology of Explanation (Erklären)",
            "Explaining lightning by electrical force gives the necessary objective ground of the law",
            diag.to_string(),
            format!(
                "Pure self-canceling flux penetrates the supersensuous world itself (reveals_flux={}), \
                 generating the second supersensuous law: the Inverted World",
                audit.reveals_pure_flux_in_understanding
            ),
        );

        let flux_truth = PureFluxTruth {
            supersensuous_flux: FuerSich::new(
                "Pure flux: self-retracting distinction within Understanding now posited as law of the Inner"
                    .to_string(),
            ),
            first_calm_world: AnSich::new(
                "First Supersensuous World: calm copy of the perceptual world where like stays like"
                    .to_string(),
            ),
        };

        InvertedWorld::from_pure_flux(
            self.perceptual_truth,
            Moment::preserve("TautologicalExplanation", self.explanation),
            flux_truth,
        )
    }
}

impl Sublate<InvertedWorld> for CalmRealmOfLaws {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> InvertedWorld {
        self.experience(trace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn universal_attraction_strips_determinate_content_of_specific_laws() {
        let falling = LawOfFallingBodies::default();
        assert!((falling.distance_for_time(2.0) - 19.62).abs() < 1e-6);

        let unified = UniversalAttraction::unify(falling, LawOfCelestialMotion::default());
        assert_eq!(unified.stripped_laws.len(), 2);
        assert!(!unified.preserves_specific_determinacy);
        assert!(unified.refutes_thoughtless_contingency);
    }

    #[test]
    fn electricity_and_motion_expose_empty_necessity() {
        let elec = Electricity::default();
        assert!(elec.poles_imply_each_other());
        assert!(matches!(
            elec.test_force_to_law_necessity(),
            NecessityVerdict::EmptyWord { .. }
        ));
        assert!(matches!(
            elec.test_by_definition_escape(),
            NecessityVerdict::EmptyWord {
                relapses_into_multiplicity: true,
                ..
            }
        ));

        let motion = LawOfMotion::new(5.0, 4.0);
        assert!((motion.distance_meters - 20.0).abs() < 1e-9);
        assert!(!motion.components_mutually_implicative());
        assert!(matches!(
            motion.test_immanent_necessity(),
            NecessityVerdict::EmptyWord { .. }
        ));
    }

    #[test]
    fn explanation_of_lightning_is_self_retracting_tautology_revealing_flux() {
        let exp = Explanation::lightning_example();
        let audit = exp.audit_tautology();
        assert!(audit.law_and_force_constitutions_identical);
        assert!(!audit.yields_new_content_in_object);
        assert!(audit.distinction_retracts_itself);
        assert!(audit.reveals_pure_flux_in_understanding);
    }
}

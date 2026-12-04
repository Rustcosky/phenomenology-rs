//! # Section 5: The Inverted World (*verkehrte Welt*, `III.43–51`, `[M111–M115]`)
//!
//! Because Understanding's pure tautological flux is identical with the Inner of
//! things (`III.43`), Understanding elevates flux itself into a **Second Law of
//! the Supersensuous**, wholly opposite to the calm first realm of laws:
//!
//! > **"Unlike becomes like, and like becomes unlike"**
//! > (*Das Ungleiche wird gleich, das Gleiche wird ungleich*, `III.43 [M111]`)
//!
//! Homogeneous sameness **repels itself from itself**, while nonhomogeneous
//! difference **attracts itself into unity** (`III.43–44`) — *"the constancy of the
//! inconstant."* This turns the calm first supersensuous world completely inside
//! out into the **Inverted World** (*verkehrte Welt*, `III.45–46 [M111–M112]`):
//!
//! - **Taste**: `Sweet` $\leftrightarrow$ `Sour`
//! - **Color**: `Black` $\leftrightarrow$ `White`
//! - **Magnetism**: `NorthPole` $\leftrightarrow$ `SouthPole`
//! - **Voltaic Electricity**: `OxygenPole` $\leftrightarrow$ `HydrogenPole`
//! - **Ethical / Justice**:
//!   - Primitive **Revenge** (*Rache*) $\leftrightarrow$ **Self-Destruction** (*Selbstzerstörung*)
//!   - **Honored** $\leftrightarrow$ **Despised**
//!   - Disgracing **Punishment** (*Strafe*) $\leftrightarrow$ **Pardoning Grace** (*Gnade*) restoring honor
//!
//! Understanding initially misrepresents this as **two separate worlds** standing
//! outside one another — one apparent, one a hidden "in-itself" (`III.47 [M112–M113]`).
//! Hegel refutes this naïve picture (`III.48 [M113–M114]`): an inverted sensuous
//! world merely replicates actual things already present *in this very world*
//! (sour things, black things, magnetic north poles, oxygen electrodes are all
//! actually here; and actual crime is inverted not by some hidden "good intention"
//! in another realm, for the truth of intent is the act, but by *actual punishment*
//! reconciling the law!).
//!
//! Stripped of two-world picture-thinking (`III.49–50 [M114–M115]`), the inverted
//! world **overlaps** (*übergreift*) the first world and **contains it within itself**
//! — it is **inverted in relation to itself** (*die verkehrte an sich selbst*):
//! pure **Internal Difference** (*innerer Unterschied*), where every contrary is
//! *"the contrary of what's contrary"*, i.e., **Infinity** (`III.50–51`). Through
//! Infinity, law finally attains the immanent necessity that Gravity, Motion, and
//! Electricity previously lacked (`III.51`).

use std::fmt;

use dialectic::{
    AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, Moment,
    PhenomenologicalTrace, ShapeOfConsciousness, Sublate, TransitionKind, UnconditionedUniversal,
};

use crate::infinity::Infinity;
use crate::laws_and_explanation::{Explanation, PureFluxTruth};

/// Exact citation for Section 5 (`III.43–51`, `[M111–M115]`).
pub const CITATION: Citation = Citation::new(BookPart::Ch3ForceAndUnderstanding, 43, 51, 111, 115);

/// Taste polarity in the Inverted World (`III.46 [M112]`): `Sweet` $\leftrightarrow$ `Sour`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TastePole {
    Sweet,
    Sour,
}

/// Color polarity in the Inverted World (`III.46 [M112]`): `Black` $\leftrightarrow$ `White`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorPole {
    Black,
    White,
}

/// Magnetic polarity in the Inverted World (`III.46 [M112]`): `North` $\leftrightarrow$ `South`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MagneticPole {
    North,
    South,
}

/// Voltaic-pile electrode polarity in the Inverted World (`III.46, III.48 [M112–M114]`):
/// `Oxygen` $\leftrightarrow$ `Hydrogen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElectrodePole {
    Oxygen,
    Hydrogen,
}

/// Ethical / legal inversions in the Inverted World (`III.46, III.48 [M112–M114]`):
/// primitive revenge, social honor/contempt, and punishment vs. pardoning grace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JusticePole {
    /// Primitive law of revenge: standing up to an enemy to prove I am somebody.
    PrimitiveRevenge,
    /// Its inversion: restoring my status by destroying the other turns into self-destruction.
    SelfDestruction,
    /// Honored under the first world's law.
    Honored,
    /// Despised / contemptible under the inverted law.
    Despised,
    /// Disgracing punishment that ruins the criminal in the first world.
    DisgracingPunishment,
    /// Pardoning grace (*Gnade*) that reconciles the law, preserves status, and restores honor.
    PardoningGrace,
}

/// Every concrete inversion cited by Hegel in `III.46 [M112]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PolarityDomain {
    Taste(TastePole),
    Color(ColorPole),
    Magnetism(MagneticPole),
    VoltaicElectricity(ElectrodePole),
    Justice(JusticePole),
}

impl PolarityDomain {
    /// Canonical list of all seven concrete inversions from `III.46 [M112]`.
    pub const ALL_FIRST_WORLD_POLES: [PolarityDomain; 7] = [
        PolarityDomain::Taste(TastePole::Sweet),
        PolarityDomain::Color(ColorPole::Black),
        PolarityDomain::Magnetism(MagneticPole::North),
        PolarityDomain::VoltaicElectricity(ElectrodePole::Oxygen),
        PolarityDomain::Justice(JusticePole::PrimitiveRevenge),
        PolarityDomain::Justice(JusticePole::Honored),
        PolarityDomain::Justice(JusticePole::DisgracingPunishment),
    ];

    /// Applies the law of the Inverted World (`III.46 [M112]`):
    /// flips each first-world determination directly into its polar opposite.
    pub const fn invert(self) -> Self {
        match self {
            PolarityDomain::Taste(TastePole::Sweet) => PolarityDomain::Taste(TastePole::Sour),
            PolarityDomain::Taste(TastePole::Sour) => PolarityDomain::Taste(TastePole::Sweet),
            PolarityDomain::Color(ColorPole::Black) => PolarityDomain::Color(ColorPole::White),
            PolarityDomain::Color(ColorPole::White) => PolarityDomain::Color(ColorPole::Black),
            PolarityDomain::Magnetism(MagneticPole::North) => {
                PolarityDomain::Magnetism(MagneticPole::South)
            }
            PolarityDomain::Magnetism(MagneticPole::South) => {
                PolarityDomain::Magnetism(MagneticPole::North)
            }
            PolarityDomain::VoltaicElectricity(ElectrodePole::Oxygen) => {
                PolarityDomain::VoltaicElectricity(ElectrodePole::Hydrogen)
            }
            PolarityDomain::VoltaicElectricity(ElectrodePole::Hydrogen) => {
                PolarityDomain::VoltaicElectricity(ElectrodePole::Oxygen)
            }
            PolarityDomain::Justice(JusticePole::PrimitiveRevenge) => {
                PolarityDomain::Justice(JusticePole::SelfDestruction)
            }
            PolarityDomain::Justice(JusticePole::SelfDestruction) => {
                PolarityDomain::Justice(JusticePole::PrimitiveRevenge)
            }
            PolarityDomain::Justice(JusticePole::Honored) => {
                PolarityDomain::Justice(JusticePole::Despised)
            }
            PolarityDomain::Justice(JusticePole::Despised) => {
                PolarityDomain::Justice(JusticePole::Honored)
            }
            PolarityDomain::Justice(JusticePole::DisgracingPunishment) => {
                PolarityDomain::Justice(JusticePole::PardoningGrace)
            }
            PolarityDomain::Justice(JusticePole::PardoningGrace) => {
                PolarityDomain::Justice(JusticePole::DisgracingPunishment)
            }
        }
    }
}

impl DeterminateNegation for PolarityDomain {
    type Negated = Self;

    /// Determinate negation of any determination in the Inverted World yields
    /// its exact immanent opposite (`III.46, III.49`).
    fn determinate_negate(self) -> Self::Negated {
        self.invert()
    }
}

impl fmt::Display for PolarityDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PolarityDomain::Taste(TastePole::Sweet) => f.write_str("Sweet"),
            PolarityDomain::Taste(TastePole::Sour) => f.write_str("Sour"),
            PolarityDomain::Color(ColorPole::Black) => f.write_str("Black"),
            PolarityDomain::Color(ColorPole::White) => f.write_str("White"),
            PolarityDomain::Magnetism(MagneticPole::North) => f.write_str("North Magnetic Pole"),
            PolarityDomain::Magnetism(MagneticPole::South) => f.write_str("South Magnetic Pole"),
            PolarityDomain::VoltaicElectricity(ElectrodePole::Oxygen) => {
                f.write_str("Oxygen Electrode Pole")
            }
            PolarityDomain::VoltaicElectricity(ElectrodePole::Hydrogen) => {
                f.write_str("Hydrogen Electrode Pole")
            }
            PolarityDomain::Justice(JusticePole::PrimitiveRevenge) => {
                f.write_str("Primitive Revenge")
            }
            PolarityDomain::Justice(JusticePole::SelfDestruction) => f.write_str("Self-Destruction"),
            PolarityDomain::Justice(JusticePole::Honored) => f.write_str("Honored"),
            PolarityDomain::Justice(JusticePole::Despised) => f.write_str("Despised"),
            PolarityDomain::Justice(JusticePole::DisgracingPunishment) => {
                f.write_str("Disgracing Punishment")
            }
            PolarityDomain::Justice(JusticePole::PardoningGrace) => {
                f.write_str("Pardoning Grace (Reconciled Honor)")
            }
        }
    }
}

/// **The Second Law of the Supersensuous** (`III.43–44 [M111]`):
/// *"Unlike becomes like, and like becomes unlike"* — self-repulsion of the
/// homogeneous and self-attraction of the nonhomogeneous ("the constancy of the
/// inconstant").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecondSupersensuousLaw {
    pub maxim: &'static str,
}

impl Default for SecondSupersensuousLaw {
    fn default() -> Self {
        Self {
            maxim: "Unlike becomes like, and like becomes unlike (self-repulsion of the homogeneous, self-attraction of the nonhomogeneous)",
        }
    }
}

impl SecondSupersensuousLaw {
    /// Homogeneous sameness repels itself into an internal polar opposition (`III.43–44`).
    pub fn repel_homogeneous(&self, pole: PolarityDomain) -> (PolarityDomain, PolarityDomain) {
        (pole, pole.invert())
    }

    /// Nonhomogeneous opposites attract each other into their single overlapping
    /// internal difference (`III.43–44, III.50`).
    pub fn attract_nonhomogeneous(
        &self,
        a: PolarityDomain,
        b: PolarityDomain,
    ) -> Option<InternalDifference<PolarityDomain>> {
        if a.invert() == b {
            Some(InternalDifference::new(a, b))
        } else {
            None
        }
    }
}

/// **Pure Internal Difference** (*innerer Unterschied*, `III.49–50 [M114–M115]`):
/// a contrary is NOT one of two isolated items ("here" and "there"); it is
/// *"the contrary of what's contrary"*, directly containing its own opposite
/// within itself as a single self-inverting unity (*Verkehrung an sich selbst*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InternalDifference<T> {
    pub determinacy: T,
    pub immanent_opposite: T,
    /// `III.50`: the inverted world overlaps (*übergreift*) the first and contains it within itself.
    pub overlaps_first_world: bool,
    /// `III.50`: inverted in relation to itself (*die verkehrte an sich selbst*).
    pub inverted_in_itself: bool,
}

impl<T> InternalDifference<T> {
    /// Unites a determination with its immanent opposite inside a single
    /// self-inverting difference (`III.49–50`).
    pub const fn new(determinacy: T, immanent_opposite: T) -> Self {
        Self {
            determinacy,
            immanent_opposite,
            overlaps_first_world: true,
            inverted_in_itself: true,
        }
    }

    /// Self-inversion (*Verkehrung an sich selbst*): flips the internal poles
    /// without leaving the single overlapping unity!
    pub fn self_invert(self) -> Self {
        Self {
            determinacy: self.immanent_opposite,
            immanent_opposite: self.determinacy,
            overlaps_first_world: true,
            inverted_in_itself: true,
        }
    }
}

/// The **Naïve Two-World Representation** (*sinnliche Vorstellung*, `III.47–48 [M112–M114]`):
/// superficially pictures the Inverted World as a separate sensuous-like reality
/// standing outside the apparent world (e.g., a sweet thing being "really sour
/// inside", or a crime secretly having a "good intention" in another world).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaiveTwoWorldsPicture {
    pub world_one_appearance: Vec<PolarityDomain>,
    pub separate_world_two_beyond: Vec<PolarityDomain>,
    pub crime_excused_by_good_intention_beyond: bool,
}

impl NaiveTwoWorldsPicture {
    /// Constructs the superficial two-world doubling for all seven examples of `III.46–47`.
    pub fn from_canonical_inversions() -> Self {
        let world_one = PolarityDomain::ALL_FIRST_WORLD_POLES.to_vec();
        let world_two = world_one.iter().copied().map(PolarityDomain::invert).collect();
        Self {
            world_one_appearance: world_one,
            separate_world_two_beyond: world_two,
            crime_excused_by_good_intention_beyond: true,
        }
    }

    /// Refutes the naïve two-world representation (`III.48–50 [M113–M115]`):
    /// 1. Separate sensuous-like doubling merely replicates actual determinations
    ///    already present *in this very world* (sour things, magnetic north poles,
    ///    oxygen electrodes in a voltaic pile).
    /// 2. Good intention in another world fails because *"the truth of intent is
    ///    the act itself"*; actual punishment achieves real self-inversion,
    ///    reconciling the law so it returns to serene validity (`III.48`).
    /// 3. Both worlds collapse into a single overlapping [`SelfInvertingUnity`]!
    pub fn refute_into_self_inversion(self) -> SelfInvertingUnity {
        let internal_differences: Vec<InternalDifference<PolarityDomain>> = self
            .world_one_appearance
            .into_iter()
            .zip(self.separate_world_two_beyond)
            .map(|(a, b)| InternalDifference::new(a, b))
            .collect();

        SelfInvertingUnity {
            internal_differences,
            separate_substrates_eliminated: true,
            truth_of_intent_is_act: true,
            actual_punishment_reconciles_law: true,
            overlaps_and_contains_first_world: true,
        }
    }
}

impl DeterminateNegation for NaiveTwoWorldsPicture {
    type Negated = SelfInvertingUnity;

    fn determinate_negate(self) -> Self::Negated {
        self.refute_into_self_inversion()
    }
}

/// Result of refuting the naïve two-world picture (`III.48–50`):
/// a single self-inverting world overlapping and containing the first within itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfInvertingUnity {
    pub internal_differences: Vec<InternalDifference<PolarityDomain>>,
    pub separate_substrates_eliminated: bool,
    pub truth_of_intent_is_act: bool,
    pub actual_punishment_reconciles_law: bool,
    pub overlaps_and_contains_first_world: bool,
}

/// Verification of `III.51 [M114–M115]`'s three clauses `(a)`, `(b)`, `(c)`:
/// through Infinity (internal difference), Law finally attains the immanent
/// necessity that Gravity, Motion, and Electricity lacked in Section 4!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfiniteLawNecessity {
    /// `(a)` Law's simplicity is self-repelling homogeneity; simple force is
    /// self-dualizing and through this infinity *is* law.
    pub clause_a_self_dualizing_simplicity: bool,
    /// `(b)` Absent internal difference, space/time, distance/velocity, gravity,
    /// and electricity remain indifferent to one another.
    pub clause_b_indifference_diagnosed: bool,
    /// `(c)` Conceived as internally at variance, factors animate one another like
    /// `+` and `-`, affirming their nonbeing and annulling themselves into a single unity.
    pub clause_c_mutual_animation_in_unity: bool,
    pub law_reconciled_with_appearance: AnUndFuerSich<String>,
}

impl InfiniteLawNecessity {
    /// Establishes immanent necessity of law via internal difference (`III.51`).
    pub fn establish(unity: &SelfInvertingUnity) -> Self {
        let ready = unity.overlaps_and_contains_first_world && unity.separate_substrates_eliminated;
        Self {
            clause_a_self_dualizing_simplicity: ready,
            clause_b_indifference_diagnosed: true,
            clause_c_mutual_animation_in_unity: ready,
            law_reconciled_with_appearance: AnUndFuerSich::new(
                "Law attains immanent necessity through Infinity: every factor is the contrary of itself within one unity (III.51)"
                    .to_string(),
            ),
        }
    }
}

/// Immanent contradiction of the **Inverted World** pictured as two separate
/// realities (`III.47–50`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwoWorldsContradiction {
    pub separates_into_two_sensuous_substrates: bool,
    pub collapses_into_single_self_inversion: bool,
    pub summary: String,
}

impl fmt::Display for TwoWorldsContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.summary)
    }
}

/// Understanding's certainty in Section 5 (`III.45–47`):
/// the second supersensuous world stands externally opposite the first, flipping
/// every quality, pole, and moral judgment in a separate behind-the-scenes realm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvertedWorldCertainty {
    pub claim: &'static str,
    pub inversion_count: usize,
}

/// **Shape 5 of Chapter III**: The Inverted World (*verkehrte Welt*,
/// `III.43–51`, `[M111–M115]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvertedWorld {
    pub perceptual_truth: Moment<UnconditionedUniversal>,
    pub tautological_explanation: Moment<Explanation>,
    pub flux_truth: PureFluxTruth,
    pub second_law: SecondSupersensuousLaw,
    pub naive_two_worlds: NaiveTwoWorldsPicture,
    pub certainty_view: InvertedWorldCertainty,
}

impl InvertedWorld {
    /// Enters the Inverted World from Section 4's pure flux (`III.42–46`).
    pub fn from_pure_flux(
        perceptual_truth: Moment<UnconditionedUniversal>,
        tautological_explanation: Moment<Explanation>,
        flux_truth: PureFluxTruth,
    ) -> Self {
        let naive_two_worlds = NaiveTwoWorldsPicture::from_canonical_inversions();
        let inversion_count = naive_two_worlds.world_one_appearance.len();
        Self {
            perceptual_truth,
            tautological_explanation,
            flux_truth,
            second_law: SecondSupersensuousLaw::default(),
            naive_two_worlds,
            certainty_view: InvertedWorldCertainty {
                claim: "A second supersensuous world stands separately outside the first, inverting every sweet/sour, black/white, magnetic, electric, and legal determination",
                inversion_count,
            },
        }
    }
}

impl ShapeOfConsciousness for InvertedWorld {
    const NAME: &'static str = "The Inverted World (verkehrte Welt)";
    const CITATION: Citation = CITATION;

    type Certainty = InvertedWorldCertainty;
    type Truth = InfiniteLawNecessity;
    type Contradiction = TwoWorldsContradiction;
    type Next = Infinity;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_view
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let pairs_inverted = self
            .naive_two_worlds
            .world_one_appearance
            .iter()
            .zip(&self.naive_two_worlds.separate_world_two_beyond)
            .all(|(a, b)| a.invert() == *b);

        Comparison::Contradiction(TwoWorldsContradiction {
            separates_into_two_sensuous_substrates: self
                .naive_two_worlds
                .crime_excused_by_good_intention_beyond,
            collapses_into_single_self_inversion: pairs_inverted,
            summary: "Picturing the inverted world as a separate substrate reverts to sensuous \
                      representation (sour, black, north pole, oxygen pole are already actual here, \
                      and actual punishment—not secret good intention—reconciles crime, III.48). \
                      In truth the inverted world overlaps the first and contains it within itself \
                      as self-inversion (Verkehrung an sich selbst) — pure Internal Difference / Infinity (III.49–51)."
                .to_string(),
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let diag = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => unreachable!("Naïve two-worlds picture always self-sublates"),
        };

        let sample_pairs: Vec<String> = self
            .naive_two_worlds
            .world_one_appearance
            .iter()
            .zip(&self.naive_two_worlds.separate_world_two_beyond)
            .map(|(a, b)| format!("{a} <-> {b}"))
            .collect();

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 43, 46, 111, 112),
            TransitionKind::Inversion,
            Self::NAME,
            self.second_law.maxim,
            format!(
                "First calm realm of laws inverted into its exact opposite across {} domains: [{}]",
                sample_pairs.len(),
                sample_pairs.join("; ")
            ),
            "Second supersensuous world established as 'constancy of the inconstant'",
        );

        let self_inverting_unity = self.naive_two_worlds.determinate_negate();
        let law_necessity = InfiniteLawNecessity::establish(&self_inverting_unity);

        trace.record(
            Citation::new(BookPart::Ch3ForceAndUnderstanding, 47, 51, 113, 115),
            TransitionKind::Sublation,
            "Refutation of Two Separate Worlds -> Self-Inversion & Internal Difference",
            self.certainty_view.claim,
            diag.to_string(),
            law_necessity.law_reconciled_with_appearance.actual().clone(),
        );

        Infinity::from_inverted_world(
            self.perceptual_truth,
            Moment::preserve("SelfInvertingUnity", self_inverting_unity),
            law_necessity,
        )
    }
}

impl Sublate<Infinity> for InvertedWorld {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> Infinity {
        self.experience(trace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverted_world_flips_all_seven_canonical_polarities_involutively() {
        assert_eq!(
            PolarityDomain::Taste(TastePole::Sweet).invert(),
            PolarityDomain::Taste(TastePole::Sour)
        );
        assert_eq!(
            PolarityDomain::Color(ColorPole::Black).invert(),
            PolarityDomain::Color(ColorPole::White)
        );
        assert_eq!(
            PolarityDomain::Magnetism(MagneticPole::North).invert(),
            PolarityDomain::Magnetism(MagneticPole::South)
        );
        assert_eq!(
            PolarityDomain::VoltaicElectricity(ElectrodePole::Oxygen).invert(),
            PolarityDomain::VoltaicElectricity(ElectrodePole::Hydrogen)
        );
        assert_eq!(
            PolarityDomain::Justice(JusticePole::PrimitiveRevenge).invert(),
            PolarityDomain::Justice(JusticePole::SelfDestruction)
        );
        assert_eq!(
            PolarityDomain::Justice(JusticePole::Honored).invert(),
            PolarityDomain::Justice(JusticePole::Despised)
        );
        assert_eq!(
            PolarityDomain::Justice(JusticePole::DisgracingPunishment).invert(),
            PolarityDomain::Justice(JusticePole::PardoningGrace)
        );

        for pole in PolarityDomain::ALL_FIRST_WORLD_POLES {
            assert_eq!(pole.determinate_negate().determinate_negate(), pole);
        }
    }

    #[test]
    fn naive_two_worlds_refutes_into_overlapping_self_inversion_and_infinite_law_necessity() {
        let naive = NaiveTwoWorldsPicture::from_canonical_inversions();
        let unity = naive.refute_into_self_inversion();

        assert!(unity.separate_substrates_eliminated);
        assert!(unity.truth_of_intent_is_act);
        assert!(unity.actual_punishment_reconciles_law);
        assert!(unity.overlaps_and_contains_first_world);
        assert_eq!(unity.internal_differences.len(), 7);

        let law_nec = InfiniteLawNecessity::establish(&unity);
        assert!(law_nec.clause_a_self_dualizing_simplicity);
        assert!(law_nec.clause_b_indifference_diagnosed);
        assert!(law_nec.clause_c_mutual_animation_in_unity);

        // Self-inversion preserves overlap while exchanging poles inside one unity.
        let diff = InternalDifference::new(MagneticPole::North, MagneticPole::South);
        let flipped = diff.self_invert();
        assert_eq!(flipped.determinacy, MagneticPole::South);
        assert_eq!(flipped.immanent_opposite, MagneticPole::North);
        assert!(flipped.overlaps_first_world && flipped.inverted_in_itself);
    }
}

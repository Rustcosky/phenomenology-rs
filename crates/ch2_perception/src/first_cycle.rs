//! # First Cycle of Perceptual Experience and Deception (*Täuschung*) (`II.¶10–11`, `[M83–M84]`)
//!
//! Attempting to practice **pure apprehending** (*reines Auffassen*) of the
//! self-same Thing, consciousness unpacks the contradictions already implicit in
//! the Thing's constitution (`II.¶10`, `[M83]`). Every time a dissimilarity
//! emerges, consciousness clings to the object's self-sameness and blames
//! *itself* for **deception / illusoriness** (*Täuschung*), successively revising
//! its apprehension through five collapsing stages (`II.¶11`, `[M83–M84]`):
//!
//! 1. [`ApprehendedAsOne`]: apprehends the object sheerly as **One** (*Eins*) →
//!    discovers a property is *universal*, extending beyond singularity → blames
//!    itself and reinterprets the object as a **Community**.
//! 2. [`ApprehendedAsCommunity`]: apprehends the object as a **Community /
//!    Continuum** (*Gemeinschaft*) → discovers each property is *specific*
//!    (*bestimmt*), contrary to and incompatible with others → blames itself and
//!    disrupts the continuum into an **Exclusive One**.
//! 3. [`ApprehendedAsExclusiveOne`]: apprehends the object as an **Exclusive One**
//!    (*ausschließendes Eins*) → discovers multiple properties within it that do
//!    not affect one another → blames itself and reinterprets it as an
//!    all-inclusive **Common Medium** (`Also`).
//! 4. [`ApprehendedAsCommonMedium`]: apprehends the object as a **Common Medium**
//!    in which properties subsist on their own while excluding others → each
//!    subsists alone, collapsing the object into an **Isolated Property**.
//! 5. [`RelapseToSensuousBeing`]: an isolated property neither inheres in a `One`
//!    nor relates to other properties, losing all negativity and regressing into
//!    bare **sensuous being** (*sinnliches Sein*) and mere **meaning** (*Meinen* —
//!    Sense-Certainty!) → consciousness **involutes / reflects into itself**,
//!    only to be thrown back into perception with a new awareness of its own
//!    self-reflection (`II.¶12`, `[M84–M85]`).

use std::fmt;

use dialectic::{
    BookPart, Citation, Comparison, MediatedUniversalThis, Moment, PhenomenologicalTrace,
    ShapeOfConsciousness, TransitionKind,
};

use crate::second_cycle::SelfReflectivePerception;
use crate::thing::{PerceptualPrinciple, Property, Thing};

/// Citation for the first experiential cycle of Perception (`II.¶10–11`, `[M83–M84]`).
pub const FIRST_CYCLE_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 10, 11, 83, 84);

/// Citation specifically for the five-step collapsing movement (`II.¶11`, `[M83–M84]`).
pub const FIRST_CYCLE_STEPS_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 11, 11, 83, 84);

/// Record of consciousness blaming *itself* for perceptual deception (*Täuschung*)
/// across the first cycle (`II.¶9, 11`, `[M82–M84]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeceptionBlame {
    pub rejected_apprehension: &'static str,
    pub revised_apprehension: &'static str,
    pub reason: String,
}

/// Accumulated log of self-blaming corrections throughout the first cycle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeceptionBlameLog {
    pub entries: Vec<DeceptionBlame>,
}

impl DeceptionBlameLog {
    /// Logs a moment in which consciousness attributes untruth to its own apprehension
    /// to preserve the object's self-sameness.
    pub fn record_self_blame(
        &mut self,
        rejected_apprehension: &'static str,
        revised_apprehension: &'static str,
        reason: impl Into<String>,
    ) {
        self.entries.push(DeceptionBlame {
            rejected_apprehension,
            revised_apprehension,
            reason: reason.into(),
        });
    }

    /// Number of self-blaming reversals suffered during pure apprehension.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no deception blames have been logged.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The specific immanent contradictions unfolding across the five stages of the
/// First Cycle (`II.¶11`, `[M83–M84]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirstCycleContradiction {
    /// Step 1 (`One` -> `Community`): the property perceived within the `One` is
    /// *universal*, extending beyond bare singularity.
    UniversalPropertyExceedsSingularity { property_name: String },
    /// Step 2 (`Community` -> `Exclusive One`): the property is *specific*,
    /// contrary to and excluding other properties, disrupting any smooth continuum.
    SpecificPropertyDisruptsContinuum {
        property_name: String,
        excluded_contrary: String,
    },
    /// Step 3 (`Exclusive One` -> `Common Medium`): within the discrete `One`,
    /// multiple properties coexist without affecting one another.
    IndifferentPropertiesCoexistInOne {
        first_property: String,
        second_property: String,
    },
    /// Step 4 (`Common Medium` -> `Isolated Property`): since each property subsists
    /// on its own and excludes others, the object ceases to be a universal medium
    /// and collapses into an isolated property.
    MediumDissolvesIntoIsolatedProperty { isolated_property: String },
    /// Step 5 (`Isolated Property` -> `Sensuous Being` / `Meaning` -> `Perception`):
    /// stripped of both `One` and negative contrast, the isolated property becomes
    /// bare sensuous being, reducing consciousness to Sense-Certainty's `Meinen`,
    /// which immediately mutates back into perception.
    SensuousMeaningMutatesBackIntoPerception { bare_sensuous_content: String },
}

impl fmt::Display for FirstCycleContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FirstCycleContradiction::UniversalPropertyExceedsSingularity { property_name } => {
                write!(
                    f,
                    "Property '{property_name}' is universal and extends beyond singularity, refuting sheer One."
                )
            }
            FirstCycleContradiction::SpecificPropertyDisruptsContinuum {
                property_name,
                excluded_contrary,
            } => write!(
                f,
                "Property '{property_name}' is specific and excludes '{excluded_contrary}', disrupting the indifferent community/continuum."
            ),
            FirstCycleContradiction::IndifferentPropertiesCoexistInOne {
                first_property,
                second_property,
            } => write!(
                f,
                "Properties '{first_property}' and '{second_property}' coexist without affecting each other inside the discrete One."
            ),
            FirstCycleContradiction::MediumDissolvesIntoIsolatedProperty { isolated_property } => {
                write!(
                    f,
                    "Each property subsists on its own and excludes others, dissolving the common medium into the isolated property '{isolated_property}'."
                )
            }
            FirstCycleContradiction::SensuousMeaningMutatesBackIntoPerception {
                bare_sensuous_content,
            } => write!(
                f,
                "Isolated '{bare_sensuous_content}' loses negativity and relapses into bare sensuous being / mere meaning (Meinen), which mutates back into perception."
            ),
        }
    }
}

/// **First Cycle, Stage 1 (`II.¶10–11`, `[M83]`)**: Consciousness apprehends the
/// Thing sheerly as a singular **`One`** (*Eins*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprehendedAsOne {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub certainty_claim: &'static str,
    pub blame_log: DeceptionBlameLog,
}

impl ApprehendedAsOne {
    /// Begins the first cycle of perceptual experience from the established
    /// [`PerceptualPrinciple`] (`II.¶9–10`, `[M82–M83]`).
    pub fn begin(principle: PerceptualPrinciple) -> Self {
        Self {
            sense_truth: principle.sense_truth,
            thing: principle.thing.into_inner(),
            certainty_claim: "The object apprehended purely is sheerly One (Eins).",
            blame_log: DeceptionBlameLog::default(),
        }
    }
}

impl ShapeOfConsciousness for ApprehendedAsOne {
    const NAME: &'static str = "Perception — First Cycle (1/5): Apprehended as One";
    const CITATION: Citation = FIRST_CYCLE_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = FirstCycleContradiction;
    type Next = ApprehendedAsCommunity;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if let Some(universal_prop) = self.thing.properties.iter().find(|p| p.is_universal) {
            Comparison::Contradiction(
                FirstCycleContradiction::UniversalPropertyExceedsSingularity {
                    property_name: universal_prop.name.clone(),
                },
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => FirstCycleContradiction::UniversalPropertyExceedsSingularity {
                property_name: "universal property".to_string(),
            },
        };

        self.blame_log.record_self_blame(
            "One (Eins)",
            "Community / Continuum (Gemeinschaft)",
            contradiction.to_string(),
        );

        trace.record(
            FIRST_CYCLE_STEPS_CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "Consciousness blames its own apprehension (Täuschung) and reinterprets the object as a Community (Gemeinschaft).",
        );

        ApprehendedAsCommunity {
            sense_truth: self.sense_truth,
            thing: self.thing,
            certainty_claim: "The object is a Community / Continuum (Gemeinschaft) of it and its universal properties.",
            blame_log: self.blame_log,
        }
    }
}

/// **First Cycle, Stage 2 (`II.¶11`, `[M83]`)**: Having blamed itself for taking
/// the object as a bare `One`, consciousness reinterprets it as a generic
/// **`Community`** (*Gemeinschaft*) or **`Continuum`**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprehendedAsCommunity {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub certainty_claim: &'static str,
    pub blame_log: DeceptionBlameLog,
}

impl ShapeOfConsciousness for ApprehendedAsCommunity {
    const NAME: &'static str = "Perception — First Cycle (2/5): Apprehended as Community";
    const CITATION: Citation = FIRST_CYCLE_STEPS_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = FirstCycleContradiction;
    type Next = ApprehendedAsExclusiveOne;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if let Some(specific_prop) = self.thing.properties.iter().find(|p| p.is_specific()) {
            Comparison::Contradiction(FirstCycleContradiction::SpecificPropertyDisruptsContinuum {
                property_name: specific_prop.name.clone(),
                excluded_contrary: specific_prop.contrary.clone(),
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => FirstCycleContradiction::SpecificPropertyDisruptsContinuum {
                property_name: "specific property".to_string(),
                excluded_contrary: "contrary".to_string(),
            },
        };

        self.blame_log.record_self_blame(
            "Community / Continuum (Gemeinschaft)",
            "Exclusive One (ausschließendes Eins)",
            contradiction.to_string(),
        );

        trace.record(
            FIRST_CYCLE_STEPS_CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "Consciousness blames itself again, disrupts the continuum, and redefines the object as an Exclusive One.",
        );

        ApprehendedAsExclusiveOne {
            sense_truth: self.sense_truth,
            thing: self.thing,
            certainty_claim: "The object is an Exclusive One (ausschließendes Eins) excluding otherness.",
            blame_log: self.blame_log,
        }
    }
}

/// **First Cycle, Stage 3 (`II.¶11`, `[M83]`)**: Consciousness disrupts the
/// continuum and apprehends the object as an **`Exclusive One`** (*ausschließendes Eins*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprehendedAsExclusiveOne {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub certainty_claim: &'static str,
    pub blame_log: DeceptionBlameLog,
}

impl ShapeOfConsciousness for ApprehendedAsExclusiveOne {
    const NAME: &'static str = "Perception — First Cycle (3/5): Apprehended as Exclusive One";
    const CITATION: Citation = FIRST_CYCLE_STEPS_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = FirstCycleContradiction;
    type Next = ApprehendedAsCommonMedium;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        for (i, left) in self.thing.properties.iter().enumerate() {
            for right in &self.thing.properties[i + 1..] {
                if left.coexists_indifferently_with(right) {
                    return Comparison::Contradiction(
                        FirstCycleContradiction::IndifferentPropertiesCoexistInOne {
                            first_property: left.name.clone(),
                            second_property: right.name.clone(),
                        },
                    );
                }
            }
        }
        Comparison::Corresponds
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                FirstCycleContradiction::IndifferentPropertiesCoexistInOne {
                    first_property: "white".to_string(),
                    second_property: "tangy".to_string(),
                }
            }
        };

        self.blame_log.record_self_blame(
            "Exclusive One (ausschließendes Eins)",
            "Common Medium (allgemeines Medium / Also)",
            contradiction.to_string(),
        );

        trace.record(
            FIRST_CYCLE_STEPS_CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "Consciousness blames itself once more and takes the object as an all-inclusive Common Medium (Also).",
        );

        ApprehendedAsCommonMedium {
            sense_truth: self.sense_truth,
            thing: self.thing,
            certainty_claim: "The object is an all-inclusive Common Medium (Also) sustaining independent sensuous universals.",
            blame_log: self.blame_log,
        }
    }
}

/// **First Cycle, Stage 4 (`II.¶11`, `[M83]`)**: Consciousness takes the object
/// as an all-inclusive **`Common Medium`** (`Also`) in which several properties
/// subsist independently while, as specific, excluding others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprehendedAsCommonMedium {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub certainty_claim: &'static str,
    pub blame_log: DeceptionBlameLog,
}

impl ShapeOfConsciousness for ApprehendedAsCommonMedium {
    const NAME: &'static str = "Perception — First Cycle (4/5): Apprehended as Common Medium";
    const CITATION: Citation = FIRST_CYCLE_STEPS_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = FirstCycleContradiction;
    type Next = RelapseToSensuousBeing;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if let Some(first_prop) = self.thing.properties.first()
            && first_prop.is_specific()
        {
            return Comparison::Contradiction(
                FirstCycleContradiction::MediumDissolvesIntoIsolatedProperty {
                    isolated_property: first_prop.name.clone(),
                },
            );
        }
        Comparison::Corresponds
    }

    fn experience(mut self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let isolated = self
            .thing
            .properties
            .first()
            .cloned()
            .unwrap_or_else(|| Property::new("white", "black", crate::thing::SenseModality::Sight));

        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                FirstCycleContradiction::MediumDissolvesIntoIsolatedProperty {
                    isolated_property: isolated.name.clone(),
                }
            }
        };

        self.blame_log.record_self_blame(
            "Common Medium (Also)",
            "Isolated Property -> Bare Sensuous Being",
            contradiction.to_string(),
        );

        trace.record(
            FIRST_CYCLE_STEPS_CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "The universal medium collapses into an isolated property stripped of inherence and relationality.",
        );

        RelapseToSensuousBeing {
            sense_truth: self.sense_truth,
            thing: self.thing,
            isolated_content: isolated.name,
            inheres_in_one: false,
            relates_to_other_properties: false,
            certainty_claim: "What is true is a single isolated property by itself (bare sensuous being / Meinen).",
            blame_log: self.blame_log,
        }
    }
}

/// **First Cycle, Stage 5 (`II.¶11`, `[M83–M84]`)**: The **isolated property**
/// (*einzelne Eigenschaft*) neither inheres in a `One` nor stands in relation
/// to other properties, losing all negativity and collapsing into bare **sensuous
/// being** (*sinnliches Sein*), reducing perceiving consciousness back to
/// Sense-Certainty's mere **meaning** (*Meinen*) and forcing it to **involute /
/// reflect into itself** (*in sich zurückgegangen*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelapseToSensuousBeing {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing: Thing,
    pub isolated_content: String,
    pub inheres_in_one: bool,
    pub relates_to_other_properties: bool,
    pub certainty_claim: &'static str,
    pub blame_log: DeceptionBlameLog,
}

impl RelapseToSensuousBeing {
    /// Returns `true` only if the isolated determination retains negativity —
    /// which is `false` once torn from both the `One` and contrasting properties (`II.¶11`, `[M84]`).
    pub fn retains_negativity(&self) -> bool {
        self.inheres_in_one || self.relates_to_other_properties
    }
}

impl ShapeOfConsciousness for RelapseToSensuousBeing {
    const NAME: &'static str =
        "Perception — First Cycle (5/5): Relapse into Sensuous Being & Involution";
    const CITATION: Citation = FIRST_CYCLE_STEPS_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = FirstCycleContradiction;
    type Next = SelfReflectivePerception;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if !self.retains_negativity() {
            Comparison::Contradiction(
                FirstCycleContradiction::SensuousMeaningMutatesBackIntoPerception {
                    bare_sensuous_content: self.isolated_content.clone(),
                },
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                FirstCycleContradiction::SensuousMeaningMutatesBackIntoPerception {
                    bare_sensuous_content: self.isolated_content.clone(),
                }
            }
        };

        trace.record(
            FIRST_CYCLE_STEPS_CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "Thrown back into perception, consciousness now knows that perceiving necessarily reflects into itself rather than remaining pure apprehension.",
        );

        SelfReflectivePerception::from_first_cycle(
            self.sense_truth,
            self.thing,
            Moment::preserve("FirstCycleDeceptionBlames", self.blame_log),
        )
    }
}

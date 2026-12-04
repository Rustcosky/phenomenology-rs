//! # Third Cycle: Splitting the Thing Against Other Things (`Für sich` vs `Für anderes`, `Essential` vs `Unessential`) (`II.¶17–23`, `[M87–M89]`)
//!
//! Having learned in Cycle 2 that both `One` and `Also` belong to the Thing itself,
//! consciousness hands the entire dynamic over to the object (`II.¶17`, `[M87–M88]`).
//! The Thing is now both **being-for-itself** (*Fürsichsein* — self-related,
//! reflected into itself) and **being-for-other** (*Sein-für-Anderes* — relating
//! to otherness). To avoid placing this contradiction inside a single Thing,
//! consciousness splits the contradiction across **different things** (*verschiedene
//! Dinge*), distinguishing each thing's **"essential character"** from its
//! **"necessary yet unessential"** internal manifold via a **dual `"insofar"` of
//! unequal import** (`II.¶18`, `[M88]`).
//!
//! This final perceptual refuge collapses through three devastating steps:
//!
//! 1. **Undone by Its Own Essential Property (`II.¶19`, `[M88–M89]`)**: A thing is
//!    independent (`für sich`) only by *not* relating to other things; yet the very
//!    "essential character" that defines it uniquely *is* its negative contrast and
//!    interconnection with *other* things — so it is undone by its own essential
//!    property (*durch seine wesentliche Eigenschaft zugrunde geht*).
//! 2. **Self-Sublating Absolute Negation & Sheerly Verbal Split (`II.¶20–21`, `[M89]`)**:
//!    Absolute negation relating solely to itself is *self-sublative*, placing the
//!    thing's essence in another; meanwhile, claiming an internal diversity that is
//!    *"necessary yet unessential"* is sheerly verbal (*nur in den Worten*) and
//!    self-nullifying.
//! 3. **Collapse of the Last `"Insofar"` & Unconditioned Universality (`II.¶22–23`, `[M89]`)**:
//!    In **one and the same respect**, the object is self-related *insofar as* it is
//!    relative to otherness, and relative to otherness *insofar as* it is self-related
//!    (`SpeculativeProposition` recoil!). Conditioned sensuous universality sublates
//!    into **unconditioned, absolute universality** (*unbedingte absolute
//!    Allgemeinheit*), opening the threshold to **Understanding** (*Verstand*).

use std::fmt;

use dialectic::{
    AnUndFuerSich, BookPart, Citation, Comparison, FuerAnderes, FuerSich, MediatedUniversalThis,
    Moment, PhenomenologicalTrace, ShapeOfConsciousness, SpeculativeProposition, TransitionKind,
};

use crate::common_sense_critique::SoundCommonSense;
use crate::second_cycle::InsofarGuard;
use crate::thing::{Property, SenseModality, Thing};

/// Citation for splitting the contradiction across different things (`II.¶17–18`, `[M87–M88]`).
pub const SPLIT_DIFFERENT_THINGS_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 17, 18, 87, 88);

/// Citation for the collapse of Essential vs Unessential and self-sublating negation (`II.¶19–21`, `[M88–M89]`).
pub const ESSENTIAL_SPLIT_COLLAPSE_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 19, 21, 88, 89);

/// Citation for the collapse of the last `"insofar"` and emergence of unconditioned universality (`II.¶22–23`, `[M89]`).
pub const COLLAPSED_INSOFAR_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 22, 23, 89, 89);

/// Consciousness's attempted ranking of properties within a Thing (`II.¶18, 21`, `[M88–M89]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EssentialityStatus {
    /// The "simple specificity" defining the thing's *essential character* (*wesentlicher Charakter*)
    /// differentiating it from other things.
    EssentialCharacter,
    /// The further internal complexity that is admitted to be *necessary* and
    /// indispensable to the thing, yet dismissed as *"unessential"* (*unwesentlich doch notwendig*).
    NecessaryYetUnessential,
}

/// A property tagged with perceptual consciousness's unequal valuation (`II.¶18, 21`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValuedProperty {
    pub property: Property,
    pub status: EssentialityStatus,
    pub is_necessary: bool,
    pub is_essential: bool,
}

impl ValuedProperty {
    /// Marks a property as the Thing's allegedly simple essential character.
    pub fn essential(property: Property) -> Self {
        Self {
            property,
            status: EssentialityStatus::EssentialCharacter,
            is_necessary: true,
            is_essential: true,
        }
    }

    /// Marks an integral property as "necessary yet unessential" — Hegel's target
    /// of sheerly verbal contradiction (`II.¶21`, `[M89]`).
    pub fn necessary_yet_unessential(property: Property) -> Self {
        Self {
            property,
            status: EssentialityStatus::NecessaryYetUnessential,
            is_necessary: true,
            is_essential: false,
        }
    }

    /// Detects the self-nullifying verbal contradiction (`II.¶21`, `[M89]`):
    /// *"anything unessential that's nonetheless allegedly necessary is self-sublative."*
    pub fn is_verbally_self_nullifying(&self) -> bool {
        self.is_necessary && !self.is_essential
    }
}

/// The **dual `"insofar"` of unequal import** (*doppeltes Insofern von ungleichem Werte*,
/// `II.¶18`, `[M88]`): claims that contrariety arises only *vis-à-vis* external things
/// while internal multiplicity remains "unessential."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualInsofarOfUnequalImport {
    pub outward_contrariety_clause: String,
    pub inward_unessential_clause: String,
}

/// Contradictions emerging across the Third Cycle (`II.¶17–23`, `[M87–M89]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThirdCycleContradiction {
    /// `II.¶17–18`: Splitting the contradiction across different things forces each
    /// thing to contain both a differentiating essential character and a necessary
    /// internal manifold, requiring an unequal dual `"insofar"`.
    ContrarietyReentersEachSeparateThing {
        thing_name: String,
        other_thing_name: String,
    },
    /// `II.¶19–21`: The thing is undone by its own essential property (since that
    /// very property *is* its relation to other things), absolute negation
    /// self-sublates, and "necessary yet unessential" is sheerly verbal.
    UndoneByOwnEssentialPropertyAndVerbalSplit {
        essential_property: String,
        opposed_other_property: String,
        verbal_contradiction_count: usize,
    },
    /// `II.¶22–23`: The last `"insofar"` collapses — `für sich` and `für anderes`
    /// coincide in *one and the same respect*, sublating conditioned sensuous
    /// universality into unconditioned absolute universality.
    SelfRelationAndOtherRelationCoincide {
        speculative_formula: String,
    },
}

impl fmt::Display for ThirdCycleContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThirdCycleContradiction::ContrarietyReentersEachSeparateThing {
                thing_name,
                other_thing_name,
            } => write!(
                f,
                "Splitting unity and diversity between '{thing_name}' and '{other_thing_name}' still leaves immanent differentness inside '{thing_name}'."
            ),
            ThirdCycleContradiction::UndoneByOwnEssentialPropertyAndVerbalSplit {
                essential_property,
                opposed_other_property,
                verbal_contradiction_count,
            } => write!(
                f,
                "Essential character '{essential_property}' defines the thing solely via negative relation to '{opposed_other_property}' (undoing its independence / self-sublating absolute negation), while {verbal_contradiction_count} 'necessary yet unessential' properties are sheerly verbal."
            ),
            ThirdCycleContradiction::SelfRelationAndOtherRelationCoincide {
                speculative_formula,
            } => write!(
                f,
                "The last 'insofar' collapses: {speculative_formula}; conditioned sensuous universality sublates into unconditioned universality."
            ),
        }
    }
}

/// **Third Cycle, Stage 1 (`II.¶17–18`, `[M87–M88]`)**: Consciousness splits the
/// contradiction of `One` (`für sich`) vs `Also` (`für anderes`) across **different
/// things** (*verschiedene Dinge*), attempting to keep otherness outside the
/// self-same Thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitAcrossDifferentThings {
    pub sense_truth: Moment<MediatedUniversalThis>,
    /// The Thing affirmed as existing in relation to itself (*für sich*).
    pub self_thing: FuerSich<Thing>,
    /// External contrasting things (*für anderes*) blamed for disrupting oneness (e.g., *sugar* / *charcoal*).
    pub other_things: Vec<FuerAnderes<Thing>>,
    pub prior_insofar: Moment<InsofarGuard>,
    pub certainty_claim: &'static str,
}

impl SplitAcrossDifferentThings {
    /// Constructs `SplitAcrossDifferentThings` at the close of Cycle 2 (`II.¶17`, `[M87–M88]`),
    /// setting Hegel's *salt* over against contrasting things (*sweet spherical sugar*, *black charcoal*).
    pub fn from_second_cycle(
        sense_truth: Moment<MediatedUniversalThis>,
        salt: Thing,
        prior_insofar: Moment<InsofarGuard>,
    ) -> Self {
        let sugar = Thing::contrasting_thing(
            "sugar",
            "another Here",
            vec![
                Property::new("white", "black", SenseModality::Sight),
                Property::new("sweet", "tangy", SenseModality::Taste),
                Property::new("spherical", "cubical", SenseModality::Touch),
            ],
        );
        let charcoal = Thing::contrasting_thing(
            "charcoal",
            "yet another Here",
            vec![
                Property::new("black", "white", SenseModality::Sight),
                Property::new("bitter", "sweet", SenseModality::Taste),
            ],
        );

        Self {
            sense_truth,
            self_thing: FuerSich::new(salt),
            other_things: vec![FuerAnderes::new(sugar), FuerAnderes::new(charcoal)],
            prior_insofar,
            certainty_claim: "In and of itself the Thing is self-same (für sich); disruption and otherness belong solely to different external things (für anderes).",
        }
    }
}

impl ShapeOfConsciousness for SplitAcrossDifferentThings {
    const NAME: &'static str =
        "Perception — Third Cycle (1/3): Contradiction Split Across Different Things";
    const CITATION: Citation = SPLIT_DIFFERENT_THINGS_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = ThirdCycleContradiction;
    type Next = EssentialVsUnessentialSplit;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let self_thing = self.self_thing.explicit();
        if let Some(other) = self.other_things.first() {
            // Even when separated from other things, self_thing still carries internal manifold diversity (>1 property)
            // while depending on its contrast with other_thing for distinctness!
            let has_internal_diversity = self_thing.properties.len() > 1;
            let opposes_other = other
                .mediated()
                .properties
                .iter()
                .any(|p| self_thing.excludes_property(p));

            if has_internal_diversity && opposes_other {
                return Comparison::Contradiction(
                    ThirdCycleContradiction::ContrarietyReentersEachSeparateThing {
                        thing_name: self_thing.name.clone(),
                        other_thing_name: other.mediated().name.clone(),
                    },
                );
            }
        }
        Comparison::Corresponds
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c,
            Comparison::Corresponds => {
                ThirdCycleContradiction::ContrarietyReentersEachSeparateThing {
                    thing_name: self.self_thing.explicit().name.clone(),
                    other_thing_name: "other thing".to_string(),
                }
            }
        };

        let salt = self.self_thing.into_inner();
        // Pick the defining property contrasting sharply with sugar (e.g., `tangy` vs `sweet`) as the "essential character",
        // demoting the rest (`white`, `cubical`, `specific_density`) to "necessary yet unessential" (II.¶18)!
        let essential_idx = salt
            .properties
            .iter()
            .position(|p| p.name == "tangy")
            .unwrap_or(0);

        let essential_prop = salt.properties[essential_idx].clone();
        let unessential_manifold: Vec<ValuedProperty> = salt
            .properties
            .iter()
            .enumerate()
            .filter(|(idx, _)| *idx != essential_idx)
            .map(|(_, p)| ValuedProperty::necessary_yet_unessential(p.clone()))
            .collect();

        let dual_insofar = DualInsofarOfUnequalImport {
            outward_contrariety_clause: format!(
                "Insofar as '{}' is '{}', it stands in absolute contrariety ONLY to external '{}' things.",
                salt.name, essential_prop.name, essential_prop.contrary
            ),
            inward_unessential_clause: format!(
                "Insofar as '{}' also contains {} other integral properties, that complexity is necessary yet 'unessential'.",
                salt.name,
                unessential_manifold.len()
            ),
        };

        trace.record(
            SPLIT_DIFFERENT_THINGS_CITATION,
            TransitionKind::Reversal,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            format!(
                "To shield '{}' from internal contradiction, consciousness invokes a dual 'insofar' of unequal import: '{}' is its Essential Character, while its remaining {} integral properties are deemed 'necessary yet unessential'.",
                salt.name,
                essential_prop.name,
                unessential_manifold.len()
            ),
        );

        EssentialVsUnessentialSplit {
            sense_truth: self.sense_truth,
            thing_name: salt.name.clone(),
            all_properties: salt.properties,
            essential_character: FuerSich::new(ValuedProperty::essential(essential_prop)),
            necessary_unessential_manifold: unessential_manifold,
            other_things: self.other_things,
            dual_insofar,
            certainty_claim: "Each thing has a simple 'essential character' sustaining its being-for-itself against others, while its internal complexity is necessary yet unessential.",
        }
    }
}

/// **Third Cycle, Stage 2 (`II.¶18–21`, `[M88–M89]`)**: Distinguishes the Thing's
/// **"essential character"** (*wesentlicher Charakter*) from its **"necessary yet
/// unessential"** manifold via a dual `"insofar"` of unequal import — only to see
/// the Thing **undone by its own essential property** (`II.¶19`), its **absolute
/// negation self-sublate** (`II.¶20`), and its essential/unessential split exposed
/// as **sheerly verbal** (`II.¶21`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EssentialVsUnessentialSplit {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing_name: String,
    pub all_properties: Vec<Property>,
    /// The simple specificity purported to guarantee autonomous being-for-itself (*für sich*).
    pub essential_character: FuerSich<ValuedProperty>,
    /// Integral properties labeled "necessary yet unessential" (`II.¶18, 21`).
    pub necessary_unessential_manifold: Vec<ValuedProperty>,
    /// Contrasting external things against which the essential character is defined.
    pub other_things: Vec<FuerAnderes<Thing>>,
    pub dual_insofar: DualInsofarOfUnequalImport,
    pub certainty_claim: &'static str,
}

impl EssentialVsUnessentialSplit {
    /// **Hegel's Proof 1 (`II.¶19`, `[M88–M89]`)**: Tests whether the thing's
    /// essential character actually sustains pure self-relation (`für sich`) or
    /// instead binds it essentially to *another* thing (`für anderes`).
    ///
    /// Returns the name of the opposing external property if the essential
    /// character undoes the thing's independence!
    pub fn undone_by_essential_property(&self) -> Option<String> {
        let essential = &self.essential_character.explicit().property;
        for other in &self.other_things {
            for other_prop in &other.mediated().properties {
                if essential.excludes(other_prop) {
                    return Some(format!("{} (of {})", other_prop.name, other.mediated().name));
                }
            }
        }
        None
    }

    /// **Hegel's Proof 2 (`II.¶20`, `[M89]`)**: Conceptual summary of self-sublating
    /// absolute negation — *"negation that relates in this self-to-self manner is
    /// self-sublative, tantamount to the thing having its essence in something other than it."*
    ///
    /// Consumes `FuerSich` via `relate_to_other` to demonstrate structurally that
    /// pure exclusive self-relation turns *directly* into `FuerAnderes`!
    pub fn absolute_negation_self_sublates(
        essential_for_self: FuerSich<ValuedProperty>,
        opposed_other: &str,
    ) -> FuerAnderes<String> {
        essential_for_self.relate_to_other(|vp| {
            format!(
                "Absolute negation '{}' relates solely to itself -> self-sublates into having its essence in its relation to {}",
                vp.property.name, opposed_other
            )
        })
    }

    /// **Hegel's Proof 3 (`II.¶21`, `[M89]`)**: Counts the properties trapped in
    /// the sheerly verbal contradiction *"necessary yet unessential"*.
    pub fn verbal_contradiction_count(&self) -> usize {
        self.necessary_unessential_manifold
            .iter()
            .filter(|vp| vp.is_verbally_self_nullifying())
            .count()
    }
}

impl ShapeOfConsciousness for EssentialVsUnessentialSplit {
    const NAME: &'static str =
        "Perception — Third Cycle (2/3): Essential Character vs Necessary-Yet-Unessential";
    const CITATION: Citation = ESSENTIAL_SPLIT_COLLAPSE_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = ThirdCycleContradiction;
    type Next = CollapsedInsofarUnity;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let opposed = self.undone_by_essential_property();
        let verbal_count = self.verbal_contradiction_count();

        if let Some(opposed_other_property) = opposed {
            Comparison::Contradiction(
                ThirdCycleContradiction::UndoneByOwnEssentialPropertyAndVerbalSplit {
                    essential_property: self.essential_character.explicit().property.name.clone(),
                    opposed_other_property,
                    verbal_contradiction_count: verbal_count,
                },
            )
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let opposed_other = self
            .undone_by_essential_property()
            .unwrap_or_else(|| "other things".to_string());
        let verbal_count = self.verbal_contradiction_count();
        let essential_name = self.essential_character.explicit().property.name.clone();

        let contradiction =
            ThirdCycleContradiction::UndoneByOwnEssentialPropertyAndVerbalSplit {
                essential_property: essential_name.clone(),
                opposed_other_property: opposed_other.clone(),
                verbal_contradiction_count: verbal_count,
            };

        // Demonstrate II.¶20 move: FuerSich absolute negation self-sublates directly into FuerAnderes!
        let self_relation = FuerSich::new(format!(
            "being-for-itself of '{}' via essential character '{}'",
            self.thing_name, essential_name
        ));
        let other_relation =
            Self::absolute_negation_self_sublates(self.essential_character, &opposed_other);

        let speculative_unity = SpeculativeProposition::new(
            self_relation,
            other_relation,
            "The object is self-related (für sich) insofar as it is relative to what's other than it (für anderes), and relative to what's other than it insofar as it is self-related.",
        );

        trace.record(
            ESSENTIAL_SPLIT_COLLAPSE_CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "The last 'insofar' collapses: in one and the same respect, being-for-itself IS being-for-other, and being-for-other IS being-for-itself.",
        );

        CollapsedInsofarUnity {
            sense_truth: self.sense_truth,
            thing_name: self.thing_name,
            unified_properties: self.all_properties,
            speculative_unity,
            dual_insofar_collapsed: true,
            certainty_claim: "In one and the same respect, the object is self-related (für sich) insofar as it is relative to another (für anderes), and vice versa.",
        }
    }
}

/// **Third Cycle, Stage 3 (`II.¶22–23`, `[M89]`)**: Collapse of the last
/// **`"insofar"`** (*das letzte Insofern*)!
///
/// The object is now **in one and the same respect** (*in einer und derselben
/// Rücksicht*) the opposite of itself: `FuerSich` insofar as `FuerAnderes`, and
/// `FuerAnderes` insofar as `FuerSich`. Because both extremes (`One` and `Also`)
/// exist essentially in unison, conditioned sensuous universality sublates into
/// **unconditioned, absolute universality** (*unbedingte absolute Allgemeinheit*)
/// — entering the realm of **Understanding** (*Verstand*), whose threshold is
/// first secured against the final sophistical resistance of "sound common sense"
/// (`II.¶24–28`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapsedInsofarUnity {
    pub sense_truth: Moment<MediatedUniversalThis>,
    pub thing_name: String,
    pub unified_properties: Vec<Property>,
    /// Speculative identity of `FuerSich` and `FuerAnderes` (`II.¶22`, `[M89]`).
    pub speculative_unity: SpeculativeProposition<FuerSich<String>, FuerAnderes<String>>,
    pub dual_insofar_collapsed: bool,
    pub certainty_claim: &'static str,
}

impl CollapsedInsofarUnity {
    /// Executes the speculative recoil (*Gegenstoß*) of `II.¶22` (`[M89]`):
    /// `FuerSich` recoils into `FuerAnderes` and back, comprehending both into
    /// mediated actuality (`AnUndFuerSich<String>`).
    pub fn comprehend_unconditioned_unity(self) -> (Moment<MediatedUniversalThis>, Vec<String>, AnUndFuerSich<String>) {
        let prop_names = self
            .unified_properties
            .iter()
            .map(|p| p.name.clone())
            .collect();
        let recoiled = self.speculative_unity.recoil();
        let actuality = recoiled.comprehend(|for_other, for_self| {
            for_other.sublate_into_actuality(|mediated| {
                format!(
                    "Unconditioned Universal: [{}] <-> [{}]",
                    for_self.into_inner(),
                    mediated
                )
            })
        });
        (self.sense_truth, prop_names, actuality)
    }
}

impl ShapeOfConsciousness for CollapsedInsofarUnity {
    const NAME: &'static str =
        "Perception — Third Cycle (3/3): Collapse of Last 'Insofar' & Unconditioned Universality";
    const CITATION: Citation = COLLAPSED_INSOFAR_CITATION;

    type Certainty = &'static str;
    type Truth = String;
    type Contradiction = ThirdCycleContradiction;
    type Next = SoundCommonSense;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.dual_insofar_collapsed {
            Comparison::Contradiction(
                ThirdCycleContradiction::SelfRelationAndOtherRelationCoincide {
                    speculative_formula: self.speculative_unity.sentence.to_string(),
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
                ThirdCycleContradiction::SelfRelationAndOtherRelationCoincide {
                    speculative_formula: self.speculative_unity.sentence.to_string(),
                }
            }
        };

        trace.record(
            COLLAPSED_INSOFAR_CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            self.certainty_claim,
            contradiction.to_string(),
            "Both One and Also exist essentially in unison as unconditioned absolute universality — yet perceptual 'sound common sense' makes one final sophistical stand before yielding to Understanding.",
        );

        SoundCommonSense::from_collapsed_unity(self)
    }
}

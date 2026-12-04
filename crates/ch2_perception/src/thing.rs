//! # The Perceptual Principle and the Thing of Multiple Properties (`II.¶1–9`, `[M80–M83]`)
//!
//! Immediate certainty (*sinnliche Gewißheit*) failed to grasp truth because it
//! tried to lay hold of the immediate *this*, whereas its truth turned out to be
//! the **universal** (*das Allgemeine*). **Perception** (*Wahrnehmen* — literally
//! "taking-truly") takes what is matter-of-factly existent *as universal*
//! (`II.¶1`, `[M80]`).
//!
//! Because universality is mediated by negation, the perceptual object is a
//! **thing of multiple properties** (*Ding von vielen Eigenschaften*, `II.¶3`,
//! `[M80]`). Hegel analyzes its anatomy through three interrelated moments
//! (`II.¶5–8`, `[M80–M82]`):
//!
//! 1. **Indifferent universal medium (`Also` / *Auch* / *Dingheit*)**: a simplex
//!    `Here` in which properties (e.g., **salt** being *white*, and *also tangy*,
//!    and *also cubical*, and *also having a specific density*) interpenetrate
//!    without colliding or affecting one another (`II.¶5–6`, `[M80–M81]`).
//! 2. **Exclusive negative unity (`One` / *Eins*)**: simple self-relating
//!    negation excluding contrary properties (e.g., *white* excluding *black*),
//!    specifying generic thinghood into a determinate *thing* (`II.¶7`, `[M81–M82]`).
//! 3. **Determinate properties (*Eigenschaften*)**: sensuous universals uniting
//!    immediacy and negation — *"a single point radiating into multiplicity within
//!    a sustaining medium"* (`II.¶8`, `[M82]`).
//!
//! Perceiving consciousness approaches this self-same object as **pure
//! apprehending** (*reines Auffassen*), adopting **self-sameness**
//! (*Sichselbstgleichheit*) as its criterion of truth and blaming any discovered
//! dissimilarity on its own **deception / illusoriness** (*Täuschung*, `II.¶9`,
//! `[M82–M83]`).

use std::fmt;

use dialectic::{
    AnSich, BookPart, Citation, DeterminateNegation, MediatedUniversalThis, Moment,
    PhenomenologicalTrace, Sublate, Syllogism, TransitionKind,
};

/// Citation for the emergence of the perceptual principle (`II.¶1–2`, `[M80]`).
pub const PRINCIPLE_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 1, 2, 80, 80);

/// Citation for the thing of multiple properties and the dual sense of sublation (`II.¶3–4`, `[M80]`).
pub const SUBLATED_THIS_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 3, 4, 80, 80);

/// Citation for the universal medium (`Also`) and Hegel's Salt example (`II.¶5–6`, `[M80–M81]`).
pub const SALT_MEDIUM_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 5, 6, 80, 81);

/// Citation for the exclusive `One` and completion of the Thing (`II.¶7–8`, `[M81–M82]`).
pub const THING_ANATOMY_CITATION: Citation = Citation::new(BookPart::Ch2Perception, 7, 8, 81, 82);

/// Citation for pure apprehension, self-sameness criterion, and deception (`II.¶9`, `[M82–M83]`).
pub const PURE_APPREHENSION_CITATION: Citation =
    Citation::new(BookPart::Ch2Perception, 9, 9, 82, 83);

/// The essentiality asymmetry initially posited between perceiving and perceived (`II.¶2`, `[M80]`).
///
/// Although both the universal `I` (perceiving) and the universal `object` (the
/// perceived) jointly constitute the universal essence, they relate as contraries,
/// so only one can count as essential: the simplex **object** exists whether
/// perceived or not (*essential*), whereas **perceiving** can occur or not
/// (*unessential*).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PerceptualRole {
    /// The simplex object (*das Wahrgenommene*): essential, self-same, independent of being perceived.
    EssentialObject,
    /// The variable act of perceiving (*das Wahrnehmen*): unessential, contingent, prone to deception.
    UnessentialPerceiving,
}

/// The sensory modality through which a sensuous universal property is encountered
/// (crucial in `II.¶6` and the sense-organ fragmentation of `II.¶13`, `[M85]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SenseModality {
    /// Visual modality (e.g., *white* to our eyes).
    Sight,
    /// Gustatory modality (e.g., *tangy* / *scharf* to our tongue).
    Taste,
    /// Tactile/spatial modality (e.g., *cubical* to our touch).
    Touch,
    /// Gravimetric modality (e.g., *specific density* / *bestimmte Schwere*).
    Weight,
}

impl fmt::Display for SenseModality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SenseModality::Sight => f.write_str("eyes (sight)"),
            SenseModality::Taste => f.write_str("tongue (taste)"),
            SenseModality::Touch => f.write_str("touch (shape)"),
            SenseModality::Weight => f.write_str("heft (specific density)"),
        }
    }
}

/// The immediate sensuous `This` inherited from Chapter I prior to its
/// determinate negation into a perceptual property (`II.¶4`, `[M80]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImmediateSensuousThis {
    pub raw_content: String,
    pub contrary_determination: String,
    pub modality: SenseModality,
}

/// A **sublated `this`** (*Nichtdieses*, "non-this this") — a **specific nullity**
/// (*bestimmtes Nichts*) demonstrating the true dual meaning of *Aufheben*
/// (`II.¶4`, `[M80]`):
///
/// - **Negates** (*negieren*) the immediate, unmediated singularity meant in Sense-Certainty.
/// - **Retains** (*aufbewahren*) sensuous immediacy, now elevated into the form of a universal **Property**.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SublatedThis {
    pub negated_immediacy: bool,
    pub retained_sensuous_content: String,
    pub contrary_determination: String,
    pub modality: SenseModality,
}

impl DeterminateNegation for ImmediateSensuousThis {
    type Negated = SublatedThis;

    /// Determinately negates the immediate `This` into a "non-this this" (`II.¶4`, `[M80]`):
    /// not abstract void, but the specific nullity of a content retaining sensuous immediacy.
    fn determinate_negate(self) -> Self::Negated {
        SublatedThis {
            negated_immediacy: true,
            retained_sensuous_content: self.raw_content,
            contrary_determination: self.contrary_determination,
            modality: self.modality,
        }
    }
}

impl DeterminateNegation for SublatedThis {
    type Negated = Property;

    /// Elevates the sublated sensuous `This` into a determinate universal **Property**
    /// (*Eigenschaft*, `II.¶4–5`, `[M80]`).
    fn determinate_negate(self) -> Self::Negated {
        Property {
            name: self.retained_sensuous_content,
            contrary: self.contrary_determination,
            modality: self.modality,
            is_universal: true,
        }
    }
}

/// A determinate perceptual **Property** (*Eigenschaft*, `II.¶4–8`, `[M80–M82]`):
/// sensuous universality directly uniting immediacy of being with determinate negation.
///
/// - Within the indifferent universal medium (`Also`), a property relates solely to
///   itself and does not interfere with properties of other domains (e.g., *white*
///   does not alter *cubical* or *tangy*).
/// - Within the exclusive negative unity (`One`), a property is *specific* (*bestimmt*)
///   only by excluding its contrary (e.g., *white* excludes *black*).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Property {
    /// Positive sensuous universal determination (e.g., `"white"`, `"tangy"`, `"cubical"`).
    pub name: String,
    /// The contrary determination excluded by this property's specificity (e.g., `"black"`, `"sweet"`, `"spherical"`).
    pub contrary: String,
    /// Sensory modality through which this property manifests.
    pub modality: SenseModality,
    /// Always `true` for a genuine perceptual property: extends beyond any single `This`.
    pub is_universal: bool,
}

impl Property {
    /// Constructs a determinate sensuous universal property.
    pub fn new(
        name: impl Into<String>,
        contrary: impl Into<String>,
        modality: SenseModality,
    ) -> Self {
        Self {
            name: name.into(),
            contrary: contrary.into(),
            modality,
            is_universal: true,
        }
    }

    /// Returns `true` when two properties belong to independent sensory domains
    /// and therefore **interpenetrate indifferently** in the same simplex `Here`
    /// without colliding or altering one another (`II.¶6`, `[M81]`).
    ///
    /// For instance, salt's *whiteness* does not affect its *cubical* shape, and
    /// neither affects its *tanginess*.
    pub fn coexists_indifferently_with(&self, other: &Property) -> bool {
        self.modality != other.modality && self.name != other.contrary && other.name != self.contrary
    }

    /// Returns `true` when `self` determinately **excludes** `other` as a contrary
    /// specification within the same respect (`II.¶7`, `[M81–M82]`).
    ///
    /// E.g., *white* excludes *black* (and any different color within `Sight`).
    pub fn excludes(&self, other: &Property) -> bool {
        self.name == other.contrary
            || other.name == self.contrary
            || (self.modality == other.modality && self.name != other.name)
    }

    /// Returns `true` when this property has determinate specificity (i.e., an
    /// active negative contrast against a contrary property, `II.¶7`, `[M81]`).
    pub fn is_specific(&self) -> bool {
        !self.contrary.is_empty() && self.contrary != self.name
    }
}

impl fmt::Display for Property {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (excludes {}; via {})", self.name, self.contrary, self.modality)
    }
}

/// Moment (1) of the Thing: **Indifferent, passive universality** — the **`Also`**
/// (*Auch*), **universal medium** (*allgemeines Medium*), or **thinghood**
/// (*Dingheit*, `II.¶5–6, 8`, `[M80–M82]`).
///
/// Nothing other than what the *Here* and *Now* of Sense-Certainty turned out to
/// be: a simplex togetherness in which multiple universal properties interpenetrate
/// at every point without touching or affecting one another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversalMedium {
    /// The single simplex `Here` sustaining all coexisting properties.
    pub simplex_here: String,
    /// Names of the coexisting materialities/properties linked solely by indifferent "also".
    pub coexisting_aspects: Vec<String>,
}

impl UniversalMedium {
    /// Creates an indifferent `Also` medium anchored in one simplex `Here`.
    pub fn new(simplex_here: impl Into<String>, properties: &[Property]) -> Self {
        Self {
            simplex_here: simplex_here.into(),
            coexisting_aspects: properties.iter().map(|p| p.name.clone()).collect(),
        }
    }

    /// Renders the classic Hegelian `"and also"` (*und auch*) conjunction (`II.¶6`, `[M81]`).
    pub fn also_conjunction(&self) -> String {
        self.coexisting_aspects.join(" and also ")
    }
}

/// Moment (2) of the Thing: **Simple negation** — the exclusive **`One`** (*Eins*,
/// `II.¶7–8`, `[M81–M82]`).
///
/// Whereas in a property negation is directly fused with sensuous immediacy, in
/// the `One` negation is freed from that fusion and relates solely to itself,
/// excluding contrary determinations and specifying generic *thinghood* into a
/// *given thing*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExclusiveOne {
    /// Designation of this singular exclusive unity (e.g., `"this salt"`).
    pub singular_label: String,
    /// Contrary determinations excluded from this exclusive unity.
    pub excluded_contraries: Vec<String>,
}

impl ExclusiveOne {
    /// Creates an exclusive `One` excluding every contrary of its properties.
    pub fn new(singular_label: impl Into<String>, properties: &[Property]) -> Self {
        Self {
            singular_label: singular_label.into(),
            excluded_contraries: properties.iter().map(|p| p.contrary.clone()).collect(),
        }
    }

    /// Tests Hegel's decisive insight (`II.¶14`, `[M85]`): does bare being-`One`
    /// (pure self-relation, abstracted from specific properties) exclude another `One`?
    ///
    /// **Always returns `false`**: *"a given thing doesn't exclude others simply
    /// insofar as it's one, since to be one is to be in every respect self-related;
    /// its being one sooner makes it like all others."*
    pub fn distinguishes_by_bare_oneness(&self, _other: &ExclusiveOne) -> bool {
        false
    }
}

/// The **Thing of Multiple Properties** (*Ding von vielen Eigenschaften*,
/// `II.¶3–8`, `[M80–M82]`): the object as initially constituted for Perception.
///
/// Unites all three fundamental moments (`II.¶8`, `[M82]`):
/// 1. `medium`: the passive, indifferent universal **`Also`** (*Dingheit*),
/// 2. `unity`: the simple negative exclusive **`One`** (*Eins*), and
/// 3. `properties`: the determinate **Properties** (*Eigenschaften*) mediating
///    both — *"a single point radiating into multiplicity within a sustaining medium."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thing {
    pub name: String,
    pub medium: UniversalMedium,
    pub unity: ExclusiveOne,
    pub properties: Vec<Property>,
}

impl Thing {
    /// Constructs a perceptual `Thing` from its name, simplex `Here`, and determinate properties.
    pub fn new(
        name: impl Into<String>,
        simplex_here: impl Into<String>,
        properties: Vec<Property>,
    ) -> Self {
        let name = name.into();
        let medium = UniversalMedium::new(simplex_here, &properties);
        let unity = ExclusiveOne::new(name.clone(), &properties);
        Self {
            name,
            medium,
            unity,
            properties,
        }
    }

    /// Constructs Hegel's canonical example of a perceptual Thing — **Salt**
    /// (`II.¶6`, `[M81]`):
    ///
    /// > *"This salt is a here that's at once simple and complex: it is **white**,
    /// > and also **tangy** (*scharf*), and also **cubical** in shape, and also has
    /// > a certain **density** (*bestimmte Schwere*), and so on."*
    pub fn salt(simplex_here: impl Into<String>) -> Self {
        // Construct each property via determinate negation of an immediate sensuous This (II.¶4).
        let raw_sensed = [
            ImmediateSensuousThis {
                raw_content: "white".to_string(),
                contrary_determination: "black".to_string(),
                modality: SenseModality::Sight,
            },
            ImmediateSensuousThis {
                raw_content: "tangy".to_string(),
                contrary_determination: "sweet".to_string(),
                modality: SenseModality::Taste,
            },
            ImmediateSensuousThis {
                raw_content: "cubical".to_string(),
                contrary_determination: "spherical".to_string(),
                modality: SenseModality::Touch,
            },
            ImmediateSensuousThis {
                raw_content: "specific_density".to_string(),
                contrary_determination: "weightless".to_string(),
                modality: SenseModality::Weight,
            },
        ];

        let properties = raw_sensed
            .into_iter()
            .map(|s| s.determinate_negate().determinate_negate())
            .collect();

        Self::new("salt", simplex_here, properties)
    }

    /// Constructs a contrasting thing (e.g., *charcoal* or *sugar*) used in the
    /// Third Cycle (`II.¶17–19`, `[M87–M89]`) to expose how a thing's "essential
    /// character" exists only in negative relation to *other* things.
    pub fn contrasting_thing(
        name: impl Into<String>,
        simplex_here: impl Into<String>,
        properties: Vec<Property>,
    ) -> Self {
        Self::new(name, simplex_here, properties)
    }

    /// Verifies Moment (1) (`II.¶6`, `[M81]`): all distinct properties of this Thing
    /// coexist indifferently in the same simplex `Here` without colliding or altering one another.
    pub fn verify_indifferent_interpenetration(&self) -> bool {
        if self.properties.len() < 2 {
            return false;
        }
        for (i, left) in self.properties.iter().enumerate() {
            for right in &self.properties[i + 1..] {
                if !left.coexists_indifferently_with(right) {
                    return false;
                }
            }
        }
        true
    }

    /// Verifies Moment (2) (`II.¶7`, `[M81–M82]`): every property is genuinely
    /// *specific* by determinately excluding a contrary outside this Thing's `Also`.
    pub fn verify_exclusive_specificity(&self) -> bool {
        !self.properties.is_empty() && self.properties.iter().all(Property::is_specific)
    }

    /// Exposes the Thing's three moments as a Hegelian [`Syllogism`] (`II.¶8`, `[M82]`):
    /// `Universal` (`Also` medium), `Particular` (determinate `Properties`), and
    /// `Singular` (`ExclusiveOne`).
    pub fn as_syllogism(&self) -> Syllogism<UniversalMedium, Vec<Property>, ExclusiveOne> {
        Syllogism::new(
            self.medium.clone(),
            self.properties.clone(),
            self.unity.clone(),
        )
    }

    /// Tests whether a candidate property would be excluded by this Thing's
    /// determinate properties (`II.¶7–8`, `[M81–M82]`).
    pub fn excludes_property(&self, candidate: &Property) -> bool {
        self.properties.iter().any(|p| p.excludes(candidate))
    }

    /// Returns the names of all properties belonging to this Thing.
    pub fn property_names(&self) -> Vec<String> {
        self.properties.iter().map(|p| p.name.clone()).collect()
    }
}

/// The established **Perceptual Principle** (`II.¶1–9`, `[M80–M83]`): carries the
/// preserved truth of Chapter I (`Moment<MediatedUniversalThis>`), the newly
/// constituted `Thing` (Salt), and consciousness's initial posture of **pure
/// apprehending** (*reines Auffassen*) governed by the criterion of **self-sameness**
/// (*Sichselbstgleichheit*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerceptualPrinciple {
    /// Preserved truth of Chapter I (Sense-Certainty).
    pub sense_truth: Moment<MediatedUniversalThis>,
    /// The object taken as essential, universal, and self-same (*an sich*).
    pub thing: AnSich<Thing>,
    /// Consciousness's initial essentiality assignment (`Object = Essential`, `Perceiving = Unessential`).
    pub object_role: PerceptualRole,
    pub perceiving_role: PerceptualRole,
    /// Consciousness's criterion of truth (`II.¶9`, `[M82–M83]`): self-sameness.
    pub criterion_is_self_sameness: bool,
    /// Consciousness recognizes the possibility of deception (*Täuschung*) and blames itself.
    pub aware_of_deception: bool,
}

impl PerceptualPrinciple {
    /// Establishes the perceptual standpoint from the sublated result of Sense-Certainty
    /// (`II.¶1–9`, `[M80–M83]`), recording the constitutive emergence of the Thing
    /// of multiple properties in `trace`.
    pub fn from_sense_certainty(
        input: MediatedUniversalThis,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let here = if input.universal_here.is_empty() {
            "this simplex Here".to_string()
        } else {
            input.universal_here.clone()
        };

        let salt = Thing::salt(here);
        let also_desc = salt.medium.also_conjunction();

        trace.record(
            PRINCIPLE_CITATION,
            TransitionKind::Sublation,
            "Perceptual Principle (Wahrnehmen)",
            "Both the universal I and the universal Object emerge of necessity; the simplex Object is essential, perceiving is unessential.",
            "Immediate certainty tried to grasp the singular 'this' while its truth was already the universal.",
            format!(
                "Perception takes what is matter-of-factly existent as a mediated universal — a Thing of multiple properties ({also_desc})."
            ),
        );

        trace.record(
            THING_ANATOMY_CITATION,
            TransitionKind::DeterminateNegation,
            "The Thing of Multiple Properties (Salt)",
            format!(
                "Salt in one simplex Here is simultaneously passive Also ({also_desc}) and exclusive One."
            ),
            "Positive indifference (Also) and negative exclusion (One) are contraries united inside the same sensuous Thing.",
            "Pure apprehending consciousness adopts self-sameness as its criterion and prepares to blame any dissimilarity on its own deception (Täuschung).",
        );

        Self {
            sense_truth: Moment::preserve("SenseCertaintyTruth", input),
            thing: AnSich::new(salt),
            object_role: PerceptualRole::EssentialObject,
            perceiving_role: PerceptualRole::UnessentialPerceiving,
            criterion_is_self_sameness: true,
            aware_of_deception: true,
        }
    }

    /// Checks consciousness's initial criterion of truth (`II.¶9`, `[M82–M83]`):
    /// whenever two apprehended moments of the self-same object prove dissimilar,
    /// nontruth is blamed on perception (deception / *Täuschung*), not the object.
    pub fn attribute_dissimilarity_to_deception(
        &self,
        first_moment: &str,
        second_moment: &str,
    ) -> bool {
        self.criterion_is_self_sameness && self.aware_of_deception && first_moment != second_moment
    }
}

/// Sublating Chapter I's [`MediatedUniversalThis`] directly yields [`PerceptualPrinciple`].
impl Sublate<PerceptualPrinciple> for MediatedUniversalThis {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> PerceptualPrinciple {
        PerceptualPrinciple::from_sense_certainty(self, trace)
    }
}

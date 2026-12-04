//! Part I of Chapter VIII (`VIII.¶1–24`, `[M517–M523]`):
//! **Overcoming the Form of Representation (*Vorstellung*), Gathering the Moments
//! of Consciousness, Bilateral Reconciliation, and the Emergence of Absolute Knowing**.
//!
//! Manifest Religion already possesses Absolute Spirit in its complete substantive
//! *content*, yet still clad in the alien *form* of objectivity and pictorial
//! representation (*Vorstellung*, `VIII.¶1`). Because this bare form belongs to
//! consciousness as such, its overcoming has already been enacted piecemeal across
//! three decisive prior shapes (`VIII.¶6–11`):
//!
//! 1. **Observational Reason** (`VIII.¶6`, `[M517–M518]`): immediate being / thinghood
//!    — the infinite judgment *"The being of the I is a thing"* (spiritlessness on
//!    its surface, consummately spiritual in its concept).
//! 2. **Pure Insight & Enlightenment** (`VIII.¶7`, `[M518]`): relational specificity
//!    (*Sein-für-Anderes*) — the reversed infinite judgment *"The thing is I"*,
//!    exposing the thing as sheer **Utility** (*Nützlichkeit*).
//! 3. **Moral Self-Consciousness, Conscience & Forgiveness** (`VIII.¶8–11`, `[M518–M519]`):
//!    essence / universal (*Fürsichsein*) — pure willing and pure knowing, shattered
//!    by action into conflict and reconciled through **Forgiveness** into `I = I`.
//!
//! Integrating the two bilateral reconciliations — Manifest Religion (*an sich*,
//! substantive content) and Self-Certain Conscience (*für sich*, pure form of the
//! self) — through the crisis of the **Beautiful Soul**, **Good and Evil**, and
//! **Mutual Confession & Forgiveness** (`VIII.¶12–20`, `[M519–M523]`) yields
//! **Absolute Knowing** (*absolutes Wissen*, `VIII.¶21–24`, `[M523]`): Spirit
//! knowing itself in the form of Spirit, where Truth and Certainty finally coincide
//! in the pure element of **Science** (*Wissenschaft*).

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, DeterminateNegation, FuerAnderes,
    FuerSich, ManifestSpiritInRepresentation, Moment, PhenomenologicalTrace, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, Syllogism, TransitionKind,
};

// ---------------------------------------------------------------------------
// Citations for Part I (VIII.¶1–24, [M517–M523])
// ---------------------------------------------------------------------------

/// `VIII.¶1–5 [M517]`: Manifest Religion's representational form, double import
/// of self-externalization, and the object as triadic syllogism.
pub const CIT_VORSTELLUNG_AND_SYLLOGISM: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 1, 5, 517, 517);

/// `VIII.¶6 [M517–M518]`: Observational Reason — *"The being of the I is a thing"*.
pub const CIT_OBSERVATIONAL_THINGHOOD: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 6, 6, 517, 518);

/// `VIII.¶7 [M518]`: Pure Insight & Enlightenment — *"The thing is I"* (Utility).
pub const CIT_ENLIGHTENMENT_UTILITY: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 7, 7, 518, 518);

/// `VIII.¶8–11 [M518–M519]`: Moral Self-Consciousness, Conscience, Action, and Forgiveness.
pub const CIT_MORAL_CONSCIENCE: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 8, 11, 518, 519);

/// `VIII.¶12–13 [M519–M520]`: Bilateral reconciliation of Religion (*an sich*) and
/// Consciousness (*für sich*).
pub const CIT_BILATERAL_RECONCILIATION: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 12, 13, 519, 520);

/// `VIII.¶14–15 [M520–M521]`: The Beautiful Soul in conceptual stasis vs. realization.
pub const CIT_BEAUTIFUL_SOUL: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 14, 15, 520, 521);

/// `VIII.¶16–19 [M521–M522]`: Action as Evil vs. abstract Universal as Good;
/// mutual relinquishment via Confession and Forgiveness.
pub const CIT_GOOD_EVIL_CONFESSION: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 16, 19, 521, 522);

/// `VIII.¶20 [M522–M523]`: Conceiving binds religious content to the self's action
/// — Subject is Substance.
pub const CIT_SUBJECT_IS_SUBSTANCE: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 20, 20, 522, 523);

/// `VIII.¶21–24 [M523]`: Absolute Knowing, the pure element of Science, and the
/// universal-singular `I`.
pub const CIT_ABSOLUTE_KNOWING: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 21, 24, 523, 523);

// ===========================================================================
// 1. Overcoming Representational Form & the Object as Syllogism (VIII.¶1–5)
// ===========================================================================

/// The twofold significance of self-consciousness's self-externalization
/// (*Entäußerung*, `VIII.¶2 [M517]`): not merely negative (reducing the object
/// to nullity) but equally positive (setting forth thinghood and reintegrating
/// it so the self abides with itself amidst its own integral otherness).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfExternalizationImport {
    /// Negative moment: the object demonstrates its evanescence and nullity to the self.
    pub negative_nullity_of_object: &'static str,
    /// Positive moment: self-consciousness itself posits thinghood and reintegrates it,
    /// abiding with itself in its otherness (*Beisichsein im Anderssein*).
    pub positive_reintegration_in_otherness: &'static str,
    /// Evident not merely *an sich* (to us, *für uns*), but explicitly to self-consciousness itself.
    pub evident_to_self_consciousness: bool,
}

impl SelfExternalizationImport {
    /// Constructs the full dialectical meaning of self-externalization (`VIII.¶2`).
    pub const fn complete() -> Self {
        Self {
            negative_nullity_of_object: "the object demonstrates its evanescence and nullity to the self",
            positive_reintegration_in_otherness: "self-consciousness posits thinghood, sublates its own objectification, and abides with itself amidst its integral otherness",
            evident_to_self_consciousness: true,
        }
    }
}

/// Direction of traversal within the object's triadic syllogism (`VIII.¶4 [M517]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyllogismDirection {
    /// From Universal (essence) through Specificity (relativized determinacy) to Individuality (immediate thing).
    UniversalToIndividual,
    /// From Individuality through Specificity (sublated individuality) back to the Universal.
    IndividualToUniversal,
}

/// The three modalities that constitute the object as an implicit spiritual entity
/// (`VIII.¶3–4 [M517]`):
/// - Immediate being / Thing (corresponding to Immediate Consciousness / Sense-Certainty),
/// - Becoming other / Relativized specificity (corresponding to Perception),
/// - Essence / Universal (corresponding to Understanding).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSyllogism {
    pub triad: Syllogism<&'static str, &'static str, &'static str>,
}

impl ObjectSyllogism {
    /// Constructs the object's full triadic structure (`VIII.¶4`).
    pub const fn new() -> Self {
        Self {
            triad: Syllogism::new(
                "Essence / Universal (Understanding)",
                "Relativized Specificity / Being-for-other & Being-for-self (Perception)",
                "Immediate Being / Thing directly present (Immediate Consciousness)",
            ),
        }
    }

    /// Traverses the syllogism in either direction (`VIII.¶4`), demonstrating how
    /// the object as a totality is already implicitly spiritual (*an sich*).
    pub fn traverse(&self, direction: SyllogismDirection) -> AnSich<String> {
        let movement = match direction {
            SyllogismDirection::UniversalToIndividual => format!(
                "{} -> {} -> {}",
                self.triad.universal, self.triad.particular, self.triad.singular
            ),
            SyllogismDirection::IndividualToUniversal => format!(
                "{} -> [sublated individuality: {}] -> {}",
                self.triad.singular, self.triad.particular, self.triad.universal
            ),
        };
        AnSich::new(movement)
    }

    /// Mediates all three modalities into a unified implicit spiritual totality.
    pub fn mediate_totality(self) -> AnSich<String> {
        self.triad.mediate(|u, p, s| {
            AnSich::new(format!(
                "Spiritual totality of the object: [{s}] <-> [{p}] <-> [{u}]"
            ))
        })
    }
}

impl Default for ObjectSyllogism {
    fn default() -> Self {
        Self::new()
    }
}

/// Immanent contradiction of Manifest Religion at the threshold of Chapter VIII
/// (`VIII.¶1 [M517]`): its *content* is Absolute Spirit, yet its *form* remains
/// alien objectivity / pictorial representation (*Vorstellung*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VorstellungFormContradiction {
    pub content: String,
    pub alien_form: &'static str,
}

impl fmt::Display for VorstellungFormContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Content ('{}') is Absolute Spirit, yet remains confined to {}",
            self.content, self.alien_form
        )
    }
}

/// Entry shape of Chapter VIII (`VIII.¶1–5 [M517]`): Manifest Religion as received
/// from Chapter VII, still clad in the bare form of representation (*Vorstellung*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestReligionThreshold {
    pub handoff: ManifestSpiritInRepresentation,
    pub externalization_import: SelfExternalizationImport,
    pub object_syllogism: ObjectSyllogism,
}

impl ManifestReligionThreshold {
    /// Wraps the Chapter VII handoff into the opening shape of Chapter VIII.
    pub fn from_handoff(handoff: ManifestSpiritInRepresentation) -> Self {
        Self {
            handoff,
            externalization_import: SelfExternalizationImport::complete(),
            object_syllogism: ObjectSyllogism::new(),
        }
    }
}

impl ShapeOfConsciousness for ManifestReligionThreshold {
    const NAME: &'static str = "Manifest Religion in Representational Form (Vorstellung)";
    const CITATION: Citation = CIT_VORSTELLUNG_AND_SYLLOGISM;

    type Certainty = AnSich<String>;
    type Truth = GatheredConsciousnessMoments;
    type Contradiction = VorstellungFormContradiction;
    type Next = GatheredConsciousnessMoments;

    fn certainty(&self) -> &Self::Certainty {
        &self.handoff.absolute_content_in_vorstellung
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.handoff.representation_form_remaining {
            Comparison::Contradiction(VorstellungFormContradiction {
                content: self
                    .handoff
                    .absolute_content_in_vorstellung
                    .implicit()
                    .clone(),
                alien_form: "representational thinking (Vorstellung) and the form of alien objectivity",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => {
                "Representation already dissolved into conceptual self-presence".to_string()
            }
        };

        let _downward = self
            .object_syllogism
            .traverse(SyllogismDirection::UniversalToIndividual);
        let _upward = self
            .object_syllogism
            .traverse(SyllogismDirection::IndividualToUniversal);
        let implicit_totality = self.object_syllogism.mediate_totality();

        trace.record(
            Self::CITATION,
            TransitionKind::Sublation,
            Self::NAME,
            format!(
                "Manifest religion holds absolute spirit in content: '{}'",
                self.handoff.absolute_content_in_vorstellung.implicit()
            ),
            contradiction,
            format!(
                "Surmounting representational form requires recalling consciousness's three gathered moments across the object-syllogism ({})",
                implicit_totality.implicit()
            ),
        );

        GatheredConsciousnessMoments::gather(self.handoff, self.externalization_import, trace)
    }
}

// ===========================================================================
// 2. Gathering the Three Permutations of Consciousness (VIII.¶6–11)
// ===========================================================================

/// Moment 1 (`VIII.¶6 [M517–M518]`): **Observational Reason** — immediate being /
/// thinghood, culminating in the infinite judgment *"The being of the I is a thing"*
/// (recalling Phrenology's *"Spirit is a bone"* from Ch. V).
///
/// Contrasted with representing the I as a ghostly `"soul"` (invisible, intangible,
/// hence not genuinely an immediate thing), this harsh judgment sounds utterly
/// devoid of spirit (*geistlos*), yet in its speculative concept is consummately
/// spiritual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationalThinghood {
    pub infinite_judgment: SpeculativeProposition<&'static str, &'static str>,
    pub surface_appearance: &'static str,
    pub ghostly_soul_evasion_rejected: bool,
}

impl ObservationalThinghood {
    /// Constructs Observational Reason's culminating infinite judgment (`VIII.¶6`).
    pub const fn new() -> Self {
        Self {
            infinite_judgment: SpeculativeProposition::new(
                "The being of the I",
                "a sensuous immediate thing (a bone)",
                "The being of the I is a thing",
            ),
            surface_appearance: "spiritlessness itself (Geistlosigkeit) when taken merely as it sounds",
            ghostly_soul_evasion_rejected: true,
        }
    }

    /// Executes the speculative recoil (*Gegenstoß*) revealing the inner spiritual
    /// truth hidden within the harsh phrenological judgment: *"The thing is I"*.
    pub fn recoil_into_utility(self) -> SpeculativeProposition<&'static str, &'static str> {
        self.infinite_judgment.recoil()
    }
}

impl Default for ObservationalThinghood {
    fn default() -> Self {
        Self::new()
    }
}

impl DeterminateNegation for ObservationalThinghood {
    type Negated = EnlightenmentUtility;

    fn determinate_negate(self) -> Self::Negated {
        let recoiled = self.recoil_into_utility();
        EnlightenmentUtility::from_recoil(recoiled)
    }
}

/// Moment 2 (`VIII.¶7 [M518]`): **Pure Insight & Enlightenment** — relational
/// specificity (*Sein-für-Anderes*): the reversed infinite judgment *"The thing is I"*.
///
/// The thing has no autonomous being in itself; its very essence is relational
/// **Utility** (*Nützlichkeit*) — existing solely via the I and at the disposal
/// of another. Even its apparent self-relatedness (sense-certainty's nonrelativistic
/// truth) is exposed as a fleeting moment passing immediately into being-for-other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnlightenmentUtility {
    pub reversed_judgment: SpeculativeProposition<&'static str, &'static str>,
    pub thing_as_relational: FuerAnderes<&'static str>,
    pub self_relatedness_is_fleeting_moment: bool,
}

impl EnlightenmentUtility {
    /// Constructs Enlightenment's standpoint of Utility from the recoil of thinghood (`VIII.¶7`).
    pub fn from_recoil(recoiled: SpeculativeProposition<&'static str, &'static str>) -> Self {
        Self {
            reversed_judgment: SpeculativeProposition::new(
                recoiled.subject,
                recoiled.predicate,
                "The thing is I",
            ),
            thing_as_relational: FuerAnderes::new(
                "nonautonomous thinghood whose very being is sheerly relational utility (Sein-für-Anderes)",
            ),
            self_relatedness_is_fleeting_moment: true,
        }
    }
}

impl DeterminateNegation for EnlightenmentUtility {
    type Negated = MoralConscienceMoment;

    fn determinate_negate(self) -> Self::Negated {
        let returned_into_self = self.thing_as_relational.return_into_self(|_| {
            "pure knowing and pure willing: to be is nothing but to will and to know"
        });
        MoralConscienceMoment::from_returned_utility(returned_into_self)
    }
}

/// Moment 3 (`VIII.¶8–11 [M518–M519]`): **Moral Self-Consciousness, Conscience,
/// Action, and Forgiveness** — essence / universal / self (*Fürsichsein*).
///
/// Knowing existence as nothing but pure willing and pure knowing (everything else
/// being an empty shell), conscience utters its dutiful conviction whose word is
/// itself the warrant of action (`VIII.¶9`). Action disrupts conceptual simplicity
/// in the public element of recognition against stubborn reality, until **Forgiveness**
/// relents from obdurate resistance (`VIII.¶10`) and reconciles individual knowing
/// with universal knowing in `I = I` (`VIII.¶11`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoralConscienceMoment {
    pub pure_knowing_and_willing: FuerSich<&'static str>,
    pub word_is_warrant_of_action: bool,
    pub action_disrupted_simplicity: bool,
    pub forgiveness_relented_resistance: bool,
    pub universal_singular_identity: AnUndFuerSich<&'static str>,
}

impl MoralConscienceMoment {
    /// Constructs Moral Self-Consciousness & Forgiving Conscience (`VIII.¶8–11`).
    pub fn from_returned_utility(pure_knowing: FuerSich<&'static str>) -> Self {
        Self {
            pure_knowing_and_willing: pure_knowing,
            word_is_warrant_of_action: true,
            action_disrupted_simplicity: true,
            forgiveness_relented_resistance: true,
            universal_singular_identity: AnUndFuerSich::new(
                "I = I: the individual self is immediately instantiative of pure universal knowing",
            ),
        }
    }

    /// Consolidates all three moments of consciousness into the third moment itself
    /// (`VIII.¶9 [M519]`: *"the last of these moments is of necessity itself this very
    /// unity, and in fact, as is evident, consolidates them all within itself"*).
    pub const fn consolidates_all_moments(&self) -> bool {
        self.word_is_warrant_of_action
            && self.action_disrupted_simplicity
            && self.forgiveness_relented_resistance
    }
}

/// The three gathered permutations of consciousness (`VIII.¶6–11 [M517–M519]`)
/// preserved as [`Moment`]s alongside the Chapter VII handoff, ready for bilateral
/// integration with Manifest Religion (`VIII.¶12`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatheredConsciousnessMoments {
    pub manifest_religion: ManifestSpiritInRepresentation,
    pub externalization_import: SelfExternalizationImport,
    pub observational_thinghood: Moment<ObservationalThinghood>,
    pub enlightenment_utility: Moment<EnlightenmentUtility>,
    pub moral_conscience: Moment<MoralConscienceMoment>,
}

impl GatheredConsciousnessMoments {
    /// Recalls and gathers the three moments of consciousness's reconciliation with
    /// objectivity (`VIII.¶6–11`), recording each determinate negation in `trace`.
    pub fn gather(
        manifest_religion: ManifestSpiritInRepresentation,
        externalization_import: SelfExternalizationImport,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let obs = ObservationalThinghood::new();
        let obs_preserved = Moment::preserve("ObservationalThinghood", obs.clone());
        trace.record(
            CIT_OBSERVATIONAL_THINGHOOD,
            TransitionKind::Recollection,
            "Observational Reason (Infinite Judgment)",
            obs.infinite_judgment.sentence,
            "Taken merely as it sounds, equating I with a bone is spiritlessness itself; calling I a ghostly 'soul' evades immediate being",
            "Speculative recoil discloses its consummately spiritual inner concept: 'The thing is I'",
        );

        let util = obs.determinate_negate();
        let util_preserved = Moment::preserve("EnlightenmentUtility", util.clone());
        trace.record(
            CIT_ENLIGHTENMENT_UTILITY,
            TransitionKind::DeterminateNegation,
            "Pure Insight & Enlightenment (Utility)",
            util.reversed_judgment.sentence,
            "The thing has no autonomous being in itself; even sense-certainty's apparent self-relatedness is a fleeting moment passing into being-for-other",
            "Relational utility is sublated inward: the object must be known not merely in immediacy and specificity, but as essence and self",
        );

        let conscience = util.determinate_negate();
        let conscience_preserved = Moment::preserve("MoralConscienceAndForgiveness", conscience.clone());
        trace.record(
            CIT_MORAL_CONSCIENCE,
            TransitionKind::Reconciliation,
            "Moral Self-Consciousness, Conscience & Forgiveness",
            "Existence itself is sheer pure willing and pure knowing; the word of dutiful conviction is the warrant of action",
            "Action disrupts conceptual simplicity in the public element of recognition against stubbornly resistant reality",
            "Forgiveness relents from obdurate resistance, consolidating all three moments into I = I: individual self immediately instantiative of universal knowing",
        );

        Self {
            manifest_religion,
            externalization_import,
            observational_thinghood: obs_preserved,
            enlightenment_utility: util_preserved,
            moral_conscience: conscience_preserved,
        }
    }

    /// Advances to the bilateral confrontation of Manifest Religion (*an sich*) and
    /// Self-Certain Conscience (*für sich*) (`VIII.¶12–13`).
    pub fn into_bilateral_reconciliation(
        self,
        trace: &mut PhenomenologicalTrace,
    ) -> BilateralReconciliation {
        let religious_in_itself = self.manifest_religion.absolute_content_in_vorstellung.clone();
        let conscious_for_itself = FuerSich::new(
            self.moral_conscience
                .get()
                .universal_singular_identity
                .actual()
                .to_string(),
        );

        trace.record(
            CIT_BILATERAL_RECONCILIATION,
            TransitionKind::Sublation,
            "Bilateral Reconciliation (Religion An-Sich vs. Conscience Für-Sich)",
            "Reconciliation has occurred bilaterally: in Religion (as absolute substantive content in itself) and in Consciousness (as pure self-certainty present to itself)",
            "Neither side alone exhibits being in-and-for-itself: Religion lacks self-conscious form; Conscience lacks substantive content",
            "Integration proceeds from self-consciousness's reflection into self, beginning with simplex conceiving in the Beautiful Soul",
        );

        BilateralReconciliation {
            gathered: self,
            religious_side_in_itself: religious_in_itself,
            conscious_side_for_itself: conscious_for_itself,
        }
    }
}

// ===========================================================================
// 3. Bilateral Reconciliation: Beautiful Soul, Good/Evil, Forgiveness (VIII.¶12–20)
// ===========================================================================

/// The two unintegrated poles of reconciliation (`VIII.¶12–13 [M519–M520]`):
/// - Religious Spirit: reconciliation *in itself* (*an sich*, full substantive content,
///   resistant to self-consciousness's dynamic).
/// - Self-Certain Spirit: reconciliation *for itself* (*für sich*, pure reflection into
///   self, substantively contentless form).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BilateralReconciliation {
    pub gathered: GatheredConsciousnessMoments,
    pub religious_side_in_itself: AnSich<String>,
    pub conscious_side_for_itself: FuerSich<String>,
}

impl BilateralReconciliation {
    /// Isolates simplex conceptual unity as it first appears in self-consciousness:
    /// the **Beautiful Soul** (*schöne Seele*, `VIII.¶14 [M520–M521]`).
    pub fn enter_beautiful_soul(self) -> BeautifulSoulInStasis {
        BeautifulSoulInStasis {
            bilateral: self,
            pure_inward_beholding: FuerSich::new(
                "not just a beholding of divinity, but divinity's own beholding of itself",
            ),
            resists_realization: true,
        }
    }
}

/// Contradiction of the Beautiful Soul in conceptual stasis (`VIII.¶14 [M520–M521]`):
/// clinging to objectless inward purity either makes it pine away ethereally or
/// forces it to get out of itself and realize conception in action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtherealStasisContradiction {
    pub diagnosis: &'static str,
}

impl fmt::Display for EtherealStasisContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.diagnosis)
    }
}

/// The two possible trajectories of the Beautiful Soul (`VIII.¶14 [M520–M521]`):
/// sterile ethereal evaporation vs. positive self-distantiation into realized conception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BeautifulSoulFate {
    /// Intransigently resisting realization, it pines away ethereally into shapeless vapor.
    PinesAwayEthereally(&'static str),
    /// Makes the positive move of getting out of itself, attaining universality as realized conceiving.
    RealizesConceptionInAction(Box<PracticalConceptionDialectic>),
}

/// The **Beautiful Soul** (*schöne Seele*) revisited in Chapter VIII (`VIII.¶14–15
/// [M520–M521]`): Spirit's knowledge of itself in pure transparent conceptual stasis,
/// sans object — holding the simplex unity needed to integrate Religion and Self-Consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeautifulSoulInStasis {
    pub bilateral: BilateralReconciliation,
    pub pure_inward_beholding: FuerSich<&'static str>,
    pub resists_realization: bool,
}

impl BeautifulSoulInStasis {
    /// Models the negative path if the Beautiful Soul refuses all self-externalization:
    /// it pines away ethereally without attaining objective actuality (`VIII.¶14`).
    pub fn refuse_realization(self) -> BeautifulSoulFate {
        BeautifulSoulFate::PinesAwayEthereally(
            "intransigently resistant to realization, one-sided conception pines away ethereally",
        )
    }

    /// Models the positive path: surrendering objectless inwardness and entering
    /// practical self-distantiation (`VIII.¶14–16`).
    pub fn make_positive_move(self) -> BeautifulSoulFate {
        BeautifulSoulFate::RealizesConceptionInAction(Box::new(PracticalConceptionDialectic::new(
            self.bilateral,
        )))
    }
}

impl ShapeOfConsciousness for BeautifulSoulInStasis {
    const NAME: &'static str = "Beautiful Soul in Conceptual Stasis (Schöne Seele)";
    const CITATION: Citation = CIT_BEAUTIFUL_SOUL;

    type Certainty = FuerSich<&'static str>;
    type Truth = PracticalConceptionDialectic;
    type Contradiction = EtherealStasisContradiction;
    type Next = PracticalConceptionDialectic;

    fn certainty(&self) -> &Self::Certainty {
        &self.pure_inward_beholding
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.resists_realization {
            Comparison::Contradiction(EtherealStasisContradiction {
                diagnosis: "Self-consciousness sans object delimits conception in one-sided stasis and threatens to pine away ethereally",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Already exited stasis".to_string(),
        };

        trace.record(
            Self::CITATION,
            TransitionKind::Externalization,
            Self::NAME,
            *self.pure_inward_beholding.explicit(),
            contradiction,
            "Supersedes objectless inwardness by getting out of itself: realized conceiving is self-consciousness at one with its self-distantiation",
        );

        match self.make_positive_move() {
            BeautifulSoulFate::RealizesConceptionInAction(practical) => *practical,
            BeautifulSoulFate::PinesAwayEthereally(_) => {
                unreachable!("make_positive_move always yields RealizesConceptionInAction")
            }
        }
    }
}

/// The two poles of conceptual dissevering in practical self-assured Spirit
/// (`VIII.¶16–19 [M521–M522]`):
/// - **Evil** (*das Böse*): simplex conceiving gives up its eternal essence, acts,
///   and reflects existentially out of universal knowing in upon singular self.
/// - **Good** (*das Gute*): disengaged, ineffectual pure knowledge of what is essential,
///   clinging to abstract stagnant universality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticalConceptionDialectic {
    pub bilateral: BilateralReconciliation,
    pub acting_self_as_evil: FuerSich<&'static str>,
    pub judging_universal_as_good: AnSich<&'static str>,
    pub both_mediated_by_negativity: bool,
}

impl PracticalConceptionDialectic {
    /// Instantiates the tension of Acting (Evil) vs. Judging (Good) (`VIII.¶16–17`).
    pub fn new(bilateral: BilateralReconciliation) -> Self {
        Self {
            bilateral,
            acting_self_as_evil: FuerSich::new(
                "incongruously pent up within individualistic self-oriented existence (Evil)",
            ),
            judging_universal_as_good: AnSich::new(
                "disengaged, ineffectual pure knowledge clinging to stagnant abstract universality (Good)",
            ),
            both_mediated_by_negativity: true,
        }
    }

    /// Executes mutual relinquishment (`VIII.¶18–20 [M522–M523]`):
    /// - The acting individual **dies to its self-orientedness, comes out of itself, and confesses**,
    ///   making itself whole via the moment of universality.
    /// - The judging universal **renounces the intransigence of its stagnant abstract universality**,
    ///   making itself whole via the universality entailed in being a self.
    /// - Spirit emerges as the pure universality of self-conscious knowing, binding Religion's
    ///   substantive content to the Self's own action (**Subject = Substance**).
    pub fn mutually_relinquish(self, trace: &mut PhenomenologicalTrace) -> UnitedSubjectSubstance {
        let reconciled_subject_substance = self
            .acting_self_as_evil
            .reconcile_with_in_itself(self.judging_universal_as_good, |actor, judge| {
                format!(
                    "Confession & Forgiveness unite [Actor renouncing: {actor}] with [Judge renouncing: {judge}] -> pure self-conscious universality of knowing"
                )
            });

        trace.record(
            CIT_GOOD_EVIL_CONFESSION,
            TransitionKind::Reconciliation,
            "Evil (Acting Self) vs. Good (Judging Universal) -> Mutual Relinquishment",
            "Acting conscience claims singular actuality ('evil'); judging conscience claims pure universal essence ('good')",
            "Each is inherently mediated by conceptual negativity: both are one-sided abstractions confronting their negative complement",
            "Acting self dies to self-orientedness and confesses; judging self renounces stagnant abstract universality — Spirit emerges in simplex unity of knowing",
        );

        let proposition = SpeculativeProposition::new(
            "The Subject doing the conceiving (Self's own action)",
            "The Substance of the conceiving (Absolute religious content)",
            "The subject is the substance, and the substance is the self's knowing what it is doing",
        );

        trace.record(
            CIT_SUBJECT_IS_SUBSTANCE,
            TransitionKind::Sublation,
            "Conception Binding Religious Content to the Self's Action",
            proposition.sentence,
            "What stood in Religion as pictorial representation of an 'other' is now enacted directly as the self's own action",
            "Subject and Substance coincide explicitly in the form of Conception (Begriff)",
        );

        let BilateralReconciliation {
            gathered,
            religious_side_in_itself,
            conscious_side_for_itself,
        } = self.bilateral;

        let unified_actuality = conscious_side_for_itself.reconcile_with_in_itself(
            religious_side_in_itself,
            |self_form, rel_content| {
                format!(
                    "Absolute Content [{rel_content}] united with Self-Certain Form [{self_form}] via [{reconciled}]",
                    reconciled = reconciled_subject_substance.actual()
                )
            },
        );

        UnitedSubjectSubstance {
            manifest_religion: Moment::preserve(
                "ManifestSpiritInRepresentation",
                gathered.manifest_religion,
            ),
            gathered_thinghood: gathered.observational_thinghood,
            gathered_utility: gathered.enlightenment_utility,
            gathered_conscience: gathered.moral_conscience,
            subject_is_substance: proposition,
            unified_actuality,
        }
    }
}

/// Result of `VIII.¶20 [M522–M523]`: Religion's substantive content is bound to
/// the Self's own action in the form of the Concept — Subject is Substance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitedSubjectSubstance {
    pub manifest_religion: Moment<ManifestSpiritInRepresentation>,
    pub gathered_thinghood: Moment<ObservationalThinghood>,
    pub gathered_utility: Moment<EnlightenmentUtility>,
    pub gathered_conscience: Moment<MoralConscienceMoment>,
    pub subject_is_substance: SpeculativeProposition<&'static str, &'static str>,
    pub unified_actuality: AnUndFuerSich<String>,
}

impl Sublate<AbsoluteKnowingStandpoint> for UnitedSubjectSubstance {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> AbsoluteKnowingStandpoint {
        let standpoint = AbsoluteKnowingStandpoint::from_united(self);
        trace.record(
            CIT_ABSOLUTE_KNOWING,
            TransitionKind::Sublation,
            AbsoluteKnowingStandpoint::NAME,
            "Truth is no longer merely implicitly identical with certainty (as in Religion); it has the explicit form of self-certainty",
            "None — discrepancy between certainty and truth is completely superseded in the element of the Concept",
            "Spirit appearing to and brought forth by consciousness in the element of Conception is Science (Wissenschaft): universal-singular I traversing itself as Spirit",
        );
        standpoint
    }
}

// ===========================================================================
// 4. Absolute Knowing & the Pure Element of Science (VIII.¶21–24)
// ===========================================================================

/// Placeholder contradiction type for [`AbsoluteKnowingStandpoint`]: in Absolute
/// Knowing, certainty and truth finally correspond (`Comparison::Corresponds`),
/// eliminating consciousness's phenomenological discrepancy (`VIII.¶21–22`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoPhenomenologicalDiscrepancy;

impl fmt::Display for NoPhenomenologicalDiscrepancy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("No discrepancy: Truth and Self-Certainty coincide in Absolute Knowing")
    }
}

/// The universal-singular `I` of Absolute Knowing (`VIII.¶23–24 [M523]`):
/// *"an I that is this particular I and no other I, and yet one that's immediately
/// mediated or sublated, a universal I"*, whose differentiated content is itself pure
/// negativity (`I`), Spirit traversing itself on its own behalf as Spirit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniversalSingularI {
    pub particular_this_i: &'static str,
    pub immediately_universal_i: &'static str,
    pub content_as_pure_negativity: &'static str,
}

impl UniversalSingularI {
    /// Constructs the self-transparent `I` of Absolute Knowing (`VIII.¶23–24`).
    pub const fn new() -> Self {
        Self {
            particular_this_i: "this particular I and no other I",
            immediately_universal_i: "immediately mediated or sublated, a universal I",
            content_as_pure_negativity: "pure self-dissociation (negativity) whose otherness is at one with the I itself: Spirit traversing itself as Spirit",
        }
    }
}

impl Default for UniversalSingularI {
    fn default() -> Self {
        Self::new()
    }
}

/// **Absolute Knowing** (*absolutes Wissen*, `VIII.¶21–24 [M523]`): the last
/// embodiment of Spirit, endowing its complete and true content with the form of
/// Self and thereby entering the pure element of **Science** (*Wissenschaft*).
///
/// Uniquely in the entire *Phenomenology of Spirit*, [`ShapeOfConsciousness::examine`]
/// returns [`Comparison::Corresponds`]: truth and self-certainty are explicitly identical.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteKnowingStandpoint {
    pub united: UnitedSubjectSubstance,
    pub truth_equals_certainty: bool,
    pub element_is_science: bool,
    pub universal_singular_i: UniversalSingularI,
}

impl AbsoluteKnowingStandpoint {
    /// Constructs Absolute Knowing from the reconciliation of Subject and Substance (`VIII.¶21–24`).
    pub fn from_united(united: UnitedSubjectSubstance) -> Self {
        Self {
            united,
            truth_equals_certainty: true,
            element_is_science: true,
            universal_singular_i: UniversalSingularI::new(),
        }
    }
}

impl ShapeOfConsciousness for AbsoluteKnowingStandpoint {
    const NAME: &'static str = "Absolute Knowing (Absolutes Wissen) — Element of Science";
    const CITATION: Citation = CIT_ABSOLUTE_KNOWING;

    type Certainty = AnUndFuerSich<String>;
    type Truth = AnUndFuerSich<String>;
    type Contradiction = NoPhenomenologicalDiscrepancy;
    type Next = Self;

    fn certainty(&self) -> &Self::Certainty {
        &self.united.unified_actuality
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.truth_equals_certainty && self.element_is_science {
            Comparison::Corresponds
        } else {
            Comparison::Contradiction(NoPhenomenologicalDiscrepancy)
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        trace.record(
            Self::CITATION,
            TransitionKind::Reconciliation,
            Self::NAME,
            "Spirit knows itself conceptually in the form of Spirit (Truth == Self-Certainty)",
            "Zero discrepancy: the I reflects into itself within its own differentiated negative content",
            "Pure element of Science established; Spirit now examines the existence of Science in Time and actual History",
        );
        self
    }
}

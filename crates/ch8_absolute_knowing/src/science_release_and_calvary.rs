//! Part III of Chapter VIII (`VIII.¶37–44`, `[M528–M531]`):
//! **The Ether of Science (*Logic*), Free Self-Externalization into Sense-Certainty,
//! Nature (Space), and History (Time), Inwardizing Recollection (*Er-Innerung*),
//! Comprehended History, the Calvary of Absolute Spirit, and the Schiller Finale**.
//!
//! Having overcome consciousness's heterogeneity, Spirit enters the pure ether of
//! **Science** (*Wissenschaft* — the *Science of Logic*, `VIII.¶37–38`), where
//! every pure conceptual moment corresponds structurally to a generic permutation
//! (*Gestalt*) of manifest Spirit. Yet knowing also knows its **limit** (*Grenze*),
//! and *"to know its limit is tantamount to knowingly sacrificing itself"* (`VIII.¶40`).
//!
//! Through this supereminent free self-externalization (*Entäußerung*), Spirit:
//! 1. Releases itself back into immediate **sense-consciousness** (`VIII.¶39`),
//!    closing the methodological circle of the *Phenomenology*.
//! 2. Externalizes its being into **Space** as **Nature** — living, immediate
//!    becoming that generates the subject (`VIII.¶40`).
//! 3. Externalizes its pure self into **Time** as **History** — the slow, stately
//!    **gallery of portraits** (*Galerie von Bildern*) preserved across the **night
//!    of self-consciousness** via inwardizing **Recollection** (*Er-Innerung*,
//!    `VIII.¶41–43`).
//! 4. Unites contingent **History** and the **Science of knowledge in process of
//!    appearing** (*Phenomenology*) as **Comprehended History** (*begriffene
//!    Geschichte*): the **recollective internalization** and **Calvary / Golgotha
//!    of Absolute Spirit** (*die Schädelstätte des absoluten Geistes*), without
//!    which it would dwell in lifeless isolation — sealed by Hegel's adaptation of
//!    Friedrich Schiller's *"Friendship"* (`VIII.¶44`).

use dialectic::{
    AbsoluteKnowledge, AnSich, AnUndFuerSich, BookPart, Citation, FuerAnderes, FuerSich,
    ManifestSpiritInRepresentation, Moment, PhenomenologicalTrace, Sublate, TransitionKind,
};

use crate::time_and_history_of_thought::ModernPhilosophyRecollection;

// ---------------------------------------------------------------------------
// Citations for Part III (VIII.¶37–44, [M528–M531])
// ---------------------------------------------------------------------------

/// `VIII.¶37–38 [M528–M529]`: The pure ether of Science (*Logic*) vs. Phenomenology
/// of Spirit; exact correspondence between abstract moments of Science and shapes of Spirit.
pub const CIT_ETHER_OF_SCIENCE: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 37, 38, 528, 529);

/// `VIII.¶39–40 [M529–M530]`: Free release back into sense-consciousness; knowing
/// one's limit as knowing how to sacrifice oneself (*Entäußerung*) into Nature (Space).
pub const CIT_FREE_RELEASE_AND_NATURE: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 39, 40, 529, 530);

/// `VIII.¶41–43 [M530]`: History (externalization in Time), gallery of portraits,
/// night of self-consciousness, inwardizing recollection (*Er-Innerung*), and the
/// succession of the realm of spirits.
pub const CIT_HISTORY_AND_RECOLLECTION: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 41, 43, 530, 530);

/// `VIII.¶44 [M530–M531]`: Comprehended History (*begriffene Geschichte*), the
/// Calvary of Absolute Spirit, and the Schiller chalice finale.
pub const CIT_CALVARY_AND_SCHILLER: Citation =
    Citation::new(BookPart::Ch8AbsoluteKnowing, 44, 44, 530, 531);

/// Hegel's concluding poetic seal adapted from the last stanza of Friedrich
/// Schiller's poem *"Friendship"* (`VIII.¶44 [M531]`, Fuss & Dobbins p. 408).
pub const SCHILLER_CHALICE: &str =
    "from the chalice of this realm of spirits\ndoes there foam forth to Geist its infinity.";

// ===========================================================================
// 1. The Pure Ether of Science & Logic-Phenomenology Correspondence (VIII.¶37–38)
// ===========================================================================

/// Contrasts the mode of movement in *Phenomenology of Spirit* against the
/// *Science of Logic* (`VIII.¶38 [M528–M529]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScientificElement {
    /// Phenomenology of Spirit: each moment exhibits a discrepancy between
    /// knowledge and truth and shifts between consciousness/representation and
    /// self-consciousness.
    PhenomenologyWithDiscrepancy,
    /// Pure Science (*Science of Logic*): discrepancy is superseded; each moment
    /// has pure conceptual form directly uniting objective truth and knowing self.
    PureLogicInEtherOfConception,
}

/// One structural pairing between an abstract logical category of Science
/// (*Science of Logic*) and its corresponding generic shape (*Gestalt*) of
/// manifest Spirit (`VIII.¶38 [M529]`):
/// *"to each abstract moment of science there corresponds a generic permutation
/// of manifest spirit. While existentially engaged spirit is no richer than
/// science, in content it is no poorer."*
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicalShapeCorrespondence {
    pub logic_moment: &'static str,
    pub phenomenological_shape: &'static str,
    pub book_part: BookPart,
}

/// The pure ether of **Science** (`VIII.¶37–38 [M528–M529]`): Spirit has
/// concluded the process of embodying itself under consciousness's heterogeneity
/// and now unfolds its organic, internally grounded conceptual dynamic (*Logic*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtherOfScience {
    pub recollection: ModernPhilosophyRecollection,
    pub element: ScientificElement,
    pub existence_is_directly_thinking: bool,
    pub discrepancy_between_knowledge_and_truth: bool,
    pub logic_to_spirit_correspondences: Vec<LogicalShapeCorrespondence>,
}

impl EtherOfScience {
    /// Enters the pure ether of Science from the completed recollection of modern
    /// philosophy (`VIII.¶37–38`), establishing the isomorphism between Science
    /// (*Logic*) and manifest Spirit (*Phenomenology*).
    pub fn enter(
        recollection: ModernPhilosophyRecollection,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let correspondences = vec![
            LogicalShapeCorrespondence {
                logic_moment: "Immediate Pure Being (Sein)",
                phenomenological_shape: "Sense-Certainty (The immediate This)",
                book_part: BookPart::Ch1SenseCertainty,
            },
            LogicalShapeCorrespondence {
                logic_moment: "Determinate Being / Thing & Properties (Dasein)",
                phenomenological_shape: "Perception (Thing as Also and One)",
                book_part: BookPart::Ch2Perception,
            },
            LogicalShapeCorrespondence {
                logic_moment: "Essence, Appearance, Force, Law & Infinity",
                phenomenological_shape: "Force and Understanding (Inverted World)",
                book_part: BookPart::Ch3ForceAndUnderstanding,
            },
            LogicalShapeCorrespondence {
                logic_moment: "Being-for-Self & Infinite Self-Relation",
                phenomenological_shape: "Self-Consciousness (Desire, Mastery/Servitude, Unhappy Consciousness)",
                book_part: BookPart::Ch4SelfConsciousness,
            },
            LogicalShapeCorrespondence {
                logic_moment: "Subjective Concept, Judgment & Syllogism",
                phenomenological_shape: "Reason (Observational, Active, Law-Testing)",
                book_part: BookPart::Ch5Reason,
            },
            LogicalShapeCorrespondence {
                logic_moment: "Objectivity & Realized Ethical Idea",
                phenomenological_shape: "Spirit (Ethical Life, Culture, Morality & Forgiveness)",
                book_part: BookPart::Ch6Spirit,
            },
            LogicalShapeCorrespondence {
                logic_moment: "Absolute Idea in Representational Immediacy",
                phenomenological_shape: "Religion (Natural, Art, Manifest Community)",
                book_part: BookPart::Ch7Religion,
            },
            LogicalShapeCorrespondence {
                logic_moment: "The Absolute Idea Knowing Itself (Pure Method)",
                phenomenological_shape: "Absolute Knowing (Science of Pure Conception)",
                book_part: BookPart::Ch8AbsoluteKnowing,
            },
        ];

        trace.record(
            CIT_ETHER_OF_SCIENCE,
            TransitionKind::Sublation,
            "The Ether of Science (Transition into the Science of Logic)",
            "Spirit attains the pure element of conceptual presence where existence is directly thinking",
            "Phenomenology's discrepancy between knowledge and truth vanishes in pure Science; yet Science is neither richer nor poorer in content than existentially engaged Spirit",
            "Every abstract moment of the Science of Logic corresponds to a generic shape of manifest Spirit",
        );

        Self {
            recollection,
            element: ScientificElement::PureLogicInEtherOfConception,
            existence_is_directly_thinking: true,
            discrepancy_between_knowledge_and_truth: false,
            logic_to_spirit_correspondences: correspondences,
        }
    }

    /// Verifies Hegel's parity thesis (`VIII.¶38 [M529]`): existentially engaged
    /// Spirit is neither richer nor poorer in content than Science.
    pub fn spirit_and_science_content_equal(&self) -> bool {
        self.logic_to_spirit_correspondences.len() == 8
            && !self.discrepancy_between_knowledge_and_truth
    }

    /// Advances to Science's free release back into immediate sense-consciousness
    /// and recognition of its limit (`VIII.¶39–40`).
    pub fn recognize_limit_and_freedom(self) -> KnowingOnesLimit {
        let return_to_sense = SenseCertaintyReturn {
            relinquished_pure_conception_form: true,
            returned_to_immediate_sense_consciousness: "immediate self-identity amidst diversity: certainty of what is directly present (sense-consciousness, the beginning from which we started)",
            supereminent_freedom_and_surety: true,
        };

        KnowingOnesLimit {
            ether_of_science: self,
            sense_certainty_return: return_to_sense,
            limit_maxim: "To know its limit is tantamount to knowingly sacrificing itself (seine Grenze wissen, heißt sich aufzuopfern wissen)",
        }
    }
}

// ===========================================================================
// 2. Free Release into Sense-Certainty, Sacrifice, Nature (Space) (VIII.¶39–40)
// ===========================================================================

/// Science's free transition back into immediate sense-consciousness (`VIII.¶39 [M529]`):
/// emancipating itself even from the form of its own self constitutes *"the
/// supereminent freedom and surety of its self-knowledge"*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenseCertaintyReturn {
    pub relinquished_pure_conception_form: bool,
    pub returned_to_immediate_sense_consciousness: &'static str,
    pub supereminent_freedom_and_surety: bool,
}

/// Spirit knowing its own limit (*Grenze*, `VIII.¶40 [M529–M530]`):
/// *"Knowing knows not only itself but also what's negatively complementary to it —
/// that is, knows its limit. And to know its limit is tantamount to knowingly
/// sacrificing itself."*
///
/// Consuming `self` via [`KnowingOnesLimit::sacrifice_into_externalization`]
/// enacts this sacrifice (*Entäußerung*) through Rust's move semantics, freely
/// releasing Spirit simultaneously into **Space (Nature)** and **Time (History)**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowingOnesLimit {
    pub ether_of_science: EtherOfScience,
    pub sense_certainty_return: SenseCertaintyReturn,
    pub limit_maxim: &'static str,
}

/// **Nature** (`VIII.¶40 [M530]`): Spirit's free externalization of its being in
/// **Space** — its living, immediate becoming, the endless externalization of its
/// ongoing existence and the process that generates the subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NatureInSpace {
    pub spatial_externalization: FuerAnderes<&'static str>,
    pub living_immediate_becoming: bool,
    pub generates_the_subject: bool,
}

/// Result of Spirit's free sacrifice (*Entäußerung*, `VIII.¶39–40`): holds both
/// externalizations — **Nature** in Space and **History** in Time — alongside the
/// preserved moment of the Ether of Science and the return to Sense-Certainty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualExternalization {
    pub manifest_religion: Moment<ManifestSpiritInRepresentation>,
    pub sense_certainty_return: Moment<SenseCertaintyReturn>,
    pub ether_of_science_preserved: Moment<EtherOfScience>,
    pub nature_in_space: NatureInSpace,
    pub history_in_time: HistoryInTime,
}

impl KnowingOnesLimit {
    /// Performs the supereminent sacrifice (*Aufopferung* / *Entäußerung*, `VIII.¶39–40`):
    /// consumes `self` by move and freely releases Spirit into **Space (Nature)**
    /// and **Time (History)**.
    pub fn sacrifice_into_externalization(
        self,
        trace: &mut PhenomenologicalTrace,
    ) -> DualExternalization {
        let nature = NatureInSpace {
            spatial_externalization: AnSich::new("Spirit's immediate being")
                .externalize(|_| "Space — Nature as living, immediate becoming and endless externalization generating the subject"),
            living_immediate_becoming: true,
            generates_the_subject: true,
        };

        let history = HistoryInTime::unfold_gallery();

        trace.record(
            CIT_FREE_RELEASE_AND_NATURE,
            TransitionKind::Externalization,
            "Supereminent Freedom, Sacrifice of Limit & Externalization into Nature (Space)",
            self.limit_maxim,
            "Mere pure conception withholding itself from externality would lack complete freedom; knowing knows its negative complement — its limit",
            "Spirit freely releases itself back into Sense-Certainty and sacrifices itself into Space (Nature: living immediate becoming generating the subject) and Time (History)",
        );

        let manifest_religion = self
            .ether_of_science
            .recollection
            .sublated_time
            .standpoint
            .united
            .manifest_religion
            .clone();

        DualExternalization {
            manifest_religion,
            sense_certainty_return: Moment::preserve(
                "SenseCertaintyReturn",
                self.sense_certainty_return,
            ),
            ether_of_science_preserved: Moment::preserve("EtherOfScience", self.ether_of_science),
            nature_in_space: nature,
            history_in_time: history,
        }
    }
}

// ===========================================================================
// 3. History (Time), Gallery of Portraits, Night & Recollection (VIII.¶41–43)
// ===========================================================================

/// One portrait (*Bild*) in Spirit's historical **gallery of portraits**
/// (`VIII.¶41–43 [M530]`): endowed with the full wealth of Spirit, relieved by
/// its successor in the worldly realm yet preserved via inwardizing recollection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiritPortrait {
    pub title: &'static str,
    pub stage_depth: u8,
    pub substance_digested: &'static str,
}

/// The **night of its own self-consciousness** (`VIII.¶42 [M530]`): when Spirit
/// turns inward, leaves behind its bygone existence, and hands it over to
/// **Recollection (*Er-Innerung*)**, the superseded world is preserved and reborn
/// in knowledge so that the new Spirit — though seemingly starting afresh from
/// nothing — actually begins at a **more advanced stage**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NightOfSelfConsciousness {
    pub bygone_stage: u8,
    pub reborn_stage: u8,
    pub preserved_in_recollection: FuerSich<String>,
    pub appears_to_start_afresh: bool,
}

impl NightOfSelfConsciousness {
    /// Sublates a completed portrait into the night of self-consciousness and
    /// reborns it as a higher stage via *Er-Innerung* (`VIII.¶42`).
    pub fn inwardize_and_reborn(portrait: &SpiritPortrait) -> Self {
        Self {
            bygone_stage: portrait.stage_depth,
            reborn_stage: portrait.stage_depth + 1,
            preserved_in_recollection: FuerSich::new(format!(
                "Er-Innerung preserves '{}' ({}) as internalized, more advanced substance",
                portrait.title, portrait.substance_digested
            )),
            appears_to_start_afresh: true,
        }
    }

    /// Confirms that inward recollection elevates cultivation to a strictly higher stage.
    pub const fn starts_at_higher_stage(&self) -> bool {
        self.reborn_stage > self.bygone_stage
    }
}

/// **History** (`VIII.¶41–43 [M530]`): Spirit externalized in **Time** — a knowing,
/// self-mediative becoming (*ein wissendes, sich vermittelndes Werden*), a negating
/// that is negative of itself, manifesting as a stately progression of spirits
/// (*eine Galerie von Bildern*) moving slowly because the Self must penetrate and
/// digest the entire wealth of its substance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryInTime {
    pub temporal_self_negation: &'static str,
    pub gallery_of_portraits: Vec<SpiritPortrait>,
    pub inwardizations: Vec<NightOfSelfConsciousness>,
    pub depth_disclosed_as_extension_and_time: bool,
}

impl HistoryInTime {
    /// Unfolds the slow, stately gallery of portraits across the succession of
    /// the realm of spirits (`VIII.¶41–43`).
    pub fn unfold_gallery() -> Self {
        let gallery = vec![
            SpiritPortrait {
                title: "Immediate Ethical World (Greek Polis)",
                stage_depth: 1,
                substance_digested: "living ethical harmony shattered into divine vs. human law",
            },
            SpiritPortrait {
                title: "Self-Estranged World of Culture & Enlightenment",
                stage_depth: 2,
                substance_digested: "alienation, pure insight, utility, and total freedom",
            },
            SpiritPortrait {
                title: "Moral Conscience & Reconciled Forgiveness",
                stage_depth: 3,
                substance_digested: "self-certain duty, confession, and mutual Yes of forgiveness",
            },
            SpiritPortrait {
                title: "Manifest Religious Community (Gemeinde)",
                stage_depth: 4,
                substance_digested: "incarnation, death of the abstract beyond, living communal Spirit",
            },
            SpiritPortrait {
                title: "Absolute Self-Knowing Spirit (Science)",
                stage_depth: 5,
                substance_digested: "pure conceptual comprehension disclosing Spirit's entire depth",
            },
        ];

        let inwardizations = gallery
            .iter()
            .map(NightOfSelfConsciousness::inwardize_and_reborn)
            .collect();

        Self {
            temporal_self_negation: "knowing, self-mediative becoming in Time — an externalization that is itself self-distantiative (a negating negative of itself)",
            gallery_of_portraits: gallery,
            inwardizations,
            depth_disclosed_as_extension_and_time: true,
        }
    }

    /// Verifies that every transition through the night of self-consciousness
    /// elevates Spirit to a strictly higher stage (`VIII.¶42`).
    pub fn all_reborn_stages_elevated(&self) -> bool {
        !self.inwardizations.is_empty()
            && self
                .inwardizations
                .iter()
                .all(NightOfSelfConsciousness::starts_at_higher_stage)
    }
}

impl DualExternalization {
    /// Gathers Nature (Space) and History (Time / Gallery of Portraits / *Er-Innerung*)
    /// into **Comprehended History** (*begriffene Geschichte*) and the **Calvary of
    /// Absolute Spirit** (`VIII.¶41–44 [M530–M531]`).
    pub fn comprehend_history(self, trace: &mut PhenomenologicalTrace) -> ComprehendedHistory {
        trace.record(
            CIT_HISTORY_AND_RECOLLECTION,
            TransitionKind::Recollection,
            "History (Gallery of Portraits), Night of Self-Consciousness & Er-Innerung",
            "History is Spirit externalized in Time: a slow, stately gallery of portraits where each spirit relieves its predecessor",
            "Each new spirit seems to begin afresh as though everything prior were lost",
            "Inward recollection (Er-Innerung) preserves bygone existence in the night of self-consciousness as higher internalized substance, disclosing Spirit's conceptual depth",
        );

        let contingent_history = AnSich::new(
            "History: preservation of spirits viewed from their spontaneous existence appearing in the form of contingency",
        );
        let science_of_appearing_knowledge = FuerSich::new(
            "Science of knowledge in process of appearing (Phenomenology of Spirit): preservation viewed from their conceptual organization",
        );

        let comprehended_unity = science_of_appearing_knowledge
            .reconcile_with_in_itself(contingent_history, |science, hist| {
                format!("Comprehended History (begriffene Geschichte) = [{hist}] + [{science}]")
            });

        let calvary = CalvaryOfAbsoluteSpirit {
            recollective_internalization: "Er-Innerung (inwardizing recollection preserving the entire realm of spirits)",
            calvary_or_golgotha: "die Schädelstätte des absoluten Geistes (the Calvary of Absolute Spirit)",
            reality_truth_and_certainty_of_throne: true,
            avoids_lifeless_isolation: true,
            lifeless_isolation_contrast: "das leblose Einsame (lifeless isolation without the realm of spirits)",
            schiller_chalice: SCHILLER_CHALICE,
        };

        trace.record(
            CIT_CALVARY_AND_SCHILLER,
            TransitionKind::Reconciliation,
            "Comprehended History, Calvary of Absolute Spirit & Schiller Finale",
            comprehended_unity.actual().clone(),
            "Without the Calvary of Absolute Spirit and the recollected realm of spirits, the Absolute would dwell in lifeless isolation (das leblose Einsame)",
            format!(
                "Recollective internalization and Calvary constitute the reality, truth, and certainty of Spirit's throne: \"{}\"",
                SCHILLER_CHALICE.replace('\n', " / ")
            ),
        );

        ComprehendedHistory {
            manifest_religion: self.manifest_religion,
            sense_certainty_return: self.sense_certainty_return,
            ether_of_science: self.ether_of_science_preserved,
            nature_in_space: self.nature_in_space,
            history_in_time: self.history_in_time,
            comprehended_unity,
            calvary,
        }
    }
}

// ===========================================================================
// 4. Comprehended History, Calvary of Absolute Spirit & Schiller Finale (VIII.¶44)
// ===========================================================================

/// **The Calvary / Golgotha of Absolute Spirit** (*die Schädelstätte des absoluten
/// Geistes*, `VIII.¶44 [M531]`): together with recollective internalization
/// (*Er-Innerung*), it forms the reality, truth, and certainty of Absolute Spirit's
/// throne — without which Spirit would exist in **lifeless isolation**
/// (*das leblose Einsame*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalvaryOfAbsoluteSpirit {
    pub recollective_internalization: &'static str,
    pub calvary_or_golgotha: &'static str,
    pub reality_truth_and_certainty_of_throne: bool,
    pub avoids_lifeless_isolation: bool,
    pub lifeless_isolation_contrast: &'static str,
    pub schiller_chalice: &'static str,
}

/// **Comprehended History** (*begriffene Geschichte*, `VIII.¶44 [M530–M531]`):
/// the union of contingent **History** (*Geschichte*) and the **Science of
/// knowledge in process of appearing** (*Wissenschaft des erscheinenden Wissens*),
/// culminating in [`AbsoluteKnowledge`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComprehendedHistory {
    pub manifest_religion: Moment<ManifestSpiritInRepresentation>,
    pub sense_certainty_return: Moment<SenseCertaintyReturn>,
    pub ether_of_science: Moment<EtherOfScience>,
    pub nature_in_space: NatureInSpace,
    pub history_in_time: HistoryInTime,
    pub comprehended_unity: AnUndFuerSich<String>,
    pub calvary: CalvaryOfAbsoluteSpirit,
}

impl Sublate<AbsoluteKnowledge> for ComprehendedHistory {
    fn sublate(self, _trace: &mut PhenomenologicalTrace) -> AbsoluteKnowledge {
        let pure_concept = AnUndFuerSich::new(format!(
            "Absolute Knowing (Begriff): {} | Calvary: {} | Throne: truth & self-certainty united",
            self.comprehended_unity.actual(),
            self.calvary.calvary_or_golgotha,
        ));

        AbsoluteKnowledge {
            manifest_religion: self.manifest_religion,
            representation_sublated_into_concept: true,
            time_sublated_by_concept: true,
            nature_and_history_released: self.nature_in_space.living_immediate_becoming
                && self.history_in_time.all_reborn_stages_elevated(),
            pure_concept,
            schiller_chalice: self.calvary.schiller_chalice,
        }
    }
}

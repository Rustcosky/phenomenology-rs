//! Chapter VI Introduction (`VI.1–9`, `[M289–M291]`) and VI.A Opening:
//! Pristine Spirit's Self-Sundering (`VI.10–11`, `[M291–M292]`).
//!
//! Reason becomes **Spirit** (*Geist*) when its certainty of being all reality
//! is raised to **truth** — when it is aware of itself as its world and its
//! world as itself (`VI.1`, `[M289]`). Whereas Chapters I–V traced abstract
//! shapes of consciousness (*Gestalten nur eines Bewußtseins*), Chapter VI
//! traces actualized **shapes of a world** (*Gestalten einer Welt*, `VI.7`,
//! `[M290]`):
//!
//! 1. **Pristine Ethical Life** (*Sittlichkeit*) founding in **Legal Status**
//!    (`VI.8`, `[M290]` -> `VI.A`)
//! 2. **Self-Estranged Spirit** split into Culture (*Bildung*) and Faith
//!    (*Glaube*), revolutionized by Enlightenment (`VI.8`, `[M290–M291]` -> `VI.B`)
//! 3. **Spirit Certain of Itself** — Morality (*Moralität*) and Conscience
//!    (*Gewissen*) (`VI.8–9`, `[M291]` -> `VI.C`)

use std::fmt;

use dialectic::{
    AnSich, AnUndFuerSich, BookPart, Citation, Comparison, EthicalSubstance, FuerAnderes,
    FuerSich, Moment, PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness,
    SpeculativeProposition, Sublate, Syllogism, TransitionKind,
};

use super::ethical_world::EthicalWorld;

/// Fuss & Dobbins citation for Chapter VI Introduction (`VI.1–9`, `[M289–M291]`).
pub const CIT_SPIRIT_INTRO: Citation = Citation::new(BookPart::Ch6Spirit, 1, 9, 289, 291);

/// Fuss & Dobbins citation for VI.A Opening: Pristine Spirit's self-sundering
/// (`VI.10–11`, `[M291–M292]`).
pub const CIT_PRISTINE_SUNDERING: Citation = Citation::new(BookPart::Ch6Spirit, 10, 11, 291, 292);

/// Returns paragraph-coverage entries for `VI.1–11` (`[M289–M292]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "Chapter VI Introduction: Reason Raised to Spirit, Actual World, and Preview of Spirit's Three Worlds",
            rust_module: "ethical::spirit_intro",
            citation: CIT_SPIRIT_INTRO,
            core_concepts: &[
                "Spirit (Geist)",
                "Ethical Substance as Unmoved Ground",
                "Collective Achievement (Werk Aller und Jeder)",
                "Shape of a World (Gestalt einer Welt)",
                "Three Worlds of Spirit",
            ],
        },
        SectionCoverage {
            heading: "VI.A Pristine Spirit: Sundering of Simple Ethical Substance into Substance and Consciousness",
            rust_module: "ethical::spirit_intro",
            citation: CIT_PRISTINE_SUNDERING,
            core_concepts: &[
                "Pristine Spirit (Wahrer Geist)",
                "Self-Sundering (Entzweiung)",
                "Human Law vs Divine Law",
                "Cognizant and Ignorant Self-Consciousness",
            ],
        },
    ]
}

/// The prior shapes of consciousness recollected as ephemeral abstractions
/// sustained within Spirit as their ground (`VI.5–6`, `[M289–M290]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbstractMomentOfSpirit {
    /// Spirit holding to the moment in which it is evident to itself as an
    /// objective, matter-of-fact reality while abstracting from its own
    /// presence-to-self (`VI.6`, `[M289–M290]`).
    Consciousness {
        sense_certainty: &'static str,
        perception: &'static str,
        understanding: &'static str,
    },
    /// Spirit holding to the opposing moment in which its object is its own
    /// presence-to-self (`VI.6`, `[M290]`).
    SelfConsciousness { object_is_presence_to_self: &'static str },
    /// Consciousness "in possession of reason" (*Vernunft habend*): bearing the
    /// category in principle, traversing observational immediacy (`AnSich`),
    /// active self-assertion (`FuerSich`), and formalistic abiding concern
    /// (*die Sache selbst*, `VI.1–2, VI.6`, `[M289–M290]`).
    PossessedReason {
        observational_an_sich: &'static str,
        active_fuer_sich: &'static str,
        formal_abiding_concern: &'static str,
    },
}

impl AbstractMomentOfSpirit {
    /// Explains why this isolated standpoint is an abstraction rather than an
    /// actual world (`VI.5–7`, `[M289–M290]`).
    pub const fn why_abstract(&self) -> &'static str {
        match self {
            Self::Consciousness { .. } => {
                "Abstracts from the fact that objective matter-of-fact reality is Spirit's own presence-to-self"
            }
            Self::SelfConsciousness { .. } => {
                "Fixates on presence-to-self in isolation from objectively existent substance"
            }
            Self::PossessedReason { .. } => {
                "Merely possesses the category in principle without seeing reason as its own actual ethical world"
            }
        }
    }
}

/// The three realized worlds (*Gestalten einer Welt*) previewed by Hegel as the
/// full arc of Chapter VI (`VI.7–9`, `[M290–M291]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpiritWorldStage {
    /// **VI.A**: Vibrant ethical world in pristine truth, foundering into the
    /// formalistic universality of legal right (*Rechtszustand*).
    PristineEthicalWorld {
        element: &'static str,
        dissolves_into: &'static str,
    },
    /// **VI.B**: Spirit internally divided between the here-and-now realm of
    /// culture (*Bildung*) and the realm beyond of faith (*Glaube*),
    /// revolutionized by insight and enlightenment (*Aufklärung*).
    SelfEstrangedDividedWorld {
        here_and_now: &'static str,
        realm_beyond: &'static str,
        revolutionized_by: &'static str,
    },
    /// **VI.C**: Self-consciousness comprehending itself as what is fundamental
    /// in morality (*Moralität*) and, as conscience (*Gewissen*), becoming
    /// Spirit certain of itself.
    MoralWorldView {
        standpoint: &'static str,
        culmination: &'static str,
    },
}

/// The living polarity of actual ethical substance (`VI.3–4`, `[M289]`):
/// simultaneously the unmoved solid ground of everyone's action AND the
/// self-sacrificial communal way of life continuously dissolved and engendered
/// by the action of each and all (*Werk Aller und Jeder*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubstanceActionPolarity {
    /// Imperturbable, indissoluble ground and point of departure for the
    /// activity of everyone (*unbewegte feste Grund und Ausgangspunkt*, `VI.3`).
    pub unmoved_ground: AnSich<&'static str>,
    /// Noetic inner principle, common purpose, and goal of all self-conscious
    /// beings (`VI.3`).
    pub common_purpose: AnUndFuerSich<&'static str>,
    /// Collective achievement engendering itself via the unifying and
    /// equalizing action of each and all (`VI.4`).
    pub collective_achievement: FuerSich<&'static str>,
    /// Benevolent, self-sacrificial way of life (*sich aufopfernde Wesen*)
    /// within which each rends common existence to take his portion, thereby
    /// ensouling substance (`VI.4`).
    pub self_sacrificial_dissolution: FuerAnderes<&'static str>,
}

impl SubstanceActionPolarity {
    /// Constructs the vibrant polarity of ethical substance (`VI.3–4`, `[M289]`).
    pub fn actual_ethical_reality() -> Self {
        Self {
            unmoved_ground: AnSich::new(
                "Imperturbable, indissoluble ground and point of departure for everyone's activity",
            ),
            common_purpose: AnUndFuerSich::new(
                "Noetic inner principle, common purpose, and goal of all self-conscious beings",
            ),
            collective_achievement: FuerSich::new(
                "Collective achievement engendered by the unifying and equalizing action of each and all (Werk Aller und Jeder)",
            ),
            self_sacrificial_dissolution: FuerAnderes::new(
                "Benevolent, self-sacrificial way of life dissolved into individual selves and thereby vibrantly real",
            ),
        }
    }

    /// Ethical substance is vibrantly real rather than moribund precisely
    /// because it dissolves itself into individual selfhood and action (`VI.4`).
    pub fn is_vibrantly_real(&self) -> bool {
        !self.unmoved_ground.implicit().is_empty()
            && !self.collective_achievement.explicit().is_empty()
            && !self.self_sacrificial_dissolution.mediated().is_empty()
    }
}

/// The syllogism of ethical self-consciousness mediating universal ethical
/// essence and individuated actuality (`VI.10`, `[M291]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicalMediationSyllogism {
    /// Triadic mediation:
    /// - `universal`: all-encompassing ethical essence and purpose (`AnSich`)
    /// - `particular`: self-consciousness as endless intermediary nexus (`FuerSich`)
    /// - `singular`: individuated ethical achievement brought into actuality (`AnUndFuerSich`)
    pub syllogism: Syllogism<AnSich<&'static str>, FuerSich<&'static str>, AnUndFuerSich<&'static str>>,
}

impl EthicalMediationSyllogism {
    /// Builds the intermediating syllogism of `VI.10` (`[M291]`).
    pub fn new() -> Self {
        Self {
            syllogism: Syllogism::new(
                AnSich::new("All-encompassing ethical essence and purpose"),
                FuerSich::new(
                    "Self-consciousness elevating individuated actuality to essence and realizing essence in action",
                ),
                AnUndFuerSich::new("Unity of self and ethical substance as actual achieved reality"),
            ),
        }
    }

    /// Closes the syllogism into achieved actual ethical unity (`VI.10`).
    pub fn realize_unity(self) -> String {
        self.syllogism.mediate(|u, p, s| {
            format!(
                "{} --[{}]--> {}",
                u.into_inner(),
                p.into_inner(),
                s.into_inner()
            )
        })
    }
}

impl Default for EthicalMediationSyllogism {
    fn default() -> Self {
        Self::new()
    }
}

/// Certainty claimed by pristine ethical Spirit at the threshold of `VI.A`
/// (`VI.7, VI.10`, `[M290–M291]`): simple, guileless identity of self and
/// ethical world embodied in the life of a whole people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PristineSpiritCertainty {
    pub aware_of_world_as_self: bool,
    pub simple_guileless_immediacy: bool,
    pub people_as_insular_world: &'static str,
}

/// Truth revealed as soon as pristine Spirit takes action (`VI.10–11`,
/// `[M291–M292]`): simple ethical substance sunders into substance vs
/// consciousness and bifurcates into Human Law and Divine Law.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SunderedEthicalReality {
    pub substance_divided_into: (&'static str, &'static str),
    pub consciousness_cognitively_split: bool,
    pub individual_self_will_emerge_at_ethos_end: bool,
}

/// Immanent contradiction of unmediated pristine Spirit (`VI.10–11`,
/// `[M291–M292]`): simple ethical immediacy cannot remain static; taking
/// action inevitably sunders it into two opposing ethical powers and a
/// cognitively split self-consciousness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PristineSpiritContradiction {
    pub summary: &'static str,
    pub bifurcated_powers: (&'static str, &'static str),
    pub cognitive_split: &'static str,
}

impl fmt::Display for PristineSpiritContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({} vs {}; {})",
            self.summary,
            self.bifurcated_powers.0,
            self.bifurcated_powers.1,
            self.cognitive_split
        )
    }
}

/// **Pristine Spirit** (*Wahrer Geist*, `VI.1–11`, `[M289–M292]`):
/// Reason's certainty of being all reality elevated to the truth of an actual
/// ethical world, poised at the moment action sunders its guileless immediacy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PristineEthicalSpirit {
    ethical_substance: Moment<EthicalSubstance>,
    polarity: SubstanceActionPolarity,
    recollected_abstractions: Vec<AbstractMomentOfSpirit>,
    three_worlds_preview: [SpiritWorldStage; 3],
    certainty: PristineSpiritCertainty,
}

impl PristineEthicalSpirit {
    /// Raises Chapter V's [`EthicalSubstance`] into Spirit (`VI.1–9`, `[M289–M291]`):
    /// executes the speculative proposition `"Reason is Spirit"` via recoil
    /// (*Gegenstoß*) so that Reason is no longer an abstract category possessed
    /// by an individual ego, but an objectively actual ethical World (*Welt*).
    pub fn emerge_from_reason(
        input: EthicalSubstance,
        trace: &mut PhenomenologicalTrace,
    ) -> Self {
        let speculative = SpeculativeProposition::new(
            Moment::preserve("EthicalSubstance", input),
            SubstanceActionPolarity::actual_ethical_reality(),
            "Reason is Spirit when its certainty of being all reality is raised to truth",
        );

        // Speculative recoil: Spirit's actual ethical world is the true subject
        // sustaining all prior rational determinations as its moments (VI.1, VI.5).
        let recoiled = speculative.recoil();
        let (polarity, ethical_substance) = recoiled.comprehend(|world_polarity, substance| {
            (world_polarity, substance)
        });

        let recollected_abstractions = vec![
            AbstractMomentOfSpirit::Consciousness {
                sense_certainty: "Immediate sensuous This",
                perception: "Thing with many properties",
                understanding: "Force, law, and supersensuous world",
            },
            AbstractMomentOfSpirit::SelfConsciousness {
                object_is_presence_to_self: "Desire, recognition, stoic/skeptical/unhappy self",
            },
            AbstractMomentOfSpirit::PossessedReason {
                observational_an_sich: "Instinctive finding of unity as sheer being",
                active_fuer_sich: "One-sided presence-to-self at odds with being-in-itself",
                formal_abiding_concern: "Die Sache selbst, arbitrary lawgiving and formal law-testing",
            },
        ];

        let three_worlds_preview = [
            SpiritWorldStage::PristineEthicalWorld {
                element: "Edenic ethical life of a whole people (Sittlichkeit)",
                dissolves_into: "Formalistic universality of legal right (Rechtszustand)",
            },
            SpiritWorldStage::SelfEstrangedDividedWorld {
                here_and_now: "Cultural realm (Bildung) chiseled out in hard reality",
                realm_beyond: "World of faith (Glaube) in the element of pure thought",
                revolutionized_by: "Insight and its disseminator, Enlightenment (Aufklärung)",
            },
            SpiritWorldStage::MoralWorldView {
                standpoint: "Morality comprehending itself as actual self-conscious essence",
                culmination: "Conscience (Gewissen) — Spirit certain of itself",
            },
        ];

        trace.record(
            CIT_SPIRIT_INTRO,
            TransitionKind::Sublation,
            "Chapter VI Introduction: Reason Raised to Spirit (Geist)",
            "Reason possesses the category in principle and formally tests ethical laws",
            "Formal law-testing stands outside ethical substance; prior shapes of consciousness were isolated abstractions sustained only within Spirit",
            "Spirit emerges as an actual ethical World (Gestalt einer Welt) — simultaneously unmoved ground and collective self-sacrificial achievement (Werk Aller und Jeder)",
        );

        Self {
            ethical_substance,
            polarity,
            recollected_abstractions,
            three_worlds_preview,
            certainty: PristineSpiritCertainty {
                aware_of_world_as_self: true,
                simple_guileless_immediacy: true,
                people_as_insular_world: "Ethical life of a whole people (Volk)",
            },
        }
    }

    /// Borrows the living substance/action polarity (`VI.3–4`).
    pub const fn polarity(&self) -> &SubstanceActionPolarity {
        &self.polarity
    }

    /// Borrows the prior abstract shapes recollected inside Spirit (`VI.5–6`).
    pub fn recollected_abstractions(&self) -> &[AbstractMomentOfSpirit] {
        &self.recollected_abstractions
    }

    /// Borrows the preview of Spirit's three historical worlds (`VI.8–9`).
    pub const fn three_worlds_preview(&self) -> &[SpiritWorldStage; 3] {
        &self.three_worlds_preview
    }

    /// Borrows the preserved [`EthicalSubstance`] inherited from Chapter V.
    pub const fn ethical_substance(&self) -> &Moment<EthicalSubstance> {
        &self.ethical_substance
    }
}

impl ShapeOfConsciousness for PristineEthicalSpirit {
    const NAME: &'static str = "Pristine Spirit: Immediate Ethical Substance (Wahrer Geist)";
    const CITATION: Citation = CIT_PRISTINE_SUNDERING;

    type Certainty = PristineSpiritCertainty;
    type Truth = SunderedEthicalReality;
    type Contradiction = PristineSpiritContradiction;
    type Next = EthicalWorld;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        // Because Spirit in its simple truth is a form of conscious existence,
        // taking action necessarily dissevers its integral moments (VI.10–11).
        Comparison::Contradiction(PristineSpiritContradiction {
            summary: "Taking action sunders simple ethical Spirit into substance vs consciousness and divides substance internally",
            bifurcated_powers: ("Human Law (menschliches Gesetz)", "Divine Law (göttliches Gesetz)"),
            cognitive_split: "Self-consciousness aligns with one power alone and becomes at once cognizant and ignorant — self-deceived in what it knows",
        })
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let mediation = EthicalMediationSyllogism::new().realize_unity();

        trace.record(
            CIT_PRISTINE_SUNDERING,
            TransitionKind::Externalization,
            Self::NAME,
            "Simple, guileless ethical truth where substance and self-consciousness abide in immediate unity",
            "Taking action sunders ethical Spirit into substance vs consciousness, bifurcates substance into Human Law and Divine Law, and splits knowledge into cognizance and ignorance",
            format!(
                "Mediating syllogism ({mediation}) unfolds into VI.A.a The Ethical World articulated into Polis and Family"
            ),
        );

        EthicalWorld::from_pristine_spirit(self.ethical_substance, self.polarity)
    }
}

impl Sublate<EthicalWorld> for PristineEthicalSpirit {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> EthicalWorld {
        self.experience(trace)
    }
}

//! **VI.B.3. Total Freedom and Terror** (*Die absolute Freiheit und der
//! Schrecken*, `VI.241–269`, `[M385–M394]`).
//!
//! Utility's thin remaining veil of objecthood collapses (`VI.241–244`), and
//! the undivided substance of **Total Freedom** ascends the throne of the world
//! with no power capable of resisting it (`VI.245–246`). Modeling Rousseau's
//! **General Will** and the French Revolution:
//!
//! 1. **Ascent & Dissolution of Estates** (`VI.241–248`): every individual will
//!    claims directly to *be* the undivided general will — rejecting silent
//!    assent and representation — dissolving all social estates, classes, and
//!    mediating spiritual spheres above the corpse of both prior worlds.
//! 2. **Impossibility of Positive Work** (`VI.249–253`): any constitutional
//!    separation of powers (legislative, judicial, executive), representative
//!    assembly, or executive act requires particularization and excludes all
//!    other wills — leaving Total Freedom incapable of any positive deed, only
//!    the **Frenzy of Eradication / Fury of Destruction** (*Furie des
//!    Verschwindens*, `VI.253`).
//! 3. **The Reign of Terror** (`VI.254–259`): cold abstract universality clashes
//!    directly with obstinate atomic singularity. Any victorious **Faction**
//!    becomes "the government" and is automatically culpable merely for
//!    governing (`VI.257`); against mere inward intention, **falling under
//!    suspicion has the same import and effect as being actually guilty**
//!    (`VI.258`); execution delivers the **coldest and starkest of deaths** —
//!    *"no more significance than chopping up a head of cabbage or downing a
//!    gulp of water"* (`VI.256`).
//! 4. **Dialectical Reversal of Terror -> Moral Spirit** (`VI.260–269`):
//!    mortal fear of the absolute master Death breaks stubborn atomicity
//!    (`VI.261`), yet Spirit does *not* simply revolve back on the wheel of
//!    necessity to old estates (`VI.262–264`). Because Total Freedom strips
//!    away every positive surrogate (honor, wealth, wit, heaven, utility), its
//!    pure negativity is unmediatedly one with self-consciousness — reversing
//!    meaningless death into the sheer positivity of **pure knowing and pure
//!    willing** (`VI.265–268`), passing over into another realm of self-conscious
//!    spirit: **Moral Spirit** (`VI.269`, [`dialectic::AbsoluteFreedomOutcome`]).

use std::fmt;

use dialectic::{
    AbsoluteFreedomOutcome, BookPart, Citation, Comparison, DeterminateNegation, FuerSich, Moment,
    PhenomenologicalTrace, SectionCoverage, ShapeOfConsciousness, Sublate, TransitionKind,
};

use super::enlightenment::EnlightenmentTruthOutcome;

/// Hegel's rejection of representative proxy under Total Freedom (`VI.252` `[M389]`).
pub const NO_REPRESENTATIVE_PROXY_MAXIM: &str =
    "Wherever the self is merely 'represented' and figuratively present, it isn't actually present; where a proxy stands in for it, it itself isn't there.";

/// Hegel's characterization of death under the Reign of Terror (`VI.256` `[M390]`).
pub const COLDEST_STARKEST_DEATH_QUOTE: &str =
    "the coldest and starkest of deaths, one having no more significance than chopping up a head of cabbage or downing a gulp of water";

/// Hegel's verdict on revolutionary suspicion (`VI.258` `[M391]`).
pub const SUSPICION_EQUALS_GUILT_MAXIM: &str =
    "Just falling under suspicion takes the place of, or has the same import and effect as, being actually guilty.";

// ---------------------------------------------------------------------------
// Ascent of Total Freedom & Impossibility of Positive Work (VI.241–253)
// ---------------------------------------------------------------------------

/// The mediating social spheres and cultural institutions dissolved when
/// Total Freedom ascends the throne of the world (`VI.246–248`, `[M387–M388]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DissolvedSocialSphere {
    FeudalEstatesAndClasses,
    SpecializedOccupationalStations,
    SeparateStatePowerAndWealthDomains,
    IndependentRealmOfFaith,
}

/// Any attempt by Total Freedom to accomplish a **positive** constitutional,
/// legislative, or executive work (`VI.250–253`, `[M388–M389]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PositiveWorkAttempt {
    /// Dividing the state into legislative, judicial, and executive powers
    /// and specialized stations in life (`VI.251`).
    ConstitutionalSeparationOfPowers,
    /// Claiming individuals participate through elected proxies / silent assent (`VI.252`).
    RepresentativeAssembly,
    /// Concentrating execution in a single acting head or governing committee (`VI.253`).
    ExecutiveDecree { acting_head: String },
}

/// Immanent reason why a [`PositiveWorkAttempt`] contradicts Total Freedom and
/// forces it into purely negative action (`VI.250–253`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositiveWorkImpossibility {
    pub attempted: PositiveWorkAttempt,
    pub violates_undivided_general_will: bool,
    pub reduces_to_frenzy_of_eradication: bool,
    pub reason: &'static str,
}

impl fmt::Display for PositiveWorkImpossibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Positive work ({:?}) impossible under Total Freedom: {}",
            self.attempted, self.reason
        )
    }
}

/// Contradiction of **Total Freedom on the Throne of the World** (`VI.241–253`):
/// every individual will insists on directly *being* the entire undivided
/// general will, dissolving all estates yet proving structurally incapable of
/// any positive deed or constitution — collapsing into the **Frenzy of
/// Eradication** (*Furie des Verschwindens*, `VI.253`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalFreedomContradiction {
    pub positive_work_impossible: bool,
    pub only_negative_action_remains: bool,
    pub frenzy_of_eradication_triggered: bool,
    pub summary: &'static str,
}

impl fmt::Display for TotalFreedomContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **Total Freedom on the Throne of the World** (`VI.241–253`, `[M385–M389]`):
/// Rousseau's authentic General Will seizing direct actuality after Utility's
/// object-veil collapses, dissolving all social estates above the thin pall of
/// gas of the vacuous *être suprême*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalFreedomThrone {
    pub enlightenment_truth: Moment<EnlightenmentTruthOutcome>,
    pub dissolved_spheres: Vec<DissolvedSocialSphere>,
    pub thin_pall_of_etre_supreme: &'static str,
    pub accepts_representative_proxy: bool,
    pub certainty_claim: String,
}

impl TotalFreedomThrone {
    /// Ascends the throne of the world once Utility's object-form collapses (`VI.241–248`).
    pub fn ascend_from_utility(enlightenment_truth: EnlightenmentTruthOutcome) -> Self {
        Self {
            enlightenment_truth: Moment::preserve(
                "EnlightenmentTruthOutcome",
                enlightenment_truth,
            ),
            dissolved_spheres: vec![
                DissolvedSocialSphere::FeudalEstatesAndClasses,
                DissolvedSocialSphere::SpecializedOccupationalStations,
                DissolvedSocialSphere::SeparateStatePowerAndWealthDomains,
                DissolvedSocialSphere::IndependentRealmOfFaith,
            ],
            thin_pall_of_etre_supreme:
                "Above the corpse of both worlds hovers only a thin pall of gas — the final exhalation of a vacuous être suprême",
            accepts_representative_proxy: false,
            certainty_claim: "The undivided general will of every single individual ascends the throne of the world, directly legislating and enacting all deeds of the whole".to_string(),
        }
    }

    /// Tests any proposed positive constitutional or executive deed against
    /// Total Freedom's own criterion (`VI.250–253`): EVERY attempt fails
    /// immanently and leaves only the **Frenzy of Eradication**!
    pub fn attempt_positive_work(
        &self,
        attempt: PositiveWorkAttempt,
    ) -> Result<(), PositiveWorkImpossibility> {
        let reason = match &attempt {
            PositiveWorkAttempt::ConstitutionalSeparationOfPowers => {
                "Apportioning legislative, judicial, and executive powers confines each person to one limited branch, destroying all-comprehensive self-consciousness"
            }
            PositiveWorkAttempt::RepresentativeAssembly => NO_REPRESENTATIVE_PROXY_MAXIM,
            PositiveWorkAttempt::ExecutiveDecree { .. } => {
                "To get anything done the general will must individualize into a single acting head, immediately excluding all other individuals from the totality of the act"
            }
        };

        Err(PositiveWorkImpossibility {
            attempted: attempt,
            violates_undivided_general_will: true,
            reduces_to_frenzy_of_eradication: true,
            reason,
        })
    }
}

impl ShapeOfConsciousness for TotalFreedomThrone {
    const NAME: &'static str = "Total Freedom (General Will & Frenzy of Eradication)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 241, 253, 385, 389);

    type Certainty = String;
    type Truth = &'static str;
    type Contradiction = TotalFreedomContradiction;
    type Next = ReignOfTerror;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        let sep_fails = self
            .attempt_positive_work(PositiveWorkAttempt::ConstitutionalSeparationOfPowers)
            .is_err();
        let rep_fails = self
            .attempt_positive_work(PositiveWorkAttempt::RepresentativeAssembly)
            .is_err();
        let exec_fails = self
            .attempt_positive_work(PositiveWorkAttempt::ExecutiveDecree {
                acting_head: "Committee of Public Safety".to_string(),
            })
            .is_err();

        if sep_fails && rep_fails && exec_fails {
            Comparison::Contradiction(TotalFreedomContradiction {
                positive_work_impossible: true,
                only_negative_action_remains: true,
                frenzy_of_eradication_triggered: true,
                summary: "Incapable of any positive constitutional, representative, or executive deed without excluding other wills, Total Freedom collapses into purely negative action: the Frenzy of Eradication (Furie des Verschwindens)",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Self::CITATION,
            TransitionKind::DeterminateNegation,
            Self::NAME,
            self.certainty_claim.clone(),
            contradiction,
            "With all mediating spheres destroyed, abstract universal freedom turns directly against the lone remaining object — the obstinate atomic singular self — inaugurating the Reign of Terror",
        );

        ReignOfTerror::erupt_from_frenzy(self)
    }
}

// ---------------------------------------------------------------------------
// The Reign of Terror: Faction, Suspicion = Guilt, Coldest Death (VI.254–259)
// ---------------------------------------------------------------------------

/// A ruling **Faction** calling itself `"the government"` under the Terror
/// (`VI.257`, `[M390]`): because governing requires particular willing and
/// excludes others, the very act of governing renders it factious and guilty!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactionGovernment {
    pub faction_name: String,
    pub governs_actively: bool,
}

impl FactionGovernment {
    /// Proves Hegel's paradox of revolutionary government (`VI.257`):
    /// simply *governing* makes any victorious faction a particular will
    /// guilty of crime against the general will!
    pub const fn is_automatically_culpable_as_faction(&self) -> bool {
        self.governs_actively
    }

    /// Evaluates a citizen suspected of harboring an opposing inward intention
    /// (`VI.258`, `[M391]`): because opposing will has no overt positive deed,
    /// mere suspicion immediately equals guilt and entails bare execution!
    pub fn judge_citizen(&self, citizen: &str, under_suspicion: bool) -> RevolutionaryTribunalVerdict {
        if under_suspicion {
            RevolutionaryTribunalVerdict {
                citizen: citizen.to_string(),
                under_suspicion: true,
                deemed_guilty: true,
                overt_crime_required: false,
                sentence: COLDEST_STARKEST_DEATH_QUOTE,
                maxim: SUSPICION_EQUALS_GUILT_MAXIM,
            }
        } else {
            RevolutionaryTribunalVerdict {
                citizen: citizen.to_string(),
                under_suspicion: false,
                deemed_guilty: false,
                overt_crime_required: false,
                sentence: "Spared only until inward intent falls under suspicion",
                maxim: SUSPICION_EQUALS_GUILT_MAXIM,
            }
        }
    }
}

/// Verdict issued by the Terror's governing faction (`VI.256–258`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevolutionaryTribunalVerdict {
    pub citizen: String,
    pub under_suspicion: bool,
    pub deemed_guilty: bool,
    pub overt_crime_required: bool,
    pub sentence: &'static str,
    pub maxim: &'static str,
}

/// Earlier cultural alienations contrasted with Terror's pure, surrogate-less
/// negativity (`VI.264`, `[M392–M393]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SurrogateOfEarlierCulture {
    HonorAndWealth,
    ArticulateWitOfTornConsciousness,
    BelieversHeaven,
    EnlightenmentUtility,
}

/// Contradiction of the **Reign of Terror** (`VI.254–265`, `[M389–M393]`):
/// expecting the general will to affirm every person positively, consciousness
/// instead beholds its own negative essence in mortal terror — yet precisely
/// because this negativity offers *no* positive surrogate, meaningless death
/// reverses into the sheer positivity of **pure knowing and pure willing**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrorContradiction {
    pub faction_government_inherently_culpable: bool,
    pub suspicion_equals_guilt: bool,
    pub death_as_chopping_cabbage_or_gulp_of_water: bool,
    pub pure_negativity_reverses_into_pure_knowing_and_willing: bool,
    pub summary: &'static str,
}

impl fmt::Display for TerrorContradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.summary)
    }
}

/// **The Reign of Terror** (*Der Schrecken*, `VI.254–269`, `[M389–M394]`):
/// the unmediated collision between the cold abstract public universal and the
/// obstinate atomic self — ending in mortal fear of the absolute master Death,
/// whose surrogate-less negativity flips inward into **Moral Spirit**!
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReignOfTerror {
    pub throne: Moment<TotalFreedomThrone>,
    pub government: FactionGovernment,
    pub sample_verdict: RevolutionaryTribunalVerdict,
    pub death_characterization: &'static str,
    pub fear_of_lord_death_breaks_atomicity: bool,
    pub escapes_wheel_of_necessity: bool,
    pub certainty_claim: String,
}

impl ReignOfTerror {
    /// Erupts once the Frenzy of Eradication confronts the lone remaining
    /// object — the atomic singular self (`VI.254–259`).
    pub fn erupt_from_frenzy(throne: TotalFreedomThrone) -> Self {
        let government = FactionGovernment {
            faction_name: "Victorious Revolutionary Faction ('The Government')".to_string(),
            governs_actively: true,
        };
        let sample_verdict = government.judge_citizen("Atomic Individual Suspect", true);
        Self {
            throne: Moment::preserve("TotalFreedomThrone", throne),
            government,
            sample_verdict,
            death_characterization: COLDEST_STARKEST_DEATH_QUOTE,
            fear_of_lord_death_breaks_atomicity: true,
            escapes_wheel_of_necessity: true,
            certainty_claim: "The governing faction purifies the general will by executing every suspected particular will".to_string(),
        }
    }

    /// Explains why Total Freedom's negativity differs fundamentally from
    /// every earlier surrogate-laden alienation in Culture (`VI.262–264`),
    /// preventing Spirit from merely spinning endlessly on the wheel of necessity!
    pub const fn strips_all_positive_surrogates(surrogate: SurrogateOfEarlierCulture) -> bool {
        match surrogate {
            SurrogateOfEarlierCulture::HonorAndWealth
            | SurrogateOfEarlierCulture::ArticulateWitOfTornConsciousness
            | SurrogateOfEarlierCulture::BelieversHeaven
            | SurrogateOfEarlierCulture::EnlightenmentUtility => true,
        }
    }
}

impl DeterminateNegation for ReignOfTerror {
    type Negated = AbsoluteFreedomOutcome;

    /// Executes the profound dialectical reversal of `VI.265–269` (`[M393–M394]`):
    ///
    /// 1. Mortal fear of the absolute master Death breaks stubborn atomicity
    ///    and dissolves rigid fixed masses (`terror_dissolved_fixed_masses: true`, `VI.261`).
    /// 2. Because the general will is *purely negative* with nothing positive to
    ///    offer in return, it is *unmediatedly one* with self-consciousness:
    ///    meaningless death reverses in inner principle into **sheer positivity** (`VI.265`).
    /// 3. What vanishes is merely the abstract immediacy of the atomic point;
    ///    what emerges is **pure knowing and pure willing** (`VI.266–268`), passing
    ///    over into another realm of self-conscious spirit: **Moral Spirit** (`VI.269`).
    fn determinate_negate(self) -> Self::Negated {
        let legal_status = self
            .throne
            .get()
            .enlightenment_truth
            .get()
            .legal_status
            .clone();

        AbsoluteFreedomOutcome {
            legal_status,
            terror_dissolved_fixed_masses: self.fear_of_lord_death_breaks_atomicity,
            moral_self_certain_will: FuerSich::new(
                "Pure knowing and pure willing: universal will internalized as self-certain Moral Spirit passing into another realm (VI.266–269)".to_string(),
            ),
        }
    }
}

impl Sublate<AbsoluteFreedomOutcome> for ReignOfTerror {
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> AbsoluteFreedomOutcome {
        let contradiction = match self.examine() {
            Comparison::Contradiction(c) => c.to_string(),
            Comparison::Corresponds => "Resolved".to_string(),
        };
        trace.record(
            Citation::new(BookPart::Ch6Spirit, 254, 259, 389, 391),
            TransitionKind::Inversion,
            "The Reign of Terror (Faction, Suspicion & Coldest Death)",
            self.certainty_claim.clone(),
            contradiction,
            format!(
                "Mortal terror exposes Total Freedom's negative essence ({})",
                self.death_characterization
            ),
        );

        let outcome = self.determinate_negate();

        trace.record(
            Citation::new(BookPart::Ch6Spirit, 260, 269, 391, 394),
            TransitionKind::Sublation,
            "Dialectical Reversal of Terror -> Moral Spirit",
            "Fear of the absolute master Death threatens to fling Spirit back onto the wheel of necessity of old estates",
            "Total Freedom stripped away every positive surrogate (honor, wealth, wit, heaven, utility); pure negativity with nothing in return is unmediatedly one with self-consciousness",
            format!(
                "Meaningless death flips into sheer positivity: {} (passing over into another land: Moral Spirit)",
                outcome.moral_self_certain_will.explicit()
            ),
        );

        outcome
    }
}

impl ShapeOfConsciousness for ReignOfTerror {
    const NAME: &'static str = "The Reign of Terror (Die absolute Freiheit und der Schrecken)";
    const CITATION: Citation = Citation::new(BookPart::Ch6Spirit, 254, 269, 389, 394);

    type Certainty = String;
    type Truth = FuerSich<String>;
    type Contradiction = TerrorContradiction;
    type Next = AbsoluteFreedomOutcome;

    fn certainty(&self) -> &Self::Certainty {
        &self.certainty_claim
    }

    fn examine(&self) -> Comparison<Self::Contradiction> {
        if self.government.is_automatically_culpable_as_faction()
            && self.sample_verdict.deemed_guilty
        {
            Comparison::Contradiction(TerrorContradiction {
                faction_government_inherently_culpable: true,
                suspicion_equals_guilt: true,
                death_as_chopping_cabbage_or_gulp_of_water: true,
                pure_negativity_reverses_into_pure_knowing_and_willing: true,
                summary: "The governing faction is culpable simply for governing; suspicion equals guilt and executes the coldest death (chopping cabbage / gulp of water) — until absolute fear of Death turns surrogate-less negativity inward into pure knowing and willing",
            })
        } else {
            Comparison::Corresponds
        }
    }

    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next {
        self.sublate(trace)
    }
}

/// Executes **VI.B.3 Total Freedom and Terror** (`VI.241–269`, `[M385–M394]`):
/// Utility -> Total Freedom ascending the throne -> Impossibility of Positive
/// Work / Frenzy of Eradication -> Reign of Terror (Faction, Suspicion, Coldest
/// Death) -> Fear of Death & Pure Knowing/Willing -> [`AbsoluteFreedomOutcome`].
pub fn run(
    input: EnlightenmentTruthOutcome,
    trace: &mut PhenomenologicalTrace,
) -> AbsoluteFreedomOutcome {
    let throne = TotalFreedomThrone::ascend_from_utility(input);
    let terror = throne.experience(trace);
    terror.experience(trace)
}

/// Returns all [`SectionCoverage`] entries for `VI.241–269` (`[M385–M394]`).
pub fn sections() -> Vec<SectionCoverage> {
    vec![
        SectionCoverage {
            heading: "VI.B.3. Total Freedom and Terror: General Will Ascending the Throne of the World",
            rust_module: "culture::total_freedom_and_terror",
            citation: Citation::new(BookPart::Ch6Spirit, 241, 248, 385, 388),
            core_concepts: &[
                "Collapse of Utility's object-veil into Subject",
                "Rousseau's General Will (undivided universal will of each)",
                "Ascending the throne of the world",
                "Dissolution of all estates and social apportionments",
                "Thin pall of gas of vacuous être suprême",
            ],
        },
        SectionCoverage {
            heading: "Impossibility of Positive Work, Rejection of Representation, and Frenzy of Eradication",
            rust_module: "culture::total_freedom_and_terror",
            citation: Citation::new(BookPart::Ch6Spirit, 249, 253, 388, 389),
            core_concepts: &[
                "Impossibility of constitutional separation of powers",
                "Rejection of representative proxy",
                "Exclusion of others by executive decision",
                "Frenzy of Eradication (Furie des Verschwindens)",
            ],
        },
        SectionCoverage {
            heading: "The Reign of Terror: Faction Government, Suspicion as Guilt, and Coldest Death",
            rust_module: "culture::total_freedom_and_terror",
            citation: Citation::new(BookPart::Ch6Spirit, 254, 259, 389, 391),
            core_concepts: &[
                "Cold public universal vs. obstinate atomic self",
                "Coldest and starkest death (chopping cabbage / gulp of water)",
                "Government as victorious, inherently culpable Faction",
                "Being suspected has the same import and effect as being guilty",
            ],
        },
        SectionCoverage {
            heading: "Dialectical Reversal of Terror: Fear of Death, Pure Knowing/Willing, and Passage to Moral Spirit",
            rust_module: "culture::total_freedom_and_terror",
            citation: Citation::new(BookPart::Ch6Spirit, 260, 269, 391, 394),
            core_concepts: &[
                "Fear of the absolute master Death breaking stubborn atomicity",
                "Escaping the wheel of necessity (no cultural surrogates left)",
                "Meaningless death flipping into sheer positivity",
                "General will internalized as pure knowing and pure willing",
                "Passage into another realm: Moral Spirit",
            ],
        },
    ]
}

//! The phenomenological observer (*für uns* — "for us"): records every
//! experience, immanent contradiction, determinate negation, and sublation
//! occurring "behind the back of consciousness" (*hinter seinem Rücken*,
//! Introduction ¶26–28 `[M68–M69]`).

use std::fmt;

use crate::citation::{BookPart, Citation};

/// The logical character of a recorded dialectical movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransitionKind {
    /// *Bestimmte Negation*: contradiction yields a specific new determination rather than empty void.
    DeterminateNegation,
    /// *Aufhebung*: cancellation of immediacy, preservation as moment, elevation to higher shape.
    Sublation,
    /// *Umkehrung des Bewußtseins*: reversal of consciousness where the new true object arises behind its back.
    Reversal,
    /// *Verkehrung*: inversion of a determination into its polar opposite (e.g., Inverted World, Rameau's disruption).
    Inversion,
    /// *Entäußerung*: self-externalization / alienation into objectivity, culture, or nature.
    Externalization,
    /// *Er-Innerung*: inwardizing recollection gathering externalized shapes into self-knowledge.
    Recollection,
    /// *Versöhnung*: mutual recognition and reconciliation (e.g., Forgiveness, Community, Absolute Knowing).
    Reconciliation,
    /// Critique of a deficient standpoint, formal abstraction, or methodological illusion.
    Critique,
}

impl fmt::Display for TransitionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TransitionKind::DeterminateNegation => "Determinate Negation",
            TransitionKind::Sublation => "Sublation (Aufhebung)",
            TransitionKind::Reversal => "Reversal of Consciousness",
            TransitionKind::Inversion => "Inversion (Verkehrung)",
            TransitionKind::Externalization => "Externalization (Entäußerung)",
            TransitionKind::Recollection => "Recollection (Er-Innerung)",
            TransitionKind::Reconciliation => "Reconciliation (Versöhnung)",
            TransitionKind::Critique => "Immanent Critique",
        };
        f.write_str(s)
    }
}

/// One step in the experiential path (*Weg der Erfahrung*) observed *für uns*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialecticalEvent {
    pub citation: Citation,
    pub kind: TransitionKind,
    pub shape: String,
    pub certainty_claim: String,
    pub contradiction: String,
    pub determinate_result: String,
}

impl fmt::Display for DialecticalEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] ({}) {}\n  Certainty:     {}\n  Contradiction: {}\n  Result:        {}",
            self.citation,
            self.kind,
            self.shape,
            self.certainty_claim,
            self.contradiction,
            self.determinate_result
        )
    }
}

/// The accumulating phenomenological record witnessed by "us" (*für uns*),
/// preserving the memory of every superseded shape so that Spirit's journey
/// culminates in recollective Absolute Knowing (*Er-Innerung*).
#[derive(Debug, Default, Clone)]
pub struct PhenomenologicalTrace {
    events: Vec<DialecticalEvent>,
}

impl PhenomenologicalTrace {
    /// Creates an empty phenomenological trace at the inception of Science.
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Records a dialectical event occurring at a cited passage of the *Phenomenology*.
    pub fn record(
        &mut self,
        citation: Citation,
        kind: TransitionKind,
        shape: impl Into<String>,
        certainty_claim: impl Into<String>,
        contradiction: impl Into<String>,
        determinate_result: impl Into<String>,
    ) {
        self.events.push(DialecticalEvent {
            citation,
            kind,
            shape: shape.into(),
            certainty_claim: certainty_claim.into(),
            contradiction: contradiction.into(),
            determinate_result: determinate_result.into(),
        });
    }

    /// Returns all recorded dialectical events in experiential sequence.
    pub fn events(&self) -> &[DialecticalEvent] {
        &self.events
    }

    /// Returns all events belonging to a specific [`BookPart`].
    pub fn events_for(&self, part: BookPart) -> Vec<&DialecticalEvent> {
        self.events
            .iter()
            .filter(|e| e.citation.part == part)
            .collect()
    }

    /// Total number of dialectical movements recorded so far.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns `true` if no events have been recorded yet.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

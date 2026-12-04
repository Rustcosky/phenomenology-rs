//! Core dialectical traits and logical structures:
//!
//! - [`ShapeOfConsciousness`] (*Gestalt des Bewußtseins*): a standpoint with
//!   its own internal criterion comparing Certainty (*Gewißheit*) against Truth (*Wahrheit*)
//! - [`Sublate`] (*Aufheben*): move-based cancellation, preservation, and elevation
//! - [`DeterminateNegation`] (*bestimmte Negation*) vs [`AbstractNegation`] (skeptical void)
//! - [`SpeculativeProposition`] (*spekulativer Satz*, Preface ¶80–89)
//! - [`Syllogism`] (*Schluß* — Universal / Particular / Singular)

use std::fmt;

use crate::citation::Citation;
use crate::trace::PhenomenologicalTrace;

/// Result of comparing consciousness's own certainty (*für es*) against its
/// implicit truth (*an sich*) using consciousness's own internal criterion
/// (*Maßstab*, Introduction ¶18–25).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparison<C> {
    /// Certainty and Truth correspond (achieved only in Absolute Knowing).
    Corresponds,
    /// Certainty contradicts Truth, forcing consciousness to alter both its
    /// knowing and its object via determinate negation.
    Contradiction(C),
}

/// A *Gestalt des Bewußtseins* (Shape of Consciousness):
/// holds an explicit `Certainty` (*Gewißheit*) and an internal criterion for
/// testing whether its knowing matches its object (`Truth`).
///
/// Crucially, [`ShapeOfConsciousness::experience`] takes `self` **by value**:
/// Rust's move semantics enforce *Aufhebung* statically — once a shape undergoes
/// dialectical experience and collapses into its determinate negation, the
/// superseded immediacy can no longer be used directly.
pub trait ShapeOfConsciousness: Sized {
    /// Philosophical title of this shape.
    const NAME: &'static str;

    /// Exact Fuss & Dobbins / Meiner citation for this shape.
    const CITATION: Citation;

    /// What consciousness takes its object to be *for itself* (*Gewißheit*).
    type Certainty;

    /// What the object proves to be *in itself* (*Wahrheit*).
    type Truth;

    /// The specific immanent contradiction (*Widerspruch*) revealed when tested.
    type Contradiction: fmt::Display;

    /// The determinately negated successor shape arising from this experience.
    type Next;

    /// Returns what consciousness explicitly claims to know.
    fn certainty(&self) -> &Self::Certainty;

    /// Tests consciousness's certainty against its own internal criterion.
    fn examine(&self) -> Comparison<Self::Contradiction>;

    /// Undergoes phenomenological *Erfahrung* (experience): consumes `self`,
    /// logs the reversal in `trace` (*für uns*), and yields the successor shape.
    fn experience(self, trace: &mut PhenomenologicalTrace) -> Self::Next;
}

/// *Aufheben* (Sublation): simultaneously cancels (`self` is moved/consumed),
/// preserves (its truth survives as a moment), and elevates into `Target`.
pub trait Sublate<Target>: Sized {
    /// Consumes `self` and elevates its preserved truth into `Target`.
    fn sublate(self, trace: &mut PhenomenologicalTrace) -> Target;
}

/// *Bestimmte Negation* (Determinate Negation, Introduction ¶13 `[M62]`):
/// negating a specific content yields not empty nothingness, but the *nothing
/// of that from which it results* — a new, richer positive determination.
pub trait DeterminateNegation: Sized {
    /// The concrete, contentful successor produced by negating `Self`.
    type Negated;

    /// Performs determinate negation, consuming `self` to produce `Self::Negated`.
    fn determinate_negate(self) -> Self::Negated;
}

/// Abstract, merely skeptical negation (Introduction ¶12–13 `[M61–M62]`):
/// sees only pure nothingness (`()`) in every contradiction and stalls in empty void.
pub struct AbstractNegation;

impl AbstractNegation {
    /// Collapses any determination into sterile nothingness — the error of
    /// one-sided skepticism that Hegel contrasts with determinate negation.
    pub fn annihilate<T>(_value: T) {}
}

/// The *spekulativer Satz* (Speculative Proposition, Preface ¶80–89 `[M42–M48]`):
/// unlike an ordinary ratiocinative proposition where a static `Subject` merely
/// carries external `Predicate`s, in a speculative proposition (e.g., "God is Being",
/// "The actual is the universal", "The being of Spirit is a bone") the subject
/// passes over into the predicate, loses its fixed ground, and suffers a recoil
/// (*Gegenstoß*) back into the conceptual movement uniting both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeculativeProposition<S, P> {
    pub subject: S,
    pub predicate: P,
    pub sentence: &'static str,
}

impl<S, P> SpeculativeProposition<S, P> {
    /// Constructs a speculative proposition joining `subject` and `predicate`.
    pub const fn new(subject: S, predicate: P, sentence: &'static str) -> Self {
        Self {
            subject,
            predicate,
            sentence,
        }
    }

    /// Executes the speculative recoil (*Gegenstoß*): the predicate turns out to
    /// be the substance of the subject, inverting grammatical priority so that
    /// static predication dissolves into conceptual self-movement.
    pub fn recoil(self) -> SpeculativeProposition<P, S> {
        SpeculativeProposition {
            subject: self.predicate,
            predicate: self.subject,
            sentence: self.sentence,
        }
    }

    /// Sublates subject and predicate into their living conceptual unity.
    pub fn comprehend<C>(self, unify: impl FnOnce(S, P) -> C) -> C {
        unify(self.subject, self.predicate)
    }
}

/// Hegel's triadic *Schluß* (Syllogism): mediates `Universal`, `Particular`, and
/// `Singular` through a middle term (*Mitte*) — recurring across Observational
/// Reason, Ethical Substance, Culture, Revealed Religion (the Trinity), and
/// Absolute Knowing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllogism<U, P, S> {
    pub universal: U,
    pub particular: P,
    pub singular: S,
}

impl<U, P, S> Syllogism<U, P, S> {
    /// Constructs a syllogism relating universal, particular, and singular.
    pub const fn new(universal: U, particular: P, singular: S) -> Self {
        Self {
            universal,
            particular,
            singular,
        }
    }

    /// Closes the syllogism by mediating its extremes through the middle term.
    pub fn mediate<R>(self, close: impl FnOnce(U, P, S) -> R) -> R {
        close(self.universal, self.particular, self.singular)
    }
}

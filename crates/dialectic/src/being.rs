//! The four fundamental Hegelian determinations of being as glossed in the
//! Translators' Introduction (Fuss & Dobbins, pp. xxi–xxvii) and deployed
//! throughout the *Phenomenology of Spirit*:
//!
//! - [`AnSich<T>`] (*Ansichsein* / Being-in-itself): implicit potential (*dynamis*)
//! - [`FuerSich<T>`] (*Fürsichsein* / Being-for-itself): explicit active self-relation (*energeia*)
//! - [`FuerAnderes<T>`] (*Sein-für-Anderes* / Being-for-other): relational mediation through otherness
//! - [`AnUndFuerSich<T>`] (*An-und-fürsichsein* / Being-in-and-for-itself): mediated,
//!   self-determining actuality reconciled with its own otherness
//!
//! Rust's ownership model naturally enforces Hegelian development: transitioning
//! from implicit immediacy (`AnSich`) to externalization (`FuerAnderes`) or
//! explicit self-hood (`FuerSich`) *consumes* the unmediated stage by move.

use std::fmt;

/// *Ansichsein* (Being-in-itself): the intrinsic, latent potential (*dynamis*)
/// of an entity, substance, or consciousness prior to explicit self-actualization.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnSich<T> {
    latent: T,
}

impl<T> AnSich<T> {
    /// Wraps a value as implicit, unactualized potential (*an sich*).
    pub const fn new(latent: T) -> Self {
        Self { latent }
    }

    /// Inspects the implicit content without yet actualizing it.
    pub const fn implicit(&self) -> &T {
        &self.latent
    }

    /// *Anderswerden* / *Entäußerung*: implicit being steps outside its closed
    /// immediacy into relation with what is other than it.
    pub fn externalize<U>(self, into_other: impl FnOnce(T) -> U) -> FuerAnderes<U> {
        FuerAnderes {
            mediated: into_other(self.latent),
        }
    }

    /// Actualizes implicit potential into explicit self-related activity (*energeia*).
    pub fn actualize<U>(self, unfold: impl FnOnce(T) -> U) -> FuerSich<U> {
        FuerSich {
            active: unfold(self.latent),
        }
    }

    /// Releases the inner value directly.
    pub fn into_inner(self) -> T {
        self.latent
    }
}

/// *Fürsichsein* (Being-for-itself): active self-relatedness (*energeia*), what
/// an entity or consciousness explicitly is in its own activity and in its own eyes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FuerSich<T> {
    active: T,
}

impl<T> FuerSich<T> {
    /// Wraps a value as explicit, self-relating being-for-itself (*für sich*).
    pub const fn new(active: T) -> Self {
        Self { active }
    }

    /// Inspects the explicit self-relation.
    pub const fn explicit(&self) -> &T {
        &self.active
    }

    /// Any self-contained being-for-itself necessarily implicates itself with
    /// otherness (*Entäußerung*), discovering its relationality.
    pub fn relate_to_other<U>(self, relation: impl FnOnce(T) -> U) -> FuerAnderes<U> {
        FuerAnderes {
            mediated: relation(self.active),
        }
    }

    /// Reconciles explicit self-relation with its implicit substance (*an sich*)
    /// to yield mediated actuality (*an und für sich*).
    pub fn reconcile_with_in_itself<I, R>(
        self,
        in_itself: AnSich<I>,
        unify: impl FnOnce(T, I) -> R,
    ) -> AnUndFuerSich<R> {
        AnUndFuerSich {
            actual: unify(self.active, in_itself.latent),
        }
    }

    /// Releases the inner value.
    pub fn into_inner(self) -> T {
        self.active
    }
}

/// *Sein-für-Anderes* (Being-for-other): an entity's mediated existence through
/// its impact on, and negation by, what lies outside its immediate identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FuerAnderes<T> {
    mediated: T,
}

impl<T> FuerAnderes<T> {
    /// Wraps a value as relational being-for-other.
    pub const fn new(mediated: T) -> Self {
        Self { mediated }
    }

    /// Inspects the mediated relational determination.
    pub const fn mediated(&self) -> &T {
        &self.mediated
    }

    /// *Er-Innerung* (inwardizing reflection): returns from externalization into
    /// a richer, mediated being-for-itself.
    pub fn return_into_self<U>(self, reflect: impl FnOnce(T) -> U) -> FuerSich<U> {
        FuerSich {
            active: reflect(self.mediated),
        }
    }

    /// Sublates relational alienation directly into self-determining actuality.
    pub fn sublate_into_actuality<U>(self, unify: impl FnOnce(T) -> U) -> AnUndFuerSich<U> {
        AnUndFuerSich {
            actual: unify(self.mediated),
        }
    }

    /// Releases the inner value.
    pub fn into_inner(self) -> T {
        self.mediated
    }
}

/// *An-und-fürsichsein* (Being-in-and-for-itself): fully mediated,
/// self-determining actuality in which implicit substance and explicit subject
/// have achieved unity through the labor of the negative.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnUndFuerSich<T> {
    actual: T,
}

impl<T> AnUndFuerSich<T> {
    /// Constructs a mediated actual determination (*an und für sich*).
    pub const fn new(actual: T) -> Self {
        Self { actual }
    }

    /// Inspects the actualized concept.
    pub const fn actual(&self) -> &T {
        &self.actual
    }

    /// Even a settled actuality becomes the new immediate ground (*an sich*)
    /// for a higher stage of Spirit.
    pub fn become_new_immediacy(self) -> AnSich<T> {
        AnSich {
            latent: self.actual,
        }
    }

    /// Releases the inner value.
    pub fn into_inner(self) -> T {
        self.actual
    }
}

/// A preserved dialectical *Moment* (*das Moment*, from mechanical leverage):
/// an aspect that no longer subsists independently, having been cancelled as an
/// autonomous whole while remaining actively preserved within a higher unity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Moment<T> {
    label: &'static str,
    preserved: T,
}

impl<T> Moment<T> {
    /// Preserves a sublated determination as a dependent moment of a higher shape.
    pub const fn preserve(label: &'static str, preserved: T) -> Self {
        Self { label, preserved }
    }

    /// Philosophical label of this preserved moment.
    pub const fn label(&self) -> &'static str {
        self.label
    }

    /// Borrows the preserved inner determination.
    pub const fn get(&self) -> &T {
        &self.preserved
    }

    /// Extracts the preserved inner determination.
    pub fn into_inner(self) -> T {
        self.preserved
    }
}

impl<T: fmt::Display> fmt::Display for Moment<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Moment<{}>({})", self.label, self.preserved)
    }
}

//! Citations to the Fuss & Dobbins (2019) translation and Felix Meiner (1988)
//! German pagination (`[M...]`), plus paragraph-coverage audit metadata.

use std::fmt;

/// The ten major divisions of Hegel's *Phenomenology of Spirit* as organized in
/// the Fuss & Dobbins (2019) translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BookPart {
    /// Preface (`P.1–100`, `[M3–M57]`).
    Preface,
    /// Introduction (`In.1–28`, `[M58–M69]`).
    Introduction,
    /// Chapter I: Sense-Certainty (`I.1–24`, `[M70–M79]`).
    Ch1SenseCertainty,
    /// Chapter II: Perception (`II.1–28`, `[M80–M93]`).
    Ch2Perception,
    /// Chapter III: Force and Understanding (`III.1–60`, `[M94–M120]`).
    Ch3ForceAndUnderstanding,
    /// Chapter IV: Self-Certainty's Truth (`IV.1–95`, `[M121–M157]`).
    Ch4SelfConsciousness,
    /// Chapter V: Reason (`V.1–331`, `[M158–M288]`).
    Ch5Reason,
    /// Chapter VI: Spirit (`VI.1–396`, `[M289–M443]`).
    Ch6Spirit,
    /// Chapter VII: Religion (`VII.1–190`, `[M444–M516]`).
    Ch7Religion,
    /// Chapter VIII: Absolute Knowing (`VIII.1–44`, `[M517–M531]`).
    Ch8AbsoluteKnowing,
}

impl BookPart {
    /// All ten book parts in canonical phenomenological order.
    pub const ALL: [BookPart; 10] = [
        BookPart::Preface,
        BookPart::Introduction,
        BookPart::Ch1SenseCertainty,
        BookPart::Ch2Perception,
        BookPart::Ch3ForceAndUnderstanding,
        BookPart::Ch4SelfConsciousness,
        BookPart::Ch5Reason,
        BookPart::Ch6Spirit,
        BookPart::Ch7Religion,
        BookPart::Ch8AbsoluteKnowing,
    ];

    /// Short index abbreviation matching Fuss & Dobbins' Conceptual and Topical Index.
    pub const fn code(self) -> &'static str {
        match self {
            BookPart::Preface => "P",
            BookPart::Introduction => "In",
            BookPart::Ch1SenseCertainty => "I",
            BookPart::Ch2Perception => "II",
            BookPart::Ch3ForceAndUnderstanding => "III",
            BookPart::Ch4SelfConsciousness => "IV",
            BookPart::Ch5Reason => "V",
            BookPart::Ch6Spirit => "VI",
            BookPart::Ch7Religion => "VII",
            BookPart::Ch8AbsoluteKnowing => "VIII",
        }
    }

    /// Full chapter title as given in the Table of Contents.
    pub const fn title(self) -> &'static str {
        match self {
            BookPart::Preface => "Preface",
            BookPart::Introduction => "Introduction",
            BookPart::Ch1SenseCertainty => "Chapter I. Sense-Certainty: The This and Meaning",
            BookPart::Ch2Perception => "Chapter II. Perception: Things and Illusoriness",
            BookPart::Ch3ForceAndUnderstanding => {
                "Chapter III. Force and Understanding, Appearance and the Supersensuous World"
            }
            BookPart::Ch4SelfConsciousness => "Chapter IV. Self-Certainty's Truth",
            BookPart::Ch5Reason => "Chapter V. Reason: Its Certainty and Its Truth",
            BookPart::Ch6Spirit => "Chapter VI. Spirit",
            BookPart::Ch7Religion => "Chapter VII. Religion",
            BookPart::Ch8AbsoluteKnowing => "Chapter VIII. Absolute Knowing",
        }
    }

    /// Exact Fuss & Dobbins paragraph count for this division (`1..=expected_paragraphs()`).
    pub const fn expected_paragraphs(self) -> u16 {
        match self {
            BookPart::Preface => 100,
            BookPart::Introduction => 28,
            BookPart::Ch1SenseCertainty => 24,
            BookPart::Ch2Perception => 28,
            BookPart::Ch3ForceAndUnderstanding => 60,
            BookPart::Ch4SelfConsciousness => 95,
            BookPart::Ch5Reason => 331,
            BookPart::Ch6Spirit => 396,
            BookPart::Ch7Religion => 190,
            BookPart::Ch8AbsoluteKnowing => 44,
        }
    }

    /// Expected Felix Meiner (1988) page span `(start, end)` for this division.
    pub const fn expected_meiner_span(self) -> (u16, u16) {
        match self {
            BookPart::Preface => (3, 57),
            BookPart::Introduction => (58, 69),
            BookPart::Ch1SenseCertainty => (70, 79),
            BookPart::Ch2Perception => (80, 93),
            BookPart::Ch3ForceAndUnderstanding => (94, 120),
            BookPart::Ch4SelfConsciousness => (121, 157),
            BookPart::Ch5Reason => (158, 288),
            BookPart::Ch6Spirit => (289, 443),
            BookPart::Ch7Religion => (444, 516),
            BookPart::Ch8AbsoluteKnowing => (517, 531),
        }
    }

    /// Total Fuss & Dobbins paragraphs across the entire book (`1,296`).
    pub const TOTAL_PARAGRAPHS: usize = 100 + 28 + 24 + 28 + 60 + 95 + 331 + 396 + 190 + 44;
}

impl fmt::Display for BookPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title())
    }
}

/// A precise textual citation linking a Rust type, transition, or test back to
/// its Fuss & Dobbins paragraph range and Meiner German edition pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Citation {
    pub part: BookPart,
    pub para_start: u16,
    pub para_end: u16,
    pub meiner_start: u16,
    pub meiner_end: u16,
}

impl Citation {
    /// Creates a new citation spanning `para_start..=para_end` and `M{meiner_start}..=M{meiner_end}`.
    pub const fn new(
        part: BookPart,
        para_start: u16,
        para_end: u16,
        meiner_start: u16,
        meiner_end: u16,
    ) -> Self {
        Self {
            part,
            para_start,
            para_end,
            meiner_start,
            meiner_end,
        }
    }

    /// Number of Fuss & Dobbins paragraphs covered by this citation.
    pub const fn paragraph_count(self) -> u16 {
        if self.para_end >= self.para_start {
            self.para_end - self.para_start + 1
        } else {
            0
        }
    }
}

impl fmt::Display for Citation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.para_start == self.para_end {
            write!(
                f,
                "{}.¶{} [M{}–M{}]",
                self.part.code(),
                self.para_start,
                self.meiner_start,
                self.meiner_end
            )
        } else {
            write!(
                f,
                "{}.¶{}–{} [M{}–M{}]",
                self.part.code(),
                self.para_start,
                self.para_end,
                self.meiner_start,
                self.meiner_end
            )
        }
    }
}

/// Declares a Rust module/section's exact paragraph coverage for programmatic audit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionCoverage {
    pub heading: &'static str,
    pub rust_module: &'static str,
    pub citation: Citation,
    pub core_concepts: &'static [&'static str],
}

/// Complete structural manifest for one chapter crate, verifying that every
/// single paragraph in `1..=part.expected_paragraphs()` is mapped to Rust code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterManifest {
    pub part: BookPart,
    pub crate_name: &'static str,
    pub sections: Vec<SectionCoverage>,
}

/// Report produced when auditing a [`ChapterManifest`] for 100% paragraph coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageAudit {
    pub part: BookPart,
    pub expected_paragraphs: u16,
    pub covered_paragraphs: usize,
    pub missing_paragraphs: Vec<u16>,
    pub out_of_range_paragraphs: Vec<u16>,
}

impl CoverageAudit {
    /// Returns `true` if every single paragraph in `1..=expected_paragraphs` is covered
    /// and no out-of-range paragraph was claimed.
    pub fn is_complete(&self) -> bool {
        self.missing_paragraphs.is_empty() && self.out_of_range_paragraphs.is_empty()
    }
}

impl ChapterManifest {
    /// Audits whether the union of `sections` covers `1..=self.part.expected_paragraphs()`
    /// with zero gaps.
    pub fn audit(&self) -> CoverageAudit {
        let expected = self.part.expected_paragraphs();
        let mut seen = vec![false; (expected as usize) + 1];
        let mut out_of_range = Vec::new();

        for sec in &self.sections {
            assert_eq!(
                sec.citation.part, self.part,
                "Section '{}' claims part {:?} inside {:?} manifest",
                sec.heading, sec.citation.part, self.part
            );
            for p in sec.citation.para_start..=sec.citation.para_end {
                if p == 0 || p > expected {
                    out_of_range.push(p);
                } else {
                    seen[p as usize] = true;
                }
            }
        }

        let mut missing = Vec::new();
        let mut covered = 0usize;
        for p in 1..=expected {
            if seen[p as usize] {
                covered += 1;
            } else {
                missing.push(p);
            }
        }

        CoverageAudit {
            part: self.part,
            expected_paragraphs: expected,
            covered_paragraphs: covered,
            missing_paragraphs: missing,
            out_of_range_paragraphs: out_of_range,
        }
    }
}

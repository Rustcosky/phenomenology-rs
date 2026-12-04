//! Workspace-wide integration and fidelity audit tests for the Rust rewrite of
//! Hegel's *Phenomenology of Spirit*.

use dialectic::BookPart;
use phenomenology_of_spirit::{audit_entire_book, execute_phenomenology};

#[test]
fn entire_book_covers_all_1296_fuss_and_dobbins_paragraphs_with_zero_gaps() {
    let report = audit_entire_book();

    assert_eq!(report.chapter_audits.len(), BookPart::ALL.len());
    for (manifest, audit) in &report.chapter_audits {
        assert!(
            audit.is_complete(),
            "Chapter {:?} ({}) incomplete: covered {}/{}, missing={:?}, out_of_range={:?}",
            manifest.part,
            manifest.crate_name,
            audit.covered_paragraphs,
            audit.expected_paragraphs,
            audit.missing_paragraphs,
            audit.out_of_range_paragraphs
        );

        let (expected_m_start, expected_m_end) = manifest.part.expected_meiner_span();
        let min_m = manifest
            .sections
            .iter()
            .map(|s| s.citation.meiner_start)
            .min()
            .expect("chapter has at least one section");
        let max_m = manifest
            .sections
            .iter()
            .map(|s| s.citation.meiner_end)
            .max()
            .expect("chapter has at least one section");

        assert!(
            min_m >= expected_m_start.saturating_sub(1) && min_m <= expected_m_start + 1,
            "Chapter {:?} Meiner start {min_m} diverges from expected {expected_m_start}",
            manifest.part
        );
        assert!(
            max_m >= expected_m_end.saturating_sub(1) && max_m <= expected_m_end + 1,
            "Chapter {:?} Meiner end {max_m} diverges from expected {expected_m_end}",
            manifest.part
        );
    }

    assert!(report.is_complete());
    assert_eq!(report.total_expected_paragraphs, 1_296);
    assert_eq!(report.total_covered_paragraphs, 1_296);
}

#[test]
fn full_typestate_journey_executes_unbroken_from_preface_to_absolute_knowing_and_closes_circle() {
    let run = execute_phenomenology();

    assert!(run.absolute.representation_sublated_into_concept);
    assert!(run.absolute.time_sublated_by_concept);
    assert!(run.absolute.nature_and_history_released);
    assert!(!run.absolute.pure_concept.actual().is_empty());
    assert!(
        run.absolute
            .schiller_chalice
            .to_ascii_lowercase()
            .contains("chalice")
    );

    // Every single division of the book must emit substantive dialectical events in order.
    let mut last_part_rank: Option<BookPart> = None;
    for event in run.trace.events() {
        assert!(!event.shape.trim().is_empty(), "empty shape in {event}");
        assert!(
            !event.certainty_claim.trim().is_empty(),
            "empty certainty_claim in {event}"
        );
        assert!(
            !event.contradiction.trim().is_empty(),
            "empty contradiction in {event}"
        );
        assert!(
            !event.determinate_result.trim().is_empty(),
            "empty determinate_result in {event}"
        );
        assert!(
            event.citation.para_start >= 1
                && event.citation.para_end <= event.citation.part.expected_paragraphs(),
            "out-of-range citation {} in event {}",
            event.citation,
            event.shape
        );
        if let Some(prev) = last_part_rank {
            assert!(
                event.citation.part >= prev,
                "trace regressed from {:?} to {:?} at {}",
                prev,
                event.citation.part,
                event.shape
            );
        }
        last_part_rank = Some(event.citation.part);
    }

    for part in BookPart::ALL {
        let count = run.trace.events_for(part).len();
        assert!(
            count >= 3,
            "BookPart {:?} recorded too few dialectical events ({count})",
            part
        );
    }

    // Close the Hegelian circle back to the Preface's scientific standpoint.
    let (circle_preface, trace) = run.close_the_circle();
    assert!(circle_preface.substance_is_subject);
    assert!(circle_preface.speculative_method_ready);
    assert!(!circle_preface.preserved_insights.is_empty());
    assert!(trace.len() >= 80, "expected rich trace across entire book, got {}", trace.len());
}

//! Executable CLI runner for the Rust rewrite of Hegel's *Phenomenology of Spirit*.

use std::env;
use std::process::ExitCode;

use dialectic::BookPart;
use phenomenology_of_spirit::{audit_entire_book, execute_phenomenology};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("summary") => {
            print_summary();
            ExitCode::SUCCESS
        }
        Some("audit") => {
            let ok = print_audit();
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("trace") => {
            print_full_trace();
            ExitCode::SUCCESS
        }
        Some("chapter") => match args.get(1).and_then(|s| parse_part(s)) {
            Some(part) => {
                print_chapter(part);
                ExitCode::SUCCESS
            }
            None => {
                eprintln!(
                    "Error: specify a chapter (P, In, 1..8, or I..VIII). Example: `cargo run -- chapter IV`"
                );
                ExitCode::FAILURE
            }
        },
        Some("help" | "-h" | "--help") => {
            print_help();
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("Unknown command `{other}`.\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn parse_part(raw: &str) -> Option<BookPart> {
    match raw.to_ascii_lowercase().as_str() {
        "p" | "0" | "preface" => Some(BookPart::Preface),
        "in" | "intro" | "introduction" => Some(BookPart::Introduction),
        "1" | "i" | "ch1" | "sense" => Some(BookPart::Ch1SenseCertainty),
        "2" | "ii" | "ch2" | "perception" => Some(BookPart::Ch2Perception),
        "3" | "iii" | "ch3" | "force" | "understanding" => Some(BookPart::Ch3ForceAndUnderstanding),
        "4" | "iv" | "ch4" | "self" | "self-consciousness" => Some(BookPart::Ch4SelfConsciousness),
        "5" | "v" | "ch5" | "reason" => Some(BookPart::Ch5Reason),
        "6" | "vi" | "ch6" | "spirit" => Some(BookPart::Ch6Spirit),
        "7" | "vii" | "ch7" | "religion" => Some(BookPart::Ch7Religion),
        "8" | "viii" | "ch8" | "absolute" => Some(BookPart::Ch8AbsoluteKnowing),
        _ => None,
    }
}

fn print_help() {
    println!(
        "THE PHENOMENOLOGY OF SPIRIT — G. W. F. Hegel (Rewritten in Rust)\n\
         Source: Peter Fuss & John Dobbins (2019), 1,296 paragraphs [M3–M531]\n\n\
         USAGE:\n\
           phenomenology_of_spirit [COMMAND]\n\n\
         COMMANDS:\n\
           summary             Execute the full typestate dialectic & print overview (default)\n\
           chapter <PART>      Inspect section manifest & trace for one part (P, In, 1..8, I..VIII)\n\
           trace               Print the entire chronological PhenomenologicalTrace (für uns)\n\
           audit               Print full 1,296-paragraph coverage table across all Rust modules\n\
           help                Show this help message"
    );
}

fn print_summary() {
    let run = execute_phenomenology();
    let audit = audit_entire_book();

    println!("================================================================================");
    println!("  G. W. F. HEGEL — THE PHENOMENOLOGY OF SPIRIT (REWRITTEN IN RUST)");
    println!("  Source: Fuss & Dobbins (2019) | 10 Divisions | 1,296 Paragraphs | [M3–M531]");
    println!("================================================================================\n");

    println!(
        "{:<4} | {:<44} | {:>9} | {:>8} | {:>6}",
        "Code", "Division", "Paragraphs", "Sections", "Events"
    );
    println!("{}", "-".repeat(82));

    for (manifest, ch_audit) in &audit.chapter_audits {
        let events = run.trace.events_for(manifest.part).len();
        let short_title = truncate(manifest.part.title(), 44);
        println!(
            "{:<4} | {:<44} | {:>4}/{:<4} | {:>8} | {:>6}",
            manifest.part.code(),
            short_title,
            ch_audit.covered_paragraphs,
            ch_audit.expected_paragraphs,
            manifest.sections.len(),
            events
        );
    }

    println!("{}", "-".repeat(82));
    println!(
        "{:<4} | {:<44} | {:>4}/{:<4} | {:>8} | {:>6}\n",
        "ALL",
        "Complete Phenomenology of Spirit",
        audit.total_covered_paragraphs,
        audit.total_expected_paragraphs,
        audit.total_sections,
        run.trace.len()
    );

    println!("Culmination (Chapter VIII: Absolute Knowing):");
    println!(
        "  - Representation sublated into Concept: {}",
        run.absolute.representation_sublated_into_concept
    );
    println!(
        "  - Time sublated by Concept:             {}",
        run.absolute.time_sublated_by_concept
    );
    println!(
        "  - Nature & History freely released:     {}",
        run.absolute.nature_and_history_released
    );
    println!("  - Pure Concept:                         {}", run.absolute.pure_concept.actual());
    println!("\n  \"{}\"\n", run.absolute.schiller_chalice);

    let (circle, _trace) = run.close_the_circle();
    println!(
        "Hegelian Circle Closed -> Preface Standpoint Vindicated: substance_is_subject={}, speculative_method_ready={}",
        circle.substance_is_subject, circle.speculative_method_ready
    );
    println!(
        "Coverage Audit Status: {} ({}/{} paragraphs)",
        if audit.is_complete() { "COMPLETE" } else { "INCOMPLETE" },
        audit.total_covered_paragraphs,
        audit.total_expected_paragraphs
    );
}

fn print_audit() -> bool {
    let audit = audit_entire_book();
    println!("PARAGRAPH COVERAGE AUDIT — FUSS & DOBBINS (2019) [M3–M531]\n");

    for (manifest, ch_audit) in &audit.chapter_audits {
        let (m_start, m_end) = manifest.part.expected_meiner_span();
        println!(
            "=== {} ({}) — {}/{} paragraphs [M{}–M{}] ===",
            manifest.part.title(),
            manifest.crate_name,
            ch_audit.covered_paragraphs,
            ch_audit.expected_paragraphs,
            m_start,
            m_end
        );
        for sec in &manifest.sections {
            println!(
                "  {:<22} | {:<38} | {}",
                sec.citation.to_string(),
                sec.rust_module,
                sec.heading
            );
        }
        if !ch_audit.is_complete() {
            println!(
                "  [!] MISSING: {:?} | OUT OF RANGE: {:?}",
                ch_audit.missing_paragraphs, ch_audit.out_of_range_paragraphs
            );
        }
        println!();
    }

    println!(
        "TOTAL: {}/{} paragraphs across {} mapped sections -> {}",
        audit.total_covered_paragraphs,
        audit.total_expected_paragraphs,
        audit.total_sections,
        if audit.is_complete() { "PASS" } else { "FAIL" }
    );
    audit.is_complete()
}

fn print_chapter(part: BookPart) {
    let run = execute_phenomenology();
    let audit = audit_entire_book();

    if let Some((manifest, ch_audit)) = audit
        .chapter_audits
        .iter()
        .find(|(m, _)| m.part == part)
    {
        println!("=== {} ===", part.title());
        println!(
            "Crate: {} | Coverage: {}/{} paragraphs ({} sections)\n",
            manifest.crate_name,
            ch_audit.covered_paragraphs,
            ch_audit.expected_paragraphs,
            manifest.sections.len()
        );
        println!("Sections Mapped:");
        for sec in &manifest.sections {
            println!("  - {} | {} ({})", sec.citation, sec.heading, sec.rust_module);
        }
    }

    let events = run.trace.events_for(part);
    println!("\nDialectical Movements Recorded ({} events):", events.len());
    for (idx, ev) in events.iter().enumerate() {
        println!("\n{}. {}", idx + 1, ev);
    }
}

fn print_full_trace() {
    let run = execute_phenomenology();
    println!(
        "COMPLETE PHENOMENOLOGICAL TRACE (FÜR UNS) — {} DIALECTICAL EVENTS\n",
        run.trace.len()
    );
    for (idx, ev) in run.trace.events().iter().enumerate() {
        println!("{:>3}. {}\n", idx + 1, ev);
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

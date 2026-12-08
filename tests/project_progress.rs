//! Checks that docs/progress.md carries exactly one factory-progress block, placed after the
//! first heading, and that README.md, the crates.io page, carries none.

use std::fs;

const START: &str = "<!-- factory-progress:start -->";
const END: &str = "<!-- factory-progress:end -->";

fn progress() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/progress.md")).unwrap_or_default()
}

fn readme() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap_or_default()
}

#[test]
fn progress_markers_appear_exactly_once_in_order() {
    let text = progress();
    assert_eq!(text.matches(START).count(), 1);
    assert_eq!(text.matches(END).count(), 1);
    let s = text.find(START).unwrap_or(usize::MAX);
    let e = text.find(END).unwrap_or(0);
    assert!(s < e, "start marker must precede end marker");
}

#[test]
fn progress_block_follows_first_heading() {
    let text = progress();
    let heading = text.find("# ").unwrap_or(usize::MAX);
    let start = text.find(START).unwrap_or(0);
    assert!(heading < start, "block must come after the first heading");
}

#[test]
fn progress_block_has_supplied_content_and_no_stale_values() {
    let text = progress();
    let s = text.find(START).unwrap_or(0);
    let e = text.find(END).unwrap_or(0);
    let block = &text[s..e];
    assert!(block.contains("Updated: 2026-12-07 19:03:30 UTC"));
    assert!(block.contains("Commits main..dev-002: 15"));
    assert!(block.contains("Commits to the 500 close: 485"));
    assert!(block.contains("| 102 | 2 | 1 | 0 |"));
    assert!(!text.contains("12:33:45"));
    assert!(!text.contains("ODE-SVERIF-4-RECHECK-3"));
}

/// Given the README, when it is searched, then it has no progress marker.
#[test]
fn readme_has_no_progress_markers() {
    let text = readme();
    assert!(!text.is_empty());
    assert!(!text.contains(START));
    assert!(!text.contains(END));
}

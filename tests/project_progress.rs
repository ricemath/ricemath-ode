//! Checks that README.md carries exactly one factory-progress block, placed after the first heading.

use std::fs;

const START: &str = "<!-- factory-progress:start -->";
const END: &str = "<!-- factory-progress:end -->";

fn readme() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap_or_default()
}

#[test]
fn progress_markers_appear_exactly_once_in_order() {
    let text = readme();
    assert_eq!(text.matches(START).count(), 1);
    assert_eq!(text.matches(END).count(), 1);
    let s = text.find(START).unwrap_or(usize::MAX);
    let e = text.find(END).unwrap_or(0);
    assert!(s < e, "start marker must precede end marker");
}

#[test]
fn progress_block_follows_first_heading() {
    let text = readme();
    let heading = text.find("# ").unwrap_or(usize::MAX);
    let start = text.find(START).unwrap_or(0);
    assert!(heading < start, "block must come after the first heading");
}

#[test]
fn progress_block_has_supplied_content_and_no_stale_values() {
    let text = readme();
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

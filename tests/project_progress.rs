//! Checks that README.md, the crates.io page, carries no factory-progress block.

use std::fs;

const START: &str = "<!-- factory-progress:start -->";
const END: &str = "<!-- factory-progress:end -->";

fn readme() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap_or_default()
}

/// Given the README, when it is searched, then it has no progress marker.
#[test]
fn readme_has_no_progress_markers() {
    let text = readme();
    assert!(!text.is_empty());
    assert!(!text.contains(START));
    assert!(!text.contains(END));
}

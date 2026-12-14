//! Checks the C release workflow file and the matching section of the C guide.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

fn workflow() -> String {
    read(".github/workflows/c-release.yml")
}

/// Returns an error text when the workflow text breaks a rule.
fn check(text: &str) -> Result<(), String> {
    for want in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !text.contains(want) {
            return Err(format!("missing {want}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in text.lines() {
        let trimmed = line.trim_start().trim_start_matches("- ").trim_start();
        if let Some(rest) = trimmed.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            if !spec.contains('@') || sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit())
            {
                return Err(format!("unpinned action: {line}"));
            }
        }
    }
    let release = text
        .split("\n  release:\n")
        .nth(1)
        .ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
        return Err("release job is not gated on tag push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes_checks() {
    assert_eq!(check(&workflow()), Ok(()));
}

#[test]
fn workflow_check_fails_if_release_not_gated() {
    let bad = workflow().replace("github.event_name == 'push' && ", "");
    assert!(check(&bad).is_err());
}

#[test]
fn workflow_check_fails_if_pin_removed() {
    let bad = workflow().replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert!(check(&bad).is_err());
}

#[test]
fn guide_has_prebuilt_section() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("## Prebuilt archives"));
    assert!(doc.contains("https://github.com/ricemath/ricemath-ode/releases"));
    assert!(doc.contains("ricemath-ode-capi-<version>-<target>"));
    assert!(doc.contains("sha256sum -c SHA256SUMS.txt"));
}

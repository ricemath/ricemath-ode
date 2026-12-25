//! Checks the C release workflow file and the matching section of the C guide.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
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

/// Given nuget.yml, when it is read, then only a `v*` tag publishes, each action has a full
/// commit id, and no `uses:` line names a workflow of another repository.
#[test]
fn nuget_workflow_passes_checks() {
    let text = read(".github/workflows/nuget.yml");
    for want in [
        "tags: ['v*']",
        "workflow_dispatch:",
        "environment: nuget",
        "NUGET_API_KEY",
        "--skip-duplicate",
    ] {
        assert!(text.contains(want), "missing {want}");
    }
    let mut uses_lines = 0;
    for line in text.lines() {
        let trimmed = line.trim_start().trim_start_matches("- ").trim_start();
        if let Some(rest) = trimmed.strip_prefix("uses:") {
            uses_lines += 1;
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            assert!(
                spec.contains('@') && sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
                "unpinned action: {line}"
            );
            assert!(!spec.starts_with("ricemath/"), "other repository: {line}");
            assert!(
                !spec.contains(".github/workflows/"),
                "reusable workflow: {line}"
            );
        }
    }
    assert!(uses_lines > 0);
    let publish = text.split("\n  publish:\n").nth(1).expect("no publish job");
    let cond = publish
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .expect("publish job has no if");
    assert!(cond.contains("github.event_name == 'push'") && cond.contains("refs/tags/v"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(rid), "missing {rid}");
    }
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let text = workflow();
    let build = text.split("\n  release:\n").next().unwrap_or("");
    let entries: Vec<&str> = build.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10);
    let count = |level: &str| {
        entries
            .iter()
            .filter(|e| e.contains(&format!("level: {level}\n")))
            .count()
    };
    assert_eq!(count("baseline"), 6);
    assert_eq!(count("x86-64-v3"), 2);
    assert_eq!(count("x86-64-v4"), 2);
    assert!(entries.iter().any(|e| e.starts_with("aarch64-pc-windows-msvc\n") && e.contains("os: windows-11-arm")));
    for level in ["x86-64-v3", "x86-64-v4"] {
        for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
            assert!(entries.iter().any(|e| e.starts_with(&format!("{target}\n"))
                && e.contains(&format!("level: {level}\n"))));
        }
    }
}

#[test]
fn level_builds_have_fixed_flags_and_replay() {
    let text = workflow();
    assert!(text.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("RICEMATH_ODE_LIB="));
    assert!(text.contains("RICEMATH_ODE_RESULTS="));
    assert!(text.contains("built and not run"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
}

#[test]
fn release_counts_ten_archives() {
    let text = workflow();
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5"));
    assert!(text.contains("archives=(*.tar.gz *.zip)"));
}

#[test]
fn guide_lists_archives_normal_first() {
    let doc = read("docs/c-api.md");
    let normal = doc
        .find("| `ricemath-ode-capi-<version>-<target>` ")
        .expect("normal row");
    let v3 = doc.find("-<level>` |").expect("level row");
    assert!(normal < v3);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(doc.contains("aarch64-pc-windows-msvc"));
}

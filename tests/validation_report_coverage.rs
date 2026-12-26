//! Coverage check: every function documented in `docs/pages/functions.md` is either in
//! `docs/validation-report.json` or listed in `NOT_IN_REPORT` with a short reason, and never both.

use std::collections::{BTreeMap, BTreeSet};

const FUNCTIONS_MD: &str = include_str!("../docs/pages/functions.md");
const REPORT_JSON: &str = include_str!("../docs/validation-report.json");
const README_MD: &str = include_str!("../README.md");
const PERL_MD: &str = include_str!("../docs/perl.md");
const GO_README_MD: &str = include_str!("../go/README.md");

/// Documented functions that have no reference rows (property-only checks or helpers).
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "dae",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_band",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_band_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "dae_consistent_start",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_consistent_start_fd",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_consistent_start_fd_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "dae_consistent_start_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "dae_differential",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_fd",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_fd_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "dae_observe",
        "checked by reference tests in tests/dae.rs against independent generator values; no per-row report table",
    ),
    (
        "dae_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "band_len",
        "buffer-length helper checked by exact formula and band_lu tests; no reference rows",
    ),
    (
        "band_lu_factor",
        "factored band storage is checked through band_lu_solve reference rows; no separate raw-factor rows",
    ),
    (
        "batch_kernel",
        "runtime kernel-name helper returning a static string; no reference rows",
    ),
    (
        "bdf_band_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "bdf_fd_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "bdf_fixed",
        "checked by measured order 1-5 convergence property in tests/bdf.rs; no per-row tolerance reference table",
    ),
    (
        "bdf_interp",
        "checked by dense-output property against exp(-t) in tests/bdf.rs; no reference rows",
    ),
    (
        "bdf_observe",
        "checked by order-change and dense-output properties in tests/bdf.rs; no reference rows",
    ),
    (
        "bdf_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "dop853_dense_eval",
        "checked by order-7 dense-output and endpoint properties in tests/dop853.rs; no reference rows",
    ),
    (
        "dop853_dense_prepare",
        "checked by order-7 dense-output and endpoint properties in tests/dop853.rs; no reference rows",
    ),
    (
        "dop853_error_norm",
        "checked by closed-form algebraic formula in tests/dop853.rs; no reference rows",
    ),
    (
        "dop853_solve_event",
        "checked by cosine-zero event property in tests/dop853.rs; no reference rows",
    ),
    (
        "dop853_step",
        "checked by measured order-8 convergence property in tests/dop853.rs; no single-step reference rows",
    ),
    (
        "dop853_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "lu_factor",
        "factored matrix is checked through lu_solve reference rows; no separate raw-factor rows",
    ),
    (
        "radau5_fd_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "radau5_interp",
        "checked by dense-output property against exp(-t) in tests/radau5.rs; no reference rows",
    ),
    (
        "radau5_observe",
        "checked by dense-output property against exp(-t) in tests/radau5.rs; no reference rows",
    ),
    (
        "radau5_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "richardson_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "rosenbrock23_fd_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "rosenbrock23_work_len",
        "buffer-length helper checked by solver tests; no reference rows",
    ),
    (
        "work_len",
        "buffer-length helper checked by exact formula and solver tests; no reference rows",
    ),
];

/// Extract every function name that has a `###` section in `docs/pages/functions.md`.
fn documented_functions(markdown: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in markdown.lines() {
        let Some(rest) = line.strip_prefix("### ") else {
            continue;
        };
        for part in rest.split(',') {
            let cleaned = part.trim().trim_matches('`').trim_end_matches("()").trim();
            if !cleaned.is_empty()
                && cleaned
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                names.insert(cleaned.to_string());
            }
        }
    }
    names
}

/// Extract every `"function":"<name>"` value from `docs/validation-report.json`.
fn reported_functions(report: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in report.lines().filter(|l| !l.trim().is_empty()) {
        let marker = "\"function\":\"";
        let start = line
            .find(marker)
            .unwrap_or_else(|| panic!("missing function key in report line: {line}"))
            + marker.len();
        let rest = &line[start..];
        let end = rest
            .find('"')
            .unwrap_or_else(|| panic!("unterminated function name in report line: {line}"));
        names.insert(rest[..end].to_string());
    }
    names
}

/// Validate that every documented function is either in `reported` or in `not_in_report` with a
/// non-empty reason, and never in both.
fn check_coverage(
    documented: &BTreeSet<String>,
    reported: &BTreeSet<String>,
    not_in_report: &[(&str, &str)],
) -> Result<(), String> {
    let mut excluded = BTreeMap::new();
    for &(name, reason) in not_in_report {
        if reason.trim().is_empty() {
            return Err(format!("NOT_IN_REPORT entry {name} has an empty reason"));
        }
        if excluded.insert(name, reason).is_some() {
            return Err(format!("duplicate NOT_IN_REPORT entry: {name}"));
        }
        if reported.contains(name) {
            return Err(format!(
                "{name} is in both docs/validation-report.json and NOT_IN_REPORT"
            ));
        }
        if !documented.contains(name) {
            return Err(format!(
                "{name} is in NOT_IN_REPORT but has no section in docs/pages/functions.md"
            ));
        }
    }

    let missing: Vec<_> = documented
        .iter()
        .filter(|name| !reported.contains(name.as_str()) && !excluded.contains_key(name.as_str()))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "documented functions neither in docs/validation-report.json nor in NOT_IN_REPORT: {missing:?}"
        ));
    }
    Ok(())
}

/// Given `docs/pages/functions.md` and `docs/validation-report.json`, when coverage is checked,
/// then every documented function is in the report or in `NOT_IN_REPORT` with a reason, and never both.
#[test]
fn every_documented_function_is_reported_or_explained() {
    let documented = documented_functions(FUNCTIONS_MD);
    assert!(
        documented.len() >= 45,
        "expected at least 45 documented functions, found {}",
        documented.len()
    );
    let reported = reported_functions(REPORT_JSON);
    if let Err(msg) = check_coverage(&documented, &reported, NOT_IN_REPORT) {
        panic!("{msg}");
    }
}

/// Given synthetic coverage inputs, when a documented function is missing, duplicated in both
/// lists, or lacks a reason, then `check_coverage` rejects it.
#[test]
fn coverage_check_rejects_missing_overlap_and_empty_reason() {
    let docs: BTreeSet<String> = ["alpha", "beta"].into_iter().map(String::from).collect();
    let rep: BTreeSet<String> = ["alpha"].into_iter().map(String::from).collect();
    assert!(check_coverage(&docs, &rep, &[("beta", "helper")]).is_ok());
    assert!(check_coverage(&docs, &rep, &[]).is_err());
    assert!(check_coverage(&docs, &rep, &[("beta", "")]).is_err());
    assert!(check_coverage(&docs, &rep, &[("alpha", "overlap"), ("beta", "helper")]).is_err());
}

/// Given the user documentation pages, when accuracy sections are checked,
/// then no page states stale record or row counts for the validation report.
#[test]
fn user_pages_do_not_state_stale_report_counts() {
    for (page, text) in [
        ("README.md", README_MD),
        ("docs/perl.md", PERL_MD),
        ("go/README.md", GO_README_MD),
    ] {
        for stale in ["44 records", "3,062", "3062"] {
            assert!(
                !text.contains(stale),
                "{page} still contains stale validation report count {stale:?}"
            );
        }
    }
}

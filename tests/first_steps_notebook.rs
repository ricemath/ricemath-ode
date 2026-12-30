//! Checks the first-steps notebook: its shape, the page link, and (when the C library is built)
//! that the generator is repeatable and the checker names a changed cell.

use std::path::Path;
use std::process::Command;

const NOTEBOOK: &str = include_str!("../notebooks/first_steps.ipynb");
const SOURCE: &str = include_str!("../notebooks/first_steps.md");
const PAGE: &str = include_str!("../python/README.md");
const GATE: &str = include_str!("../tools/gate.sh");
const LIB: &str = "target/release/libricemath_ode_capi.so";

fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs")
}

fn lib_built() -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(LIB).exists()
}

/// Given `notebooks/first_steps.md`, when the generator runs twice, then the notebook has the same bytes.
#[test]
fn generator_gives_same_bytes() {
    if !lib_built() {
        return; // The gate builds the C library first and runs the same check.
    }
    assert!(
        python(&["tools/gen_notebook.py", "--check"])
            .status
            .success()
    );
    assert!(
        python(&["tools/gen_notebook.py", "--check"])
            .status
            .success()
    );
}

/// Given the notebook with its three tasks, when `tools/check_notebook.py` runs, then each stored
/// output agrees with the package of the gate.
#[test]
fn stored_outputs_agree_with_package() {
    assert!(NOTEBOOK.contains("\"nbformat\": 4"));
    assert!(NOTEBOOK.contains("\"nbformat_minor\": 5"));
    assert!(NOTEBOOK.contains("\"name\": \"python3\""));
    assert!(NOTEBOOK.contains("%pip install -q pyrmathode==0.1.2"));
    assert!(NOTEBOOK.contains("rosenbrock23("));
    assert!(NOTEBOOK.contains("max_steps"));
    assert!(NOTEBOOK.contains("lu_solve("));
    assert!(!NOTEBOOK.contains("image/png"));
    let cells = NOTEBOOK.matches("\"cell_type\"").count();
    assert!((12..=20).contains(&cells), "cells: {cells}");
    assert!(SOURCE.contains("Rust crate has more methods"));
    if lib_built() {
        let out = python(&["tools/check_notebook.py"]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// Given a changed stored number, when the check runs, then it fails and names the cell.
#[test]
fn changed_number_fails_and_names_cell() {
    if !lib_built() {
        return;
    }
    let dir = std::env::temp_dir().join("first_steps_notebook_test");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let bad = dir.join("bad.ipynb");
    std::fs::write(&bad, NOTEBOOK.replace("0.367867", "0.367868")).expect("write");
    let out = python(&[
        "tools/check_notebook.py",
        "--notebook",
        bad.to_str().expect("utf8"),
    ]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("cell 6 (cell-06)"));
}

/// Given the page, the gate and the changelog, when they are read, then the link, the step and
/// the changelog line are there.
#[test]
fn page_gate_and_changelog_name_the_notebook() {
    assert!(PAGE.contains("Try it in a notebook"));
    assert!(PAGE.contains(
        "https://colab.research.google.com/github/ricemath/ricemath-ode/blob/main/notebooks/first_steps.ipynb"
    ));
    assert!(GATE.contains("tools/gen_notebook.py --check"));
    assert!(GATE.contains("tools/check_notebook.py"));
    let changelog = python(&["tools/parts.py", "--show", "CHANGELOG.md"]);
    assert!(changelog.status.success());
    assert!(String::from_utf8_lossy(&changelog.stdout).contains("notebooks/first_steps.ipynb"));
}

//! Runnable README examples and checks of the documented root API.

mod common;

#[test]
fn readme_quick_start_block_1() {
    use ricemath_ode::{DOPRI5, Options, solve, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut work = [0.0; work_len(7, 1)];
    let options = Options::default();
    let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
    assert!(stats.accepted > 0);
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    let expected = (-1.0_f64).exp();
    assert!((y[0] - expected).abs() < options.atol + options.rtol);
}

/// Given the README example, when it changes, then its runnable test must change too.
#[test]
fn readme_rust_blocks_match_tests() {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap();
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(&indented),
            "README example differs from its test"
        );
    }
}

/// Given root re-exports, when reading the index, then every function has its own row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.lines().filter(|line| line.starts_with("pub use ")) {
        let (_, names) = export.rsplit_once("::").unwrap();
        for name in names
            .trim_matches(['{', '}', ';'])
            .split(',')
            .map(str::trim)
        {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    let headings = [
        "## What you can compute",
        "## Install and solve an initial value problem",
        "## Find a function",
        "## Handle errors and choose inputs",
        "## Understand accuracy and validation",
        "## Citations and licence",
    ];
    let mut rest = readme;
    for heading in headings {
        rest = rest.split_once(heading).expect("README section in order").1;
    }
}

/// Replay the existing oracle for the norm used by the README's tolerance description.
#[test]
fn replay_documented_error_norm() {
    let report = common::replay::<f64, _>("error_norm", "-", |case| {
        let values = case.list::<f64>();
        let options = case.options::<f64>();
        Ok(common::Outcome {
            values: vec![ricemath_ode::error_norm(
                &values[0..2],
                &values[2..4],
                &values[4..6],
                options.atol,
                options.rtol,
            )],
            steps: None,
        })
    });
    assert!(report.rows > 0);
}

/// Given guide pages, when their Rust blocks change, then matching runnable tests exist.
#[test]
fn guide_rust_blocks_match_tests() {
    let pages = [
        include_str!("../docs/guide/initial-value-problems-with-runge-kutta.md"),
        include_str!("../docs/guide/fixed-step-runge-kutta.md"),
        include_str!("../docs/guide/sample-ode-solutions-with-dense-output.md"),
        include_str!("../docs/guide/locate-ode-events.md"),
    ];
    let source = include_str!("doc_examples.rs");
    for page in pages {
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        for block in blocks {
            let body = block.split("```").next().unwrap();
            let mut indented = String::new();
            for line in body.lines() {
                indented.push_str("    ");
                indented.push_str(line);
                indented.push('\n');
            }
            assert!(source.contains(&indented), "guide example differs from its test");
        }
    }
}

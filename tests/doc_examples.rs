//! Runnable README and guide examples and checks of the documented root API.

mod common;

/// Return the fenced blocks of a page as (language, body), with the indent of the fence removed.
fn fenced_blocks(text: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(String, usize, String)> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        match open.take() {
            None => {
                if let Some(lang) = trimmed.strip_prefix("```") {
                    open = Some((lang.to_string(), indent, String::new()));
                }
            }
            Some((lang, width, mut body)) => {
                if trimmed == "```" {
                    blocks.push((lang, body));
                } else {
                    body.push_str(line.get(width.min(line.len())..).unwrap_or(""));
                    body.push('\n');
                    open = Some((lang, width, body));
                }
            }
        }
    }
    blocks
}

/// Given the README examples, when the tests run, then each example runs and gives the printed result.
#[test]
fn readme_examples_run_and_print_their_results() {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let blocks = fenced_blocks(readme);
    let mut found = 0;
    let mut wrong = Vec::new();
    for (index, (lang, code)) in blocks.iter().enumerate() {
        if lang != "rust" {
            continue;
        }
        let (name, run) = README_EXAMPLES
            .get(found)
            .expect("README has a new example");
        found += 1;
        let mut indented = String::new();
        for line in code.lines() {
            if !line.is_empty() {
                indented.push_str("    ");
            }
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(&indented),
            "README example {name} differs from its test"
        );
        let printed = match blocks.get(index + 1) {
            Some((next, text)) if next == "text" => text.as_str(),
            _ => panic!("README example {name} has no printed result"),
        };
        let mut out = String::new();
        run(&mut out);
        if out != printed {
            wrong.push(format!("EXAMPLE {name}\n{out}END"));
        }
    }
    assert_eq!(
        found,
        README_EXAMPLES.len(),
        "an example has no README block"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Given root re-exports, when reading the README and crate indexes, then every function has a row.
#[test]
fn readme_and_crate_indexes_cover_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("\npub use ").skip(1) {
        let export = export.split_once(';').unwrap().0;
        let (_, names) = export.rsplit_once("::").unwrap();
        for name in names
            .trim()
            .trim_matches(['{', '}', ';'])
            .split(',')
            .map(str::trim)
        {
            if name.starts_with(char::is_lowercase) {
                let heading = format!("\n### `{name}`\n");
                assert!(readme.contains(&heading), "missing {name}");
            }
        }
    }
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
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
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = include_str!("doc_examples.rs");
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let page = std::fs::read_to_string(&path).unwrap();
        let stem = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('-', "_");
        for (number, block) in page.split("```rust\n").skip(1).enumerate() {
            let name = format!("fn {stem}_block_{}() {{\n", number + 1);
            let test = source
                .split_once(&name)
                .expect("named example test")
                .1
                .split("\n}")
                .next()
                .unwrap();
            let body = block.split("```").next().unwrap();
            let mut indented = String::new();
            for line in body.lines() {
                indented.push_str("    ");
                indented.push_str(line);
                indented.push('\n');
            }
            assert_eq!(
                test.trim_end(),
                indented.trim_end(),
                "{} example differs from its test",
                path.display()
            );
        }
    }
}

/// Given the guide problem, when solved, then its documented example checks hold.
#[test]
fn initial_value_problems_with_runge_kutta_block_1() {
    use ricemath_ode::{DOPRI5, Options, solve, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0]; // Dimensionless state; time is dimensionless too.
    let options = Options::default();
    let mut work = [0.0; work_len(7, 1)];
    let stats = solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work).unwrap();
    println!("y(1) = {}, accepted steps = {}", y[0], stats.accepted);
    assert!(stats.accepted > 0);
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
    assert!((y[0] - (-1.0_f64).exp()).abs() < options.atol + options.rtol);
}

/// Given the guide problem, when solved, then its documented example checks hold.
#[test]
fn fixed_step_runge_kutta_block_1() {
    use ricemath_ode::{RK4, solve_fixed, work_len};
    let mut y = [1.0_f64]; // Dimensionless state and time.
    let mut work = [0.0; work_len(4, 1)];
    let stats = solve_fixed(
        &RK4,
        |_, y, dy| dy[0] = -y[0],
        0.0,
        1.0,
        20,
        &mut y,
        &mut work,
    )
    .unwrap();
    println!("y(1) = {}, fixed steps = {}", y[0], stats.steps);
    assert_eq!(stats.steps, 20);
    assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-7);
}

/// Given the guide problem, when solved, then its documented example checks hold.
#[test]
fn sample_ode_solutions_with_dense_output_block_1() {
    use ricemath_ode::{DOPRI5, Options, solve_dense, work_len};
    let mut y = [1.0_f64]; // Dimensionless state and time.
    let times = [0.0, 0.5, 1.0];
    let mut samples = [0.0; 3];
    let mut work = [0.0; work_len(7, 1)];
    solve_dense(
        &DOPRI5,
        |_, y, dy| dy[0] = -y[0],
        0.0,
        &mut y,
        &times,
        &mut samples,
        &Options::default(),
        &mut work,
    )
    .unwrap();
    for (t, value) in times.iter().zip(samples) {
        println!("y({t}) = {value}");
    }
    assert_eq!(samples[0].to_bits(), 1.0_f64.to_bits());
    assert_eq!(samples[2].to_bits(), y[0].to_bits());
}

/// Given the guide problem, when solved, then its documented example checks hold.
#[test]
fn locate_ode_events_block_1() {
    use ricemath_ode::{BS23, Options, solve_event, work_len};
    let mut y = [1.0_f64]; // Dimensionless state and time.
    let mut options = Options::default();
    options.rtol = 1e-8;
    options.atol = 1e-10;
    let mut work = [0.0; work_len(4, 1) + 1];
    let event = solve_event(
        &BS23,
        |_, y, dy| dy[0] = -y[0],
        |_, y| y[0] - 0.5,
        0.0,
        2.0,
        &mut y,
        &options,
        &mut work,
    )
    .unwrap();
    println!(
        "found = {}, time = {}, state = {}",
        event.found, event.t, y[0]
    );
    assert!(event.found);
    assert!((event.t - 2.0_f64.ln()).abs() < 1e-6);
    assert!((y[0] - 0.5).abs() < 1e-6);
}

/// Given README and guides, when following links, then every target stays in this repository.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        // The Languages line links to the pages of other languages, which other rows write.
        let text: String = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let base = "https://github.com/ricemath/ricemath-ode/blob/main/";
            let (target, absolute) = match target.strip_prefix(base) {
                Some(local) => (local, true),
                None if target.starts_with("https://") || target.starts_with('#') => continue,
                None => (target, false),
            };
            let path = target.split('#').next().unwrap();
            let resolved = if absolute {
                root.join(path)
            } else {
                page.parent().unwrap().join(path)
            };
            assert!(
                resolved.exists(),
                "{}: broken link {target}",
                page.display()
            );
            assert!(
                resolved.canonicalize().unwrap().starts_with(root),
                "{}: link leaves repository: {target}",
                page.display()
            );
        }
    }
}

/// Given README task groups, when browsing the guide index, then each has a linked page.
#[test]
fn guide_index_covers_readme_task_groups_and_questions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let readme = include_str!("../README.md");
    let groups = readme
        .split_once("### Guides by task")
        .unwrap()
        .1
        .split("### Index of functions")
        .next()
        .unwrap();
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let link = line
            .split_once("](https://github.com/ricemath/ricemath-ode/blob/main/docs/guide/")
            .unwrap()
            .1;
        let page = link.split(')').next().unwrap();
        assert!(
            root.join("docs/guide").join(page).is_file(),
            "missing {page}"
        );
        assert!(index.contains(&format!("]({page})")), "index misses {page}");
    }
    assert!(index.contains("## Which function do I need?"));
    for term in [
        "initial value",
        "RK4",
        "dense output",
        "threshold",
        "stiff",
        "Ax = b",
        "tolerance",
    ] {
        assert!(index.contains(term), "question map misses {term}");
    }
}

/// Given the guide inputs, when its example runs, then its documented checks hold.
#[test]
fn solve_stiff_odes_with_rosenbrock23_block_1() {
    use ricemath_ode::{Options, rosenbrock23, rosenbrock23_work_len};
    let mut y = [1.0_f64, 1.0]; // Dimensionless state and time.
    let mut work = [0.0; rosenbrock23_work_len(2)];
    let mut pivots = [0; 2];
    let stats = rosenbrock23(
        |_, y, dy| {
            dy[0] = -y[0];
            dy[1] = -1001.0 * y[1];
        },
        |_, _, dfdy, dfdt| {
            dfdy.copy_from_slice(&[-1.0, 0.0, 0.0, -1001.0]);
            dfdt.fill(0.0); // Partial time derivative at fixed state.
        },
        0.0,
        1.0,
        &mut y,
        &Options::default(),
        &mut work,
        &mut pivots,
    )
    .unwrap();
    println!("final state = {y:?}, Jacobian calls = {}", stats.jacobians);
    assert!(y.iter().all(|value| value.is_finite() && value.abs() < 1.0));
    assert!(stats.accepted > 0);
    assert_eq!(stats.steps, stats.accepted + stats.rejected);
}

/// Given the guide inputs, when its example runs, then its documented checks hold.
#[test]
fn solve_linear_systems_with_lu_block_1() {
    use ricemath_ode::{lu_factor, lu_solve};
    let mut a = [0.0_f64, 1.0, 2.0, 3.0]; // Rows [0, 1] and [2, 3].
    let mut pivots = [0; 2];
    let mut b = [1.0, 5.0];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    lu_solve(&a, 2, &pivots, &mut b).unwrap();
    println!("solution x = {b:?}");
    assert_eq!(pivots, [1, 1]);
    assert!(b.iter().all(|x| (*x - 1.0).abs() < 1e-14));
}

/// Given the guide inputs, when its example runs, then its documented checks hold.
#[test]
fn control_ode_error_and_step_size_block_1() {
    use ricemath_ode::{DOPRI5, Options, error_norm, initial_step};
    let options = Options::default();
    let norm = error_norm(&[1e-6_f64], &[1.0], &[0.5], options.atol, options.rtol);
    assert!((norm - 1e-6 / 1.001e-3).abs() < 1e-18);
    let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut work = [0.0; 2];
    let h = initial_step(
        &mut f,
        0.0,
        5.0,
        &[1.0],
        &[-1.0], // f(0, y0), not the error estimate.
        DOPRI5.step_order(),
        &options,
        &mut work,
    )
    .unwrap();
    println!("scaled error = {norm}, first step magnitude = {h}");
    assert!(h > 0.0 && h <= 5.0);
}

/// Given the binding docs, when they are read, then each extension function and the error mapping are named.
#[test]
fn binding_docs_name_extension_functions_and_errors() {
    let python = include_str!("../docs/python.md");
    for name in [
        "solve_integral",
        "solve_event_dir",
        "solve_fixed_richardson",
        "OdeError",
        "SingularMatrixError",
    ] {
        assert!(python.contains(name), "python.md lacks {name}");
    }
    for (doc, names) in [
        (
            include_str!("../docs/c-api.md"),
            [
                "rm_ode_solve_integral",
                "rm_ode_solve_event_dir",
                "rm_ode_solve_fixed_richardson",
            ],
        ),
        (
            include_str!("../docs/go.md"),
            ["SolveIntegral", "SolveEventDir", "SolveFixedRichardson"],
        ),
        (
            include_str!("../docs/wasm.md"),
            ["solveIntegral", "solveEventDir", "solveFixedRichardson"],
        ),
    ] {
        for name in names {
            assert!(doc.contains(name), "binding doc lacks {name}");
        }
    }
}

// BEGIN GENERATED README EXAMPLES: each block below is a copy of a README block

/// The README example functions, in README order. Each prints its result into the string.
type Example = (&'static str, fn(&mut String));
const README_EXAMPLES: &[Example] = &[
    ("quick_ok", readme_quick_start_ok),
    ("quick_err", readme_quick_start_error),
    ("solve", readme_example_solve),
    ("solve_with", readme_example_solve_with),
    ("work_len", readme_example_work_len),
    ("step", readme_example_step),
    ("error_norm", readme_example_error_norm),
    ("initial_step", readme_example_initial_step),
    ("solve_dense", readme_example_solve_dense),
    ("hermite", readme_example_hermite),
    ("solve_integral", readme_example_solve_integral),
    ("solve_event", readme_example_solve_event),
    ("solve_event_dir", readme_example_solve_event_dir),
    ("solve_fixed", readme_example_solve_fixed),
    (
        "solve_fixed_richardson",
        readme_example_solve_fixed_richardson,
    ),
    ("richardson_work_len", readme_example_richardson_work_len),
    ("rosenbrock23", readme_example_rosenbrock23),
    ("rosenbrock23_fd", readme_example_rosenbrock23_fd),
    ("rosenbrock23_step", readme_example_rosenbrock23_step),
    (
        "rosenbrock23_work_len",
        readme_example_rosenbrock23_work_len,
    ),
    (
        "rosenbrock23_fd_work_len",
        readme_example_rosenbrock23_fd_work_len,
    ),
    ("fd_jacobian", readme_example_fd_jacobian),
    ("lu_factor", readme_example_lu_factor),
    ("lu_solve", readme_example_lu_solve),
    ("lu_solve_transpose", readme_example_lu_solve_transpose),
    ("lu_det", readme_example_lu_det),
    ("matrix_norm1", readme_example_matrix_norm1),
    ("lu_rcond1", readme_example_lu_rcond1),
    ("band_len", readme_example_band_len),
    ("band_lu_factor", readme_example_band_lu_factor),
    ("band_lu_solve", readme_example_band_lu_solve),
    ("band_lu_det", readme_example_band_lu_det),
];

// The body is the README example, with lines of at most 72 characters.
#[rustfmt::skip]
fn readme_quick_start_ok(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, solve, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut work = [0.0; work_len(7, 1)];
    let options = Options::default();
    let stats = solve(
        &DOPRI5,
        f,
        0.0,
        1.0,
        &mut y,
        &options,
        &mut work,
    )
    .unwrap();
    println!("y(1) = {:.5}", y[0]);
    println!("accepted steps: {}", stats.accepted);
}

fn readme_quick_start_error(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Error, Options, solve, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y: [f64; 0] = [];
    let mut work = [0.0; work_len(7, 1)];
    let options = Options::default();
    match solve(&DOPRI5, f, 0.0, 1.0, &mut y, &options, &mut work) {
        Ok(_) => println!("solved"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(other) => println!("other error: {other}"),
    }
}

fn readme_example_solve(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, solve, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut work = [0.0; work_len(7, 1)];
    let stats = solve(&DOPRI5, f, 0.0, 2.0, &mut y, &Options::default(), &mut work).unwrap();
    println!("y(2) = {:.5}, accepted steps: {}", y[0], stats.accepted);
}

fn readme_example_solve_with(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, solve_with, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut work = [0.0; work_len(7, 1)];
    let mut seen = 0;
    let options = Options::default();
    let observe = |_step: &ricemath_ode::Accepted<'_, f64>| {
        seen += 1;
        seen == 3
    };
    solve_with(&DOPRI5, f, 0.0, 2.0, &mut y, &options, &mut work, observe).unwrap();
    println!("stopped after {seen} accepted steps, y = {:.5}", y[0]);
}

fn readme_example_work_len(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::work_len;
    println!("work for DOPRI5 (7 stages), 3 values: {}", work_len(7, 3));
}

fn readme_example_step(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{RK4, step};
    let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let y = [1.0];
    let mut k = [0.0; 4];
    f(0.0, &y, &mut k[..1]);
    let (mut y_new, mut err) = ([0.0], [0.0]);
    step(&RK4, &mut f, 0.0, 0.1, &y, &mut k, &mut y_new, &mut err).unwrap();
    println!("y(0.1) = {:.6}", y_new[0]);
}

fn readme_example_error_norm(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::error_norm;
    let norm = error_norm(&[2.0e-4], &[1.0], &[0.9], 1.0e-6, 1.0e-3);
    println!("scaled error: {norm:.3}");
}

fn readme_example_initial_step(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, initial_step};
    let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let y0 = [1.0];
    let mut f0 = [0.0];
    f(0.0, &y0, &mut f0);
    let mut work = [0.0; 2];
    let h = initial_step(
        &mut f,
        0.0,
        1.0,
        &y0,
        &f0,
        DOPRI5.step_order(),
        &Options::default(),
        &mut work,
    );
    println!("first step: {:.5}", h.unwrap());
}

fn readme_example_solve_dense(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, solve_dense, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let t_out = [0.5, 1.0, 1.5];
    let mut y_out = [0.0; 3];
    let mut work = [0.0; work_len(7, 1)];
    let options = Options::default();
    solve_dense(
        &DOPRI5, f, 0.0, &mut y, &t_out, &mut y_out, &options, &mut work,
    )
    .unwrap();
    println!("{:.4} {:.4} {:.4}", y_out[0], y_out[1], y_out[2]);
}

fn readme_example_hermite(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{Accepted, hermite};
    let step = Accepted {
        t0: 0.0,
        t1: 1.0,
        y0: &[1.0],
        y1: &[0.5],
        f0: &[-1.0],
        f1: &[-0.5],
    };
    let mut out = [0.0];
    hermite(&step, 0.5, &mut out);
    println!("y(0.5) = {:.5}", out[0]);
}

fn readme_example_solve_integral(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, solve_integral, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut area = [0.0];
    let mut work = [0.0; work_len(7, 1)];
    let options = Options::default();
    solve_integral(&DOPRI5, f, 0.0, 1.0, &mut y, &mut area, &options, &mut work).unwrap();
    println!("y(1) = {:.5}, area = {:.5}", y[0], area[0]);
}

fn readme_example_solve_event(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, Options, solve_event, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = y[1];
        dy[1] = -9.81;
    };
    let mut y = [10.0, 0.0];
    let mut work = [0.0; work_len(7, 2) + 2];
    let options = Options::default();
    let event = solve_event(
        &DOPRI5,
        f,
        |_, y: &[f64]| y[0],
        0.0,
        5.0,
        &mut y,
        &options,
        &mut work,
    )
    .unwrap();
    println!(
        "found: {}, t = {:.4}, speed = {:.3}",
        event.found, event.t, y[1]
    );
}

fn readme_example_solve_event_dir(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{DOPRI5, EventOptions, Options, solve_event_dir, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = y[1];
        dy[1] = -9.81;
    };
    let mut y = [0.0, 10.0];
    let mut work = [0.0; work_len(7, 2) + 2];
    let options = Options::default();
    let falling = EventOptions::new(&options).with_direction(-1);
    let event = solve_event_dir(
        &DOPRI5,
        f,
        |_, y: &[f64]| y[0],
        0.0,
        5.0,
        &mut y,
        &falling,
        &mut work,
    )
    .unwrap();
    println!("found: {}, t = {:.4}", event.found, event.t);
}

fn readme_example_solve_fixed(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{RK4, solve_fixed, work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut work = [0.0; work_len(4, 1)];
    let stats = solve_fixed(&RK4, f, 0.0, 1.0, 10, &mut y, &mut work).unwrap();
    println!("y(1) = {:.6}, steps: {}", y[0], stats.steps);
}

fn readme_example_solve_fixed_richardson(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{RK4, richardson_work_len, solve_fixed_richardson};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
    let mut y = [1.0];
    let mut err = [0.0];
    let mut work = [0.0; richardson_work_len(4, 1)];
    solve_fixed_richardson(&RK4, f, 0.0, 1.0, 10, &mut y, &mut err, &mut work).unwrap();
    println!("y(1) = {:.8}, error estimate = {:.2e}", y[0], err[0]);
}

fn readme_example_richardson_work_len(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::richardson_work_len;
    println!(
        "work for RK4 (4 stages), 3 values: {}",
        richardson_work_len(4, 3)
    );
}

fn readme_example_rosenbrock23(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{Options, rosenbrock23, rosenbrock23_work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -50.0 * (y[0] - 1.0);
    let jac = |_: f64, _: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
        dfdy[0] = -50.0;
        dfdt[0] = 0.0;
    };
    let mut y = [1.0];
    let mut work = [0.0; rosenbrock23_work_len(1)];
    let mut pivots = [0usize; 1];
    let options = Options::default();
    let stats = rosenbrock23(f, jac, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
    println!("y(1) = {:.4}, Jacobian calls: {}", y[0], stats.jacobians);
}

fn readme_example_rosenbrock23_fd(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{Options, rosenbrock23_fd, rosenbrock23_fd_work_len};
    let f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -50.0 * (y[0] - 1.0);
    let mut y = [1.0];
    let mut work = [0.0; rosenbrock23_fd_work_len(1)];
    let mut pivots = [0usize; 1];
    let options = Options::default();
    let stats = rosenbrock23_fd(f, 0.0, 1.0, &mut y, &options, &mut work, &mut pivots).unwrap();
    println!("y(1) = {:.4}, Jacobian calls: {}", y[0], stats.jacobians);
}

fn readme_example_rosenbrock23_step(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{rosenbrock23_step, rosenbrock23_work_len};
    let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -50.0 * (y[0] - 1.0);
    let mut jac = |_: f64, _: &[f64], dfdy: &mut [f64], dfdt: &mut [f64]| {
        dfdy[0] = -50.0;
        dfdt[0] = 0.0;
    };
    let mut out = [0.0; 2];
    let mut work = [0.0; rosenbrock23_work_len(1)];
    let mut pivots = [0usize; 1];
    rosenbrock23_step(
        &mut f,
        &mut jac,
        0.0,
        0.01,
        &[0.0],
        &mut out,
        &mut work,
        &mut pivots,
    )
    .unwrap();
    println!("y(0.01) = {:.5}, error estimate = {:.2e}", out[0], out[1]);
}

fn readme_example_rosenbrock23_work_len(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::rosenbrock23_work_len;
    println!("work for 3 values: {}", rosenbrock23_work_len(3));
}

fn readme_example_rosenbrock23_fd_work_len(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::rosenbrock23_fd_work_len;
    println!("work for 3 values: {}", rosenbrock23_fd_work_len(3));
}

fn readme_example_fd_jacobian(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::fd_jacobian;
    let mut f = |_: f64, y: &[f64], dy: &mut [f64]| {
        dy[0] = -2.0 * y[0] + y[1];
        dy[1] = y[0] * y[0];
    };
    let y = [1.0, 3.0];
    let mut f0 = [0.0; 2];
    f(0.0, &y, &mut f0);
    let (mut jy, mut jt, mut work) = ([0.0; 4], [0.0; 2], [0.0; 4]);
    fd_jacobian(&mut f, 0.0, &y, &f0, &mut jy, &mut jt, &mut work).unwrap();
    println!("row 0: {:.3} {:.3}", jy[0], jy[1]);
    println!("row 1: {:.3} {:.3}", jy[2], jy[3]);
}

fn readme_example_lu_factor(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::lu_factor;
    let mut a = [4.0, 3.0, 6.0, 3.0];
    let mut pivots = [0usize; 2];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    println!("factors: {a:?}");
    println!("pivots: {pivots:?}");
}

fn readme_example_lu_solve(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{lu_factor, lu_solve};
    let mut a = [4.0, 3.0, 6.0, 3.0];
    let mut pivots = [0usize; 2];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    let mut b = [10.0, 12.0];
    lu_solve(&a, 2, &pivots, &mut b).unwrap();
    println!("x = {:.3} {:.3}", b[0], b[1]);
}

fn readme_example_lu_solve_transpose(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{lu_factor, lu_solve_transpose};
    let mut a = [4.0, 3.0, 6.0, 3.0];
    let mut pivots = [0usize; 2];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    let mut b = [10.0, 12.0];
    lu_solve_transpose(&a, 2, &pivots, &mut b).unwrap();
    println!("x = {:.3} {:.3}", b[0], b[1]);
}

fn readme_example_lu_det(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{lu_det, lu_factor};
    let mut a = [4.0, 3.0, 6.0, 3.0];
    let mut pivots = [0usize; 2];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    println!("determinant: {:.3}", lu_det(&a, 2, &pivots).unwrap());
}

fn readme_example_matrix_norm1(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::matrix_norm1;
    let a = [4.0, 3.0, 6.0, -3.0];
    println!("norm: {}", matrix_norm1(&a, 2).unwrap());
}

fn readme_example_lu_rcond1(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{lu_factor, lu_rcond1, matrix_norm1};
    let mut a = [4.0, 3.0, 6.0, 3.0];
    let anorm = matrix_norm1(&a, 2).unwrap();
    let mut pivots = [0usize; 2];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    let mut work = [0.0; 4];
    let rcond = lu_rcond1(&a, 2, &pivots, anorm, &mut work).unwrap();
    println!("1 / condition number: {rcond:.4}");
}

fn readme_example_band_len(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::band_len;
    println!("storage for n = 3, kl = 1, ku = 1: {}", band_len(3, 1, 1));
}

fn readme_example_band_lu_factor(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{band_len, band_lu_factor};
    // Matrix [[2, -1, 0], [-1, 2, -1], [0, -1, 2]] in band storage.
    let mut ab = [
        0.0, 0.0, 2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0, 0.0,
    ];
    assert_eq!(ab.len(), band_len(3, 1, 1));
    let mut pivots = [0usize; 3];
    band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
    println!("pivots: {pivots:?}");
}

fn readme_example_band_lu_solve(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{band_lu_factor, band_lu_solve};
    let mut ab = [
        0.0, 0.0, 2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0, 0.0,
    ];
    let mut pivots = [0usize; 3];
    band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
    let mut b = [1.0, 0.0, 1.0];
    band_lu_solve(&ab, 3, 1, 1, &pivots, &mut b).unwrap();
    println!("x = {:.3} {:.3} {:.3}", b[0], b[1], b[2]);
}

fn readme_example_band_lu_det(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => {
            writeln!(out, $($arg)*).unwrap()
        };
    }
    use ricemath_ode::{band_lu_det, band_lu_factor};
    let mut ab = [
        0.0, 0.0, 2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0, 0.0,
    ];
    let mut pivots = [0usize; 3];
    band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
    println!(
        "determinant: {:.3}",
        band_lu_det(&ab, 3, 1, 1, &pivots).unwrap()
    );
}

// END GENERATED README EXAMPLES

type WorkedExample = (&'static str, fn(&mut String), &'static str);

/// Given the worked examples page, when its Rust blocks run, then their printed results match.
#[test]
fn worked_examples_run_and_print_their_results() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.is_file() {
        eprintln!("worked examples page is not included in this crate archive; skipped");
        return;
    }
    let page = std::fs::read_to_string(page_path).unwrap();
    let source = include_str!("doc_examples.rs");
    let blocks = fenced_blocks(&page);
    let mut rust_blocks = blocks.iter().filter(|(lang, _)| lang == "rust");
    let mut python_blocks = blocks.iter().filter(|(lang, _)| lang == "python");
    let examples: &[WorkedExample] = &[
        (
            "balance_two_unknowns",
            worked_balance_two_unknowns,
            "import pyrmathode as ode\n\na = [0.0, 1.0, 2.0, 3.0]\npivots = [0, 0]\nb = [1.0, 5.0]\node.lu_factor(a, 2, pivots)\node.lu_solve(a, 2, pivots, b)\nprint(f\"x = {b[0]:.1f} kg, {b[1]:.1f} kg\")",
        ),
        (
            "tridiagonal_load_model",
            worked_tridiagonal_load_model,
            "import pyrmathode as ode\n\nab = [0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0]\npivots = [0, 0, 0]\nb = [4.0, 8.0, 8.0]\nassert len(ab) == ode.band_len(3, 1, 1)\node.band_lu_factor(ab, 3, 1, 1, pivots)\node.band_lu_solve(ab, 3, 1, 1, pivots, b)\nprint(f\"loads = {b[0]:.1f}, {b[1]:.1f}, {b[2]:.1f} N\")",
        ),
        (
            "largest_column_total",
            worked_largest_column_total,
            "import pyrmathode as ode\n\na = [1.0, -2.0, 3.0, 4.0]\nnorm = ode.matrix_norm1(a, 2)\nprint(f\"largest column total = {norm:.1f}\")",
        ),
    ];
    for (name, run, expected_python) in examples {
        let (_, code) = rust_blocks.next().expect("worked example Rust block");
        let (_, python) = python_blocks.next().expect("worked example Python block");
        assert_eq!(
            python.trim_end(),
            *expected_python,
            "worked example {name} Python block"
        );
        let mut indented = String::new();
        for line in code.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(&indented),
            "worked example {name} differs from its test"
        );
        let index = blocks.iter().position(|block| block.1 == *code).unwrap();
        let printed = blocks
            .get(index + 2)
            .filter(|(lang, _)| lang == "text")
            .expect("worked example printed result");
        let mut actual = String::new();
        run(&mut actual);
        assert_eq!(actual, printed.1, "worked example {name}");
    }
    assert!(
        rust_blocks.next().is_none(),
        "unexpected Rust worked example"
    );
    assert!(
        python_blocks.next().is_none(),
        "unexpected Python worked example"
    );
}

fn worked_balance_two_unknowns(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => { writeln!(out, $($arg)*).unwrap() };
    }
    use ricemath_ode::{lu_factor, lu_solve};
    let mut a = [0.0_f64, 1.0, 2.0, 3.0];
    let mut pivots = [0; 2];
    let mut b = [1.0, 5.0];
    lu_factor(&mut a, 2, &mut pivots).unwrap();
    lu_solve(&a, 2, &pivots, &mut b).unwrap();
    println!("x = {:.1} kg, {:.1} kg", b[0], b[1]);
}

fn worked_tridiagonal_load_model(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => { writeln!(out, $($arg)*).unwrap() };
    }
    use ricemath_ode::{band_len, band_lu_factor, band_lu_solve};
    let mut ab = [
        0.0_f64, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0,
    ];
    let mut pivots = [0; 3];
    let mut b = [4.0, 8.0, 8.0];
    assert_eq!(ab.len(), band_len(3, 1, 1));
    band_lu_factor(&mut ab, 3, 1, 1, &mut pivots).unwrap();
    band_lu_solve(&ab, 3, 1, 1, &pivots, &mut b).unwrap();
    println!("loads = {:.1}, {:.1}, {:.1} N", b[0], b[1], b[2]);
}

fn worked_largest_column_total(out: &mut String) {
    use core::fmt::Write as _;
    macro_rules! println {
        ($($arg:tt)*) => { writeln!(out, $($arg)*).unwrap() };
    }
    use ricemath_ode::matrix_norm1;
    let a = [1.0_f64, -2.0, 3.0, 4.0];
    let norm = matrix_norm1(&a, 2).unwrap();
    println!("largest column total = {:.1}", norm);
}

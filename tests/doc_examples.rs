//! Runnable README and guide examples and checks of the documented root API.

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
                let row = format!("| `{name}` |");
                assert!(
                    readme.contains(&row) || root.contains(&row),
                    "missing {name}"
                );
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
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let path = target.split('#').next().unwrap();
            let resolved = page.parent().unwrap().join(path);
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
        .split_once("## What you can compute")
        .unwrap()
        .1
        .split("## Install")
        .next()
        .unwrap();
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let link = line.split_once("](docs/guide/").unwrap().1;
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

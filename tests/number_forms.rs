//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

#[path = "tool_present/mod.rs"]
mod tool_present;

use ricemath_ode::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn solver_state_and_error_diagnostics_have_uncertainty_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (module, function, explanation) in [
        ("bdf", "bdf_interp", "correlated backward differences"),
        (
            "control",
            "error_norm",
            "solver error estimates and tolerances",
        ),
        (
            "dop853",
            "dop853_error_norm",
            "solver error estimates and tolerances",
        ),
        (
            "linalg",
            "lu_rcond1",
            "correlated LU factors and original matrix norm",
        ),
        (
            "radau5",
            "radau5_interp",
            "correlated initial state and stage increments",
        ),
    ] {
        let text =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let header: Vec<_> = lines.next().unwrap().split('\t').collect();
        let row: Vec<_> = lines
            .find(|line| line.split('\t').next() == Some(function))
            .unwrap()
            .split('\t')
            .collect();
        let column = |name| {
            let index = header.iter().position(|cell| *cell == name).unwrap();
            row.get(index).copied().unwrap()
        };
        assert_eq!(column("uncertain"), "-", "{module}::{function}");
        let reason = column("reason").split("uncertain: ").nth(1).unwrap();
        assert!(
            reason.contains(explanation),
            "{module}::{function}: {reason}"
        );
        assert!(!reason.contains("to do"), "{module}::{function}: {reason}");
    }
}

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() || !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

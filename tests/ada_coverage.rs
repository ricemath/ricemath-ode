//! Coverage: each `rm_ode_*` function of the C header (the `double` names) is in `ada/src/`, or
//! it is in the list of exceptions below, and each exception has a reason.

use std::fs;

/// (C name, the Ada name or the reason). An entry that starts with `=` names the Ada
/// declaration that holds the function under another name; the test checks that it exists.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("hermite", "=Evaluate"),
    ("version", "=Version"),
    ("error_kind", "=Error_Kind"),
    ("error_kind_name", "=Error_Kind"),
    (
        "method_stages",
        "a method is a package in Ada, so a table of stages by number has no use",
    ),
    (
        "dop853_error_norm",
        "the Ada library has no adaptive DOP853 loop yet, so it has no error norm of the DOP853 form",
    ),
    (
        "dop853_solve",
        "the Ada library has no adaptive DOP853 loop",
    ),
    (
        "dop853_solve_dense",
        "the Ada library has no adaptive DOP853 loop",
    ),
    (
        "dop853_solve_event",
        "the Ada library has no adaptive DOP853 loop",
    ),
    (
        "dop853_work_len",
        "the Ada library has no adaptive DOP853 loop that needs a work array",
    ),
    (
        "rosenbrock23",
        "the Ada library has the step `Rosenbrock23_Step`, not the adaptive loop",
    ),
    (
        "rosenbrock23_fd",
        "the Ada library has the step `Rosenbrock23_Step`, not the adaptive loop",
    ),
    (
        "radau5",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "radau5_fd",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "radau5_mass",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "radau5_mass_fd",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "radau5_observe",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "radau5_tableau",
        "the Ada library has no adaptive stiff solver base",
    ),
    ("bdf", "the Ada library has no adaptive stiff solver base"),
    (
        "bdf_fd",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "bdf_band",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "bdf_observe",
        "the Ada library has no adaptive stiff solver base",
    ),
    (
        "dae_work_len",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_fd_work_len",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_band_work_len",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_consistent_start_work_len",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_consistent_start_fd_work_len",
        "the Ada library has no implicit DAE solver base",
    ),
    ("dae", "the Ada library has no implicit DAE solver base"),
    (
        "dae_observe",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_differential",
        "the Ada library has no implicit DAE solver base",
    ),
    ("dae_fd", "the Ada library has no implicit DAE solver base"),
    (
        "dae_band",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_consistent_start",
        "the Ada library has no implicit DAE solver base",
    ),
    (
        "dae_consistent_start_fd",
        "the Ada library has no implicit DAE solver base",
    ),
];

fn c_names(header: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in header.split("rm_ode_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if part[name.len()..].starts_with('(') && !name.ends_with("_f32") && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

fn declared(src: &str, name: &str) -> bool {
    let low = src.to_lowercase();
    ["procedure", "function"].iter().any(|kw| {
        low.match_indices(&format!("{kw} {name}")).any(|(i, m)| {
            !low[i + m.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        })
    })
}

fn ada_source() -> String {
    let mut text = String::new();
    for entry in fs::read_dir("ada/src").expect("ada/src") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "ads" || e == "adb") {
            text.push_str(&fs::read_to_string(path).expect("read"));
        }
    }
    text
}

fn missing(header: &str, src: &str) -> Vec<String> {
    c_names(header)
        .into_iter()
        .filter(|n| !declared(src, n))
        .filter(|n| match EXCEPTIONS.iter().find(|(k, _)| k == n) {
            Some((_, why)) => why
                .strip_prefix('=')
                .is_some_and(|a| !src.to_lowercase().contains(&a.to_lowercase())),
            None => true,
        })
        .collect()
}

#[test]
fn every_c_function_is_in_ada_or_has_a_reason() {
    let header = fs::read_to_string("capi/include/ricemath_ode.h").expect("header");
    let got = missing(&header, &ada_source());
    assert!(
        got.is_empty(),
        "not in ada/src and not in the exceptions: {got:?}"
    );
}

#[test]
fn the_new_dop853_functions_are_found() {
    let src = ada_source();
    for n in [
        "dop853_step",
        "dop853_dense_prepare",
        "dop853_dense_eval",
        "band_lu_det",
        "bdf_fixed",
    ] {
        assert!(declared(&src, n), "{n}");
    }
}

#[test]
fn a_copy_without_a_function_fails_and_names_it() {
    let header = fs::read_to_string("capi/include/ricemath_ode.h").expect("header");
    let cut = ada_source()
        .replace("Dop853_Dense_Eval", "Gone")
        .replace("dop853_dense_eval", "gone");
    assert_eq!(
        missing(&header, &cut),
        vec!["dop853_dense_eval".to_string()]
    );
}

#[test]
fn each_exception_has_a_reason_and_is_in_the_header() {
    let header = fs::read_to_string("capi/include/ricemath_ode.h").expect("header");
    let names = c_names(&header);
    for (k, why) in EXCEPTIONS {
        assert!(names.iter().any(|n| n == k), "{k} is not in the header");
        assert!(
            why.len() > 5 && !why.contains("not written yet"),
            "{k}: weak reason"
        );
    }
}

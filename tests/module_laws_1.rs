//! Fixed-seed algebraic laws for the stiff solvers, DOP853 building blocks and drivers.
#![cfg(test)]

const MODULES: [&str; 8] = [
    "bdf",
    "dae",
    "dense",
    "dop853",
    "dop853_solve",
    "event",
    "radau5",
    "rosenbrock23",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

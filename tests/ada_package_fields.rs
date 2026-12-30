//! Checks the fixed names and fields of the Go module and the Ada package.
//! A Go user imports the module path, and the Ada index reads the author fields,
//! so a change to any of these values breaks users after the first release.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// The value of the first line of the form `key = value` (the top of the Ada manifest).
fn toml_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix(key)?;
        let rest = rest.trim_start().strip_prefix('=')?;
        Some(rest.trim())
    })
}

#[test]
fn go_module_path_is_ricemath_ode() {
    let gomod = read("go/go.mod");
    let module = gomod
        .lines()
        .find_map(|l| l.strip_prefix("module "))
        .map(str::trim);
    assert_eq!(module, Some("ricemath.com/ode"));
}

#[test]
fn ada_authors_is_exactly_kevin() {
    let alire = read("ada/alire.toml");
    assert_eq!(
        toml_value(&alire, "authors"),
        Some("[\"Kevin J. Rice\"]"),
        "authors must be exactly [\"Kevin J. Rice\"]"
    );
}

#[test]
fn ada_maintainers_is_kevin_with_contact() {
    let alire = read("ada/alire.toml");
    assert_eq!(
        toml_value(&alire, "maintainers"),
        Some("[\"Kevin J. Rice <info@ricemath.com>\"]"),
        "maintainers must be exactly [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
}

#[test]
fn ada_package_name_is_ricemath_ode() {
    let alire = read("ada/alire.toml");
    assert_eq!(toml_value(&alire, "name"), Some("\"ricemath_ode\""));
}

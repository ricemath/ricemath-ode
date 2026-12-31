//! Checks the fixed names and fields of the Go module and the Ada package.
//! A Go user imports the module path, and the Ada index reads the author fields,
//! so a change to any of these values breaks users after the first release.
//! The files are read at run time. When the folder `ada/` or `go/` is not in
//! this package (the unpacked crate file has neither), the test prints a skip
//! line and passes. When the folder is there, a missing or wrong file fails.

use std::fs;
use std::path::Path;

/// Returns the text of `rel` under the crate root, or `None` when the folder
/// `folder` is not in this package (the test then skips).
fn read_if_folder(folder: &str, rel: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(folder).is_dir() {
        eprintln!("skipped: folder {folder}/ is not in this package");
        return None;
    }
    Some(fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}")))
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
    let Some(gomod) = read_if_folder("go", "go/go.mod") else {
        return;
    };
    let module = gomod
        .lines()
        .find_map(|l| l.strip_prefix("module "))
        .map(str::trim);
    assert_eq!(module, Some("ricemath.com/ode"));
}

#[test]
fn ada_authors_is_exactly_kevin() {
    let Some(alire) = read_if_folder("ada", "ada/alire.toml") else {
        return;
    };
    assert_eq!(
        toml_value(&alire, "authors"),
        Some("[\"Kevin J. Rice\"]"),
        "authors must be exactly [\"Kevin J. Rice\"]"
    );
}

#[test]
fn ada_maintainers_is_kevin_with_contact() {
    let Some(alire) = read_if_folder("ada", "ada/alire.toml") else {
        return;
    };
    assert_eq!(
        toml_value(&alire, "maintainers"),
        Some("[\"Kevin J. Rice <info@ricemath.com>\"]"),
        "maintainers must be exactly [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
}

#[test]
fn ada_package_name_is_ricemath_ode() {
    let Some(alire) = read_if_folder("ada", "ada/alire.toml") else {
        return;
    };
    assert_eq!(toml_value(&alire, "name"), Some("\"ricemath_ode\""));
}

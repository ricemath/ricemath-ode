//! Checks that README.md, the crates.io page of the crate, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Return the byte offset of a heading line, or `None` when it is absent.
fn heading(text: &str, line: &str) -> Option<usize> {
    let mut offset = 0;
    for current in text.split_inclusive('\n') {
        if current.trim_end() == line {
            return Some(offset);
        }
        offset += current.len();
    }
    None
}

/// Return the text from a heading to the next heading, without the heading line.
fn section<'a>(text: &'a str, line: &str) -> &'a str {
    let start = heading(text, line).unwrap_or_else(|| panic!("missing {line}"));
    let rest = text.get(start + line.len()..).unwrap_or_default();
    let end = rest.find("\n#").unwrap_or(rest.len());
    rest.get(..end).unwrap_or_default()
}

/// Given the README, when it is read, then its first line is the crate name.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-ode"));
}

/// Given the README, when it is read, then a description of the calculation follows the title.
#[test]
fn introduction_follows_title() {
    let start = heading(README, "# ricemath-ode").expect("title");
    let install = heading(README, "## Install").expect("## Install");
    let intro = README.get(start..install).unwrap_or_default();
    assert!(intro.contains("ordinary differential equations"), "{intro}");
    assert!(intro.contains("initial value problems"), "{intro}");
}

/// Given the README, when its headings are read, then they come in the required order.
#[test]
fn headings_in_order() {
    let order = [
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
    let mut previous = 0;
    for line in order {
        let start = heading(README, line).unwrap_or_else(|| panic!("missing {line}"));
        assert!(previous <= start, "{line} is out of order");
        previous = start;
    }
    assert!(heading(README, "## Other languages").is_none());
}

/// Given the README, when its start is read, then the Languages line and a plain description come before Install.
#[test]
fn languages_and_plain_description_before_install() {
    let install = heading(README, "## Install").expect("## Install");
    let start = README.get(..install).unwrap_or_default();
    assert!(start.contains("**Languages:** [Rust]("));
    assert!(start.contains("Many things change with time."));
    assert!(start.find("**Languages:**") < start.find("Many things change"));
}

/// Given the README, when it is searched, then it has dated release notes and the footer.
#[test]
fn release_notes_and_footer() {
    let notes = section(README, "## Release notes");
    assert!(notes.contains("**0.1.2 (2026-12-14):**"), "{notes}");
    assert!(notes.contains("(2026-12-08)"), "{notes}");
    assert!(notes.contains("CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("Licensed under the [MIT licence]"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("## Progress"));
}

/// Given the README, when each function section is read, then it has every required part.
#[test]
fn function_sections_have_every_part() {
    let start = heading(README, "## Functions").expect("## Functions");
    let end = heading(README, "## Errors").expect("## Errors");
    let functions = README.get(start..end).unwrap_or_default();
    let mut count = 0;
    for body in functions.split("\n### `").skip(1) {
        let name = body.split('`').next().unwrap_or_default();
        for label in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(body.contains(label), "{name} has no {label}");
        }
        assert!(
            !body.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{name} has a table"
        );
        let inputs = body.split("- **Inputs:**").nth(1).unwrap_or_default();
        assert!(
            inputs.trim_start().starts_with("- `"),
            "{name} has no input list"
        );
        assert!(
            inputs.contains("): "),
            "{name} input list has no unit or meaning"
        );
        count += 1;
    }
    assert!(count >= 30, "only {count} function sections");
}

/// Given the README, when the install section is read, then it gives the cargo command.
#[test]
fn install_section_has_cargo_add() {
    let install = section(README, "## Install");
    assert!(install.contains("cargo add ricemath-ode"));
    assert!(install.contains("ricemath-ode = \"0.1\""));
}

/// Given the README, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_factory_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "not yet published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

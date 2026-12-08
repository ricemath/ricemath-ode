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
    let intro = section(README, "# ricemath-ode");
    assert!(intro.contains("ordinary differential equations"), "{intro}");
    assert!(intro.contains("initial value problems"), "{intro}");
}

/// Given the README, when its headings are read, then they come in the required order.
#[test]
fn headings_in_order() {
    let install = heading(README, "## Install").expect("## Install");
    let example = heading(README, "## Example").expect("## Example");
    let citations = heading(README, "## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "## Install after ## Example");
    assert!(
        example < citations,
        "## Example after ## Citations and licence"
    );
    if let Some(other) = heading(README, "## Other languages") {
        assert!(example < other, "## Other languages before ## Example");
    }
}

/// Given the README, when the install section is read, then it gives the cargo command.
#[test]
fn install_section_has_cargo_add() {
    assert!(README.contains("cargo add ricemath-ode"));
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
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

/// Given the README, when the other languages are read, then each has a header, a status and a link.
#[test]
fn each_language_has_header_status_and_link() {
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut previous = heading(README, "## Other languages").expect("## Other languages");
    for (header, document) in languages {
        let start = heading(README, header).unwrap_or_else(|| panic!("missing {header}"));
        assert!(previous < start, "{header} out of order");
        let text = section(README, header);
        assert!(
            text.contains("Status: complete, not yet published.")
                || text.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            text.contains(&format!("]({document})")),
            "{header} has no link"
        );
        previous = start;
    }
}

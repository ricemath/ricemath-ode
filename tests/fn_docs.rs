//! Given public Rust functions, when the doc lint runs, then required sections are enforced.

mod common;

use std::{fs, path::PathBuf, process::Command};

const DOCS: &str = "/// # Usage\n/// Call it.\n/// # Examples\n/// ```\n/// call();\n/// ```\n/// # See also\n/// Related items.\n";

/// True when `python3` runs. The tests of the repository tools skip with a reason when it does not.
fn python_available() -> bool {
    let found = Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("skipped: python3 is not available, so the repository lint tool cannot run");
    }
    found
}

fn check(source: &str) -> std::process::Output {
    let root = std::env::temp_dir().join(format!("ode-fn-docs-{}", std::process::id()));
    fs::create_dir_all(root.join("src/nested")).unwrap();
    fs::create_dir_all(root.join("tools/lint")).unwrap();
    fs::write(root.join("src/nested/api.rs"), source).unwrap();
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py"),
        root.join("tools/lint/check_fn_docs.py"),
    )
    .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(&root)
        .output()
        .unwrap();
    fs::remove_dir_all(root).unwrap();
    output
}

#[test]
fn required_sections_and_rust_syntax() {
    if !python_available() {
        return;
    }
    // Given missing sections, when checked, then every missing heading and location is reported.
    let output = check("pub fn missing() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    for expected in ["src/nested/api.rs:1", "# Usage", "# Examples", "# See also"] {
        assert!(diagnostic.contains(expected), "{diagnostic}");
    }
    for heading in ["# Usage", "# Examples", "# See also"] {
        let output = check(&format!(
            "{}pub fn call() {{}}",
            DOCS.replace(heading, "text")
        ));
        assert!(!output.status.success(), "missing {heading} passed");
    }
    // Given attributes and multiline signatures, then all public function forms are covered.
    for prefix in ["pub fn", "pub const fn", "pub async fn", "pub unsafe fn"] {
        let source = format!("{DOCS}#[must_use]\n{prefix} call<T>(\n x: T,\n) -> T {{ x }}");
        assert!(check(&source).status.success(), "{source}");
    }
    // Given a Result return, then Errors is mandatory, including qualified return paths.
    for result in ["Result", "core::result::Result", "std::result::Result"] {
        let source = format!("{DOCS}pub fn call() -> {result}<(), ()> {{ Ok(()) }}");
        let output = check(&source);
        assert!(!output.status.success());
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("# Errors")
        );
        assert!(check(&format!("/// # Errors\n{source}")).status.success());
    }
    // Given comments, literals, restricted visibility and callback returns, then no false fault.
    let source = format!(
        "// pub fn fake() {{}}\n/* pub fn fake() {{}} */\n\
         const S: &str = r###\"pub fn fake() {{}}\"###;\n\
         pub(crate) fn internal() {{}}\nfn private() {{}}\n\
         {DOCS}#[cfg_attr(feature = \"std\",\n inline)]\n\
         pub fn call<F: Fn() -> Result<(), ()>>(f: F) {{}}"
    );
    assert!(check(&source).status.success());
    // Given nested comments or fenced headings, then neither can hide missing sections.
    for source in [
        "/* outer /* nested */ // text */\npub fn missing() {}".to_owned(),
        format!("/// ```text\n{DOCS}/// ```\npub fn missing() {{}}"),
    ] {
        assert!(!check(&source).status.success());
    }
    // Given the current crate, then the gate's checker passes.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    common::replay::<f64, _>("hermite", "-", |c| {
        let mut values = vec![0.0; c.index + 1];
        values[c.index] = c.o;
        Ok(common::Outcome {
            values,
            steps: None,
        })
    });
}

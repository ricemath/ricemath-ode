//! The C forms follow the number index, including its unavailable forms and examples.

use std::path::Path;
use std::process::Command;

#[test]
fn index_coverage_and_generated_examples_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/gen_c_number_forms.py", "--check", "--self-test"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

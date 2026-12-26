//! Checks that release-ci.yml tests the unpacked crate package in each of its three jobs.

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).expect("release-ci.yml")
}

/// Returns the text of one job: from its `  name:` line to the next job line.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("no job {name}"));
    let rest = &text[start + 1..];
    let end = rest[1..]
        .find("\n  ")
        .and_then(|_| {
            rest.match_indices('\n')
                .map(|(i, _)| i + 1)
                .skip(1)
                .find(|&i| {
                    let line = &rest[i..];
                    line.starts_with("  ")
                        && !line.starts_with("   ")
                        && line.trim_end().ends_with(':')
                })
        })
        .unwrap_or(rest.len());
    &rest[..end]
}

/// Given release-ci.yml, when the three jobs are read, then each packs the crate, unpacks it and
/// tests the unpacked folder.
#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: pack"
        );
        assert!(body.contains("tar -xzf"), "{name}: unpack");
        assert!(body.contains("unpacked"), "{name}: unpacked folder");
    }
    assert!(job(&text, "native").contains("cargo test --release)"));
    assert!(job(&text, "musl").contains("cargo test --release)"));
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

/// Given release-ci.yml, when the native and Alpine jobs are read, then each checks for exactly
/// one `.crate` file, and the Windows path goes through cygpath.
#[test]
fn native_and_alpine_check_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
    assert!(job(&text, "native").contains("cygpath -u"));
}

/// Given .github/cross.toml, when it is read, then the QEMU-sensitive targets use the native runner.
#[test]
fn cross_config_has_native_runner_for_s390x_and_ppc() {
    let path = format!("{}/../.github/cross.toml", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(path).expect("cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = text
            .split("[target.")
            .find(|t| t.starts_with(target))
            .expect(target);
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}

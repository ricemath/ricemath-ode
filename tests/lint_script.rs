//! Runs `tools/lint.sh` in a temporary git repository with two language folders (capi and cobol)
//! and a small PATH whose linters are false ones, so that the test needs no real tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A linter stand-in that fails when the file `fail` exists next to it.
fn fake_tool(bin: &Path, name: &str) {
    let path = bin.join(name);
    fs::write(&path, "#!/bin/sh\n[ ! -e \"$FAKE_FAIL\" ]\n").expect("write fake tool");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod fake tool");
    }
}

fn run(repo: &Path, bin: &Path, fail: &Path, args: &[&str]) -> Output {
    let tool_dirs = ["/usr/bin", "/bin"].join(":");
    Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(repo)
        .env("PATH", format!("{}:{}", bin.display(), tool_dirs))
        .env("HOME", repo)
        .env("FAKE_FAIL", fail)
        .output()
        .expect("sh runs tools/lint.sh")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn lint_script_lints_only_the_changed_language_and_fails_on_a_finding() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    let git_ok = Command::new("git")
        .arg("--version")
        .output()
        .map(|o| o.status.success());
    if !script.is_file() || !git_ok.unwrap_or(false) {
        eprintln!("skipped: tools/lint.sh or git is not here");
        return;
    }
    let repo: PathBuf =
        std::env::temp_dir().join(format!("lint-script-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    let bin = repo.join("fakebin");
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("capi")).unwrap();
    fs::create_dir_all(repo.join("cobol")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    for name in ["cc", "c++", "cobc"] {
        fake_tool(&bin, name);
    }
    fs::copy(&script, repo.join("tools/lint.sh")).unwrap();
    fs::write(repo.join("capi/a.c"), "int a;\n").unwrap();
    fs::write(repo.join("cobol/a.cbl"), "x\n").unwrap();
    let fail = repo.join("fail");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "seed"]);
    // A shared branch has the seed commit.
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

    // A clean branch: no language is named.
    let clean = run(&repo, &bin, &fail, &[]);
    assert!(clean.status.success(), "{}", text(&clean));
    assert!(!text(&clean).contains("lint: "), "{}", text(&clean));

    // A new file that is not in git: only its language is linted.
    fs::write(repo.join("cobol/b.cbl"), "y\n").unwrap();
    git(&repo, &["add", "-N", "cobol/b.cbl"]);
    let one = run(&repo, &bin, &fail, &[]);
    let one_text = text(&one);
    assert!(one.status.success(), "{one_text}");
    assert!(one_text.contains("lint: cobol is done"), "{one_text}");
    assert!(!one_text.contains("capi"), "{one_text}");

    // A finding: exit 1 and the language is named.
    fs::write(&fail, "").unwrap();
    let bad = run(&repo, &bin, &fail, &["capi"]);
    assert_eq!(bad.status.code(), Some(1), "{}", text(&bad));
    assert!(
        text(&bad).contains("lint: capi has findings"),
        "{}",
        text(&bad)
    );

    // A tool that is not installed is an error, not a skip.
    fs::remove_file(bin.join("cobc")).unwrap();
    fs::remove_file(&fail).unwrap();
    let missing = run(&repo, &bin, &fail, &["cobol"]);
    // The real cobc may exist in /usr/bin: the result is then a pass of that tool, never a skip.
    let missing_text = text(&missing);
    assert!(
        missing_text.contains("lint: cobol is done"),
        "{missing_text}"
    );
    if !Path::new("/usr/bin/cobc").exists() {
        assert_eq!(missing.status.code(), Some(1), "{missing_text}");
    }

    let _ = fs::remove_dir_all(&repo);
}

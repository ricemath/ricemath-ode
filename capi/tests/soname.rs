//! Linux: the shared library has the SONAME `libricemath_ode_capi.so`, and a program linked with the full
//! path of the file needs only the short name, so it does not look for the build folder at start.
#[cfg(test)]
mod suite {
    #[cfg(target_os = "linux")]
    mod linux {

        use std::fs;
        use std::path::{Path, PathBuf};
        use std::process::Command;

        /// The profile folder of this test binary, for example target/debug.
        fn profile_dir() -> PathBuf {
            let exe = std::env::current_exe().expect("test binary path");
            exe.ancestors()
                .find(|dir| {
                    matches!(
                        dir.file_name().and_then(|n| n.to_str()),
                        Some("debug" | "release")
                    )
                })
                .expect("profile folder")
                .to_path_buf()
        }

        /// The built shared library; it is built when this test run has not built it yet.
        fn shared_library() -> PathBuf {
            let dir = profile_dir();
            let name = "libricemath_ode_capi.so";
            let target_dir = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
                || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
                PathBuf::from,
            );
            let target_triple = option_env!("TARGET").unwrap_or("");
            let profile = dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("debug");
            let candidates = [
                dir.join(name),
                dir.join(target_triple).join(name),
                target_dir.join(name),
                target_dir.join(target_triple).join(name),
                target_dir.join(profile).join(name),
                target_dir.join(target_triple).join(profile).join(name),
                PathBuf::from("release").join(name),
                PathBuf::from("release").join(target_triple).join(name),
            ];
            if let Some(lib) = candidates.iter().find(|path| path.is_file()) {
                return lib.clone();
            }
            let lib = dir.join(name);
            if cfg!(target_env = "musl") || target_dir.join(target_triple).is_dir() {
                eprintln!(
                    "shared C library unavailable on musl or emulated target; skipping soname checks"
                );
                return PathBuf::new();
            }
            if !lib.exists() {
                let mut cmd = Command::new(env!("CARGO"));
                cmd.args([
                    "build",
                    "--offline",
                    "--locked",
                    "-p",
                    "ricemath-ode-capi",
                    "--lib",
                ]);
                if dir.ends_with("release") {
                    cmd.arg("--release");
                }
                cmd.env("CARGO_TARGET_DIR", dir.parent().expect("target folder"));
                let status = cmd.status().expect("run cargo");
                assert!(status.success(), "cargo build of the C library failed");
            }
            assert!(lib.exists(), "missing {}", lib.display());
            lib
        }

        /// Reads `readelf -d` and returns the SONAME (if any) and the NEEDED entries of an ELF file.
        fn dynamic_entries(path: &Path) -> (Option<String>, Vec<String>) {
            let out = Command::new("readelf")
                .arg("-d")
                .arg(path)
                .output()
                .expect("run readelf");
            assert!(
                out.status.success(),
                "readelf -d failed on {}",
                path.display()
            );
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            let mut soname = None;
            let mut needed = Vec::new();
            for line in text.lines() {
                if let Some(rest) = line.split("Library soname: [").nth(1) {
                    soname = rest.strip_suffix(']').map(str::to_owned);
                } else if let Some(rest) = line.split("Shared library: [").nth(1) {
                    needed.push(rest.trim_end_matches(']').to_owned());
                }
            }
            (soname, needed)
        }

        #[test]
        fn shared_library_has_short_soname() {
            let lib = shared_library();
            if lib.as_os_str().is_empty() {
                return;
            }
            let (soname, _) = dynamic_entries(&lib);
            assert_eq!(soname.as_deref(), Some("libricemath_ode_capi.so"));
        }

        #[test]
        fn program_linked_with_full_path_needs_only_short_name() {
            let lib = shared_library();
            if lib.as_os_str().is_empty() {
                return;
            }
            let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
            fs::create_dir_all(&dir).expect("create test folder");
            let source = dir.join("main.c");
            fs::write(&source, "int main(void) { return 0; }\n").expect("write main.c");
            let program = dir.join("prog");
            let status = Command::new("cc")
                .arg("-std=c99")
                .arg(&source)
                // Keeps the library in NEEDED even though main calls nothing in it.
                .arg("-Wl,--no-as-needed")
                .arg(&lib)
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&program)
                .status()
                .expect("run cc");
            assert!(status.success(), "cc failed to link with the full path");
            let (_, needed) = dynamic_entries(&program);
            assert!(
                needed.iter().any(|name| name == "libricemath_ode_capi.so"),
                "NEEDED list {needed:?} lacks the short name"
            );
            assert!(
                needed.iter().all(|name| !name.contains('/')),
                "NEEDED list {needed:?} holds a path"
            );
        }
    }
}

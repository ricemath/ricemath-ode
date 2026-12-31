//! Checks the release workflows: each used `LIB_` name is defined, each job that calls `cpanm` or
//! `pytest` installs it in an earlier step, and each job that calls `javac`, `java` or `mvn` has the
//! setup-java step before the first call.

const NAMES: [&str; 6] = [
    "cpan.yml",
    "maven.yml",
    "release.yml",
    "npm.yml",
    "wheels.yml",
    "nuget.yml",
];

/// Read the workflows at run time. `None` when the folder is absent (the unpacked crate file).
fn load() -> Option<Vec<(&'static str, String)>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here: workflow checks skipped");
        return None;
    }
    Some(
        NAMES
            .iter()
            .map(|n| {
                let text = std::fs::read_to_string(dir.join(n))
                    .unwrap_or_else(|e| panic!("cannot read workflow {n}: {e}"));
                (*n, text)
            })
            .collect(),
    )
}

/// Split the text into job blocks (a `  name:` line under `jobs:` starts one).
fn jobs(text: &str) -> Vec<&str> {
    let mut starts = Vec::new();
    let mut offset = 0;
    let mut in_jobs = false;
    for line in text.split_inclusive('\n') {
        if !line.starts_with(' ') && !line.trim().is_empty() {
            in_jobs = line.trim_end() == "jobs:";
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            starts.push(offset);
        }
        offset += line.len();
    }
    (0..starts.len())
        .map(|i| &text[starts[i]..starts.get(i + 1).copied().unwrap_or(text.len())])
        .collect()
}

/// Byte offset of the first command line of the job that starts with one of the words.
fn first_call(job: &str, words: &[&str]) -> Option<usize> {
    let mut offset = 0;
    for line in job.split_inclusive('\n') {
        let t = line.trim_start().trim_start_matches("run: ").trim_start();
        let t = t.trim_start_matches(['"', '$', '{']);
        let t = t
            .trim_start_matches("JAVA_HOME}/bin/")
            .trim_start_matches("JAVA_HOME/bin/");
        let t = t
            .trim_start_matches("java_home/bin/")
            .trim_start_matches("py/");
        let t = t.trim_start_matches('"');
        if !t.starts_with('#') && words.iter().any(|w| t.starts_with(&format!("{w} "))) {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

fn pytest_call(job: &str) -> Option<usize> {
    job.find("-m pytest")
        .or_else(|| first_call(job, &["pytest"]))
}

/// Return the problems of one workflow text. An empty list means it passes.
fn problems(name: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut used: Vec<&str> = Vec::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if word.starts_with("LIB_") && !used.contains(&word) {
            used.push(word);
        }
    }
    for lib in used {
        let key = format!("{lib}:");
        if !text.lines().any(|l| l.trim_start().starts_with(&key)) {
            found.push(format!("{name}: {lib} is used and not defined"));
        }
    }
    for job in jobs(text) {
        let head = job.lines().next().unwrap_or("").trim().to_string();
        let offline_cargo = job
            .lines()
            .any(|line| line.contains("cargo ") && line.contains("--offline"));
        let offline_script = job.contains("bash csharp/pack.sh");
        if offline_cargo || offline_script {
            let fetch = job.find("cargo fetch --locked");
            let offline = job
                .find("--offline")
                .or_else(|| job.find("bash csharp/pack.sh"));
            if fetch.is_none_or(|at| offline.is_none_or(|end| at > end)) {
                found.push(format!(
                    "{name} {head}: offline cargo call has no earlier cargo fetch --locked"
                ));
            }
        }
        if let Some(call) = first_call(job, &["cpanm"]) {
            let install = job
                .find("install -y cpanminus")
                .or_else(|| job.find("install --yes cpanminus"));
            if install.is_none_or(|i| i > call) {
                found.push(format!(
                    "{name} {head}: cpanm is called before it is installed"
                ));
            }
            let env_ok = job.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
            if !env_ok || job.find("PERL5LIB").is_none_or(|i| i > call) {
                found.push(format!(
                    "{name} {head}: PERL5LIB is not in GITHUB_ENV before cpanm"
                ));
            }
        }
        if let Some(call) = pytest_call(job) {
            let install = job
                .lines()
                .position(|l| l.contains("pip install") && l.contains("pytest"));
            let at = install.map(|n| job.lines().take(n).map(|l| l.len() + 1).sum::<usize>());
            if at.is_none_or(|i| i > call) {
                found.push(format!(
                    "{name} {head}: pytest is called before it is installed"
                ));
            }
        }
        let java = first_call(job, &["javac", "java", "mvn"]);
        if let Some(call) = java {
            let setup = job.find("actions/setup-java@");
            if setup.is_none_or(|i| i > call) {
                found.push(format!(
                    "{name} {head}: Java is used without an earlier setup-java step"
                ));
            }
        }
    }
    found
}

#[test]
fn release_workflows_install_what_they_call() {
    let mut all = Vec::new();
    let Some(files) = load() else { return };
    for (name, text) in &files {
        all.extend(problems(name, text));
    }
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: 1\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(
        problems("x.yml", text),
        vec!["x.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn cpanm_before_install_fails() {
    let text = "jobs:\n  j:\n    steps:\n      - run: |\n          cpanm Foo\n";
    assert_eq!(problems("x.yml", text).len(), 2);
}

#[test]
fn java_without_setup_fails() {
    let text = "jobs:\n  j:\n    steps:\n      - run: |\n          mvn -B package\n";
    assert_eq!(problems("x.yml", text).len(), 1);
}

#[test]
fn offline_cargo_without_fetch_fails() {
    let text = "jobs:\n  package:\n    steps:\n      - run: cargo build --offline --locked\n";
    assert_eq!(
        problems("x.yml", text),
        vec!["x.yml package:: offline cargo call has no earlier cargo fetch --locked".to_string()]
    );
}

#[test]
fn maven_uses_no_architecture_java_names() {
    let Some(files) = load() else { return };
    assert!(!files[1].1.contains("JAVA_HOME_"));
}

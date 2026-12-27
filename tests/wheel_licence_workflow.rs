//! Checks that every step of .github/workflows/wheels.yml that runs `maturin build` stages the
//! licence files first, and that every job that builds wheels checks them before the upload.

const WORKFLOW: &str = include_str!("../.github/workflows/wheels.yml");
const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

/// Return the step blocks of a workflow text: each block starts at a `      - ` line.
fn steps(text: &str) -> Vec<&str> {
    let mut starts: Vec<usize> = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("      - ") {
            starts.push(offset);
        }
        offset += line.len();
    }
    starts
        .iter()
        .enumerate()
        .map(|(i, &start)| {
            let end = starts.get(i + 1).copied().unwrap_or(text.len());
            &text[start..end]
        })
        .collect()
}

/// Return the job blocks of a workflow text: each block starts at a `  name:` line under `jobs:`.
fn jobs(text: &str) -> Vec<&str> {
    let mut starts: Vec<usize> = Vec::new();
    let mut offset = 0;
    let mut in_jobs = false;
    for line in text.split_inclusive('\n') {
        if !line.starts_with(' ') && line.trim_end() != "" {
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
    starts
        .iter()
        .enumerate()
        .map(|(i, &start)| {
            let end = starts.get(i + 1).copied().unwrap_or(text.len());
            &text[start..end]
        })
        .collect()
}

/// Return the problems of a workflow text: a `maturin build` step without the stage call, or a
/// wheel job whose check is missing or comes after its upload. An empty list means it passes.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for step in steps(text) {
        if step.contains("maturin build") && !step.contains(STAGE) {
            found.push(format!(
                "step without {STAGE} runs maturin build: {}",
                first_line(step)
            ));
        }
    }
    for job in jobs(text) {
        if !job.contains("maturin build") {
            continue;
        }
        match (job.find(CHECK), job.find("upload-artifact")) {
            (None, _) => found.push(format!("wheel job without {CHECK}: {}", first_line(job))),
            (Some(check), Some(upload)) if check > upload => {
                found.push(format!(
                    "wheel job checks after the upload: {}",
                    first_line(job)
                ));
            }
            _ => {}
        }
    }
    found
}

/// Return the first line of a block, trimmed, for an error message.
fn first_line(block: &str) -> &str {
    block.lines().next().unwrap_or_default().trim()
}

/// Given the workflow, when each step and job is read, then every step that runs `maturin build`
/// stages the licence files and every wheel job checks its wheels before the upload.
#[test]
fn wheel_steps_stage_and_jobs_check_licence_files() {
    let found = problems(WORKFLOW);
    assert!(found.is_empty(), "{found:#?}");
    assert!(steps(WORKFLOW).iter().any(|s| s.contains("maturin build")));
}

/// Given a copy of the workflow without the stage call, when it is read, then the test refuses it.
#[test]
fn a_build_step_without_the_stage_call_is_refused() {
    let changed = WORKFLOW.replace(&format!("bash {STAGE}\n"), "");
    assert_ne!(changed, WORKFLOW, "the copy must change");
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.contains("runs maturin build")),
        "{found:#?}"
    );
}

/// Given a copy of the workflow without the check call, when it is read, then the test refuses it.
#[test]
fn a_wheel_job_without_the_check_is_refused() {
    let changed = WORKFLOW.replace(CHECK, "tools/none.py");
    assert_ne!(changed, WORKFLOW, "the copy must change");
    let found = problems(&changed);
    assert!(found.iter().any(|p| p.contains("without")), "{found:#?}");
}

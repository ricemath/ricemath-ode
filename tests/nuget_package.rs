//! Checks that the `NuGet` workflow only builds and uploads the package, and that the gate runs the pack script.

const WORKFLOW: &str = include_str!("../.github/workflows/nuget.yml");
const GATE: &str = include_str!("../tools/gate.sh");
const PROJECT: &str = include_str!("../csharp/src/RiceMath.Ode.csproj");
const PAGE: &str = include_str!("../csharp/README.md");

/// Given nuget.yml, when it is read, then it uploads nuget-package and has no publish step and no key.
#[test]
fn nuget_workflow_uploads_and_does_not_publish() {
    assert!(WORKFLOW.contains("name: nuget-package"));
    assert!(WORKFLOW.contains("target/csharp/pkg/*.nupkg"));
    assert!(WORKFLOW.contains("bash csharp/pack.sh"));
    assert!(!WORKFLOW.contains("NUGET_API_KEY"));
    assert!(!WORKFLOW.contains("dotnet nuget push"));
    assert!(!WORKFLOW.contains("api-key"));
    assert!(!WORKFLOW.contains("secrets."));
    assert!(WORKFLOW.split("\n  publish:\n").nth(1).is_none());
    assert!(WORKFLOW.contains("permissions:\n  contents: read\n"));
}

/// Given tools/gate.sh, when it is read, then the C# step runs csharp/pack.sh.
#[test]
fn gate_runs_pack_script() {
    assert!(GATE.contains("bash csharp/pack.sh"));
    assert!(!GATE.contains("dotnet nuget push"));
    assert!(!GATE.contains("RiceMathNative"));
}

/// Given the package project and the C# page, when they are read, then the package id,
/// the author, the install command and the carried platforms are stated.
#[test]
fn package_page_names_install_and_platforms() {
    assert!(PROJECT.contains("<PackageId>RiceMath.Ode</PackageId>"));
    assert!(PROJECT.contains("<Authors>Kevin J. Rice</Authors>"));
    assert!(
        PROJECT.contains("<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>")
    );
    assert!(PROJECT.contains("NativeDir"));
    assert!(!PROJECT.contains("PackageReference"));
    assert!(PAGE.contains("dotnet add package RiceMath.Ode"));
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(PAGE.contains(rid), "missing {rid}");
    }
    assert!(PAGE.contains("y(1) = 0.367879, exact 0.367879, accepted steps 12"));
}

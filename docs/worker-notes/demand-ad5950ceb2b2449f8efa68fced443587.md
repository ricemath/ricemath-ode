Continue the retained number-form implementation for the twelve assigned modules.
Inspect existing lists, generated wrappers, and public-function readers before changing code.
Use focused generation, Rust tests, bibliography checks, and gate lint steps; the full gate is reserved for the factory.
Preserve existing function signatures and fixture contents.
Initial checks pass, but all wrappers are disabled; inspect generator limitations and correct incomplete reasons before validating native forms.
Added bibliography regressions: generated forms failed before the scanner fix; handwritten suffix forms must still require entries. Added directory-only exclusions to citation and rustdoc scans.
Focused control/linalg tests passed (11 tests). mw-test needs --full here because affected selection incorrectly supplies --collect-only to cargo. Verifying default wrapper compiler errors and restoring native f32 entries.
Default generation was compiled and failed with E0107 (Error<T>) and E0425 (missing callback/const generics). Restored sources, regenerated all lists with native f32 retained, and documented each unavailable ratio/integer/measured form.
Generation check, 13 bibliography regressions, rustdoc regression, fixture manifest, exact-number check, formatting, Ruff, and lint checker/self-test pass. Running fixture/API/report tests for all assigned modules and workspace Clippy.
All focused solver, event, interpolation, fixture, plain-API and validation-report tests passed. Workspace Clippy with -D warnings passed; all-tools/tests Ruff, specs/pages, formatting and lint self-tests are clean. Full gate is reserved for the factory by this run's instructions.
Final: twelve inventories regenerate cleanly with no question marks; native f32 is retained and unsupported ratio/integer forms have explicit reasons. Citation/rustdoc scanner regressions, focused module/API/report tests, 22 no_std unit tests and all requested focused lint checks passed. Existing Rust functions, fixtures and oracle sources are unchanged from the declared base. Factory full gate remains pending.

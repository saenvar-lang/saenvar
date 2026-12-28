# CI Validation Report

## Prepared workflows

| File | Scope | Local status | GitHub status |
|---|---|---|---|
| `.github/workflows/ci.yml` | Windows 2025, Rust/Cargo 1.100.1, feature-off check/test debug/test release/fmt/Clippy/release build/tree | Prepared; source and commands manually reviewed | Not run |
| `.github/workflows/native-windows.yml` | Verified LLVM archive, exact SDK check, LLVM-enabled validation, explicit native harness in a temporary source snapshot, first executable, PE inspection | Prepared; embedded PowerShell blocks parsed locally and commands manually reviewed | Not run |

Both workflows request only `contents: read`, use `pull_request` rather than `pull_request_target`, contain no project secrets, and pin `actions/checkout` to the full SHA `3d3c42e5aac5ba805825da76410c181273ba90b1` (upstream `v7.0.1`). GitHub documents a full commit SHA as the immutable action reference and supports least-privilege job permissions; see [secure use](https://docs.github.com/en/actions/reference/security/secure-use) and [workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax).

The native job uses the `windows-2025` hosted image and fails closed if SDK 10.0.26100.0 is absent. This image label is rolling; the workflow's exact version checks are required because the runner image can change. The LLVM archive is verified against the Phase 0.5 recorded SHA-256 before extraction. Toolchain download occurs only when GitHub runs the workflow, not during Phase 1.6.1.

The explicit Phase 1.5 harness writes selected evidence into report paths. The workflow therefore creates a temporary source snapshot and runs the harness there so tracked historical matrices in the checkout are not overwritten.

## Validation boundary

GitHub workflows cannot be considered passing until an actual GitHub run has completed. No remote or repository is configured, and no remote workflow was run. PowerShell parser checks passed for every embedded PowerShell block in the native workflow. No general YAML parser or `actionlint` is installed, so YAML structure received manual review only; neither workflow has a local GitHub Actions runner. The report distinguishes these checks from remote CI evidence. Any future owner-approved runner, SDK, archive, or action change requires review and a new workflow run.

## Local source-snapshot validation

Phase 1.6.1 ran all eight requested Cargo checks in both feature profiles from a 350-file sanitized source snapshot, with a new external `CARGO_TARGET_DIR`, locked dependencies, and offline mode. Feature-off tests passed 178/178 in debug and release. LLVM-enabled tests passed 197 with zero failures and one ignored test in debug and release. Check, fmt, Clippy with warnings denied, debug/release builds, and Cargo tree all exited zero with zero warnings. The ignored native harness was run explicitly with `-- --ignored --nocapture` and passed one test. The snapshot's official driver reported `saenvarc 0.1.0-prealpha.1`; the first program returned 42 at O0 and O2.

This local checkout used the existing Rust/Cargo cache, LLVM 22.1.8 distribution, and Windows SDK on the original machine. It is a clean source-copy check, not a second-machine test. The generated target output and validation-only toolchain link were removed from the final snapshot. These results do not change the `Not run` GitHub status above.

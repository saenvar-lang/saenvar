# Contributing to Saenvar

Saenvar is an experimental Pre-Alpha language and compiler. Contributions must describe current behavior from code and test evidence and keep proposed functionality clearly marked.

## Before proposing a change

1. Read `README.md`, `AGENTS.md`, and the relevant design documents.
2. Check whether the topic is already covered by an open proposal or decision record.
3. For a significant language change, write or update an RFC under `rfcs/` before implementation.
4. For a material architecture choice, record the rationale and consequences under `docs/decisions/`.

## Change expectations

- Keep changes focused and preserve the modular boundaries described in the architecture overview.
- Mark unresolved choices `PROPOSED` or `TBD`.
- Add or update tests for implementation changes, and document the exact checks actually run.
- Do not introduce dependencies without a technical justification.
- Do not add implementation claims unsupported by repository evidence.
- Preserve historical reports and manifests unless a change is explicitly authorized and its provenance is recorded.
- Keep generated binaries, local toolchains, credentials, private reports, and machine-specific configuration out of contributions.

## Submitting work

The owner maintains the repository `saenvar-lang/saenvar`. Use the contribution paths available under the repository's current visibility and settings, and only with the permissions you have been granted. This document does not grant repository access or promise that a particular contribution venue will be available.

For a future proposal, include the problem, affected rule or component, alternatives considered, compatibility impact, tests, and known limitations. Significant syntax, semantics, safety, execution, or compatibility changes require an RFC before implementation.

## Licensing

The project is licensed under Apache-2.0; see [LICENSE](LICENSE). No Contributor License Agreement or Developer Certificate of Origin is required at this stage. Contributions intentionally submitted for inclusion are governed by the license terms. No public contribution venue is open yet.

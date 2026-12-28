# Development Agent Guidelines

These rules apply to all agents and contributors working in this repository.

## Project state and claims

- Treat this project as pre-alpha and conceptual unless repository evidence shows otherwise.
- Do not confuse proposed architecture with existing implementation.
- Never describe a feature as implemented without verifiable evidence in code and appropriate validation.
- Document known limitations, assumptions, and technical risks.
- Keep experimental work clearly separated from components designated stable in the future.

## Architecture and design process

- Preserve the modular architecture and avoid circular dependencies.
- Do not add a dependency without a clear technical justification and review of its impact.
- Do not implement a language feature without a corresponding specification.
- Record material architectural decisions in an Architecture Decision Record (ADR).
- Use an RFC for significant changes to language syntax, semantics, safety, execution, or compatibility.
- Mark undecided items `PROPOSED` or `TBD`; do not present them as settled.

## Implementation and validation

- Require relevant tests for new functionality once implementation begins.
- Keep tests, examples, benchmarks, and documentation consistent with observable behavior.
- Report validation commands and results accurately; do not imply that an unrun check passed.
- Document limitations and risks that affect the change.

## Repository operations

- Do not create commits or push changes without explicit authorization.
- Do not install global dependencies or modify system configuration for repository work.
- Keep changes within the project unless the user explicitly authorizes a broader scope.
- Preserve existing user data; inspect files before replacing them.

# Architecture Decision Records

This directory records material architecture and project-structure decisions. Each ADR should state its status, context, decision, consequences, and relevant alternatives. Use `PROPOSED` while a decision is under review and update its status when the project owner establishes the outcome.

- [ADR-0001: Adopt a Monorepo](ADR-0001.md) — **Accepted** for the initial repository foundation.
- [ADR-0002: Compiler Implementation Language](ADR-0002.md) — **APPROVED**, scoped to Rust as the initial compiler implementation language.
- [ADR-0003: Initial Code Generation Backend](ADR-0003.md) — **PROPOSED**.
- [ADR-0004: Intermediate Representation Strategy](ADR-0004.md) — **PROPOSED**.
- [ADR-0005: Initial Compilation Target](ADR-0005.md) — **PROPOSED**.
- [ADR-0006: Runtime and Library Boundaries](ADR-0006.md) — **PROPOSED**.
- [ADR-0007: Compiler Modularity and Backend Interface](ADR-0007.md) — **PROPOSED**.
- [ADR-0008: Explicit Rust-only Launcher Mode](ADR-0008.md) — **Accepted** for the Phase 2.2 launcher implementation.

ADR-0003 through ADR-0007 remain **PROPOSED** and record Phase 0.3 backend, IR, target, runtime, and modularity proposals. ADR-0002's approval does not decide those areas. ADR-0008 records the bounded toolchain-launcher interface and does not decide compiler architecture or language behavior. The Phase 1.0 owner scope is recorded in [PHASE_1_0_OWNER_APPROVAL_SCOPE.md](PHASE_1_0_OWNER_APPROVAL_SCOPE.md). Decision template and review process remain **TBD**.

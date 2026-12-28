# Backend Interface Proposal

**Status: PROPOSED. Internal interface only; no stable plugin ABI is proposed.**

## Purpose

The interface separates Saenvar language meaning and verification from code-generation infrastructure. The semantic specification and project-owned IR define what an operation means. An adapter declares which target, ABI, object format, and operations it can represent. It may not silently approximate an unsupported operation.

## Conceptual request and response

| Concern | Proposed interface information |
|---|---|
| Target resolution | Requested architecture, operating environment, ABI, object format, and required target features; resolved target identity or a precise incompatibility. |
| Capability query | Supported operation classes, widths/layouts, calling conventions, object formats, debug features, atomics/volatile behavior, and freestanding-related constraints where known. Unknown is not equivalent to supported. |
| Operation support | A preflight check over verified IR that identifies the exact unsupported operation and requirement. |
| Low-level operations | Explicit target operation and feature requirements, with source location and semantic constraints; no backend-specific opaque escape that bypasses safety/verification policy. |
| Object emission | Object sections/symbols/relocations and target metadata, or a structured error. Linking remains a separately configured service unless a future decision says otherwise. |
| Diagnostics | Preserve source locations, target and operation context, backend version/build identity, and actionable failure details without exposing internal state as source semantics. |
| Runtime requirements | Report helper symbols or library requirements introduced by lowering so the driver and artifact checks can make dependencies explicit. |

## Required behavior

Before emission, the adapter must validate target compatibility and operation coverage. If an operation cannot be represented while preserving specified meaning, compilation fails explicitly. It must not silently change overflow, bounds, atomic, volatile, calling-convention, or failure behavior. Where backend facilities have weaker or stronger semantics than Saenvar requires, the adapter must prove a legal mapping or reject the request.

Capabilities are versioned implementation data, not language rules. The compiler should distinguish unsupported, unknown, and supported. A target name alone does not establish availability of a linker, sysroot, startup code, runtime, or hardware service.

## Independence limits

Changing adapters is not expected to be trivial. Backends differ in target feature models, data layout, ABI conventions, debug metadata, object writers, intrinsic sets, optimization assumptions, and error reporting. A shared IR and conformance suite reduce accidental coupling but cannot erase these differences. Backend-specific extensions may be needed, and they must remain explicit and reviewable.

## Test proposal

Future backend conformance cases should cover every claimed IR operation, target/ABI mismatch rejection, source-location preservation, required helper symbols, object metadata, relocation correctness, and negative cases for unsupported operations. Cross-backend differential tests can compare observable behavior only for the common specified subset; they cannot certify all target behavior. No interface implementation or conformance test exists yet.

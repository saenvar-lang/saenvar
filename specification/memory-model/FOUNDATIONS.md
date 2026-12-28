# Saenvar Core 0.1 Memory Foundations

**Status: DRAFT.** This document bounds what the subset says about memory. It does not define a complete Saenvar memory model.

## Core 0.1 boundary

Core 0.1 has only primitive scalar values, initialized bindings, by-value function parameters/results, and local lexical scopes. It has no pointer, reference, aggregate, array, slice, dynamic allocation, foreign handle, address-taking, aliasing, deallocation, or shared-memory construct.

The language can check names, primitive types, and binding reassignment in this subset. Those checks do not establish lifetime or alias guarantees for features that do not exist, and they do not prove that future low-level operations are safe. No complete memory-safety claim follows from a Core 0.1 program compiling.

## Vocabulary and future scope

- **Storage** is the implementation location for a value; Core 0.1 does not promise a stack/register layout or ABI.
- **Resource** may include memory, a handle, a service, or an external facility; only primitive values are modeled here.
- **Ownership** and **lifetime** are future rules for responsibility and validity, not consequences of `let`/`var`.
- **Aliasing** and **borrowing** have no source construct in Core 0.1.
- **Allocation** is not a Core 0.1 operation. A compiler may use host memory for its own process, but that is not a Saenvar program allocation facility.
- **Release** and deterministic cleanup are not defined for Core 0.1 because it creates no explicit resource value.

Future memory rules must define validity, aliasing, moves, borrows, lifetime extension, cleanup on every exit path, and foreign-resource contracts together. They must also identify which rules are statically checked, dynamically checked, or programmer obligations.

## Milestone boundary

The first Core 0.1 executable (MVC-03) can validate only primitive values and control flow. MVC-04 is the proposed first resource/safety subset. MVC-05 qualification requires conformance evidence for every implemented rule. A missing pointer feature is a scope exclusion, not evidence that pointer safety has been solved.

## RFC dependencies

RFC-0002 must resolve ownership, borrowing, allocation, and release interactions. RFC-0004 must define checked guarantees and unchecked obligations. RFC-0003 is needed for any runtime helper or platform service. None is approved by this document.

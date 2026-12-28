# Intermediate Representation Architecture

**Status: PARTIALLY ADOPTED FOR PHASE 1.4.** A Saenvar-owned, typed, backend-independent CFG with a required verifier is authorized for this phase. No concrete stable syntax, serialized format, or binary format is defined; other proposals and open questions below remain unresolved.

## Candidate responsibilities

| Representation | Candidate responsibility | Information that should remain available | Introduction condition |
|---|---|---|---|
| AST | Preserve parsed source structure for diagnostics and semantic analysis. | Exact source spans, syntax distinctions relevant to meaning, recovered-error markers. | Needed for the first parser. |
| HIR | Represent resolved, typed, normalized language constructs close to source semantics. | Source-level types, symbol identity, effects/contracts if specified, ownership/resource facts if specified. | Introduce as a distinct graph when semantic passes need a stable typed input or normalized forms. |
| MIR / core IR | Make control flow, values, operations, and resource-relevant behavior explicit. | Operation semantics, source locations, memory/effect attributes that are normative, target-independent values. | Introduce a minimal CFG form when execution, dataflow, or safety analysis needs it. It may initially replace a separate elaborate HIR-to-MIR ladder. |
| LIR / target lowering | Represent target-sized values, calling conventions, layouts, intrinsics, and backend-ready operations. | Mapping to target data layout, ABI, required features, source locations. | Defer until multiple targets or concrete backend constraints justify a distinct stage. |

The IR layers are proposals, not a commitment to three permanent representations. Duplicating every construct through multiple graphs adds conversion, verifier, and maintenance costs. A minimal typed semantic form plus one CFG-oriented core IR is a plausible first architecture.

## CFG and SSA options

Control-flow graphs can use basic blocks with explicit terminators. Values may use Static Single Assignment (SSA), where each value has one definition, to simplify dataflow and many optimizations. At control-flow joins, conventional phi nodes or block parameters are alternatives. Phi nodes align with common backend IR conventions; block parameters make predecessor values explicit in edge arguments and can simplify some transformations. The initial representation should be chosen after a small operation-set prototype and verifier design, not by familiarity alone.

An initial IR may avoid SSA if the first supported language subset has simpler lowering and no useful dataflow pass needs it. If SSA is adopted, dominance, definition uniqueness, edge argument arity, and type consistency need verifier rules. Loops and unreachable blocks need explicit treatment.

## Values, locations, and verification

Value representation should begin as target-independent typed values. Machine register classes, stack slots, aggregate layouts, and physical register constraints belong in target lowering unless a specified language rule requires earlier layout knowledge. Source locations should travel with operations and be preserved through transformations where practical; synthesized operations need an explicit origin policy so diagnostics and debug information do not fabricate source claims.

Every IR stage should have a verifier for its own invariants. A pass declares required input invariants and guaranteed output invariants. During development, verification after each pass provides useful fault localization; release frequency and cost remain future toolchain choices. Invalid IR must stop emission with an internal compiler diagnostic, not be treated as valid source behavior.

## Optimization and semantic invariants

An optimization is legal only relative to normative source semantics, including overflow, memory access, effects, atomics, volatile operations, and any specified undefined or implementation-defined behavior. A backend optimization must not infer stronger assumptions than the language grants. Tests can compare pass outputs or execute supported programs, but testing alone cannot prove all transformations correct.

## Proposed staging

1. AST with source spans and error-state tracking.
2. Typed, resolved semantic representation (HIR-like) with an explicit verifier.
3. One minimal control-flow representation when functions and branches enter the executable subset.
4. Choose SSA and phi nodes versus block parameters based on concrete dataflow needs and implementation review.
5. Add a separate LIR only when target-specific layout or multiple backend adapters make the boundary useful.

No stable IR API or serialized form should be promised in this phase. The open questions include ownership/effect encoding, debug-location propagation, generic instantiation, and whether the first backend consumes the core IR directly or a later lowered form.

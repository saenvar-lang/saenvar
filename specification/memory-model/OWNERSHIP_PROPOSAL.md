# Saenvar Ownership and Borrowing Proposal

**Status: PROPOSED.** No ownership or borrowing mechanism is selected. RFC-0002 and RFC-0004 remain DRAFT.

## Design problem

Ownership must state who is responsible for a resource's valid use and release. Borrowing must state how temporary access relates to that responsibility. Lifetime and alias rules must compose with branches, loops, errors, foreign calls, concurrency, and target services. Adding only an `owner` keyword or a local cleanup convention would not define those interactions.

## Alternatives to evaluate

| Alternative | Potential benefits | Costs and risks | Evidence needed |
|---|---|---|---|
| Exclusive/affine ownership with checked borrows | Static use-after-move and alias restrictions; deterministic responsibility paths. | Borrow inference, region/lifetime complexity, valid hardware patterns may need explicit escape hatches. | Paired valid/invalid branch, loop, return, alias, and FFI examples; diagnostics prototype. |
| Explicit region/lifetime parameters | Clear validity relation and potential caller control. | Annotation burden; regions may not model external handles or concurrency cleanly. | API examples for nested scopes, callbacks, arenas, and returned views. |
| Manual programmer conventions with explicit handles | Small compiler and direct resource control. | Weaker guarantees; difficult to enforce exactly-once release or prevent stale references. | Resource-flow tests and reviewability study; no unqualified safety claims. |
| Value-only safe base plus explicitly unchecked extensions | Very small initial core and a clear point for future low-level work. | Does not solve general pointer safety or ownership; future extension may constrain earlier design. | Demonstrate extension compatibility with the typed core and safety RFC. |
| Multiple owned/borrowed modes | Can serve different application and systems use cases. | More language concepts, conversions, and mixed-model rules; risk of inconsistent dialects. | Cross-level module and profile-composition examples. |

## Candidate evolution direction

**PROPOSED:** keep Core 0.1 value-only. Before MVC-04, define the smallest owned-resource model and a bounded checked alias subset. Add borrowing only after the validity interval and mutation/alias rules can be stated together. Preserve explicit boundaries for foreign and hardware operations, with caller obligations listed. This is an investigation order, not a commitment to Rust-like ownership or any exact source syntax.

## Required interactions before a decision

- **References and lifetimes:** define whether a reference may escape a lexical block, be returned, be stored, or cross a call; specify the proof or runtime boundary.
- **Aliasing:** state which simultaneous read/write aliases are legal and how interior mutability or atomics would be represented.
- **Moves and copies:** decide which primitive and future aggregate values copy, move, or share; define use-after-move behavior.
- **External resources:** define ownership transfer, borrowed handles, nullability, release provider, and failure paths across C/platform boundaries.
- **Control flow:** specify release on normal exit, return, loop transfer, and every supported failure/cancellation path.
- **Allocation:** separate ownership of storage from the allocator that provides it; explicit allocation does not by itself prove safe lifetime.

Acceptance cases for any selected model must include paired valid/invalid programs and instrumented cleanup tests. No complete ownership system is specified here.

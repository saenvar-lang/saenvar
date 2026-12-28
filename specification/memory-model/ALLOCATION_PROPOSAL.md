# Saenvar Allocation Proposal

**Status: PROPOSED.** Core 0.1 has no dynamic allocation. Future allocator semantics are unresolved.

## Candidate strategies

| Strategy | Benefits | Costs and risks | Questions for evidence |
|---|---|---|---|
| Caller-provided buffer or fixed storage | Visible capacity and no implicit heap; useful for embedded systems. | Caller plumbing and capacity/error handling; alignment and resizing need rules. | How do APIs report insufficient capacity and preserve state on failure? |
| Explicit allocator parameter | Provider is visible at each API boundary and can vary by target. | Verbose propagation and allocator lifetime/identity constraints. | How are nested libraries and allocation failure handled? |
| Scoped allocator context | Reduces repeated parameters and can support arenas. | Context can hide authority/cost and raises concurrency/reentrancy questions. | Is the context lexical, dynamic, or passed through effects? |
| Optional arena/region | Bulk release may simplify temporary data and bound phases. | Individual object release may be unavailable; reset/use-after-reset rules are critical. | How do nested arenas, alignment, failure, and borrows interact? |
| Platform/global default allocator | Convenient for hosted applications and existing libraries. | Hidden dependency, fragmentation, process-wide coupling, not freestanding. | Is a default ever allowed, and how is it declared and replaced? |

## Candidate constraints

Any future operation that can allocate should identify the provider or receive it through an approved context. Allocation failure must be represented or terminate under a specified failure rule; it cannot disappear as an undocumented null or process crash. Alignment, zero-size requests, overflow in size calculations, reallocation, deallocation authority, and allocator thread safety require separate rules.

Core 0.1 declarations and function calls do not allocate as language operations. Its compiler may need its own host allocations, which are outside Saenvar program semantics. This subset makes no claim about compiler memory use or generated stack size.

## Recommended future evidence

Use a caller-buffer API, an explicit allocator API, and an arena example to compare call-site clarity, failure propagation, resource lifetime, and generated dependencies. Instrument allocation counts and ownership/release paths after implementation exists. Keep all results target-scoped. RFC-0002 and RFC-0003 must resolve allocator and runtime boundaries before MVC-04/MVC-05 qualification.

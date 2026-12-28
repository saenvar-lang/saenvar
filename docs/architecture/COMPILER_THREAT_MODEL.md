# Compiler Threat Model

**Status: PROPOSED. This is a planning model, not a security audit or a claim of protection.**

## Assets and trust boundaries

Assets include host filesystem integrity, compiler process integrity, generated object/executable correctness, user source confidentiality where relevant, build reproducibility, and integrity of toolchain/dependency inputs. Source files, project paths, target requests, IR, backend results, linker outputs, downloaded tools, and environment variables are untrusted until validated. The compiler may invoke external assemblers/linkers in a later design; those are separate processes and trust boundaries.

Potential attacker-controlled inputs include malformed source, deeply nested syntax, pathological type/constant expressions, crafted IR, unusual paths and filenames, hostile external libraries, and compromised dependencies or toolchain binaries. This phase does not assume an adversarial multi-tenant service, but such a deployment would need a stronger isolation model.

## Threats and future controls

| Threat | Potential impact | Future controls to evaluate |
|---|---|---|
| Malformed source triggers buffer overflow or compiler-language UB | Compiler compromise, wrong output, or crash. | Memory-safe implementation candidate, checked boundaries, fuzzing, parser invariants, sanitizer runs, minimized regression cases. |
| Integer overflow in lengths, offsets, or layout | Incorrect allocation, invalid object, memory corruption. | Checked arithmetic, range validation, boundary tests, IR/object verifier. |
| Excessive source size, recursion, type expansion, or pass work | Resource exhaustion or denial of service. | Explicit limits, cancellation, iterative algorithms, time/memory budget tests; limit values remain TBD. |
| Crafted or stale IR violates assumptions | Miscompilation or backend crash. | Treat IR as untrusted at deserialization/plugin boundary; verify before every trusted pass; avoid a serialized format until needed. |
| Optimization/codegen defect | Silent behavior change, memory safety failure, or wrong binary. | Pass invariants, differential/property tests, backend conformance, target-specific artifact and execution tests. |
| Compromised dependency or build tool | Malicious compiler binary or altered output. | Version pinning, source and license review, artifact provenance, reproducible-build investigation, controlled CI inputs. |
| Temporary path or linker argument injection | Overwrite unintended files or execute unintended tools/options. | Structured process arguments, safe temporary-file ownership, path validation, explicit environment policy, no shell-string concatenation. |
| Diagnostic leakage | Source paths or content disclosed in logs. | Document output policy, avoid dumping source by default, test redaction/configuration where applicable. |
| Hidden helper/runtime dependency | Unexpected execution or link behavior in hosted/freestanding output. | Symbol and link-map audit, provider inventory, explicit target capability/dependency report. |

## Secure development evidence

Future review should maintain a threat-to-test mapping and record mitigations that are implemented, tested, and still residual. Fuzzing, IR verification, negative compilation tests, dependency review, and artifact inspection are proposed methods. No mitigations above have been implemented or validated in Phase 0.3.

## Scope limitations

This model does not define a sandbox, trusted computing base, secure build service, signing scheme, vulnerability response process, or supply-chain policy. Those decisions require an implementation and deployment context. It is not evidence that Saenvar source can safely process hostile input today.

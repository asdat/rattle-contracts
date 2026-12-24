# Threat model: Rattle Contracts

Three small unsigned-arithmetic functions with Rattle preconditions and postconditions (`contracts/src/lib.rt`): `transfer`, `remaining` and `split`. It has no I/O, storage or network code. It is a research prototype.

## In-scope code

- `contracts/src/lib.rt`: the Rattle source and its contracts. Main target.
- `check.sh` and `test.rs`: strip contracts, compile with overflow checks and run executable examples.
- `contracts/proofs/Lib.antt`, `contracts/BUILD.bazel`, `native.sh`: the native AnTT proof wiring.

## Adversarial inputs

- Any u64 arguments that satisfy the stated `requires` clause. Callers must establish the precondition; the functions do not validate untrusted input.

The host is trusted to pass back the state the kernel returned and to serialize calls. Within that model, an attacker controls every command field.

## Properties that must hold

- `transfer`: exact debit and credit, `result.0 + amount == source` and `result.1 == destination + amount`.
- `remaining`: `result + used == limit`.
- `split`: `result.0 == first` and the shares add up to `amount`.
- No overflow for any input that satisfies the precondition.

## Out of scope

- Authentication and authorization of callers, roles and agents. Every README makes the host responsible for this; the kernel trusts the values it is given.
- Storage, crash recovery, concurrency and serialization of transitions. The host must serialize calls and commit every returned field atomically; two workers reading stale state can break the global invariants by design.
- Bugs in the upstream Rattle compiler, AnTT, rustc or Z3. Report those upstream (https://github.com/anthropics/rattle). A bug in this repository's own checkers (`proof/*.py`, `check.sh`, `compile.sh`, `tests/mutations.py`) that lets a wrong kernel pass *is* in scope.
- The GitHub workflows that bootstrap the compiler (hours of CPU on hosted runners) and their runtime cost.
- Behaviour the README documents as a limitation, unless the code does something different from the documentation.
- Calls that violate the documented precondition. The README states that these functions do not validate untrusted input.

## Severity rubric

- **Critical:** An input that satisfies the precondition but makes a function return a result that breaks its postcondition (money created or lost).
- **High:** An overflow or panic for an input that satisfies the precondition.
- **Medium:** A precondition that is stronger than necessary and rejects legitimate calls, or documentation that misstates it.
- **Low:** Gaps in `test.rs` coverage; documentation wording.

## Useful proof-of-concept types

- A Rust assertion added to `test.rs` with a concrete input tuple that breaks a contract or the README.
- For contract-level claims, a counterexample to a postcondition in `contracts/src/lib.rt`, ideally confirmed with the native target of `.oss-scanner/Dockerfile`.

Run the suite offline with `docker build -f .oss-scanner/Dockerfile -t oss-rattle-contracts . && docker run --rm --network none oss-rattle-contracts`.

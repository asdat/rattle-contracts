# Rattle Contracts

[All Rattle projects](https://github.com/asdat/awesome-rattle) · [Native checks](https://github.com/asdat/rattle-contracts/actions/workflows/native.yml) · [Apache 2.0](LICENSE)

Three small [contract examples](contracts/src/lib.rt) for unsigned arithmetic. Each caller must establish the precondition before invoking a function.

| Function | Caller establishes | Result |
| --- | --- | --- |
| transfer | Source covers amount and destination can receive it | Exact debit and credit |
| remaining | Usage fits the limit | Remaining capacity plus usage equals the limit |
| split | First share fits the total | Two shares add up to the original amount |

For example, transfer(70, 10, 30) yields (40, 40). A call with a debit of 71 violates the precondition. These functions do not validate untrusted inputs.

Run `./check.sh` with Rust 1.92 to exercise the shared arithmetic over 32,896 small input pairs and selected u64 boundaries. It strips annotations. To check the actual contracts, set RATTLE_HOME using [setup-rattle](https://github.com/asdat/setup-rattle), install Bazelisk as bazel and run `./native.sh`. Only a passing native job confirms the contracts for that revision.

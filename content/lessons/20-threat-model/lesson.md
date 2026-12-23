You have reached the end of **A Tour of Rattle**! Let's review what a final Rattle **Verdict** means—and where its boundaries lie.

### What a Proved `#[total]` Verdict Guarantees

1. **MIR Functional Correctness**: AnTT proved your `main` and every transitive Rattle dependency satisfy their contracts with no panics, no undefined behavior, and fair-scheduling termination.
2. **Verified Backend Refinement**: Rattle's backend theorem carries that MIR guarantee down to the **emitted x86-64 ELF executable bytes** on the formal model of x86-64 TSO and Linux.

### What Remains Trusted or Unmodeled (Read Before Relying on Any Proof!)

- **Frontend Elaboration**: Parsing and lowering surface `.rt` syntax to MIR is memory-safe, **not** formally proved correct—you must still audit `specs/` and `main`'s contract.
- **Resource Exhaustion**: Any verified binary is permitted to **abort cleanly** (`SIGTRAP`/`SIGILL`) on stack overflow, heap exhaustion, or runtime generic type-depth overflow.
- **Environment Assumptions**: Proofs assume hardware matches the x86-64 model, no debugger mutates memory, and the process does not open `/proc/self/mem`.
- **Research Preview Status**: Upstream Rattle (`3237c1496`) and AnTT have known soundness holes and are **not security-audited**.

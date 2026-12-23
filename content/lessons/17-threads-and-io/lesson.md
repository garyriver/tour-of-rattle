Rattle models weak-memory concurrency (x86-TSO) and Linux threads directly in its logic:

- **Plain `Mutex<T>`**: Needs **no proof obligations** and guarantees data-race freedom, though two locks taken in opposite orders can still deadlock. Unlike Rust, `lock()` has no poisoning—panics abort the process cleanly without running destructors, so `lock()` returns `MutexGuard` directly without `.unwrap()`.
- **`Mutex<T, Leveled>`**: Assigns each lock a numeric level. In a `#[total]` program, proving that locks are acquired strictly from higher levels to lower levels **proves deadlock freedom**!
- **System-call specs (`always io`)**: For low-level Linux servers or CLI tools like `cat`, `always io { specs.Own ... io.log }` proves properties over every `read`/`write` syscall in the trace.

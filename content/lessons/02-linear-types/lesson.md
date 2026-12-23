In plain Rattle, types are **linear by default**. Every value falls into one of three categories:

1. **Linear (default)**: Must be consumed **exactly once** (for example by destructuring all of its fields). Letting a linear value go out of scope is a compile error.
2. **`Drop` (affine)**: Like ordinary Rust types—values may go out of scope and run an optional destructor. Add `#[derive(Drop)]` for standard Rust behavior.
3. **`Copy`**: Can be duplicated with `memcpy` and dropped freely without a destructor.

### Why Linearity Helps Verification

Linear types model capabilities, obligations, and hardware resources cleanly: a lock ticket, file transaction, or raw allocation token cannot be forgotten accidentally on an early return.

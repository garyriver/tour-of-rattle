Rattle automatically translates your crate's `enum`, `struct`, and scalar `const` declarations into an AnTT module named `types`:

- **Enum variants**: `Tier::Pro` becomes `types.Pro`.
- **Constants**: `pub const PRO_QUOTA: u8 = 50;` becomes `types.PRO_QUOTA`.
- **Booleans vs Propositions**: In AnTT, `bool` has type `Bool` (`true` or `false`), which is **not** a proposition. Always write `flag ≡ true` rather than bare `flag`.

### Watch Out for Bare Names in Patterns!

In an AnTT `elim` pattern, writing `elim x [ Pro ↦ ... ]` **binds a fresh variable** named `Pro` that matches *every* variant! Always prefix crate variants and constants with `types.`, such as `types.Pro`.

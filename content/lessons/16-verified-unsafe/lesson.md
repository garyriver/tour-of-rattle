In Rust, `unsafe` tells the compiler *"trust the human."*

In Rattle, **`unsafe` blocks are verified too**! When code manipulates raw pointers (`&raw mut`, `addr`, `with_addr`, `store`, `load`), you export `main-by_hand : goals.main` in `proofs/Lib.antt` using Rattle's Iris-style **separation logic**:

| Step | Ownership Transfer |
|---|---|
| `reserving "byte" "storage"` | Allocates stack `room u8 p` plus deallocation token |
| `storing "byte"` | Updates `room` (or `points`) to `points u8 whole p 7` |
| `addressing` / `assigning` | Tracks pointer provenance across `addr` and `with_addr` |
| `loading _ _ "byte"` | Reads `7` out of `points u8 whole p 7` |
| `releasing "byte" "storage"` | Frees stack storage cleanly before `leaving` |

Result: a verified Rattle binary with **no foreign code** has **zero undefined behavior**, even inside `unsafe`!

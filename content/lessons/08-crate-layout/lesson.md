Every verified Rattle crate separates **what runs**, **what is promised**, and **why it holds** into three directories:

| Folder | Role | Read by Auditors? |
|---|---|---|
| `src/` | Executable Rattle code and `requires`/`ensures` clauses | **Yes** (contracts) |
| `specs/` | Pure mathematical definitions in AnTT (`specs.NAME`) | **Yes** |
| `proofs/` | Loop invariants, tactics, and lemmas checked by AnTT | **No** (machine-checked) |

### Explicit Imports & `abbrev pub`

- An AnTT file imports **nothing by default**—not even `ℕ` or `≡`.
- Always mark pure spec helpers `abbrev pub` instead of plain `pub`: tactics like `auto` and `grind` automatically unfold `abbrev` definitions, whereas plain `pub` definitions stay opaque unless unfolded manually.

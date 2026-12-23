# A Tour of Rattle

An interactive step-by-step guide to [Anthropic's Rattle](https://github.com/anthropics/rattle) programming language and the **AnTT** proof assistant, modeled on [A Tour of Go](https://go.dev/tour/list).

- **Live Tour**: [https://garyriver.github.io/tour-of-rattle/](https://garyriver.github.io/tour-of-rattle/)
- **Lesson Index**: [https://garyriver.github.io/tour-of-rattle/#/list](https://garyriver.github.io/tour-of-rattle/#/list)

> [!WARNING]
> **Independent educational project.** Not affiliated with or endorsed by Anthropic PBC. Upstream Rattle (`3237c1496`) is an unmaintained, unaudited research preview and must not be used in production.

## Features

- **Go-Tour Split-Screen Workspace**: Step-by-step lessons on the left, a multi-file CodeMirror 6 editor (`src/main.rt`, `specs/Lib.antt`, `proofs/Invariants.antt`, `proofs/Lib.antt`) on the right, and a full `/list` chapter directory.
- **6 Modules, 20 Lessons**: Progresses from `#![dialect(Rust)]` and linear types to `requires`/`ensures` contracts, AnTT specifications, loop invariants, termination measures, verified `unsafe` pointers, concurrency, and x86-64 O3 assembly.
- **CI-Verified Presets & Challenge Variants**: Every lesson includes a **Verified** crate and interactive **Broken / Challenge** variants (`Buggy Code`, `Weak Contract`, `Broken Proof`). GitHub Actions (`x86-64` Linux) runs the SHA-256-pinned Rattle `3237c1496` compiler and AnTT prover across all crates, capturing genuine proof verdicts, open goals, diagnostics, exit statuses, and x86-64 O3 disassembly.
- **AnTT Symbol Bar**: One-click insertion for `ℕ`, `ℤ`, `≡`, `≢`, `≤`, `≥`, `×`, `⊎`, `→`, `↔`, `λ`, and `∷`.

## Local Development

```bash
pnpm install
pnpm dev       # Build lesson bundles and start local Vite server
pnpm test      # Run curriculum, parser, and UI test suites
pnpm build     # Typecheck and produce production static bundle in dist/
```

## Verifying Lesson Crates Locally (`x86-64` Linux with AVX2)

```bash
curl -fsSL https://raw.githubusercontent.com/mikamika06/rattleup/main/install.sh | sh
export PATH="$HOME/.rattle/bin:$PATH"
bash scripts/verify-crates.sh
```

## License

Apache License 2.0. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).

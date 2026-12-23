# A Tour of Rattle

[![Open in GitHub Codespaces](https://github.com/codespaces/badge.svg)](https://codespaces.new/garyriver/tour-of-rattle?quickstart=1)

An interactive step-by-step guide to [Anthropic's Rattle](https://github.com/anthropics/rattle) programming language and the **AnTT** proof assistant, modeled on [A Tour of Go](https://go.dev/tour/list).

- **Live Static Tour**: [https://garyriver.github.io/tour-of-rattle/](https://garyriver.github.io/tour-of-rattle/)
- **Lesson Index (`/list`)**: [https://garyriver.github.io/tour-of-rattle/#/list](https://garyriver.github.io/tour-of-rattle/#/list)
- **Live Interactive Cloud Workspace**: [Launch in GitHub Codespaces](https://codespaces.new/garyriver/tour-of-rattle?quickstart=1)

> [!WARNING]
> **Independent educational project.** Not affiliated with or endorsed by Anthropic PBC. Upstream Rattle (`3237c1496`) is an unmaintained, unaudited research preview and must not be used in production.

## Two Ways to Run

### 1. Instant Static Tour (GitHub Pages)
Open [https://garyriver.github.io/tour-of-rattle/](https://garyriver.github.io/tour-of-rattle/) to explore all **6 modules and 20 lessons**, switch between **Verified** and **Challenge** presets, inspect **AnTT proof goals**, and read **x86-64 `-O3` assembly** recorded in CI.

### 2. Live Interactive `Prove & Run` Mode (Custom Code Edits)
Because Rattle's compiler targets `x86-64` Linux with AVX2, compiling arbitrary custom edits uses our sandboxed `x86-64` runner:

- **One-Click Cloud (Free GitHub Codespaces)**: Click [**Open in GitHub Codespaces**](https://codespaces.new/garyriver/tour-of-rattle?quickstart=1) — starts a preconfigured `x86-64` Linux container with Rattle `3237c1496` and auto-connects the browser UI on port `8787`.
- **One-Command Local Docker (`x86-64` Linux)**:
  ```bash
  docker run --rm -p 8787:8787 ghcr.io/garyriver/tour-of-rattle-runner:latest
  ```
  Then open `http://127.0.0.1:8787/tour-of-rattle/` (or keep [garyriver.github.io/tour-of-rattle](https://garyriver.github.io/tour-of-rattle/) open — it auto-discovers `http://127.0.0.1:8787`!).

## Local Frontend Development

```bash
pnpm install
pnpm dev       # Build lesson bundles and start local Vite server
pnpm test      # Run curriculum, parser, runner security, and UI tests
pnpm build     # Typecheck and produce production static bundle in dist/
```

## License

Apache License 2.0. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).

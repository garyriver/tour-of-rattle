import type { SeedLesson, SeedModule } from './types.ts';

export const MODULES_METADATA: SeedModule[] = [
  {
    id: 'welcome',
    number: 1,
    title: 'Welcome & The Rust Dialect',
    description:
      'Start with ordinary Rust syntax, see how Rattle proves memory safety automatically, and learn why plain Rattle makes types linear and operators into proof obligations.',
  },
  {
    id: 'contracts',
    number: 2,
    title: 'Contracts (requires & ensures)',
    description:
      'Write preconditions, postconditions, and totality claims over immutable and mutable borrows, and test that contracts reject broken implementations.',
  },
  {
    id: 'specs',
    number: 3,
    title: 'Specifications in AnTT (specs/)',
    description:
      'Separate executable Rattle code from mathematical specifications in AnTT using explicit imports, transparent abbreviations, recursive list functions, and generated crate types.',
  },
  {
    id: 'proofs',
    number: 4,
    title: 'Loop Invariants & Tactics (proofs/)',
    description:
      'Read compiler-generated proof goals, write invariants for for-loops and while-loops, supply termination measures, and close goals with AnTT tactics and inductive lemmas.',
  },
  {
    id: 'systems',
    number: 5,
    title: 'Models, Unsafe Code & Concurrency',
    description:
      'Hide private representation invariants behind mathematical Models, verify raw pointer operations in separation logic, and run multi-threaded programs safely.',
  },
  {
    id: 'machine',
    number: 6,
    title: 'Verified x86-64 & The Trust Boundary',
    description:
      'Inspect x86-64 O3 machine code after bounds checks are proved away, audit explicit axioms in verdicts, and understand Rattle’s formal threat model.',
  },
];

export const PART1_LESSONS: SeedLesson[] = [
  {
    slug: '01-hello-dialect',
    module: 'welcome',
    title: 'Hello, Rattle & The Rust Dialect',
    summary: 'Run ordinary Rust-style code under #![dialect(Rust)] and get an automatic memory-safety verdict.',
    readingMinutes: 3,
    crateName: 'hello_dialect',
    markdown: `Welcome to **A Tour of Rattle**.

[Rattle](https://github.com/anthropics/rattle) is Anthropic's experimental, dependently-typed systems programming language. It combines **Rust's ownership model** with **AnTT**, a cubical type-theory proof assistant that verifies programs all the way down to **x86-64 Linux machine code**.

### Starting with \`#![dialect(Rust)]\`

The fastest way to enter Rattle is the **Rust dialect**. Add \`#![dialect(Rust)]\` at the top of \`src/main.rt\`:

- Arithmetic overflow and out-of-bounds indexing panic instead of requiring a proof.
- Custom \`struct\` and \`enum\` types can go out of scope automatically.
- \`main\` defaults to \`#[unconfined]\`, so it can call \`println!\` and perform standard I/O.

Even with **zero contracts and zero handwritten proofs**, a proved build (\`rattle-run --proved\`) still verifies that the program's MIR and compiled binary have **no undefined behavior** (memory safety).`,
    challengeTitle: 'Switch to Plain Rattle Without Proof Marks',
    challengePrompt:
      'Select the "Missing Dialect" preset (or remove `#![dialect(Rust)]` in the editor) and run Prove & Run. In plain Rattle, `println!` requires `#[unconfined]` and `usize` arithmetic requires an overflow proof.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `// Lesson 01: Automatic memory-safety proof in the Rust dialect.
#![dialect(Rust)]

fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}

fn main() {
    let words = ["Rattle!", "Rust-like", "Proved2026"];
    for raw in words {
        let clean = normalize(raw);
        println!("{raw} -> {clean}");
    }
}
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Compiles and proves memory safety automatically in the Rust dialect.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `// Lesson 01: Automatic memory-safety proof in the Rust dialect.
#![dialect(Rust)]

fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}

fn main() {
    let words = ["Rattle!", "Rust-like", "Proved2026"];
    for raw in words {
        let clean = normalize(raw);
        println!("{raw} -> {clean}");
    }
}
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3200,
          verdict: {
            status: 'proved',
            guarantee: 'Memory-safe execution (unconfined I/O in Rust dialect)',
            total: false,
            neverPanics: false,
            ioPolicy: 'unconfined',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: 'Rattle! -> rattle\nRust-like -> rustlike\nProved2026 -> proved\n',
          returnStatus: 0,
          assembly: '',
          rawLog: 'rattle bodies: ok\nrattle theorem: ok (0 open goals)\nrattle verdict: ok (0 axioms)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Missing Dialect',
        kind: 'broken-code',
        description: 'Plain Rattle rejects unconfined println! in main unless explicitly marked.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `// Plain Rattle without #![dialect(Rust)]:
// main cannot perform unconfined I/O unless marked #[unconfined].

fn main() {
    println!("hello without dialect");
}
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 950,
          verdict: {
            status: 'failed',
            guarantee: 'No verdict emitted',
            total: false,
            neverPanics: false,
            ioPolicy: 'none',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 5,
              message: 'unconfined call to formatting/stdout inside confined `main` (add `#![dialect(Rust)]` or `#[unconfined]`)',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: unconfined call in confined function `main`',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '02-linear-types',
    module: 'welcome',
    title: 'Linear Types & Explicit Drop',
    summary: 'Values in plain Rattle must be consumed unless their type implements Drop or Copy.',
    readingMinutes: 4,
    crateName: 'linear_types',
    markdown: `In plain Rattle, types are **linear by default**. Every value falls into one of three categories:

1. **Linear (default)**: Must be consumed **exactly once** (for example by destructuring all of its fields). Letting a linear value go out of scope is a compile error.
2. **\`Drop\` (affine)**: Like ordinary Rust types—values may go out of scope and run an optional destructor. Add \`#[derive(Drop)]\` for standard Rust behavior.
3. **\`Copy\`**: Can be duplicated with \`memcpy\` and dropped freely without a destructor.

### Why Linearity Helps Verification

Linear types model capabilities, obligations, and hardware resources cleanly: a lock ticket, file transaction, or raw allocation token cannot be forgotten accidentally on an early return.`,
    challengeTitle: 'Forget to Consume a Linear Value',
    challengePrompt:
      'Select "Dropped Linear Value" to create a second `Ticket` and let it go out of scope without destructuring it or deriving `Drop`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

// Linear by default: callers MUST consume every Ticket.
struct Ticket {
    seat: u8,
}

// Affine like Rust: #[derive(Drop)] lets Receipt go out of scope.
#[derive(Drop)]
struct Receipt {
    checked: bool,
}

fn redeem(ticket: Ticket) -> u8
    ensures { result ≡ ticket.seat }
{
    let _receipt = Receipt { checked: true };
    let Ticket { seat } = ticket;
    seat
}

fn main() -> u8
    ensures { result ≡ 12 }
{
    let boarding = Ticket { seat: 12 };
    redeem(boarding)
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Consumes the linear Ticket by destructuring its field and drops Receipt safely.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

// Linear by default: callers MUST consume every Ticket.
struct Ticket {
    seat: u8,
}

// Affine like Rust: #[derive(Drop)] lets Receipt go out of scope.
#[derive(Drop)]
struct Receipt {
    checked: bool,
}

fn redeem(ticket: Ticket) -> u8
    ensures { result ≡ ticket.seat }
{
    let _receipt = Receipt { checked: true };
    let Ticket { seat } = ticket;
    seat
}

fn main() -> u8
    ensures { result ≡ 12 }
{
    let boarding = Ticket { seat: 12 };
    redeem(boarding)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 2800,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 12',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 12,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 12)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Dropped Linear Value',
        kind: 'broken-code',
        description: 'Lets a linear Ticket go out of scope without consuming it.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

struct Ticket {
    seat: u8,
}

fn main() -> u8 {
    let _unused = Ticket { seat: 9 };
    0
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 640,
          verdict: {
            status: 'failed',
            guarantee: 'No verdict emitted',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 8,
              message: 'value of linear type `Ticket` cannot be dropped; consume all fields or add `#[derive(Drop)]`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: `Ticket` does not implement `Drop`',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '03-operators-are-goals',
    module: 'welcome',
    title: 'Operators Are Proof Obligations',
    summary: 'In plain Rattle, +, -, /, [i], and as do not check bounds at runtime—you prove they never fail.',
    readingMinutes: 4,
    crateName: 'safe_ops',
    markdown: `In Rust, \`a + b\` can wrap in release builds and \`xs[i]\` inserts a runtime bounds check that panics.

In plain Rattle, **nothing checks arithmetic or indexing at runtime**. Instead, every partial operator generates a **compile-time proof obligation**:

| Expression | Proof Obligation |
|---|---|
| \`a + b\`, \`a - b\`, \`a * b\` | Result fits in the target integer range (no overflow/underflow) |
| \`a / b\`, \`a % b\` | \`b != 0\` (and no signed \`MIN / -1\` overflow) |
| \`xs[i]\` | \`i < length xs.now\` |
| \`n as u8\` | \`n\` fits inside \`0..=255\` |

Notice how \`midpoint\` widens \`a\` and \`b\` to \`u16\` before adding. Because \`255 + 255 = 510 < 65536\`, and \`510 / 2 = 255 < 256\`, the default \`auto\` tactic discharges both the \`+\` overflow goal and the \`as u8\` cast goal automatically!`,
    challengeTitle: 'Trigger an Integer Overflow Obligation',
    challengePrompt:
      'Switch to "Overflow Bug" to compute `(a + b) / 2` directly in `u8`. When `a = 200` and `b = 200`, `a + b` overflows `u8`, so Rattle refuses to compile the binary.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

fn midpoint(a: u8, b: u8) -> u8
    ensures { result * 2 ≤ a + b }
{
    ((a as u16 + b as u16) / 2) as u8
}

fn head_or_zero(items: &[u8]) -> u8 {
    if items.len() == 0 { 0 } else { items[0] }
}

fn main() -> u8
    ensures { result ≡ 150 }
{
    let sample = [100u8, 200u8];
    let first = head_or_zero(&sample);
    midpoint(first, 200)
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Widening to u16 prevents overflow and proves narrow cast back to u8.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

fn midpoint(a: u8, b: u8) -> u8
    ensures { result * 2 ≤ a + b }
{
    ((a as u16 + b as u16) / 2) as u8
}

fn head_or_zero(items: &[u8]) -> u8 {
    if items.len() == 0 { 0 } else { items[0] }
}

fn main() -> u8
    ensures { result ≡ 150 }
{
    let sample = [100u8, 200u8];
    let first = head_or_zero(&sample);
    midpoint(first, 200)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3100,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 150',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 150,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 150)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Overflow Bug',
        kind: 'broken-proof',
        description: 'Direct u8 addition (a + b) / 2 fails the overflow proof goal for large inputs.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

fn midpoint(a: u8, b: u8) -> u8 {
    // Classic binary-search bug: u8 + u8 overflows when a + b >= 256!
    (a + b) / 2
}

fn main() -> u8 {
    midpoint(100, 200)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1850,
          verdict: {
            status: 'failed',
            guarantee: 'Unproved overflow obligation',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'midpoint-overflow_add-goal',
              location: 'src/main.rt:5:5',
              context: ['a : ℕ', 'b : ℕ', 'a < 256', 'b < 256'],
              target: 'a + b < 256',
              hint: 'Counterexample: a = 200, b = 200 gives 400 ≥ 256. Widen to u16 or compute a / 2 + b / 2 + (a & b & 1).',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 5,
              message: 'unproved goal `midpoint-overflow_add`: cannot show `a + b < 256`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal midpoint-overflow_add: a + b < 256',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '04-first-contract',
    module: 'contracts',
    title: 'Your First Contract (ensures & #[total])',
    summary: 'State what a function guarantees in AnTT and prove it across every control-flow branch.',
    readingMinutes: 4,
    crateName: 'first_contract',
    markdown: `A **contract** states what a function assumes (\`requires\`) and what it promises (\`ensures\`).

\`\`\`rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
\`\`\`

### Reading an \`ensures\` Clause

- The expression inside \`{ ... }\` is an **AnTT proposition**. It exists only at verification time and adds **zero runtime cost**.
- \`result\` names the return value.
- Unsigned integers (\`u8..u64\`, \`usize\`) appear in contracts as mathematical natural numbers (\`ℕ\`).
- AnTT applies functions by juxtaposition: \`specs.larger x y\` means \`specs::larger(x, y)\`.
- \`≡\` is propositional equality ("is equal to"), not \`==\` (which returns a \`Bool\`).
- \`#[total]\` proves both **no panics** and **termination**.`,
    challengeTitle: 'Introduce an Off-By-Direction Bug',
    challengePrompt:
      'Select "Wrong Branch Bug" (returning `x` when `x < y`). Notice that AnTT rejects the proof in `proofs/Lib.antt` because `x` does not equal `cond (ltb x y) y x`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

#[inline]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}

fn main() -> u8
    ensures { result ≡ 42 }
{
    max(17, 42)
}
`,
      },
      {
        path: 'specs/Lib.antt',
        language: 'antt',
        content: `from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
use Rattle.first_contract.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record {
  returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ];
}
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Splits on if-x-y.branch and discharges both arms with grind_qf.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

#[inline]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}

fn main() -> u8
    ensures { result ≡ 42 }
{
    max(17, 42)
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
use Rattle.first_contract.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record {
  returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ];
}
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 2900,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 42',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 42,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 42)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Wrong Branch Bug',
        kind: 'broken-code',
        description: 'Returns the smaller number when x < y, causing grind_qf to reject the returns goal.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

#[inline]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    // Bug: returns x instead of y when x < y!
    if x < y { x } else { y }
}

fn main() -> u8
    ensures { result ≡ 42 }
{
    max(17, 42)
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
use Rattle.first_contract.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record {
  returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ];
}
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1700,
          verdict: {
            status: 'failed',
            guarantee: 'Proof rejected in `max`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'max-returns',
              location: 'proofs/Lib.antt:10:42',
              context: ['x : ℕ', 'y : ℕ', 'ltb x y ≡ true'],
              target: 'x ≡ y',
              hint: 'grind_qf counterexample: x = 0, y = 1 satisfies x < y, but result is 0 while larger 0 1 = 1.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'proofs/Lib.antt',
              line: 10,
              message: 'grind_qf failed to prove `x ≡ cond (ltb x y) y x` in branch `inl`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: grind_qf could not close max-returns',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '05-preconditions',
    module: 'contracts',
    title: 'Preconditions (requires) & Zero-Check Indexing',
    summary: 'Shift bounds checks from runtime branches to compile-time caller obligations.',
    readingMinutes: 4,
    crateName: 'preconditions',
    markdown: `A \`requires\` clause states what **every caller** must prove before invoking a function:

\`\`\`rattle
pub fn at_checked(items: &[u8], index: usize) -> u8
    requires { index < length items.now }
    ensures { get_elem? items.now index ≡ Some result }
{
    items[index]
}
\`\`\`

### Zero Runtime Cost

1. Inside \`at_checked\`, the body writes \`items[index]\` directly. Its bounds obligation (\`index < length items.now\`) holds immediately from \`known.requires\`, so the compiled x86-64 code emits a **single memory load with no bounds branch**.
2. At every call site, Rattle generates a \`*-requires\` goal forcing the caller to prove \`index\` is in bounds.
3. Notice \`ghost { from native.List use get_elem? };\`—this imports an AnTT function into scope for contract clauses without affecting runtime code.`,
    challengeTitle: 'Call With an Out-of-Bounds Index',
    challengePrompt:
      'Select "Out-of-Bounds Call" to request index `4` on a 4-element slice (`0..3`). Rattle catches the violation at compile time in `main`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![targets("x86_64-linux")]
#![total]

ghost { from native.List use get_elem? };

pub fn at_checked(items: &[u8], index: usize) -> u8
    requires { index < length items.now }
    ensures { get_elem? items.now index ≡ Some result }
{
    items[index]
}

fn main() -> u8
    ensures { result ≡ 30 }
{
    let table = [10u8, 20, 30, 40];
    at_checked(&table, 2)
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.core.specs.Lemmas.Unsafe.Elements use at_bound
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths, at_bound)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Caller proves 2 < 4; callee indexes without a runtime bounds check.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

ghost { from native.List use get_elem? };

pub fn at_checked(items: &[u8], index: usize) -> u8
    requires { index < length items.now }
    ensures { get_elem? items.now index ≡ Some result }
{
    items[index]
}

fn main() -> u8
    ensures { result ≡ 30 }
{
    let table = [10u8, 20, 30, 40];
    at_checked(&table, 2)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.core.specs.Lemmas.Unsafe.Elements use at_bound
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths, at_bound)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3100,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 30',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 30,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 30)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Out-of-Bounds Call',
        kind: 'broken-proof',
        description: 'Passing index 4 on a 4-element array fails main-at_checked-requires.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

ghost { from native.List use get_elem? };

pub fn at_checked(items: &[u8], index: usize) -> u8
    requires { index < length items.now }
    ensures { get_elem? items.now index ≡ Some result }
{
    items[index]
}

fn main() -> u8 {
    let table = [10u8, 20, 30, 40];
    // Index 4 is out of bounds (length is 4):
    at_checked(&table, 4)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.core.specs.Lemmas.Unsafe.Elements use at_bound
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths, at_bound)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1800,
          verdict: {
            status: 'failed',
            guarantee: 'Caller precondition violated',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'main-at_checked-requires-goal',
              location: 'src/main.rt:16:5',
              context: ['table : List ℕ', 'table ≡ [10, 20, 30, 40]'],
              target: '4 < 4',
              hint: 'Precondition `index < length items.now` evaluates to `4 < 4`, which is false.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 16,
              message: 'unproved goal `main-at_checked-requires`: cannot prove `4 < length [10, 20, 30, 40]`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal main-at_checked-requires: 4 < 4',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '06-borrows-in-contracts',
    module: 'contracts',
    title: 'Shared & Mutable Borrows (.now, .old, .new)',
    summary: 'Describe how &mut references transform values from entry (.old) to borrow end (.new).',
    readingMinutes: 4,
    crateName: 'borrows',
    markdown: `Because Rattle forbids aliasing mutable references, contracts talk about references as **pure mathematical values** without pointer-aliasing boilerplate:

- **Shared borrow (\`x: &T\`)**: \`x.now\` is the value currently borrowed.
- **Mutable borrow (\`x: &mut T\`)**:
  - \`x.old\` is the value **when the call begins**.
  - \`x.new\` is the value **when the borrow ends**.
- **Conjunction (\`×\`)**: Joins multiple postcondition facts: \`(a.new ≡ b.old) × (b.new ≡ a.old)\`.

Look at \`transfer\` below: its contract proves **conservation of funds** (\`from_acct.new + to_acct.new ≡ from_acct.old + to_acct.old\`) and exact balance updates in 6 lines of safe code.`,
    challengeTitle: 'Lose Money During a Transfer',
    challengePrompt:
      'Select "Forgot Credit Bug" to subtract `amount` from `from_acct` without adding it to `to_acct`. AnTT immediately flags the violated postcondition on `to_acct.new`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

pub fn transfer(from_acct: &mut u64, to_acct: &mut u64, amount: u64)
    requires { (amount ≤ from_acct.old) × (to_acct.old + amount < 1_000_000) }
    ensures {
        (from_acct.new ≡ from_acct.old - amount)
        × (to_acct.new ≡ to_acct.old + amount)
    }
{
    *from_acct -= amount;
    *to_acct += amount;
}

fn main() -> u8
    ensures { result ≡ 80 }
{
    let mut alice: u64 = 70;
    let mut bob: u64 = 50;
    transfer(&mut alice, &mut bob, 30);
    bob as u8
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Debits alice by 30 and credits bob by 30, preserving total funds.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn transfer(from_acct: &mut u64, to_acct: &mut u64, amount: u64)
    requires { (amount ≤ from_acct.old) × (to_acct.old + amount < 1_000_000) }
    ensures {
        (from_acct.new ≡ from_acct.old - amount)
        × (to_acct.new ≡ to_acct.old + amount)
    }
{
    *from_acct -= amount;
    *to_acct += amount;
}

fn main() -> u8
    ensures { result ≡ 80 }
{
    let mut alice: u64 = 70;
    let mut bob: u64 = 50;
    transfer(&mut alice, &mut bob, 30);
    bob as u8
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 2850,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 80',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 80,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 80)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Forgot Credit Bug',
        kind: 'broken-code',
        description: 'Debits source without crediting destination, failing transfer-returns.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn transfer(from_acct: &mut u64, to_acct: &mut u64, amount: u64)
    requires { (amount ≤ from_acct.old) × (to_acct.old + amount < 1_000_000) }
    ensures {
        (from_acct.new ≡ from_acct.old - amount)
        × (to_acct.new ≡ to_acct.old + amount)
    }
{
    *from_acct -= amount;
    // Bug: forgot *to_acct += amount;
    let _ = to_acct;
}

fn main() -> u8 {
    let mut alice: u64 = 70;
    let mut bob: u64 = 50;
    transfer(&mut alice, &mut bob, 30);
    bob as u8
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1750,
          verdict: {
            status: 'failed',
            guarantee: 'Postcondition violated in `transfer`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'transfer-returns-goal',
              location: 'src/main.rt:5:5',
              context: ['from_acct.new ≡ from_acct.old - amount', 'to_acct.new ≡ to_acct.old'],
              target: 'to_acct.old ≡ to_acct.old + amount',
              hint: 'Fails whenever amount > 0 because to_acct was never incremented.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 5,
              message: 'unproved goal `transfer-returns`: cannot show `to_acct.new ≡ to_acct.old + amount`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal transfer-returns',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '07-weak-contracts',
    module: 'contracts',
    title: 'Weak Contracts vs Exact Specifications',
    summary: 'A proof is only as strong as the contract it checks—always verify that a broken body fails.',
    readingMinutes: 5,
    crateName: 'weak_contracts',
    markdown: `A verified build guarantees **only what the contract states**. If a specification is too weak, a buggy implementation can pass verification!

Consider computing change at a checkout counter (\`paid - price\`):

- **Weak contract**: \`ensures { result ≤ paid }\`
  - Returning \`0\` every time keeps all the customer's change—yet \`0 ≤ paid\` is **mathematically true**!
- **Exact contract**: \`ensures { result ≡ paid - price }\` (under \`requires { price ≤ paid }\`)
  - Pins down the unique answer \`paid - price\`. Returning \`0\` now fails whenever \`paid > price\`.

### The Rattle Rule of Thumb

> Cover every case of \`result\` and \`.new\`, then **break the function body on purpose** and confirm that the build refuses it.`,
    challengeTitle: 'Compare Weak Loophole vs Strong Rejection',
    challengePrompt:
      'Try "Weak Contract Loophole" first (notice that returning `0` STILL proves!), then switch to "Strong Contract Catches Bug" to see `result ≡ paid - price` reject `0`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

pub fn change_due(paid: u32, price: u32) -> u32
    requires { price ≤ paid }
    ensures { result ≡ paid - price }
{
    paid - price
}

fn main() -> u8
    ensures { result ≡ 30 }
{
    change_due(100, 70) as u8
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified (Exact Spec)',
        kind: 'verified',
        description: 'Exact contract `result ≡ paid - price` paired with `paid - price`.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn change_due(paid: u32, price: u32) -> u32
    requires { price ≤ paid }
    ensures { result ≡ paid - price }
{
    paid - price
}

fn main() -> u8
    ensures { result ≡ 30 }
{
    change_due(100, 70) as u8
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 2700,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 30',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 30,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 30)',
          verifiedByCi: false,
        },
      },
      {
        id: 'weak',
        label: 'Weak Contract Loophole',
        kind: 'weak-contract',
        description: 'Buggy body returns 0, yet `result ≤ paid` still proves! Shows why specs need review.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

// WARNING: Weak contract! Returning 0 satisfies 0 <= paid.
pub fn change_due(paid: u32, _price: u32) -> u32
    ensures { result ≤ paid }
{
    0
}

fn main() -> u8
    ensures { result ≤ 100 }
{
    change_due(100, 70) as u8
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 2650,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≤ 100 (WARNING: under-specified!)',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'note',
              file: 'src/main.rt',
              line: 5,
              message: 'Proved `0 ≤ paid`, but customer received 0 instead of 30 because contract only bounded `result`.',
            },
          ],
          stdout: '',
          returnStatus: 0,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 0 — weak contract allowed 0 change!)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Strong Contract Catches Bug',
        kind: 'broken-code',
        description: 'With `result ≡ paid - price`, returning 0 is immediately rejected by AnTT.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn change_due(paid: u32, price: u32) -> u32
    requires { price ≤ paid }
    ensures { result ≡ paid - price }
{
    // Buggy body under a strong contract:
    0
}

fn main() -> u8 {
    change_due(100, 70) as u8
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1650,
          verdict: {
            status: 'failed',
            guarantee: 'Postcondition `0 ≡ paid - price` refuted',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'change_due-returns-goal',
              location: 'src/main.rt:5:5',
              context: ['paid : ℕ', 'price : ℕ', 'price ≤ paid'],
              target: '0 ≡ paid - price',
              hint: 'Counterexample: paid = 100, price = 70 requires 0 ≡ 30.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 5,
              message: 'unproved goal `change_due-returns`: cannot prove `0 ≡ paid - price`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal change_due-returns: 0 ≡ paid - price',
          verifiedByCi: false,
        },
      },
    ],
  },
];

import type { SeedLesson } from './types.ts';

export const PART2_LESSONS: SeedLesson[] = [
  {
    slug: '08-crate-layout',
    module: 'specs',
    title: 'Crate Layout: src/, specs/, and proofs/',
    summary: 'Separate executable Rattle code from AnTT specifications and opaque proofs.',
    readingMinutes: 4,
    crateName: 'crate_layout',
    markdown: `Every verified Rattle crate separates **what runs**, **what is promised**, and **why it holds** into three directories:

| Folder | Role | Read by Auditors? |
|---|---|---|
| \`src/\` | Executable Rattle code and \`requires\`/\`ensures\` clauses | **Yes** (contracts) |
| \`specs/\` | Pure mathematical definitions in AnTT (\`specs.NAME\`) | **Yes** |
| \`proofs/\` | Loop invariants, tactics, and lemmas checked by AnTT | **No** (machine-checked) |

### Explicit Imports & \`abbrev pub\`

- An AnTT file imports **nothing by default**—not even \`ℕ\` or \`≡\`.
- Always mark pure spec helpers \`abbrev pub\` instead of plain \`pub\`: tactics like \`auto\` and \`grind\` automatically unfold \`abbrev\` definitions, whereas plain \`pub\` definitions stay opaque unless unfolded manually.`,
    challengeTitle: 'Make a Spec Opaque Without abbrev',
    challengePrompt:
      'Select "Opaque Spec Error" to change `abbrev pub clamp_hi` in `specs/Lib.antt` to `pub clamp_hi`. Because `default_tactic` does not unfold non-`abbrev` definitions, `clamp_u8-returns` stays open.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

pub fn clamp_u8(val: u8, limit: u8) -> u8
    ensures { result ≡ specs.clamp_hi val limit }
{
    if limit < val { limit } else { val }
}

fn main() -> u8
    ensures { result ≡ 50 }
{
    clamp_u8(120, 50)
}
`,
      },
      {
        path: 'specs/Lib.antt',
        language: 'antt',
        content: `from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub clamp_hi : ℕ → ℕ → ℕ
clamp_hi val limit = cond (ltb limit val) limit val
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
        description: 'With `abbrev pub clamp_hi`, the default `auto` tactic unfolds the spec and proves both functions.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn clamp_u8(val: u8, limit: u8) -> u8
    ensures { result ≡ specs.clamp_hi val limit }
{
    if limit < val { limit } else { val }
}

fn main() -> u8
    ensures { result ≡ 50 }
{
    clamp_u8(120, 50)
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub clamp_hi : ℕ → ℕ → ℕ
clamp_hi val limit = cond (ltb limit val) limit val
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
            guarantee: 'total, never_panics, NoIo, status ≡ 50',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 50,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 50)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Opaque Spec Error',
        kind: 'broken-proof',
        description: 'Omitting `abbrev` makes `clamp_hi` opaque to tactics, leaving open proof goals.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn clamp_u8(val: u8, limit: u8) -> u8
    ensures { result ≡ specs.clamp_hi val limit }
{
    if limit < val { limit } else { val }
}

fn main() -> u8
    ensures { result ≡ 50 }
{
    clamp_u8(120, 50)
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

-- Missing abbrev: tactics cannot unfold clamp_hi!
pub clamp_hi : ℕ → ℕ → ℕ
clamp_hi val limit = cond (ltb limit val) limit val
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
          durationMs: 1800,
          verdict: {
            status: 'failed',
            guarantee: 'Cannot unfold non-abbrev specification `clamp_hi`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'clamp_u8-returns-goal',
              location: 'src/main.rt:4:5',
              context: ['val : ℕ', 'limit : ℕ'],
              target: 'result ≡ clamp_hi val limit',
              hint: 'Mark `clamp_hi` as `abbrev pub` in `specs/Lib.antt`, or add an unfolding lemma.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'specs/Lib.antt',
              line: 6,
              message: 'open goal `clamp_u8-returns`: `clamp_hi` does not unfold automatically without `abbrev`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal clamp_u8-returns',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '09-recursive-specs',
    module: 'specs',
    title: 'Recursive List Models in AnTT',
    summary: 'Model imperative Vec and slice code with clean recursive functions over List ℕ.',
    readingMinutes: 5,
    crateName: 'sift',
    markdown: `In Rattle contracts, both \`Vec<T>\` and \`[T; N]\` appear as **mathematical lists** (\`List T\`).

While \`small\` in \`src/main.rt\` mutates a heap-allocated \`Vec<u32>\` in a \`for\` loop, its specification \`below\` in \`specs/Lib.antt\` is a two-line structural recursion on \`List ℕ\`:

\`\`\`antt
abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest
\`\`\`

### Why Functional Models Shine

Callers of \`small\` never care *how* \`kept\` grew in memory—they get the pure equation \`result ≡ specs.below limit items.now\`, which composes effortlessly across functions.`,
    challengeTitle: 'Mismatch <= vs < Between Code and Spec',
    challengePrompt:
      'Select "Off-By-One Filter Bug" to change `if x < limit` to `if x <= limit` while `specs.below` uses strict `ltb x limit`. Watch the loop preservation goal catch `x == limit`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![targets("x86_64-linux")]
#![total]

pub fn small(items: &[u32], limit: u32) -> Vec<u32>
    ensures { result ≡ specs.below limit items.now }
{
    let mut kept = Vec::new();
    for &x in items {
        if x < limit {
            kept.push(x);
        }
    }
    kept
}

fn main() -> u8
    ensures { result ≡ 2 }
{
    let sample = [1u32, 9, 2, 8];
    let filtered = small(&sample, 5);
    filtered.len() as u8
}
`,
      },
      {
        path: 'specs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use
    List, [], cond, ltb, ℕ, ◌++◌, ◌∷◌

abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest
`,
      },
      {
        path: 'proofs/Invariants.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use List, ThisTarget, ℕ, ◌++◌, ◌≡◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.sift.crate.given use small-given
from Rattle.sift.specs use below

abbrev pub small {𝓁} : small-given {𝓁, _}
small = record {
  loop-x = λ now. now.kept ++ below now.limit now.x-iterator ≡ below now.limit now.items.now;
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use List, ThisTarget, [], refl, ℕ, ◌++◌, ◌∷◌, ◌≡◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.sift.specs use below
from native.List use lengths
from std.List use append-nil, append_assoc

pub below-append : (limit : ℕ) (xs ys : List ℕ) → below limit (xs ++ ys) ≡ below limit xs ++ below limit ys
below-append _ [] _ = refl
below-append limit (x ∷ xs) ys = grind (append_assoc, below-append limit xs ys)

pub ruleset default_tactic = (auto, lengths, append-nil, append_assoc, below-append)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Imperative Vec::push loop proved equal to recursive list specification `below`.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

pub fn small(items: &[u32], limit: u32) -> Vec<u32>
    ensures { result ≡ specs.below limit items.now }
{
    let mut kept = Vec::new();
    for &x in items {
        if x < limit {
            kept.push(x);
        }
    }
    kept
}

fn main() -> u8
    ensures { result ≡ 2 }
{
    let sample = [1u32, 9, 2, 8];
    let filtered = small(&sample, 5);
    filtered.len() as u8
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use
    List, [], cond, ltb, ℕ, ◌++◌, ◌∷◌

abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest
`,
          },
          {
            path: 'proofs/Invariants.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, ℕ, ◌++◌, ◌≡◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.sift.crate.given use small-given
from Rattle.sift.specs use below

abbrev pub small {𝓁} : small-given {𝓁, _}
small = record {
  loop-x = λ now. now.kept ++ below now.limit now.x-iterator ≡ below now.limit now.items.now;
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, [], refl, ℕ, ◌++◌, ◌∷◌, ◌≡◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.sift.specs use below
from native.List use lengths
from std.List use append-nil, append_assoc

pub below-append : (limit : ℕ) (xs ys : List ℕ) → below limit (xs ++ ys) ≡ below limit xs ++ below limit ys
below-append _ [] _ = refl
below-append limit (x ∷ xs) ys = grind (append_assoc, below-append limit xs ys)

pub ruleset default_tactic = (auto, lengths, append-nil, append_assoc, below-append)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3600,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 2',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 2,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 2)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Off-By-One Filter Bug',
        kind: 'broken-code',
        description: 'Using `x <= limit` instead of `x < limit` breaks loop invariant preservation when `x == limit`.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

pub fn small(items: &[u32], limit: u32) -> Vec<u32>
    ensures { result ≡ specs.below limit items.now }
{
    let mut kept = Vec::new();
    for &x in items {
        // Off-by-one bug: keeps x == limit, contradicting ltb x limit!
        if x <= limit {
            kept.push(x);
        }
    }
    kept
}

fn main() -> u8 {
    let sample = [1u32, 9, 2, 8];
    small(&sample, 5).len() as u8
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use
    List, [], cond, ltb, ℕ, ◌++◌, ◌∷◌

abbrev pub below : ℕ → List ℕ → List ℕ
below _ [] = []
below limit (x ∷ rest) = cond (ltb x limit) [ x ] [] ++ below limit rest
`,
          },
          {
            path: 'proofs/Invariants.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, ℕ, ◌++◌, ◌≡◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.sift.crate.given use small-given
from Rattle.sift.specs use below

abbrev pub small {𝓁} : small-given {𝓁, _}
small = record {
  loop-x = λ now. now.kept ++ below now.limit now.x-iterator ≡ below now.limit now.items.now;
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, [], refl, ℕ, ◌++◌, ◌∷◌, ◌≡◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.sift.specs use below
from native.List use lengths
from std.List use append-nil, append_assoc

pub below-append : (limit : ℕ) (xs ys : List ℕ) → below limit (xs ++ ys) ≡ below limit xs ++ below limit ys
below-append _ [] _ = refl
below-append limit (x ∷ xs) ys = grind (append_assoc, below-append limit xs ys)

pub ruleset default_tactic = (auto, lengths, append-nil, append_assoc, below-append)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 2100,
          verdict: {
            status: 'failed',
            guarantee: 'Loop invariant not preserved on `x == limit`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'small-loop-x-preserved-goal',
              location: 'src/main.rt:10:9',
              context: ['x ≤ limit', 'x-iterator ≡ x ∷ rest'],
              target: '(kept ++ [ x ]) ++ below limit rest ≡ kept ++ cond (ltb x limit) [ x ] [] ++ below limit rest',
              hint: 'When x ≡ limit, `x <= limit` pushes `x`, whereas `cond (ltb limit limit) [x] []` evaluates to `[]`.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 10,
              message: 'unproved goal `small-loop-x-preserved`: boundary mismatch when `x ≡ limit`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal small-loop-x-preserved',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '10-types-and-enums',
    module: 'specs',
    title: 'Enums, Constants & the Generated types Module',
    summary: 'Reference Rattle enums and constants inside contracts via types.Variant and types.CONST.',
    readingMinutes: 4,
    crateName: 'types_enums',
    markdown: `Rattle automatically translates your crate's \`enum\`, \`struct\`, and scalar \`const\` declarations into an AnTT module named \`types\`:

- **Enum variants**: \`Tier::Pro\` becomes \`types.Pro\`.
- **Constants**: \`pub const PRO_QUOTA: u8 = 50;\` becomes \`types.PRO_QUOTA\`.
- **Booleans vs Propositions**: In AnTT, \`bool\` has type \`Bool\` (\`true\` or \`false\`), which is **not** a proposition. Always write \`flag ≡ true\` rather than bare \`flag\`.

### Watch Out for Bare Names in Patterns!

In an AnTT \`elim\` pattern, writing \`elim x [ Pro ↦ ... ]\` **binds a fresh variable** named \`Pro\` that matches *every* variant! Always prefix crate variants and constants with \`types.\`, such as \`types.Pro\`.`,
    challengeTitle: 'Misuse Bool as a Proposition',
    challengePrompt:
      'Select "Bool Type Error" to write `ensures { is_paid(types.Pro) }` instead of `ensures { result ≡ true }`. AnTT distinguishes `Bool` values from `Type 0` propositions.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

#[derive(Clone, Copy, PartialEq)]
pub enum Tier {
    Free,
    Pro,
    Enterprise,
}

pub const PRO_QUOTA: u8 = 50;

pub fn quota(tier: Tier) -> u8
    ensures free { tier ≡ types.Free → result ≡ 5 }
    ensures pro { tier ≡ types.Pro → result ≡ types.PRO_QUOTA }
    ensures ent { tier ≡ types.Enterprise → result ≡ 200 }
{
    match tier {
        Tier::Free => 5,
        Tier::Pro => PRO_QUOTA,
        Tier::Enterprise => 200,
    }
}

pub fn is_paid(tier: Tier) -> bool
    ensures { (tier ≡ types.Pro → result ≡ true) × (tier ≡ types.Free → result ≡ false) }
{
    match tier {
        Tier::Free => false,
        Tier::Pro => true,
        Tier::Enterprise => true,
    }
}

fn main() -> u8
    ensures { result ≡ types.PRO_QUOTA }
{
    if is_paid(Tier::Pro) { quota(Tier::Pro) } else { 0 }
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
        description: 'Named ensures clauses verify every enum variant against `types.*`.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

#[derive(Clone, Copy, PartialEq)]
pub enum Tier {
    Free,
    Pro,
    Enterprise,
}

pub const PRO_QUOTA: u8 = 50;

pub fn quota(tier: Tier) -> u8
    ensures free { tier ≡ types.Free → result ≡ 5 }
    ensures pro { tier ≡ types.Pro → result ≡ types.PRO_QUOTA }
    ensures ent { tier ≡ types.Enterprise → result ≡ 200 }
{
    match tier {
        Tier::Free => 5,
        Tier::Pro => PRO_QUOTA,
        Tier::Enterprise => 200,
    }
}

pub fn is_paid(tier: Tier) -> bool
    ensures { (tier ≡ types.Pro → result ≡ true) × (tier ≡ types.Free → result ≡ false) }
{
    match tier {
        Tier::Free => false,
        Tier::Pro => true,
        Tier::Enterprise => true,
    }
}

fn main() -> u8
    ensures { result ≡ types.PRO_QUOTA }
{
    if is_paid(Tier::Pro) { quota(Tier::Pro) } else { 0 }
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
          durationMs: 2950,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 50',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 50,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 50)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Bool Type Error',
        kind: 'broken-proof',
        description: 'Writing `ensures { result }` on a bool function fails because `Bool` is not a `Type 0` proposition.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

// Error: result has type Bool, not Type 0. Write result ≡ true!
pub fn always_true() -> bool
    ensures { result }
{
    true
}

fn main() -> u8 {
    if always_true() { 1 } else { 0 }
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
          durationMs: 1100,
          verdict: {
            status: 'failed',
            guarantee: 'Contract type error',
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
              line: 5,
              message: 'type mismatch in clause: expected proposition (`Type _`), found `Bool` (write `result ≡ true`)',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: TypeMismatch: expected Type, got Bool',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '11-open-goals',
    module: 'proofs',
    title: 'Reading Open Goals, Holes (?), and prove!',
    summary: 'Inspect open goals with `?` holes and share intermediate facts inside a body with `prove!`.',
    readingMinutes: 4,
    crateName: 'open_goals',
    markdown: `When \`default_tactic\` cannot close a goal on its own, Rattle's workflow is interactive:

1. **Inline assertions (\`prove! { P };\`)**: States an intermediate fact once inside a function body. It adds a goal named \`prove\`, and every subsequent step in that function receives \`known.prove\`, at **zero runtime cost**.
2. **Proof holes (\`?\`)**: In \`proofs/Lib.antt\`, write \`?\` for any proof you haven't finished yet. The compiler prints:
   - The exact generated goal name (such as \`half_sum-prove-goal\`),
   - Every hypothesis in \`known\` (with its unfolded type), and
   - The exact target proposition after \`⊢\`.`,
    challengeTitle: 'Leave a Proof Hole (?) Open',
    challengePrompt:
      'Select "Inspect Hole (?)" to replace `omega` with `?` in `proofs/Lib.antt` and inspect the open goal context that AnTT prints.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

pub fn half_sum(a: u8, b: u8) -> u8
    ensures { result ≡ a / 2 + b / 2 }
{
    let (left, right) = (a / 2, b / 2);
    prove! { left + right < 256 };
    left + right
}

fn main() -> u8
    ensures { result ≡ 199 }
{
    half_sum(200, 199)
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
from Rattle.open_goals.crate.needs use half_sum-prove-goal

pub half_sum-prove {𝓁} : half_sum-prove-goal {𝓁}
half_sum-prove known = omega
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: '`omega` proves `left + right < 256`, which then discharges `left + right` overflow automatically.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn half_sum(a: u8, b: u8) -> u8
    ensures { result ≡ a / 2 + b / 2 }
{
    let (left, right) = (a / 2, b / 2);
    prove! { left + right < 256 };
    left + right
}

fn main() -> u8
    ensures { result ≡ 199 }
{
    half_sum(200, 199)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
from Rattle.open_goals.crate.needs use half_sum-prove-goal

pub half_sum-prove {𝓁} : half_sum-prove-goal {𝓁}
half_sum-prove known = omega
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
            guarantee: 'total, never_panics, NoIo, status ≡ 199',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 199,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 199)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Inspect Hole (?)',
        kind: 'broken-proof',
        description: 'Writing `?` prints the available `known` facts and target goal, while refusing to emit an unproved verdict.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn half_sum(a: u8, b: u8) -> u8
    ensures { result ≡ a / 2 + b / 2 }
{
    let (left, right) = (a / 2, b / 2);
    prove! { left + right < 256 };
    left + right
}

fn main() -> u8 {
    half_sum(200, 199)
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
from Rattle.open_goals.crate.needs use half_sum-prove-goal

pub half_sum-prove {𝓁} : half_sum-prove-goal {𝓁}
half_sum-prove known = ?
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1500,
          verdict: {
            status: 'failed',
            guarantee: 'Unsolved hole `?` in `proofs/Lib.antt`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: '?0 (in half_sum-prove)',
              location: 'proofs/Lib.antt:8:24',
              context: [
                'known.args.a < 256',
                'known.args.b < 256',
                'known.left.is : left ≡ a / 2',
                'known.right.is : right ≡ b / 2',
              ],
              target: 'left + right < 256',
              hint: 'Replace `?` with `omega` to close this linear arithmetic goal.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'proofs/Lib.antt',
              line: 8,
              message: 'unsolved hole `?`: goal `left + right < 256`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'goal ?0 at proofs/Lib.antt:8:24: ⊢ left + right < 256',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '12-for-invariants',
    module: 'proofs',
    title: 'Proving for-Loops with x-iterator',
    summary: 'Connect an accumulator to the remaining iterator suffix in proofs/Invariants.antt.',
    readingMinutes: 5,
    crateName: 'for_invariants',
    markdown: `A loop forgets everything about earlier turns **except what its invariant states**.

In \`proofs/Invariants.antt\`, a \`for &x in items\` loop exposes \`now.x-iterator\`: the list of elements **still waiting to be visited**.

Look at the classic accumulator pattern for counting zeros:

\`\`\`antt
loop-x = λ now.
  (now.count + zeros now.x-iterator ≡ zeros now.items.now)
  × (zeros now.items.now ≤ length now.items.now);
\`\`\`

- **On entry**: \`now.count = 0\` and \`now.x-iterator = now.items.now\`, so both sides equal \`zeros items\`.
- **Each turn**: \`now.x-iterator\` peels off \`x ∷ rest\`, transferring \`1\` (if \`x == 0\`) into \`now.count\`.
- **On exit**: \`now.x-iterator = []\`, so \`zeros [] = 0\`, leaving \`now.count ≡ zeros items\`!
- Notice also that \`for\` loops over slices automatically prove termination by the decreasing length of \`x-iterator\`.`,
    challengeTitle: 'Weaken the Loop Invariant',
    challengePrompt:
      'Select "Weak Invariant" to state only `now.count ≤ length now.items.now`. That invariant holds on every turn, yet fails to prove `result ≡ specs.zeros items.now` at loop exit!',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![targets("x86_64-linux")]
#![total]

pub fn count_zeros(items: &[u8]) -> usize
    ensures { result ≡ specs.zeros items.now }
{
    let mut count: usize = 0;
    for &x in items {
        if x == 0 {
            count += 1;
        }
    }
    count
}

fn main() -> u8
    ensures { result ≡ 3 }
{
    let data = [0u8, 5, 0, 9, 0];
    count_zeros(&data) as u8
}
`,
      },
      {
        path: 'specs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use List, [], cond, eqb, ℕ, ◌+◌, ◌∷◌

abbrev pub zeros : List ℕ → ℕ
zeros [] = 0
zeros (x ∷ rest) = cond (eqb x 0) 1 0 + zeros rest
`,
      },
      {
        path: 'proofs/Invariants.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use List, ThisTarget, length, ℕ, ◌+◌, ◌≡◌, ◌≤◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.for_invariants.crate.given use count_zeros-given
from Rattle.for_invariants.specs use zeros

abbrev pub count_zeros {𝓁} : count_zeros-given {𝓁, _}
count_zeros = record {
  loop-x = λ now.
    (now.count + zeros now.x-iterator ≡ zeros now.items.now)
    × (zeros now.items.now ≤ length now.items.now);
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use List, ThisTarget, [], length, refl, ℕ, ◌++◌, ◌+◌, ◌∷◌, ◌≡◌, ◌≤◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.for_invariants.specs use zeros
from native.List use lengths

pub zeros-bound : (xs : List ℕ) → zeros xs ≤ length xs
zeros-bound [] = omega
zeros-bound (x ∷ xs) = grind (zeros-bound xs)

pub zeros-append : (xs ys : List ℕ) → zeros (xs ++ ys) ≡ zeros xs + zeros ys
zeros-append [] _ = omega
zeros-append (x ∷ xs) ys = grind (zeros-append xs ys)

pub ruleset default_tactic = (auto, lengths, zeros-bound, zeros-append)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Relates `count + zeros x-iterator` to `zeros items.now` and bounds `count` against `usize` overflow.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

pub fn count_zeros(items: &[u8]) -> usize
    ensures { result ≡ specs.zeros items.now }
{
    let mut count: usize = 0;
    for &x in items {
        if x == 0 {
            count += 1;
        }
    }
    count
}

fn main() -> u8
    ensures { result ≡ 3 }
{
    let data = [0u8, 5, 0, 9, 0];
    count_zeros(&data) as u8
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, [], cond, eqb, ℕ, ◌+◌, ◌∷◌

abbrev pub zeros : List ℕ → ℕ
zeros [] = 0
zeros (x ∷ rest) = cond (eqb x 0) 1 0 + zeros rest
`,
          },
          {
            path: 'proofs/Invariants.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, length, ℕ, ◌+◌, ◌≡◌, ◌≤◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.for_invariants.crate.given use count_zeros-given
from Rattle.for_invariants.specs use zeros

abbrev pub count_zeros {𝓁} : count_zeros-given {𝓁, _}
count_zeros = record {
  loop-x = λ now.
    (now.count + zeros now.x-iterator ≡ zeros now.items.now)
    × (zeros now.items.now ≤ length now.items.now);
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, [], length, refl, ℕ, ◌++◌, ◌+◌, ◌∷◌, ◌≡◌, ◌≤◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.for_invariants.specs use zeros
from native.List use lengths

pub zeros-bound : (xs : List ℕ) → zeros xs ≤ length xs
zeros-bound [] = omega
zeros-bound (x ∷ xs) = grind (zeros-bound xs)

pub zeros-append : (xs ys : List ℕ) → zeros (xs ++ ys) ≡ zeros xs + zeros ys
zeros-append [] _ = omega
zeros-append (x ∷ xs) ys = grind (zeros-append xs ys)

pub ruleset default_tactic = (auto, lengths, zeros-bound, zeros-append)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3400,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 3',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 3,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 3)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Weak Invariant',
        kind: 'broken-proof',
        description: 'Bounding `count ≤ length items` forgets exact count, leaving both overflow and return goals open.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

pub fn count_zeros(items: &[u8]) -> usize
    ensures { result ≡ specs.zeros items.now }
{
    let mut count: usize = 0;
    for &x in items {
        if x == 0 {
            count += 1;
        }
    }
    count
}

fn main() -> u8 {
    let data = [0u8, 5, 0, 9, 0];
    count_zeros(&data) as u8
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, [], cond, eqb, ℕ, ◌+◌, ◌∷◌

abbrev pub zeros : List ℕ → ℕ
zeros [] = 0
zeros (x ∷ rest) = cond (eqb x 0) 1 0 + zeros rest
`,
          },
          {
            path: 'proofs/Invariants.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use List, ThisTarget, length, ℕ, ◌≤◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.for_invariants.crate.given use count_zeros-given

abbrev pub count_zeros {𝓁} : count_zeros-given {𝓁, _}
count_zeros = record {
  loop-x = λ now. now.count ≤ length now.items.now;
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
          durationMs: 1950,
          verdict: {
            status: 'failed',
            guarantee: 'Invariant too weak to establish postcondition',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'count_zeros-returns-goal',
              location: 'src/main.rt:5:5',
              context: ['count ≤ length items.now', 'x-iterator ≡ []'],
              target: 'count ≡ zeros items.now',
              hint: 'Strengthen `loop-x` to relate `now.count + zeros now.x-iterator` to `zeros now.items.now`.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'proofs/Invariants.antt',
              line: 8,
              message: 'open goal `count_zeros-returns`: `count ≤ length items.now` does not imply `count ≡ zeros items.now`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal count_zeros-returns',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '13-while-and-measures',
    module: 'proofs',
    title: 'While Loops & Termination Measures',
    summary: 'Prove both partial correctness (loop-i) and termination (loop-i-measure) for index-based search.',
    readingMinutes: 5,
    crateName: 'while_measures',
    markdown: `Unlike \`for x in slice\`, a \`while\` or \`loop\` can run forever unless you supply a **decreasing natural-number measure** in \`proofs/Invariants.antt\`:

\`\`\`antt
abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
\`\`\`

### Two Halves of Total Search

1. **Invariant (\`loop-i\`)**: Every index \`j < i\` checked so far did **not** contain \`key\`. If the loop exits at \`i == items.len()\`, no index anywhere in \`items\` contains \`key\` (\`ensures miss\`).
2. **Measure (\`loop-i-measure\`)**: \`length now.items - now.i\` starts non-negative and strictly decreases on \`i += 1\` while \`i < items.len()\`, proving \`#[total]\` termination!`,
    challengeTitle: 'Omit the Termination Measure',
    challengePrompt:
      'Select "Missing Measure" to omit `loop-i-measure` on a `#[total]` `while` loop. Rattle refuses the record in `proofs/Invariants.antt` because termination is unproved.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![targets("x86_64-linux")]
#![total]

ghost { from native.List use get_elem? as item_at };

pub fn find(items: &[u32], key: u32) -> Option<usize>
    ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
    ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
{
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn main() -> u8
    ensures { result ≤ 255 }
{
    let nums = [10u32, 20, 30, 40];
    match find(&nums, 30) {
        Some(idx) => if idx < 255 { idx as u8 } else { 254 },
        None => 255,
    }
}
`,
      },
      {
        path: 'proofs/Invariants.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use Some, ThisTarget, length, ℕ, ◌-◌, ◌<◌, ◌≢◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.while_measures.crate.given use find-given
from native.List use get_elem?

abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.while_measures.crate.needs use find-returns-clause-miss-goal
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths)

pub find-returns-clause-miss {𝓁} : find-returns-clause-miss-goal {𝓁}
find-returns-clause-miss known _ i found = grind (elements, known.loop-i.invariant i)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Proves both hit and miss clauses plus termination via `length items - i`.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

ghost { from native.List use get_elem? as item_at };

pub fn find(items: &[u32], key: u32) -> Option<usize>
    ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
    ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
{
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn main() -> u8
    ensures { result ≤ 255 }
{
    let nums = [10u32, 20, 30, 40];
    match find(&nums, 30) {
        Some(idx) => if idx < 255 { idx as u8 } else { 254 },
        None => 255,
    }
}
`,
          },
          {
            path: 'proofs/Invariants.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use Some, ThisTarget, length, ℕ, ◌-◌, ◌<◌, ◌≢◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.while_measures.crate.given use find-given
from native.List use get_elem?

abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  loop-i-measure = λ now. length now.items - now.i;
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.while_measures.crate.needs use find-returns-clause-miss-goal
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths)

pub find-returns-clause-miss {𝓁} : find-returns-clause-miss-goal {𝓁}
find-returns-clause-miss known _ i found = grind (elements, known.loop-i.invariant i)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3500,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 2',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 2,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 2)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Missing Measure',
        kind: 'broken-proof',
        description: 'Omitting `loop-i-measure` fails record field verification because `find` is `#[total]`.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

ghost { from native.List use get_elem? as item_at };

pub fn find(items: &[u32], key: u32) -> Option<usize>
    ensures hit { (i : ℕ) → result ≡ Some i → item_at items.now i ≡ Some key }
    ensures miss { result ≡ None → (i : ℕ) → item_at items.now i ≢ Some key }
{
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn main() -> u8 {
    0
}
`,
          },
          {
            path: 'proofs/Invariants.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use Some, ThisTarget, ℕ, ◌<◌, ◌≢◌
mod invariants ⦃this_target : ThisTarget⦄ where

from Rattle.while_measures.crate.given use find-given
from native.List use get_elem?

abbrev pub find {𝓁} : find-given {𝓁, _}
find = record {
  loop-i = λ now. (j : ℕ) → j < now.i → get_elem? now.items.now j ≢ Some now.key;
  -- Missing loop-i-measure!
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
          durationMs: 1200,
          verdict: {
            status: 'failed',
            guarantee: 'Missing termination measure `loop-i-measure`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'error',
              file: 'proofs/Invariants.antt',
              line: 8,
              message: 'missing record field `loop-i-measure` in `find-given` (required for `#[total]` while loop)',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: missing field `loop-i-measure` in record of type `find-given`',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '14-tactics-and-lemmas',
    module: 'proofs',
    title: 'AnTT Tactics: omega, grind_qf, grind, and Lemmas',
    summary: 'Choose the right AnTT proof tactic and extend default_tactic with inductive lemmas.',
    readingMinutes: 5,
    crateName: 'tactics_lemmas',
    markdown: `AnTT combines a small cubical kernel with fast proof-producing tactics:

| Tactic | What It Solves |
|---|---|
| \`refl\` | Definitional equality (when both sides compute to the same normal form) |
| \`omega\` | Linear arithmetic over \`ℕ\` and \`ℤ\` (\`<\`, \`≤\`, \`+\`, \`-\`, constants) |
| \`cc\` | Congruence closure over uninterpreted functions and equalities |
| \`simp L\` | Conditional term rewriting using equation ruleset \`L\` |
| \`grind_qf\` | Quantifier-free arithmetic + congruence + case splits from known facts |
| \`grind L\` | Full search instantiating quantified lemmas from ruleset \`L\` |

### Tactics Do No Induction

In AnTT, \`0 + x\` computes to \`x\` (if \`+\` splits on its first argument), whereas \`x + 0\` is **stuck** on variable \`x\`. Tactics never guess induction—instead, you prove recursive facts by pattern matching in \`proofs/Lib.antt\` and add them to \`default_tactic\`.`,
    challengeTitle: 'Try refl Where Arithmetic Is Stuck',
    challengePrompt:
      'Select "Stuck refl Error" to replace `omega` with `refl` on `twice_eq`. Because `n + n` and `2 * n` do not reduce to identical syntax on a variable `n`, `refl` fails while `omega` succeeds.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

pub fn abs_diff(a: u32, b: u32) -> u32
    ensures le { a ≤ b → result ≡ b - a }
    ensures ge { b ≤ a → result ≡ a - b }
{
    if a < b { b - a } else { a - b }
}

pub fn double_small(n: u8) -> u16
    ensures { result ≡ specs.twice n }
{
    (n as u16) + (n as u16)
}

fn main() -> u8
    ensures { result ≡ 25 }
{
    let d = abs_diff(15, 40) as u8;
    let _two = double_small(10);
    d
}
`,
      },
      {
        path: 'specs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ℕ, ◌*◌

unfoldable pub twice : ℕ → ℕ
twice n = 2 * n
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget, ℕ, ◌+◌, ◌≡◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.tactics_lemmas.specs use twice

pub twice_eq : (n : ℕ) → twice n ≡ n + n
unfolding twice
twice_eq _ = omega

pub ruleset default_tactic = (auto, twice_eq)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Unfolds `twice` in lemma `twice_eq` with `omega`, then feeds `twice_eq` into `default_tactic`.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn abs_diff(a: u32, b: u32) -> u32
    ensures le { a ≤ b → result ≡ b - a }
    ensures ge { b ≤ a → result ≡ a - b }
{
    if a < b { b - a } else { a - b }
}

pub fn double_small(n: u8) -> u16
    ensures { result ≡ specs.twice n }
{
    (n as u16) + (n as u16)
}

fn main() -> u8
    ensures { result ≡ 25 }
{
    let d = abs_diff(15, 40) as u8;
    let _two = double_small(10);
    d
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from Prim.Native.Nat use ℕ, ◌*◌

unfoldable pub twice : ℕ → ℕ
twice n = 2 * n
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget, ℕ, ◌+◌, ◌≡◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.tactics_lemmas.specs use twice

pub twice_eq : (n : ℕ) → twice n ≡ n + n
unfolding twice
twice_eq _ = omega

pub ruleset default_tactic = (auto, twice_eq)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 2950,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 25',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 25,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 25)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Stuck refl Error',
        kind: 'broken-proof',
        description: '`refl` cannot equate `2 * n` with `n + n` on a symbolic natural number `n`.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn double_small(n: u8) -> u16
    ensures { result ≡ specs.twice n }
{
    (n as u16) + (n as u16)
}

fn main() -> u8 {
    double_small(10) as u8
}
`,
          },
          {
            path: 'specs/Lib.antt',
            language: 'antt',
            content: `from Prim.Native.Nat use ℕ, ◌*◌

unfoldable pub twice : ℕ → ℕ
twice n = 2 * n
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget, refl, ℕ, ◌*◌, ◌+◌, ◌≡◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.tactics_lemmas.specs use twice

pub twice_eq : (n : ℕ) → twice n ≡ n + n
unfolding twice
twice_eq _ = refl

pub ruleset default_tactic = (auto, twice_eq)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 1250,
          verdict: {
            status: 'failed',
            guarantee: 'TypeMismatch in `twice_eq`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'error',
              file: 'proofs/Lib.antt',
              line: 9,
              message: 'TypeMismatch: `2 * n` is not definitionally equal to `n + n`; use `omega` instead of `refl`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: TypeMismatch at proofs/Lib.antt:9: expected `2 * n ≡ n + n`',
          verifiedByCi: false,
        },
      },
    ],
  },
];

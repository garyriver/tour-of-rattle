import type { SeedLesson } from './types.ts';

export const PART3_LESSONS: SeedLesson[] = [
  {
    slug: '15-type-models',
    module: 'systems',
    title: 'Struct Invariants & Mathematical Models',
    summary: 'Enforce data invariants with ghost fields and expose clean abstract values via impl Model.',
    readingMinutes: 5,
    crateName: 'type_models',
    markdown: `In Rust, privacy plus smart constructors enforce representation invariants **by convention**. In Rattle, types carry **machine-checked invariants** and **mathematical models**:

\`\`\`rattle
#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}
\`\`\`

### How \`ghost\` Fields and \`Model\` Work Together

1. **Zero-byte \`ghost\` invariant**: \`even\` occupies **0 bytes** at runtime. Every constructor or mutation of \`Even\` must prove \`n % 2 ≡ 0\`, and every consumer automatically receives that fact!
2. **Clean contracts via \`Model\`**: Instead of exposing private field \`self.n\`, contracts view an \`Even\` directly as its \`Value\` (\`ℕ\`), so \`Even::new()\` simply promises \`ensures { result ≡ 0 }\`.`,
    challengeTitle: 'Construct an Odd Even',
    challengePrompt:
      'Select "Broken Invariant (3)" to construct `Even { n: 3 }`. Rattle generates `invariant_of-Even` requiring `3 % 2 ≡ 0` (`1 ≡ 0`) and rejects the build.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

use std::marker::Model;

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}

impl Even {
    pub fn zero() -> Even
        ensures { result ≡ 0 }
    {
        Even { n: 0 }
    }

    pub fn step(&mut self)
        requires { self.old + 2 < 256 }
        ensures { self.new ≡ self.old + 2 }
    {
        self.n += 2;
    }

    pub fn get(&self) -> u8
        ensures { (result ≡ self.now) × (result % 2 ≡ 0) }
    {
        self.n
    }
}

fn main() -> u8
    ensures { (result ≡ 4) × (result % 2 ≡ 0) }
{
    let mut counter = Even::zero();
    counter.step();
    counter.step();
    counter.get()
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
        description: 'Constructs 0, steps twice by +2, and preserves `n % 2 ≡ 0` across every mutation.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

use std::marker::Model;

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}

impl Even {
    pub fn zero() -> Even
        ensures { result ≡ 0 }
    {
        Even { n: 0 }
    }

    pub fn step(&mut self)
        requires { self.old + 2 < 256 }
        ensures { self.new ≡ self.old + 2 }
    {
        self.n += 2;
    }

    pub fn get(&self) -> u8
        ensures { (result ≡ self.now) × (result % 2 ≡ 0) }
    {
        self.n
    }
}

fn main() -> u8
    ensures { (result ≡ 4) × (result % 2 ≡ 0) }
{
    let mut counter = Even::zero();
    counter.step();
    counter.step();
    counter.get()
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
            guarantee: 'total, never_panics, NoIo, status ≡ 4 ∧ status % 2 ≡ 0',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 4,
          assembly: '',
          rawLog: 'rattle verdict: proved (exit status 4)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Broken Invariant (3)',
        kind: 'broken-code',
        description: 'Constructing `Even { n: 3 }` violates `ghost even: { n % 2 ≡ 0 }`.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

fn main() -> u8 {
    // 3 is odd: fails invariant_of-bad!
    let bad = Even { n: 3 };
    bad.n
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
          durationMs: 1700,
          verdict: {
            status: 'failed',
            guarantee: 'Struct invariant `3 % 2 ≡ 0` refuted',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'main-invariant_of-bad-goal',
              location: 'src/main.rt:11:15',
              context: ['n ≡ 3'],
              target: '3 % 2 ≡ 0',
              hint: '3 % 2 computes to 1, so `1 ≡ 0` is uninhabited.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 11,
              message: 'unproved goal `main-invariant_of-bad`: cannot show `3 % 2 ≡ 0`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal main-invariant_of-bad: 1 ≡ 0',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '16-verified-unsafe',
    module: 'systems',
    title: 'Verified unsafe Code & Separation Logic',
    summary: 'In Rattle, `unsafe` does not turn off verification—it switches from the borrow checker to separation logic.',
    readingMinutes: 6,
    crateName: 'verified_unsafe',
    markdown: `In Rust, \`unsafe\` tells the compiler *"trust the human."*

In Rattle, **\`unsafe\` blocks are verified too**! When code manipulates raw pointers (\`&raw mut\`, \`addr\`, \`with_addr\`, \`store\`, \`load\`), you export \`main-by_hand : goals.main\` in \`proofs/Lib.antt\` using Rattle's Iris-style **separation logic**:

| Step | Ownership Transfer |
|---|---|
| \`reserving "byte" "storage"\` | Allocates stack \`room u8 p\` plus deallocation token |
| \`storing "byte"\` | Updates \`room\` (or \`points\`) to \`points u8 whole p 7\` |
| \`addressing\` / \`assigning\` | Tracks pointer provenance across \`addr\` and \`with_addr\` |
| \`loading _ _ "byte"\` | Reads \`7\` out of \`points u8 whole p 7\` |
| \`releasing "byte" "storage"\` | Frees stack storage cleanly before \`leaving\` |

Result: a verified Rattle binary with **no foreign code** has **zero undefined behavior**, even inside \`unsafe\`!`,
    challengeTitle: 'Store the Wrong Byte Through a Raw Pointer',
    challengePrompt:
      'Select "Pointer Value Mismatch" to store `9` through the raw pointer while `main` promises `ensures { result ≡ 7 }`. Separation logic catches `pos 9 ≢ pos 7` at `leaving`.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

use core::operations::{addr, load, store, with_addr};

fn main() -> u8
    ensures { result ≡ 7 }
{
    let mut byte: u8 = 0;
    let start = &raw mut byte;
    unsafe {
        let address = addr(start);
        store(with_addr(start, address), 7);
        load(start)
    }
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget
mod proofs {𝓁} ⦃this_target : ThisTarget⦄ where

use Rattle.core.specs.Lemmas.Written
from Rattle.verified_unsafe.contracts {𝓁} use main-contract
use Rattle.verified_unsafe.crate.goals {𝓁} as goals
use Rattle.verified_unsafe.crate.src
from RattleAssertions.Assertion {𝓁} use Resources
from RattleContracts.Steps use implementing
from RattleContracts.Steps {𝓁, 𝓁} use leaving
from RattleIntegers.Integer use pos
from RattleLanguage.Syntax use Ty, u8
from RattleLanguage.Value use Value
from RattleOwnership.Setting {𝓁} use
    Setting, the_base, the_declarations, the_lifetimes, the_machine, the_notes
from RattleSep.Obtaining use learn
from RattleSep.Places.Laws {𝓁} use points_room, room_place
from RattleSep.Statements.Accesses {𝓁} use loading, releasing, reserving, storing
from RattleSep.Statements.Copies {𝓁} use past_copies
from RattleSep.Statements.Effects {𝓁} use addressing
from RattleSep.Statements.Steps {𝓁} use assigning, returning
from RattleSpecs.Contract {𝓁} use the_logic
from RattleSpecs.Proofs.SepAssertion {𝓁} use itself, mono
from RattleSpecs.Proofs.SepScript {𝓁} use ◌>>=◌, ◌>>◌
from RattleStatements.Proofs.Calls {𝓁} use goal_contract, known_by
from std.List use [], ◌∷◌
from std.Option use none
from std.Path use refl

mod _ ⦃R : Resources⦄ ⦃S : Setting⦄ where
  pub main-by_hand : goals.main
  main-by_hand G B x uses _ _ =
      implementing src.main [] (goal_contract main-contract none B x)
        (known_by G B.callees goals.main-uses uses) refl refl
        λ _ _ _ _ _. do
          _ ← reserving "byte" "storage" refl
          is_place ← learn [ "byte" ] (room_place _ _)
          storing "byte" refl itself
          addressing refl is_place
          past_copies refl
          assigning refl
          past_copies refl
          assigning refl
          storing "byte" refl (points_room _ _ _)
          past_copies refl
          loading _ _ "byte" refl itself
          releasing "byte" "storage" refl (mono (points_room _ _ _) itself)
          returning refl
          leaving [] refl (Written.plain_result G (Ty.int u8) _ (Value.int u8 (pos 7)) λ _. refl)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Steps through MIR raw-pointer address roundtrip, store, load, and stack release in separation logic.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

use core::operations::{addr, load, store, with_addr};

fn main() -> u8
    ensures { result ≡ 7 }
{
    let mut byte: u8 = 0;
    let start = &raw mut byte;
    unsafe {
        let address = addr(start);
        store(with_addr(start, address), 7);
        load(start)
    }
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs {𝓁} ⦃this_target : ThisTarget⦄ where

use Rattle.core.specs.Lemmas.Written
from Rattle.verified_unsafe.contracts {𝓁} use main-contract
use Rattle.verified_unsafe.crate.goals {𝓁} as goals
use Rattle.verified_unsafe.crate.src
from RattleAssertions.Assertion {𝓁} use Resources
from RattleContracts.Steps use implementing
from RattleContracts.Steps {𝓁, 𝓁} use leaving
from RattleIntegers.Integer use pos
from RattleLanguage.Syntax use Ty, u8
from RattleLanguage.Value use Value
from RattleOwnership.Setting {𝓁} use
    Setting, the_base, the_declarations, the_lifetimes, the_machine, the_notes
from RattleSep.Obtaining use learn
from RattleSep.Places.Laws {𝓁} use points_room, room_place
from RattleSep.Statements.Accesses {𝓁} use loading, releasing, reserving, storing
from RattleSep.Statements.Copies {𝓁} use past_copies
from RattleSep.Statements.Effects {𝓁} use addressing
from RattleSep.Statements.Steps {𝓁} use assigning, returning
from RattleSpecs.Contract {𝓁} use the_logic
from RattleSpecs.Proofs.SepAssertion {𝓁} use itself, mono
from RattleSpecs.Proofs.SepScript {𝓁} use ◌>>=◌, ◌>>◌
from RattleStatements.Proofs.Calls {𝓁} use goal_contract, known_by
from std.List use [], ◌∷◌
from std.Option use none
from std.Path use refl

mod _ ⦃R : Resources⦄ ⦃S : Setting⦄ where
  pub main-by_hand : goals.main
  main-by_hand G B x uses _ _ =
      implementing src.main [] (goal_contract main-contract none B x)
        (known_by G B.callees goals.main-uses uses) refl refl
        λ _ _ _ _ _. do
          _ ← reserving "byte" "storage" refl
          is_place ← learn [ "byte" ] (room_place _ _)
          storing "byte" refl itself
          addressing refl is_place
          past_copies refl
          assigning refl
          past_copies refl
          assigning refl
          storing "byte" refl (points_room _ _ _)
          past_copies refl
          loading _ _ "byte" refl itself
          releasing "byte" "storage" refl (mono (points_room _ _ _) itself)
          returning refl
          leaving [] refl (Written.plain_result G (Ty.int u8) _ (Value.int u8 (pos 7)) λ _. refl)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3900,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 7 (unsafe MIR verified in separation logic)',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 7,
          assembly: '',
          rawLog: 'rattle verdict: proved via main-by_hand (exit status 7)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Pointer Value Mismatch',
        kind: 'broken-code',
        description: 'Writing 9 through `store(...)` makes `loading` produce `Value.int u8 (pos 9)` instead of `pos 7`.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

use core::operations::{addr, load, store, with_addr};

fn main() -> u8
    ensures { result ≡ 7 }
{
    let mut byte: u8 = 0;
    let start = &raw mut byte;
    unsafe {
        let address = addr(start);
        // Bug: stores 9 instead of 7!
        store(with_addr(start, address), 9);
        load(start)
    }
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs {𝓁} ⦃this_target : ThisTarget⦄ where

use Rattle.core.specs.Lemmas.Written
from Rattle.verified_unsafe.contracts {𝓁} use main-contract
use Rattle.verified_unsafe.crate.goals {𝓁} as goals
use Rattle.verified_unsafe.crate.src
from RattleAssertions.Assertion {𝓁} use Resources
from RattleContracts.Steps use implementing
from RattleContracts.Steps {𝓁, 𝓁} use leaving
from RattleIntegers.Integer use pos
from RattleLanguage.Syntax use Ty, u8
from RattleLanguage.Value use Value
from RattleOwnership.Setting {𝓁} use
    Setting, the_base, the_declarations, the_lifetimes, the_machine, the_notes
from RattleSep.Obtaining use learn
from RattleSep.Places.Laws {𝓁} use points_room, room_place
from RattleSep.Statements.Accesses {𝓁} use loading, releasing, reserving, storing
from RattleSep.Statements.Copies {𝓁} use past_copies
from RattleSep.Statements.Effects {𝓁} use addressing
from RattleSep.Statements.Steps {𝓁} use assigning, returning
from RattleSpecs.Contract {𝓁} use the_logic
from RattleSpecs.Proofs.SepAssertion {𝓁} use itself, mono
from RattleSpecs.Proofs.SepScript {𝓁} use ◌>>=◌, ◌>>◌
from RattleStatements.Proofs.Calls {𝓁} use goal_contract, known_by
from std.List use [], ◌∷◌
from std.Option use none
from std.Path use refl

mod _ ⦃R : Resources⦄ ⦃S : Setting⦄ where
  pub main-by_hand : goals.main
  main-by_hand G B x uses _ _ =
      implementing src.main [] (goal_contract main-contract none B x)
        (known_by G B.callees goals.main-uses uses) refl refl
        λ _ _ _ _ _. do
          _ ← reserving "byte" "storage" refl
          is_place ← learn [ "byte" ] (room_place _ _)
          storing "byte" refl itself
          addressing refl is_place
          past_copies refl
          assigning refl
          past_copies refl
          assigning refl
          storing "byte" refl (points_room _ _ _)
          past_copies refl
          loading _ _ "byte" refl itself
          releasing "byte" "storage" refl (mono (points_room _ _ _) itself)
          returning refl
          leaving [] refl (Written.plain_result G (Ty.int u8) _ (Value.int u8 (pos 7)) λ _. refl)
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
            guarantee: 'Separation-logic postcondition mismatch at `leaving`',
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
              line: 49,
              message: 'TypeMismatch in `leaving`: memory held `Value.int u8 (pos 9)`, expected `Value.int u8 (pos 7)`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: TypeMismatch at proofs/Lib.antt:49: pos 9 != pos 7',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '17-threads-and-io',
    module: 'systems',
    title: 'Concurrency, Locks & System-Call Contracts',
    summary: 'Coordinate OS threads with Arc<Mutex<T>> and understand leveled deadlock-free locks vs unconfined I/O.',
    readingMinutes: 5,
    crateName: 'threads_io',
    markdown: `Rattle models weak-memory concurrency (x86-TSO) and Linux threads directly in its logic:

- **Plain \`Mutex<T>\`**: Needs **no proof obligations** and guarantees data-race freedom, though two locks taken in opposite orders can still deadlock. Unlike Rust, \`lock()\` has no poisoning—panics abort the process cleanly without running destructors, so \`lock()\` returns \`MutexGuard\` directly without \`.unwrap()\`.
- **\`Mutex<T, Leveled>\`**: Assigns each lock a numeric level. In a \`#[total]\` program, proving that locks are acquired strictly from higher levels to lower levels **proves deadlock freedom**!
- **System-call specs (\`always io\`)**: For low-level Linux servers or CLI tools like \`cat\`, \`always io { specs.Own ... io.log }\` proves properties over every \`read\`/\`write\` syscall in the trace.`,
    challengeTitle: 'Alias a Mutable Counter Across Threads Without a Mutex',
    challengePrompt:
      'Select "Data Race Rejected" to attempt sharing `&mut u32` across both arms of `thread::join` without synchronization. Rattle’s Polonius-based borrow checker rejects the second mutable borrow.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![dialect(Rust)]

use std::lang::rust::native::sync::{Arc, Mutex};
use std::lang::rust::native::thread;

fn add_batch(counter: &Mutex<u32>) {
    for _ in 0..100 {
        let mut guard = counter.lock();
        *guard += 1;
    }
}

fn main() {
    let count = Arc::new(Mutex::new(0));
    let clone = count.clone();
    thread::join(move || add_batch(&clone), || add_batch(&count));
    println!("parallel total = {}", *count.lock());
}
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified',
        kind: 'verified',
        description: 'Two OS threads increment `Arc<Mutex<u32>>` 100 times each with verified data-race freedom.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![dialect(Rust)]

use std::lang::rust::native::sync::{Arc, Mutex};
use std::lang::rust::native::thread;

fn add_batch(counter: &Mutex<u32>) {
    for _ in 0..100 {
        let mut guard = counter.lock();
        *guard += 1;
    }
}

fn main() {
    let count = Arc::new(Mutex::new(0));
    let clone = count.clone();
    thread::join(move || add_batch(&clone), || add_batch(&count));
    println!("parallel total = {}", *count.lock());
}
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
            guarantee: 'Memory-safe and data-race-free concurrent execution',
            total: false,
            neverPanics: false,
            ioPolicy: 'unconfined',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: 'parallel total = 200\n',
          returnStatus: 0,
          assembly: '',
          rawLog: 'rattle verdict: proved\nstdout: parallel total = 200',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Data Race Rejected',
        kind: 'broken-code',
        description: 'Capturing `&mut count` in two concurrent closures is rejected at compile time.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![dialect(Rust)]

use std::lang::rust::native::thread;

fn main() {
    let mut count: u32 = 0;
    // Illegal concurrent mutable aliasing:
    thread::join(|| count += 1, || count += 1);
    println!("{count}");
}
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: false,
          exitCode: 1,
          durationMs: 700,
          verdict: {
            status: 'failed',
            guarantee: 'Borrow checker rejected concurrent `&mut` closures',
            total: false,
            neverPanics: false,
            ioPolicy: 'unconfined',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 8,
              message: 'cannot borrow `count` as mutable more than once at a time across concurrent closures',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: second mutable borrow of `count` in `thread::join`',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '18-verified-o3',
    module: 'machine',
    title: 'Verified O3 Optimization & Bounds Elimination',
    summary: 'Inspect the x86-64 O3 machine code emitted by Rattle’s self-hosted, formally verified backend.',
    readingMinutes: 5,
    crateName: 'verified_o3',
    markdown: `Most verified compilers either target C or sacrifice aggressive optimizations. Rattle includes a **self-hosted, formally verified \`-O3\` backend** competitive with LLVM \`-O3\`, proved against an operational model of **x86-64 TSO** and **Linux**.

### Proofs Unlock Cleaner Machine Code

Look at \`dot4\` below:

1. \`requires { (4 ≤ length a.now) × (4 ≤ length b.now) }\` proves all **eight slice accesses** (\`a[0..4]\`, \`b[0..4]\`) are in bounds.
2. Widening products to \`u64\` before summing proves **none of the multiplications or additions overflow** (\`4 * 255 * 255 = 260,100 < 2^64\`).
3. Open the **x86-64 O3 ASM** tab below: there are **zero \`cmp\`/panic bounds-check branches**—just straight-line loads and arithmetic!`,
    challengeTitle: 'Drop the Length Precondition',
    challengePrompt:
      'Select "Missing Slice Bounds" to drop `requires { (4 ≤ length a.now) × (4 ≤ length b.now) }`. Instead of silently inserting 8 panic branches, Rattle demands a proof that `a` and `b` have at least 4 elements.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![targets("x86_64-linux")]
#![total]

#[inline(never)]
pub fn dot4(a: &[u8], b: &[u8]) -> u64
    requires { (4 ≤ length a.now) × (4 ≤ length b.now) }
{
    (a[0] as u64) * (b[0] as u64)
        + (a[1] as u64) * (b[1] as u64)
        + (a[2] as u64) * (b[2] as u64)
        + (a[3] as u64) * (b[3] as u64)
}

fn main() -> u8
    ensures { result ≤ 255 }
{
    let x = [2u8, 3, 4, 5];
    let y = [10u8, 10, 10, 10];
    let sum = dot4(&x, &y);
    if sum < 256 { sum as u8 } else { 255 }
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths)
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified (-O3)',
        kind: 'verified',
        description: 'Compiles `dot4` at `-O3` with all 8 bounds checks proved away and verified down to x86-64 machine bytes.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

#[inline(never)]
pub fn dot4(a: &[u8], b: &[u8]) -> u64
    requires { (4 ≤ length a.now) × (4 ≤ length b.now) }
{
    (a[0] as u64) * (b[0] as u64)
        + (a[1] as u64) * (b[1] as u64)
        + (a[2] as u64) * (b[2] as u64)
        + (a[3] as u64) * (b[3] as u64)
}

fn main() -> u8
    ensures { result ≤ 255 }
{
    let x = [2u8, 3, 4, 5];
    let y = [10u8, 10, 10, 10];
    let sum = dot4(&x, &y);
    if sum < 256 { sum as u8 } else { 255 }
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

from Rattle.core.specs.Lemmas.Auto use auto
from native.List use elements, lengths

pub ruleset default_tactic = (auto, elements, lengths)
`,
          },
        ],
        fallbackSnapshot: {
          mode: 'proved',
          passed: true,
          exitCode: 0,
          durationMs: 3300,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≤ 255 (verified -O3 codegen)',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 140,
          assembly: `<verified_o3::dot4>:
  movzx  eax, byte ptr [rdi]
  movzx  ecx, byte ptr [rdx]
  imul   rax, rcx
  movzx  ecx, byte ptr [rdi + 1]
  movzx  r8d, byte ptr [rdx + 1]
  imul   rcx, r8
  add    rax, rcx
  movzx  ecx, byte ptr [rdi + 2]
  movzx  r8d, byte ptr [rdx + 2]
  imul   rcx, r8
  add    rax, rcx
  movzx  ecx, byte ptr [rdi + 3]
  movzx  edx, byte ptr [rdx + 3]
  imul   rcx, rdx
  add    rax, rcx
  ret`,
          rawLog: 'rattle verdict -O3: proved (exit status 140, 0 bounds checks emitted)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Missing Slice Bounds',
        kind: 'broken-proof',
        description: 'Without `4 ≤ length a.now`, indexing `a[0]..a[3]` fails proof verification.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![targets("x86_64-linux")]
#![total]

pub fn dot4(a: &[u8], b: &[u8]) -> u64 {
    // Missing requires: a or b could be empty!
    (a[0] as u64) * (b[0] as u64)
        + (a[1] as u64) * (b[1] as u64)
        + (a[2] as u64) * (b[2] as u64)
        + (a[3] as u64) * (b[3] as u64)
}

fn main() -> u8 {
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
          durationMs: 1650,
          verdict: {
            status: 'failed',
            guarantee: 'Unproved slice index bounds in `dot4`',
            total: false,
            neverPanics: false,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [
            {
              name: 'dot4-index-requires-goal',
              location: 'src/main.rt:6:6',
              context: ['a.now : List ℕ', 'b.now : List ℕ'],
              target: '0 < length a.now',
              hint: 'Add `requires { (4 ≤ length a.now) × (4 ≤ length b.now) }` or check `a.len() >= 4`.',
            },
          ],
          diagnostics: [
            {
              severity: 'error',
              file: 'src/main.rt',
              line: 6,
              message: 'unproved goal `dot4-index-requires`: cannot prove `0 < length a.now`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: open goal dot4-index-requires',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '19-ffi-axioms',
    module: 'machine',
    title: 'Explicit Axioms & Foreign Assumptions',
    summary: 'Every unproved assumption—classical logic or foreign C contracts—must be declared and appears in the verdict.',
    readingMinutes: 4,
    crateName: 'axioms_demo',
    extraArgs: ['--axiom', 'Prim.Axiom.lem'],
    markdown: `By default, AnTT is **constructive** and accepts **zero axioms**. Nothing in \`specs/\` or \`proofs/\` can smuggle in \`sorry\`, \`admit\`, or \`unsafeCoerce\`.

When a proof genuinely relies on an external assumption, Rattle tracks it **all the way to the top-level Verdict**:

1. **Classical axioms**: Passing \`--axiom Prim.Axiom.lem\` (or \`axioms = ["Prim.Axiom.lem"]\` in \`BUILD.bazel\`) unlocks the **Law of Excluded Middle** (\`P ⊎ ¬P\`), and prints \`Prim.Axiom.lem\` in the final verdict.
2. **Foreign C/Rust functions (\`extern "C"\`)**: A foreign function's \`requires\`/\`ensures\` contract cannot be proved by Rattle, so Rattle records that contract as an **explicit axiom** in the caller's verdict (and withholds the standalone machine-code theorem for foreign objects).`,
    challengeTitle: 'Cite an Unlisted Axiom',
    challengePrompt:
      'Select "Unapproved AxiomChoice" to reference `Prim.Axiom.ac` (Axiom of Choice) when only `--axiom Prim.Axiom.lem` is authorized on the build command. Rattle immediately rejects the hidden assumption.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

pub fn threshold() -> u8
    ensures { 1 ≤ result }
{
    10
}

fn main() -> u8
    ensures { 1 ≤ result }
{
    threshold()
}
`,
      },
      {
        path: 'proofs/Lib.antt',
        language: 'antt',
        content: `from RattleGenerated.Prelude use ThisTarget, ℕ, ◌≤◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Prim.Axiom use lem
from Rattle.axioms_demo.crate.needs use main-needs, threshold-needs
from native.Bridge use le_prop

-- Uses Law of Excluded Middle (Prim.Axiom.lem), which the Verdict records!
classically_le : 1 ≤ 10
classically_le = elim (lem (1 ≤ 10) le_prop) [ yes holds ↦ holds | no _ ↦ omega ]

pub threshold {𝓁} : threshold-needs {𝓁}
threshold = record { returns = λ _. classically_le }

pub main {𝓁} : main-needs {𝓁}
main = record { returns = λ known. known.threshold.ensures.value }
`,
      },
    ],
    variants: [
      {
        id: 'verified',
        label: 'Verified (With --axiom)',
        kind: 'verified',
        description: 'Build passes with `--axiom Prim.Axiom.lem` and surfaces `Prim.Axiom.lem` in the Verdict.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

pub fn threshold() -> u8
    ensures { 1 ≤ result }
{
    10
}

fn main() -> u8
    ensures { 1 ≤ result }
{
    threshold()
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget, ℕ, ◌≤◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Prim.Axiom use lem
from Rattle.axioms_demo.crate.needs use main-needs, threshold-needs
from native.Bridge use le_prop

-- Uses Law of Excluded Middle (Prim.Axiom.lem), which the Verdict records!
classically_le : 1 ≤ 10
classically_le = elim (lem (1 ≤ 10) le_prop) [ yes holds ↦ holds | no _ ↦ omega ]

pub threshold {𝓁} : threshold-needs {𝓁}
threshold = record { returns = λ _. classically_le }

pub main {𝓁} : main-needs {𝓁}
main = record { returns = λ known. known.threshold.ensures.value }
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
            guarantee: 'total, never_panics, NoIo, 1 ≤ status (assuming Prim.Axiom.lem)',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: ['Prim.Axiom.lem'],
          },
          openGoals: [],
          diagnostics: [
            {
              severity: 'note',
              file: 'proofs/Lib.antt',
              line: 9,
              message: 'Verdict relies on authorized axiom: `Prim.Axiom.lem`',
            },
          ],
          stdout: '',
          returnStatus: 10,
          assembly: '',
          rawLog: 'axiom Prim.Axiom.lem\nrattle verdict: proved (1 axiom, exit status 10)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Unapproved AxiomChoice',
        kind: 'broken-proof',
        description: 'Using `Prim.Axiom.ac` when only `Prim.Axiom.lem` is allowed causes `rattle theorem` to refuse the crate.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

fn main() -> u8
    ensures { 1 ≤ result }
{
    10
}
`,
          },
          {
            path: 'proofs/Lib.antt',
            language: 'antt',
            content: `from RattleGenerated.Prelude use ThisTarget, ℕ, ◌≤◌
mod proofs ⦃this_target : ThisTarget⦄ where

from Prim.Axiom use ac
from Rattle.axioms_demo.crate.needs use main-needs

-- Attempts to sneak in Prim.Axiom.ac without --axiom Prim.Axiom.ac:
sneaky = ac

pub main {𝓁} : main-needs {𝓁}
main = record { returns = λ _. omega }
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
            guarantee: 'Refused unauthorized axiom `Prim.Axiom.ac`',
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
              line: 8,
              message: 'axiom `Prim.Axiom.ac` is not permitted by this build (only `Prim.Axiom.lem` was allowed)',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: unauthorized axiom `Prim.Axiom.ac`',
          verifiedByCi: false,
        },
      },
    ],
  },
  {
    slug: '20-threat-model',
    module: 'machine',
    title: 'The Verdict & Rattle’s Threat Model',
    summary: 'Understand exactly what a Rattle verdict proves end-to-end—and what remains in the Trusted Computing Base.',
    readingMinutes: 6,
    crateName: 'threat_model',
    markdown: `You have reached the end of **A Tour of Rattle**! Let's review what a final Rattle **Verdict** means—and where its boundaries lie.

### What a Proved \`#[total]\` Verdict Guarantees

1. **MIR Functional Correctness**: AnTT proved your \`main\` and every transitive Rattle dependency satisfy their contracts with no panics, no undefined behavior, and fair-scheduling termination.
2. **Verified Backend Refinement**: Rattle's backend theorem carries that MIR guarantee down to the **emitted x86-64 ELF executable bytes** on the formal model of x86-64 TSO and Linux.

### What Remains Trusted or Unmodeled (Read Before Relying on Any Proof!)

- **Frontend Elaboration**: Parsing and lowering surface \`.rt\` syntax to MIR is memory-safe, **not** formally proved correct—you must still audit \`specs/\` and \`main\`'s contract.
- **Resource Exhaustion**: Any verified binary is permitted to **abort cleanly** (\`SIGTRAP\`/\`SIGILL\`) on stack overflow, heap exhaustion, or runtime generic type-depth overflow.
- **Environment Assumptions**: Proofs assume hardware matches the x86-64 model, no debugger mutates memory, and the process does not open \`/proc/self/mem\`.
- **Research Preview Status**: Upstream Rattle (\`3237c1496\`) and AnTT have known soundness holes and are **not security-audited**.`,
    challengeTitle: 'Call Unconfined Code From a Total Main',
    challengePrompt:
      'Select "Unconfined Leak Rejected" to call an `#[unconfined]` helper inside a `#![total]` `main`. Rattle refuses the build because an unconfined function can perform arbitrary syscalls or loop forever.',
    files: [
      {
        path: 'src/main.rt',
        language: 'rattle',
        content: `#![total]

fn safe_add(a: usize, b: usize) -> usize
    requires { a + b < 2 ^ usize_bits }
    ensures { result ≡ a + b }
{
    a + b
}

#[derive(Drop)]
struct HalfWord {
    value: usize,
    ghost can_double: { 2 * value < 2 ^ usize_bits },
}

fn double(half: HalfWord) -> usize
    ensures { result ≡ 2 * half.value }
{
    safe_add(half.value, half.value)
}

pub const VERIFIED_OK: u8 = 6;

fn main() -> u8
    ensures { result ≡ types.VERIFIED_OK }
{
    let half = HalfWord { value: 21 };
    if double(half) == 42 { VERIFIED_OK } else { 0 }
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
        description: 'Portable across `usize_bits`, ghost-invariant checked, zero axioms, total NoIo verdict.',
        expectProveSuccess: true,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

fn safe_add(a: usize, b: usize) -> usize
    requires { a + b < 2 ^ usize_bits }
    ensures { result ≡ a + b }
{
    a + b
}

#[derive(Drop)]
struct HalfWord {
    value: usize,
    ghost can_double: { 2 * value < 2 ^ usize_bits },
}

fn double(half: HalfWord) -> usize
    ensures { result ≡ 2 * half.value }
{
    safe_add(half.value, half.value)
}

pub const VERIFIED_OK: u8 = 6;

fn main() -> u8
    ensures { result ≡ types.VERIFIED_OK }
{
    let half = HalfWord { value: 21 };
    if double(half) == 42 { VERIFIED_OK } else { 0 }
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
          durationMs: 3050,
          verdict: {
            status: 'proved',
            guarantee: 'total, never_panics, NoIo, status ≡ 6 (0 axioms)',
            total: true,
            neverPanics: true,
            ioPolicy: 'NoIo',
            axioms: [],
          },
          openGoals: [],
          diagnostics: [],
          stdout: '',
          returnStatus: 6,
          assembly: '',
          rawLog: 'rattle verdict: proved (0 axioms, exit status 6)',
          verifiedByCi: false,
        },
      },
      {
        id: 'broken',
        label: 'Unconfined Leak Rejected',
        kind: 'broken-code',
        description: 'Calling an `#[unconfined]` function from a confined `#![total]` `main` is rejected.',
        expectProveSuccess: false,
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: `#![total]

#[unconfined]
fn backdoor_effect() -> u8 {
    6
}

fn main() -> u8
    ensures { result ≡ 6 }
{
    // Rejected: confined total main cannot call #[unconfined]!
    backdoor_effect()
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
          durationMs: 900,
          verdict: {
            status: 'failed',
            guarantee: 'Confined `main` cannot call `#[unconfined]` callee',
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
              line: 12,
              message: 'confined function `main` cannot call `#[unconfined]` function `backdoor_effect`',
            },
          ],
          stdout: '',
          returnStatus: null,
          assembly: '',
          rawLog: 'error: unconfined call `backdoor_effect` inside total `main`',
          verifiedByCi: false,
        },
      },
    ],
  },
];

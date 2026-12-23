# x86-64 emulator for the browser compiler

This folder is the `emu` crate of [mikamika06/elf-in-browser](https://github.com/mikamika06/elf-in-browser) at commit `7bb2852` (MIT, see `LICENSE`). It runs a static x86-64 Linux executable inside WebAssembly. Tour of Rattle uses it to run the unmodified `rattle` compiler, and then the program that the compiler built.

Our changes:

- `src/emu/files.rs` gives the guest regular files, and zeroes pages that the guest drops with `madvise(MADV_DONTNEED)`.
- `src/emu.rs` sends system calls to that module first.
- `src/lib.rs` exports `eib_mount`, `eib_written_len` and `eib_written_ptr`.

The emulator is tested, but no proof covers it. Run its tests with `cargo test`. `pnpm build:toolchain` builds the WebAssembly module.

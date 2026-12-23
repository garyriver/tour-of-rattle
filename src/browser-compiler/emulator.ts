/** Runs one static x86-64 Linux executable inside the WebAssembly emulator of `emulator/`. */

interface EmulatorExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  __indirect_function_table: WebAssembly.Table;
  eib_alloc(length: number): number;
  eib_free(pointer: number, length: number): void;
  eib_boot(
    elf: number,
    elfLength: number,
    args: number,
    argsLength: number,
    memoryMb: number,
    columns: number,
    rows: number,
    flags: number,
  ): number;
  eib_mount(path: number, pathLength: number, id: number, size: number): void;
  eib_run(budget: number): number;
  eib_eof(): void;
  eib_wait_until(): number;
  eib_wait_input(): number;
  eib_exit_code(): number;
  eib_msg_ptr(): number;
  eib_msg_len(): number;
  eib_written_len(path: number, pathLength: number): number;
  eib_written_ptr(path: number, pathLength: number): number;
  eib_jit_fault: WebAssembly.ExportValue;
  eib_jit_cond: WebAssembly.ExportValue;
}

export interface GuestOptions {
  module: WebAssembly.Module;
  executable: Uint8Array<ArrayBuffer>;
  args: string[];
  files?: Map<string, Uint8Array>;
  /** A path that the guest writes, to return as `written`. */
  outputPath?: string;
  memoryMb: number;
  /** Translates hot guest code to WebAssembly. It helps long loops and slows short runs. */
  translate: boolean;
  timeLimitMs: number;
  outputLimitBytes: number;
}

export type GuestEnd = 'exited' | 'crashed' | 'time-limit' | 'output-limit';

export interface GuestResult {
  end: GuestEnd;
  exitCode: number | null;
  /** Why the guest crashed. */
  message: string;
  stdout: string;
  stderr: string;
  written: Uint8Array<ArrayBuffer> | null;
  durationMs: number;
}

const FORWARD_STDOUT_AND_STDERR = 2 | 4;
const NO_TRANSLATOR = 8;
const INSTRUCTIONS_PER_SLICE = 2e7;

const RUN_AGAIN = 0;
const WAITING = 1;
const EXITED = 2;

const encoder = new TextEncoder();

function joinText(chunks: Uint8Array[]): string {
  const decoder = new TextDecoder();
  return chunks.map((chunk) => decoder.decode(chunk, { stream: true })).join('') + decoder.decode();
}

export async function runGuest(options: GuestOptions): Promise<GuestResult> {
  const files = [...(options.files ?? [])];
  const stdout: Uint8Array[] = [];
  const stderr: Uint8Array[] = [];
  let outputBytes = 0;
  let translate = options.translate;

  // Pointers above 2 GiB arrive as negative numbers, hence `>>> 0`.
  const view = (pointer: number, length: number) =>
    new Uint8Array(exports.memory.buffer, pointer >>> 0, length);

  const imports = {
    env: {
      js_write(fd: number, pointer: number, length: number) {
        const room = options.outputLimitBytes - outputBytes;
        outputBytes += length;
        if (room > 0) {
          (fd === 1 ? stdout : stderr).push(view(pointer, Math.min(room, length)).slice());
        }
      },
      js_now: () => performance.now(),
      js_wall: () => Date.now(),
      js_random(pointer: number, length: number) {
        for (let done = 0; done < length; done += 65_536) {
          crypto.getRandomValues(view(pointer + done, Math.min(65_536, length - done)));
        }
      },
      js_read_file(id: number, offset: number, pointer: number, length: number) {
        view(pointer, length).set(files[id][1].subarray(offset, offset + length));
      },
      js_jit(pointer: number, length: number): number {
        if (!translate) return 0;
        try {
          const code = new WebAssembly.Module(view(pointer, length).slice());
          const region = new WebAssembly.Instance(code, {
            env: {
              memory: exports.memory,
              table: exports.__indirect_function_table,
              fault: exports.eib_jit_fault,
              cond: exports.eib_jit_cond,
            },
          });
          const index = exports.__indirect_function_table.grow(1);
          exports.__indirect_function_table.set(index, region.exports.f);
          return index;
        } catch {
          // The interpreter runs the same code, only slower.
          translate = false;
          return 0;
        }
      },
    },
  };

  const instance = await WebAssembly.instantiate(options.module, imports);
  const exports = instance.exports as EmulatorExports;

  const copyIn = (bytes: Uint8Array): [number, number] => {
    const pointer = exports.eib_alloc(bytes.length);
    view(pointer, bytes.length).set(bytes);
    return [pointer, bytes.length];
  };
  const message = () =>
    new TextDecoder().decode(view(exports.eib_msg_ptr(), exports.eib_msg_len()).slice());

  const [elf, elfLength] = copyIn(options.executable);
  const [args, argsLength] = copyIn(encoder.encode(`program\0${options.args.map((a) => `${a}\0`).join('')}\0`));
  const flags = FORWARD_STDOUT_AND_STDERR | (options.translate ? 0 : NO_TRANSLATOR);
  if (exports.eib_boot(elf, elfLength, args, argsLength, options.memoryMb, 160, 46, flags) !== 0) {
    throw new Error(message());
  }
  exports.eib_free(elf, elfLength);
  files.forEach(([path, bytes], id) => exports.eib_mount(...copyIn(encoder.encode(path)), id, bytes.length));

  const started = performance.now();
  let end: GuestEnd | null = null;
  let crash = '';
  while (end === null) {
    const status = exports.eib_run(INSTRUCTIONS_PER_SLICE);
    const now = performance.now();
    if (status === EXITED) {
      end = 'exited';
    } else if (status !== RUN_AGAIN && status !== WAITING) {
      end = 'crashed';
      crash = message();
    }
    if (outputBytes > options.outputLimitBytes) {
      end = 'output-limit';
    } else if (end === null && now - started > options.timeLimitMs) {
      end = 'time-limit';
    } else if (end === null && status === WAITING) {
      const until = exports.eib_wait_until();
      if (exports.eib_wait_input() !== 0) {
        exports.eib_eof();
      } else {
        const wait = until < 0 ? 50 : Math.min(50, Math.max(0, until - now));
        await new Promise((resolve) => setTimeout(resolve, wait));
      }
    }
  }

  let written: Uint8Array<ArrayBuffer> | null = null;
  if (options.outputPath && end === 'exited') {
    const path = copyIn(encoder.encode(options.outputPath));
    const length = exports.eib_written_len(...path);
    if (length >= 0) written = view(exports.eib_written_ptr(...path), length).slice();
  }

  return {
    end,
    exitCode: end === 'exited' ? exports.eib_exit_code() : null,
    message: crash,
    stdout: joinText(stdout),
    stderr: joinText(stderr),
    written,
    durationMs: performance.now() - started,
  };
}

import type { LessonFile } from '../types/tour.ts';
import { runGuest, type GuestResult } from './emulator.ts';
import type { Toolchain } from './toolchain.ts';

export interface CompileRequest {
  crateName: string;
  files: LessonFile[];
}

export interface CompileOutcome {
  build: GuestResult;
  /** `null` if the build gave no executable. */
  program: GuestResult | null;
  executable: Uint8Array<ArrayBuffer> | null;
}

export const COMPILE_TIME_LIMIT_MS = 60_000;
export const PROGRAM_TIME_LIMIT_MS = 10_000;

// The compiler's image takes 361 MiB of its own.
const COMPILER_MEMORY_MB = 640;
const PROGRAM_MEMORY_MB = 384;
const OUTPUT_LIMIT_BYTES = 256 * 1024;

const EXECUTABLE = '/out/program';

export function compilerArguments(toolchain: Toolchain, request: CompileRequest): string[] {
  const { libraryCrates, dependencies } = toolchain.manifest;
  const root = request.files.find((f) => f.path === 'src/main.rt' || f.path === 'src/main.rs');
  if (!root) throw new Error('The crate has no src/main.rt.');
  return [
    'build',
    '--unproved',
    '--crate-name',
    request.crateName,
    '--output',
    EXECUTABLE,
    '--library-crates',
    libraryCrates.join(','),
    '--threads',
    '1',
    ...libraryCrates.map((name) => `${name}=/library/${name}/${name}.rti`),
    `${request.crateName}=/crate/${root.path},${dependencies.join(',')}`,
  ];
}

/** Builds a crate with `rattle build --unproved`, then runs it. No proof is checked. */
export async function compileAndRun(
  toolchain: Toolchain,
  request: CompileRequest,
  onProgramStart: () => void = () => {},
): Promise<CompileOutcome> {
  const encoder = new TextEncoder();
  const files = new Map<string, Uint8Array>();
  for (const [path, bytes] of toolchain.library) files.set(`/library/${path}`, bytes);
  for (const { path, content } of request.files) files.set(`/crate/${path}`, encoder.encode(content));

  const build = await runGuest({
    module: toolchain.emulator,
    executable: toolchain.compiler,
    args: compilerArguments(toolchain, request),
    files,
    outputPath: EXECUTABLE,
    memoryMb: COMPILER_MEMORY_MB,
    translate: false,
    timeLimitMs: COMPILE_TIME_LIMIT_MS,
    outputLimitBytes: OUTPUT_LIMIT_BYTES,
  });
  const executable = build.exitCode === 0 ? build.written : null;
  if (!executable) return { build, program: null, executable: null };

  onProgramStart();
  const program = await runGuest({
    module: toolchain.emulator,
    executable,
    args: [],
    memoryMb: PROGRAM_MEMORY_MB,
    translate: true,
    timeLimitMs: PROGRAM_TIME_LIMIT_MS,
    outputLimitBytes: OUTPUT_LIMIT_BYTES,
  });
  return { build, program, executable };
}

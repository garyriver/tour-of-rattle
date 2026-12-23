/**
 * Compiles and runs every lesson with the packed browser toolchain, under Node, and compares the
 * output and the exit status with the snapshots that native Rattle gave in CI.
 */
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { compileAndRun } from '../src/browser-compiler/compile.ts';
import {
  decompress,
  unpackLibrary,
  type PackedFile,
  type Toolchain,
  type ToolchainManifest,
} from '../src/browser-compiler/toolchain.ts';
import type { LessonVariant, VerificationSnapshot } from '../src/types/tour.ts';

const root = process.cwd();
const toolchainDir = join(root, 'public', 'toolchain');
const readJson = <T>(...path: string[]) => JSON.parse(readFileSync(join(root, ...path), 'utf8')) as T;

async function unpack({ file, sha256 }: PackedFile): Promise<Uint8Array<ArrayBuffer>> {
  const bytes = new Uint8Array(readFileSync(join(toolchainDir, file)));
  if (createHash('sha256').update(bytes).digest('hex') !== sha256) {
    throw new Error(`${file} does not match the manifest.`);
  }
  return decompress(bytes);
}

const manifest = readJson<ToolchainManifest>('public', 'toolchain', 'manifest.json');
const toolchain: Toolchain = {
  manifest,
  emulator: await WebAssembly.compile(await unpack(manifest.emulator)),
  compiler: await unpack(manifest.compiler),
  library: unpackLibrary(manifest, await unpack(manifest.library)),
};

let failures = 0;
function report(ok: boolean, text: string): void {
  if (!ok) failures += 1;
  console.log(`[${ok ? 'OK' : 'FAIL'}] ${text}`);
}

const { modules } = readJson<{ modules: Array<{ lessons: string[] }> }>('content', 'modules.json');
for (const slug of modules.flatMap((m) => m.lessons)) {
  const { crateName } = readJson<{ crateName: string }>('content', 'lessons', slug, 'meta.json');
  const variants = readJson<LessonVariant[]>('content', 'lessons', slug, 'variants.json');
  const snapshots = readJson<Record<string, VerificationSnapshot>>('content', 'snapshots', `${slug}.json`);
  const { files } = variants.find((v) => v.id === 'verified')!;
  const { build, program } = await compileAndRun(toolchain, { crateName, files });
  const expected = snapshots.verified;
  const same = program?.stdout === expected.stdout && program.exitCode === expected.returnStatus;
  report(
    same,
    `${slug}: compile ${build.durationMs.toFixed(0)} ms, exit status ${program?.exitCode} (expected ${expected.returnStatus})`,
  );
  if (!same) console.log(build.stderr, build.message, program);
}

const single = (content: string) => ({
  crateName: 'probe',
  files: [{ path: 'src/main.rt', language: 'rattle' as const, content }],
});
const dialect = '#![dialect(Rust)]\n';

const refused = await compileAndRun(toolchain, single(`${dialect}fn main() { let x: u32 = "text"; }\n`));
report(
  refused.program === null && refused.build.stderr.includes('expected `u32`'),
  'a type error gives a compiler message and no program',
);

const endless = await compileAndRun(toolchain, single(`${dialect}fn main() { loop {} }\n`));
report(endless.program?.end === 'time-limit', `an endless loop ends at the time limit (${endless.program?.end})`);

const chatty = await compileAndRun(
  toolchain,
  single(`${dialect}fn main() { loop { println!("again and again"); } }\n`),
);
report(chatty.program?.end === 'output-limit', `endless output ends at the output limit (${chatty.program?.end})`);

if (failures > 0) {
  console.error(`\n${failures} browser compiler checks failed.`);
  process.exit(1);
}
console.log('\nThe browser compiler agrees with native Rattle on every lesson.');

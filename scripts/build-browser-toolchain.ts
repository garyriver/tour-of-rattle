/**
 * Packs the Rattle compiler, its library and the emulator into public/toolchain/ for the browser.
 * It needs RATTLE_HOME (or ~/.rattle) and cargo with the wasm32-unknown-unknown target.
 */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';
import type { PackedFile, ToolchainManifest } from '../src/browser-compiler/toolchain.ts';

/** The files of a library crate that an unproved build reads. */
const LIBRARY_FILES = ['rti', 'rtc', 'rts', 'rtg'];
const COMPILER_SHA256 = 'f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0';
const LARGEST_FILE_BYTES = 95_000_000;

const root = process.cwd();
const home = process.env.RATTLE_HOME ?? join(homedir(), '.rattle');
const outDir = join(root, 'public', 'toolchain');

const sha256 = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');

function pack(name: string, content: Uint8Array): PackedFile {
  const bytes = gzipSync(content, { level: 9 });
  if (bytes.length > LARGEST_FILE_BYTES) throw new Error(`${name} is too large for GitHub Pages.`);
  const hash = sha256(bytes);
  // Not `.gz`: some servers would then decompress it on the way, and its hash would not match.
  const file = `${name}.${hash.slice(0, 16)}.bin`;
  writeFileSync(join(outDir, file), bytes);
  return { file, sha256: hash, bytes: bytes.length };
}

const layout = Object.fromEntries(
  readFileSync(join(home, 'toolchain', 'steps', 'layout'), 'utf8')
    .trim()
    .split('\n')
    .map((line) => line.split('=') as [string, string]),
);
const libraryCrates = layout.LIBRARY.split(',');

const compiler = readFileSync(join(home, 'bin', 'rattle'));
if (sha256(compiler) !== COMPILER_SHA256) {
  throw new Error(`${home}/bin/rattle is not the pinned compiler 3237c1496.`);
}

const entries: Array<[string, number]> = [];
const contents: Buffer[] = [];
for (const crate of libraryCrates) {
  for (const extension of LIBRARY_FILES) {
    const path = `${crate}/${crate}.${extension}`;
    const source = join(home, 'toolchain', 'root', layout.BIN, 'library', path);
    if (!existsSync(source)) continue;
    const content = readFileSync(source);
    entries.push([path, content.length]);
    contents.push(content);
  }
}

const features = '+simd128,+bulk-memory,+nontrapping-fptoint,+sign-ext,+mutable-globals';
execFileSync('cargo', ['build', '--release', '--locked', '--lib', '--target', 'wasm32-unknown-unknown'], {
  cwd: join(root, 'emulator'),
  stdio: 'inherit',
  env: {
    ...process.env,
    RUSTFLAGS: `-C target-feature=${features} -C link-arg=--export-table -C link-arg=--growable-table`,
  },
});
const emulator = readFileSync(
  join(root, 'emulator/target/wasm32-unknown-unknown/release/elfemu.wasm'),
);

rmSync(outDir, { recursive: true, force: true });
mkdirSync(outDir, { recursive: true });
// The site distributes these files, so their notices go with them.
const licenses = join(outDir, 'licenses');
for (const name of ['LICENSE', 'NOTICE', 'notices']) {
  cpSync(join(home, name), join(licenses, 'rattle', name), { recursive: true });
}
cpSync(join(root, 'emulator', 'LICENSE'), join(licenses, 'emulator', 'LICENSE'));

const manifest: ToolchainManifest = {
  upstreamCommit: readFileSync(join(home, 'UPSTREAM_COMMIT'), 'utf8').trim(),
  emulator: pack('emulator', emulator),
  compiler: { ...pack('rattle', compiler), executableSha256: COMPILER_SHA256 },
  library: { ...pack('library', Buffer.concat(contents)), entries },
  libraryCrates,
  dependencies: layout.DEPS.split(','),
};
writeFileSync(join(outDir, 'manifest.json'), JSON.stringify(manifest) + '\n');

for (const { file, bytes } of [manifest.emulator, manifest.compiler, manifest.library]) {
  console.log(`${(bytes / 1e6).toFixed(1).padStart(6)} MB  ${file}`);
}

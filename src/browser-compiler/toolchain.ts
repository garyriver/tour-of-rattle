/** Downloads, checks and caches the files that `scripts/build-browser-toolchain.ts` packs. */

export interface PackedFile {
  /** The name holds the start of the hash, so a cached file never goes stale. */
  file: string;
  /** The hash and the size of the compressed file. */
  sha256: string;
  bytes: number;
}

export interface ToolchainManifest {
  upstreamCommit: string;
  emulator: PackedFile;
  compiler: PackedFile & { executableSha256: string };
  library: PackedFile & { entries: Array<[path: string, bytes: number]> };
  /** The library's crates in link order, and those that a program can name. */
  libraryCrates: string[];
  dependencies: string[];
}

export interface Toolchain {
  manifest: ToolchainManifest;
  emulator: WebAssembly.Module;
  compiler: Uint8Array<ArrayBuffer>;
  library: Map<string, Uint8Array>;
}

export const CACHE_NAME = 'tour-of-rattle-toolchain';

export function downloadBytes(manifest: ToolchainManifest): number {
  return manifest.emulator.bytes + manifest.compiler.bytes + manifest.library.bytes;
}

async function sha256(bytes: Uint8Array<ArrayBuffer>): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  return Array.from(digest, (byte) => byte.toString(16).padStart(2, '0')).join('');
}

export async function decompress(bytes: Uint8Array<ArrayBuffer>): Promise<Uint8Array<ArrayBuffer>> {
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

export function unpackLibrary(
  manifest: ToolchainManifest,
  packed: Uint8Array,
): Map<string, Uint8Array> {
  const files = new Map<string, Uint8Array>();
  let offset = 0;
  for (const [path, bytes] of manifest.library.entries) {
    files.set(path, packed.subarray(offset, offset + bytes));
    offset += bytes;
  }
  if (offset !== packed.length) throw new Error('The library file does not match its manifest.');
  return files;
}

async function openCache(): Promise<Cache | null> {
  try {
    return await caches.open(CACHE_NAME);
  } catch {
    // Private windows and old browsers can refuse. The page then downloads again next time.
    return null;
  }
}

async function download(url: string, onBytes: (bytes: number) => void): Promise<Uint8Array<ArrayBuffer>> {
  const response = await fetch(url);
  if (!response.ok || !response.body) throw new Error(`Download failed: HTTP ${response.status} for ${url}`);
  const chunks: Uint8Array<ArrayBuffer>[] = [];
  const reader = response.body.getReader();
  for (let next = await reader.read(); !next.done; next = await reader.read()) {
    chunks.push(next.value as Uint8Array<ArrayBuffer>);
    onBytes(next.value.length);
  }
  return new Uint8Array(await new Blob(chunks).arrayBuffer());
}

async function fetchPacked(
  baseUrl: string,
  packed: PackedFile,
  cache: Cache | null,
  onBytes: (bytes: number) => void,
): Promise<Uint8Array<ArrayBuffer>> {
  const url = baseUrl + packed.file;
  const hit = await cache?.match(url);
  if (hit) {
    const bytes = new Uint8Array(await hit.arrayBuffer());
    if ((await sha256(bytes)) === packed.sha256) {
      onBytes(bytes.length);
      return bytes;
    }
    await cache?.delete(url);
  }
  const bytes = await download(url, onBytes);
  if ((await sha256(bytes)) !== packed.sha256) {
    throw new Error(`The checksum of ${packed.file} is wrong. Reload the page and try again.`);
  }
  try {
    await cache?.put(url, new Response(bytes));
  } catch {
    // No room to keep it. This run still works.
  }
  return bytes;
}

async function dropOldFiles(baseUrl: string, manifest: ToolchainManifest, cache: Cache | null): Promise<void> {
  const current = [manifest.emulator, manifest.compiler, manifest.library].map(
    ({ file }) => new URL(baseUrl + file, location.href).href,
  );
  for (const request of (await cache?.keys()) ?? []) {
    if (!current.includes(request.url)) await cache?.delete(request);
  }
}

export async function loadToolchain(
  baseUrl: string,
  manifest: ToolchainManifest,
  onProgress: (loadedBytes: number, totalBytes: number) => void,
): Promise<Toolchain> {
  const cache = await openCache();
  await dropOldFiles(baseUrl, manifest, cache).catch(() => {});

  const total = downloadBytes(manifest);
  let loaded = 0;
  const onBytes = (bytes: number) => {
    loaded += bytes;
    onProgress(loaded, total);
  };
  const [emulator, compiler, library] = await Promise.all(
    [manifest.emulator, manifest.compiler, manifest.library].map(async (packed) =>
      decompress(await fetchPacked(baseUrl, packed, cache, onBytes)),
    ),
  );
  return {
    manifest,
    emulator: await WebAssembly.compile(emulator),
    compiler,
    library: unpackLibrary(manifest, library),
  };
}

// @vitest-environment node
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createHash } from 'node:crypto';
import { gzipSync } from 'node:zlib';
import {
  downloadBytes,
  loadToolchain,
  unpackLibrary,
  type PackedFile,
  type ToolchainManifest,
} from '../src/browser-compiler/toolchain.ts';

const BASE = 'https://tour.example/toolchain/';
// The smallest valid WebAssembly module.
const EMULATOR = new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

let served: Map<string, Uint8Array>;
let cached: Map<string, Uint8Array>;
let fetched: string[];

function pack(name: string, content: Uint8Array): PackedFile {
  const bytes = gzipSync(content);
  served.set(BASE + name, bytes);
  return { file: name, sha256: createHash('sha256').update(bytes).digest('hex'), bytes: bytes.length };
}

function buildManifest(): ToolchainManifest {
  return {
    upstreamCommit: 'test',
    emulator: pack('emulator.bin', EMULATOR),
    compiler: { ...pack('rattle.bin', new Uint8Array([1, 2, 3])), executableSha256: '' },
    library: {
      ...pack('library.bin', new Uint8Array([4, 5, 6])),
      entries: [
        ['core/core.rti', 1],
        ['std/std.rti', 2],
      ],
    },
    libraryCrates: ['core', 'std'],
    dependencies: ['core', 'std'],
  };
}

beforeEach(() => {
  served = new Map();
  cached = new Map();
  fetched = [];
  vi.stubGlobal('location', { href: 'https://tour.example/' });
  vi.stubGlobal('fetch', async (url: string) => {
    fetched.push(url);
    const bytes = served.get(url);
    return bytes ? new Response(bytes as BodyInit) : new Response('', { status: 404 });
  });
  vi.stubGlobal('caches', {
    open: async () => ({
      match: async (url: string) => {
        const bytes = cached.get(url);
        return bytes && new Response(bytes as BodyInit);
      },
      put: async (url: string, response: Response) => {
        cached.set(url, new Uint8Array(await response.arrayBuffer()));
      },
      delete: async (key: string | { url: string }) => cached.delete(typeof key === 'string' ? key : key.url),
      keys: async () => [...cached.keys()].map((url) => ({ url })),
    }),
  });
});

afterEach(() => vi.unstubAllGlobals());

describe('Browser toolchain download', () => {
  it('unpacks the files, reports progress, and uses the cache the second time', async () => {
    const manifest = buildManifest();
    cached.set(`${BASE}rattle.old.bin`, new Uint8Array([9]));
    const progress: number[] = [];

    const toolchain = await loadToolchain(BASE, manifest, (loaded) => progress.push(loaded));
    expect([...toolchain.compiler]).toEqual([1, 2, 3]);
    expect([...toolchain.library.get('std/std.rti')!]).toEqual([5, 6]);
    expect(progress.at(-1)).toBe(downloadBytes(manifest));
    expect(fetched).toHaveLength(3);
    expect(cached.has(`${BASE}rattle.old.bin`)).toBe(false);

    await loadToolchain(BASE, manifest, () => {});
    expect(fetched).toHaveLength(3);
  });

  it('reports a failed download', async () => {
    const manifest = buildManifest();
    served.delete(`${BASE}rattle.bin`);
    await expect(loadToolchain(BASE, manifest, () => {})).rejects.toThrow('HTTP 404');
  });

  it('refuses and does not cache a file with a wrong checksum', async () => {
    const manifest = buildManifest();
    served.set(`${BASE}rattle.bin`, gzipSync(new Uint8Array([6, 6, 6])));
    await expect(loadToolchain(BASE, manifest, () => {})).rejects.toThrow('checksum of rattle.bin');
    expect(cached.has(`${BASE}rattle.bin`)).toBe(false);
  });

  it('downloads again if the cached copy is damaged', async () => {
    const manifest = buildManifest();
    cached.set(`${BASE}rattle.bin`, new Uint8Array([0]));
    const toolchain = await loadToolchain(BASE, manifest, () => {});
    expect([...toolchain.compiler]).toEqual([1, 2, 3]);
  });

  it('refuses a library that does not match its manifest', () => {
    expect(() => unpackLibrary(buildManifest(), new Uint8Array(5))).toThrow('does not match');
  });
});

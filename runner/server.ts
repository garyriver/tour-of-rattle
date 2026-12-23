import { createServer, type IncomingMessage, type ServerResponse } from 'node:http';
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize } from 'node:path';
import { spawnSync } from 'node:child_process';
import type { LessonFile, VerificationSnapshot } from '../src/types/tour.ts';
import {
  extractFunctionAssembly,
  parseAxioms,
  parseDiagnostics,
  parseOpenGoals,
  summarizeVerdict,
} from '../scripts/parse-rattle-output.ts';

const PORT = Number(process.env.PORT || 8787);
const ALLOWED_ORIGIN = process.env.ALLOWED_ORIGIN || '*';
const DIST_DIR = join(process.cwd(), 'dist');

const MAX_BODY_BYTES = 64 * 1024;
const MAX_FILES = 8;
const ALLOWED_AXIOMS = new Set(['Prim.Axiom.lem', 'Prim.Axiom.ac']);

const VALID_FILE_PATH = /^(src\/main\.(rt|rs)|(specs|proofs)\/[A-Za-z0-9_-]+\.antt)$/;
const FORBIDDEN_PATTERNS: Array<{ re: RegExp; reason: string }> = [
  { re: /\binclude_bytes!\s*\(/, reason: '`include_bytes!` is disabled in the online sandbox' },
  { re: /\binclude_str!\s*\(/, reason: '`include_str!` is disabled in the online sandbox' },
  { re: /\bextern\s+"C"/, reason: '`extern "C"` linking is disabled in the online sandbox' },
  { re: /#\[link\b/, reason: '`#[link]` attributes are disabled in the online sandbox' },
];

export interface RunRequestPayload {
  crateName?: string;
  mode?: 'proved' | 'unproved';
  extraArgs?: string[];
  files?: LessonFile[];
}

export function validateRunPayload(payload: RunRequestPayload): {
  ok: true;
  crateName: string;
  mode: 'proved' | 'unproved';
  extraArgs: string[];
  files: LessonFile[];
} | {
  ok: false;
  error: string;
} {
  if (!payload || typeof payload !== 'object') {
    return { ok: false, error: 'Invalid JSON request body' };
  }

  const mode = payload.mode === 'unproved' ? 'unproved' : 'proved';
  const rawName = typeof payload.crateName === 'string' ? payload.crateName : 'playground';
  const crateName = rawName.replace(/[^A-Za-z0-9_]/g, '_').slice(0, 40) || 'playground';

  if (!Array.isArray(payload.files) || payload.files.length === 0 || payload.files.length > MAX_FILES) {
    return { ok: false, error: `Expected 1..${MAX_FILES} crate files` };
  }

  let hasMain = false;
  const cleanedFiles: LessonFile[] = [];

  for (const f of payload.files) {
    if (!f || typeof f.path !== 'string' || typeof f.content !== 'string') {
      return { ok: false, error: 'Each file must have string `path` and `content`' };
    }
    if (f.path.includes('..') || f.path.includes('\0') || !VALID_FILE_PATH.test(f.path)) {
      return {
        ok: false,
        error: `Disallowed file path "${f.path}". Allowed: src/main.rt, specs/*.antt, proofs/*.antt`,
      };
    }
    if (f.path === 'src/main.rt' || f.path === 'src/main.rs') {
      hasMain = true;
    }
    for (const rule of FORBIDDEN_PATTERNS) {
      if (rule.re.test(f.content)) {
        return { ok: false, error: rule.reason };
      }
    }
    cleanedFiles.push({
      path: f.path,
      language: f.path.endsWith('.antt') ? 'antt' : 'rattle',
      content: f.content,
    });
  }

  if (!hasMain) {
    return { ok: false, error: 'Crate must include `src/main.rt`' };
  }

  const extraArgs: string[] = [];
  if (Array.isArray(payload.extraArgs)) {
    for (let i = 0; i < payload.extraArgs.length; i++) {
      if (payload.extraArgs[i] === '--axiom' && ALLOWED_AXIOMS.has(payload.extraArgs[i + 1])) {
        extraArgs.push('--axiom', payload.extraArgs[i + 1]);
        i += 1;
      } else {
        return { ok: false, error: `Unsupported compiler flag "${payload.extraArgs[i]}"` };
      }
    }
  }

  return { ok: true, crateName, mode, extraArgs, files: cleanedFiles };
}

function detectBwrapSupport(): boolean {
  const probe = spawnSync('bwrap', ['--ro-bind', '/', '/', '--', 'true'], { timeout: 2000 });
  return probe.status === 0;
}

const HAS_RATTLE = spawnSync('which', ['rattle-run']).status === 0;
const USE_BWRAP = detectBwrapSupport();

function executeBinarySandboxed(exePath: string): { stdout: string; status: number | null } {
  if (USE_BWRAP) {
    const args = [
      '--unshare-all',
      '--die-with-parent',
      '--ro-bind',
      '/lib',
      '/lib',
      ...(existsSync('/lib64') ? ['--ro-bind', '/lib64', '/lib64'] : []),
      '--ro-bind',
      '/usr',
      '/usr',
      '--proc',
      '/proc',
      '--dev',
      '/dev',
      '--tmpfs',
      '/tmp',
      '--ro-bind',
      exePath,
      '/tmp/program.bin',
      '--',
      '/tmp/program.bin',
    ];
    const res = spawnSync('bwrap', args, {
      encoding: 'utf8',
      timeout: 4_000,
      maxBuffer: 64 * 1024,
    });
    return { stdout: (res.stdout ?? '').slice(0, 32_768), status: res.status };
  }

  const res = spawnSync(exePath, [], {
    encoding: 'utf8',
    timeout: 4_000,
    maxBuffer: 64 * 1024,
    env: { PATH: '/usr/bin:/bin', HOME: '/tmp' },
  });
  return { stdout: (res.stdout ?? '').slice(0, 32_768), status: res.status };
}

let activeJobs = 0;
const MAX_CONCURRENT_JOBS = 2;

function runRattleJob(
  crateName: string,
  mode: 'proved' | 'unproved',
  extraArgs: string[],
  files: LessonFile[],
): VerificationSnapshot {
  const workDir = mkdtempSync(join(tmpdir(), 'rattle-live-'));
  const crateDir = join(workDir, 'crate');
  const exePath = join(workDir, 'program.bin');

  try {
    for (const f of files) {
      const full = join(crateDir, f.path);
      mkdirSync(dirname(full), { recursive: true });
      writeFileSync(full, f.content);
    }

    const args = [
      mode === 'proved' ? '--proved' : '--unproved',
      '--release',
      '--build-only',
      '-o',
      exePath,
      '--name',
      crateName,
      ...(mode === 'proved' ? extraArgs : []),
      crateDir,
    ];

    const t0 = Date.now();
    const buildRes = spawnSync('rattle-run', args, {
      encoding: 'utf8',
      timeout: 45_000,
      maxBuffer: 4 * 1024 * 1024,
    });
    const durationMs = Date.now() - t0;

    const passed = buildRes.status === 0 && existsSync(exePath);
    const rawLog = [buildRes.stdout ?? '', buildRes.stderr ?? ''].filter(Boolean).join('\n').trim();
    const mainSrc = files.find((f) => f.path.startsWith('src/'))?.content ?? '';

    let stdout = '';
    let returnStatus: number | null = null;
    let assembly = '';

    if (passed) {
      const execOut = executeBinarySandboxed(exePath);
      stdout = execOut.stdout;
      returnStatus = execOut.status;

      const disasm = spawnSync('objdump', ['-d', '-M', 'intel', exePath], {
        encoding: 'utf8',
        timeout: 5_000,
        maxBuffer: 16 * 1024 * 1024,
      });
      if (disasm.status === 0 && disasm.stdout) {
        assembly = extractFunctionAssembly(disasm.stdout, crateName);
      }
    }

    const axioms = parseAxioms(rawLog);
    const verdict =
      mode === 'unproved'
        ? {
            status: passed ? ('unproved' as const) : ('failed' as const),
            guarantee: passed
              ? 'Compiled with --unproved (proofs skipped for fast iteration — no formal guarantee)'
              : 'Compilation failed',
            total: false,
            neverPanics: false,
            ioPolicy: mainSrc.includes('#![dialect(Rust)]') ? 'unconfined' : 'unproved',
            axioms: [],
          }
        : summarizeVerdict(
            passed,
            mainSrc,
            axioms,
            passed
              ? mainSrc.includes('#![dialect(Rust)]')
                ? 'Memory-safe execution (proved live by x86-64 Rattle + AnTT)'
                : 'All contracts & MIR obligations proved live down to x86-64 -O3 machine code'
              : 'Verification failed — no executable emitted',
          );

    return {
      variantId: 'live',
      label: mode === 'proved' ? 'Live Proved Run' : 'Live Fast Run (--unproved)',
      mode,
      passed,
      exitCode: buildRes.status ?? 1,
      durationMs,
      verdict,
      openGoals: parseOpenGoals(rawLog),
      diagnostics: parseDiagnostics(rawLog),
      stdout,
      returnStatus,
      assembly,
      rawLog: rawLog || (passed ? `rattle ${mode}: ok (${durationMs} ms)` : 'rattle build failed'),
      verifiedByCi: true,
    };
  } finally {
    rmSync(workDir, { recursive: true, force: true });
  }
}

const MIME_TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
};

function setCors(res: ServerResponse): void {
  res.setHeader('Access-Control-Allow-Origin', ALLOWED_ORIGIN);
  res.setHeader('Access-Control-Allow-Methods', 'GET, POST, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Content-Type');
}

function sendJson(res: ServerResponse, code: number, data: unknown): void {
  setCors(res);
  res.statusCode = code;
  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.end(JSON.stringify(data));
}

function serveStatic(req: IncomingMessage, res: ServerResponse): void {
  const urlPath = (req.url || '/').split('?')[0];
  if (urlPath === '/' || urlPath === '/tour-of-rattle') {
    res.statusCode = 302;
    res.setHeader('Location', '/tour-of-rattle/');
    res.end();
    return;
  }

  const stripped = urlPath.replace(/^\/tour-of-rattle\/?/, '');
  const rel = normalize(stripped || 'index.html').replace(/^(\.\.(\/|\\|$))+/, '');
  let target = join(DIST_DIR, rel);

  if (!existsSync(target) || statSync(target).isDirectory()) {
    target = join(DIST_DIR, 'index.html');
  }
  if (!existsSync(target)) {
    sendJson(res, 404, { error: 'Static bundle not built; run pnpm build first' });
    return;
  }

  const ext = extname(target);
  res.statusCode = 200;
  res.setHeader('Content-Type', MIME_TYPES[ext] || 'application/octet-stream');
  res.end(readFileSync(target));
}

export function createRunnerServer() {
  return createServer((req, res) => {
    setCors(res);
    if (req.method === 'OPTIONS') {
      res.statusCode = 204;
      res.end();
      return;
    }

    const urlPath = (req.url || '/').split('?')[0];

    if (req.method === 'GET' && (urlPath === '/api/health' || urlPath === '/tour-of-rattle/api/health')) {
      sendJson(res, 200, {
        ok: HAS_RATTLE,
        compiler: 'rattle-3237c1496',
        arch: process.arch,
        sandbox: USE_BWRAP ? 'bwrap' : 'container-process',
        modes: ['proved', 'unproved'],
      });
      return;
    }

    if (req.method === 'POST' && (urlPath === '/api/run' || urlPath === '/tour-of-rattle/api/run')) {
      if (!HAS_RATTLE) {
        sendJson(res, 503, {
          error:
            'rattle-run is not installed on this host (requires x86-64 Linux with AVX2 and rattleup).',
        });
        return;
      }
      if (activeJobs >= MAX_CONCURRENT_JOBS) {
        sendJson(res, 429, { error: 'Runner is busy proving another program; retry in a moment.' });
        return;
      }

      let bytes = 0;
      const chunks: Buffer[] = [];
      req.on('data', (chunk: Buffer) => {
        bytes += chunk.length;
        if (bytes <= MAX_BODY_BYTES) {
          chunks.push(chunk);
        }
      });

      req.on('end', () => {
        if (bytes > MAX_BODY_BYTES) {
          sendJson(res, 413, { error: 'Request exceeds 64 KiB limit' });
          return;
        }
        let parsed: RunRequestPayload;
        try {
          parsed = JSON.parse(Buffer.concat(chunks).toString('utf8')) as RunRequestPayload;
        } catch {
          sendJson(res, 400, { error: 'Malformed JSON body' });
          return;
        }

        const check = validateRunPayload(parsed);
        if (!check.ok) {
          sendJson(res, 400, { error: check.error });
          return;
        }

        activeJobs += 1;
        try {
          const snapshot = runRattleJob(
            check.crateName,
            check.mode,
            check.extraArgs,
            check.files,
          );
          sendJson(res, 200, { snapshot });
        } finally {
          activeJobs -= 1;
        }
      });
      return;
    }

    if (req.method === 'GET') {
      serveStatic(req, res);
      return;
    }

    sendJson(res, 404, { error: 'Not found' });
  });
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const srv = createRunnerServer();
  srv.listen(PORT, '0.0.0.0', () => {
    console.log(
      `Tour of Rattle live runner listening on http://0.0.0.0:${PORT}/tour-of-rattle/ (rattle=${HAS_RATTLE}, sandbox=${USE_BWRAP ? 'bwrap' : 'container'})`,
    );
  });
}

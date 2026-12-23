import type { LessonFile, TourLesson, VerificationSnapshot } from '../types/tour.ts';
import type { BrowserBuildState } from './browserCompiler.ts';

export interface RunExecutionResult {
  matchedPresetId: string | null;
  isCustomEdit: boolean;
  isLiveResult: boolean;
  /** Set only for a build in the browser, which never checks a proof. */
  browserBuild?: BrowserBuildState;
  changedFiles: string[];
  snapshot: VerificationSnapshot;
  cliCommand: string;
}

export interface RunnerStatus {
  connected: boolean;
  baseUrl: string | null;
  compiler?: string;
  sandbox?: string;
}

function normalizeText(text: string): string {
  return text
    .replace(/\r\n/g, '\n')
    .split('\n')
    .map((l) => l.trimEnd())
    .join('\n')
    .trim();
}

function filesEqual(a: LessonFile[], b: LessonFile[]): boolean {
  if (a.length !== b.length) return false;
  const mapA = new Map(a.map((f) => [f.path, normalizeText(f.content)]));
  for (const fb of b) {
    if (mapA.get(fb.path) !== normalizeText(fb.content)) {
      return false;
    }
  }
  return true;
}

export function buildLocalCliCommand(lesson: TourLesson): string {
  const extra = lesson.extraArgs.length > 0 ? ` ${lesson.extraArgs.join(' ')}` : '';
  return `rattle-run --proved --release --name ${lesson.crateName}${extra} content/lessons/${lesson.slug}/crate`;
}

export async function checkRunnerEndpoint(baseUrl: string): Promise<RunnerStatus> {
  const clean = baseUrl.trim().replace(/\/+$/, '');
  const endpoint = clean ? `${clean}/api/health` : `${import.meta.env.BASE_URL || '/'}api/health`;
  try {
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), 2500);
    const res = await fetch(endpoint, { signal: ctrl.signal });
    clearTimeout(timer);
    if (!res.ok) return { connected: false, baseUrl: null };
    const data = (await res.json()) as {
      ok?: boolean;
      compiler?: string;
      sandbox?: string;
    };
    if (!data.ok) return { connected: false, baseUrl: null };
    return {
      connected: true,
      baseUrl: clean,
      compiler: data.compiler,
      sandbox: data.sandbox,
    };
  } catch {
    return { connected: false, baseUrl: null };
  }
}

export async function discoverRunner(storedUrl: string): Promise<RunnerStatus> {
  const candidates: string[] = [];
  if (storedUrl) candidates.push(storedUrl);
  const envUrl = (import.meta.env.VITE_RUNNER_URL as string | undefined)?.trim();
  if (envUrl) candidates.push(envUrl);
  // Probe same-origin (works automatically inside GitHub Codespaces and Docker container)
  if (typeof window !== 'undefined' && !window.location.hostname.endsWith('github.io')) {
    candidates.push('');
  }
  // Also probe local Docker container on 127.0.0.1:8787 if user ran `docker run -p 8787:8787 ...`
  candidates.push('http://127.0.0.1:8787');

  for (const candidate of candidates) {
    const status = await checkRunnerEndpoint(candidate);
    if (status.connected) return status;
  }
  return { connected: false, baseUrl: null };
}

export function runWorkspace(lesson: TourLesson, currentFiles: LessonFile[]): RunExecutionResult {
  const cliCommand = buildLocalCliCommand(lesson);

  for (const variant of lesson.variants) {
    if (filesEqual(currentFiles, variant.files)) {
      const snap = lesson.snapshots[variant.id];
      if (snap) {
        return {
          matchedPresetId: variant.id,
          isCustomEdit: false,
          isLiveResult: false,
          changedFiles: [],
          snapshot: snap,
          cliCommand,
        };
      }
    }
  }

  const baseMap = new Map(lesson.files.map((f) => [f.path, normalizeText(f.content)]));
  const changedFiles = currentFiles
    .filter((f) => baseMap.get(f.path) !== normalizeText(f.content))
    .map((f) => f.path);

  return {
    matchedPresetId: null,
    isCustomEdit: true,
    isLiveResult: false,
    changedFiles,
    snapshot: {
      variantId: 'custom',
      label: 'Custom Edit',
      mode: 'proved',
      passed: false,
      exitCode: 2,
      durationMs: 0,
      verdict: {
        status: 'unproved',
        guarantee:
          'Static GitHub Pages has no x86-64 compiler server attached yet. Launch in GitHub Codespaces (1 click) or connect a local Docker runner to compile and prove custom edits live.',
      total: false,
        neverPanics: false,
        ioPolicy: 'NoIo',
        axioms: [],
      },
      openGoals: [],
      diagnostics: changedFiles.map((file) => ({
        severity: 'note' as const,
        file,
        line: 1,
        message:
          'Custom edit detected. Connect a Live x86-64 Runner (top bar) to prove and execute edited code in the browser.',
      })),
      stdout: '',
      returnStatus: null,
      assembly: '',
      rawLog: `# Custom edit in: ${changedFiles.join(', ')}\n# Option 1 (Browser): Click "Connect Runner" -> Launch in GitHub Codespaces\n# Option 2 (Docker):  docker run --rm -p 8787:8787 ghcr.io/garyriver/tour-of-rattle:latest\n# Option 3 (CLI):     ${cliCommand}`,
      verifiedByCi: false,
    },
    cliCommand,
  };
}

export async function runWorkspaceLive(
  lesson: TourLesson,
  currentFiles: LessonFile[],
  mode: 'proved' | 'unproved',
  runnerBaseUrl: string,
): Promise<RunExecutionResult> {
  const cliCommand = buildLocalCliCommand(lesson);
  const clean = runnerBaseUrl.trim().replace(/\/+$/, '');
  const endpoint = clean ? `${clean}/api/run` : `${import.meta.env.BASE_URL || '/'}api/run`;

  const res = await fetch(endpoint, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      crateName: lesson.crateName,
      mode,
      extraArgs: lesson.extraArgs,
      files: currentFiles,
    }),
  });

  const payload = (await res.json()) as { snapshot?: VerificationSnapshot; error?: string };
  if (!res.ok || !payload.snapshot) {
    throw new Error(payload.error || `Runner HTTP ${res.status}`);
  }

  return {
    matchedPresetId: null,
    isCustomEdit: false,
    isLiveResult: true,
    changedFiles: [],
    snapshot: payload.snapshot,
    cliCommand,
  };
}

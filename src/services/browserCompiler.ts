import { parseDiagnostics } from '../../scripts/parse-rattle-output.ts';
import type { CompileOutcome } from '../browser-compiler/compile.ts';
import { downloadBytes, type ToolchainManifest } from '../browser-compiler/toolchain.ts';
import type { WorkerReply, WorkerRequest } from '../browser-compiler/worker.ts';
import type { LessonFile, TourLesson, VerificationSnapshot } from '../types/tour.ts';
import { buildLocalCliCommand, type RunExecutionResult } from './runnerClient.ts';

/** What a browser build shows. None of these is a verdict on a proof. */
export type BrowserBuildState = 'ran' | 'compile-error' | 'program-stopped' | 'cancelled' | 'unavailable';

export type BrowserStage =
  | { kind: 'download'; loadedBytes: number; totalBytes: number }
  | { kind: 'compiling' }
  | { kind: 'running' };

const NOT_PROVED = 'Not proved. No contract or safety proof was checked.';

export function describeStage(stage: BrowserStage): string {
  if (stage.kind === 'compiling') return 'Compiling in your browser…';
  if (stage.kind === 'running') return 'Running your program…';
  const mb = (bytes: number) => (bytes / 1e6).toFixed(0);
  return `Loading the Rattle compiler: ${mb(stage.loadedBytes)} of ${mb(stage.totalBytes)} MB`;
}

function snapshot(
  passed: boolean,
  guarantee: string,
  rest: Partial<VerificationSnapshot> = {},
): VerificationSnapshot {
  return {
    variantId: 'browser',
    label: 'Browser build',
    mode: 'unproved',
    passed,
    exitCode: passed ? 0 : 1,
    durationMs: 0,
    verdict: {
      status: 'unproved',
      guarantee,
      total: false,
      neverPanics: false,
      ioPolicy: 'not checked',
      axioms: [],
    },
    openGoals: [],
    diagnostics: [],
    stdout: '',
    returnStatus: null,
    assembly: '',
    rawLog: '',
    verifiedByCi: false,
    ...rest,
  };
}

export function summarizeOutcome(outcome: Omit<CompileOutcome, 'executable'>): {
  state: BrowserBuildState;
  snapshot: VerificationSnapshot;
} {
  const { build, program } = outcome;
  const log = (build.stdout + build.stderr)
    .split('\n')
    .filter((line) => !line.startsWith('note: this build checks no proof'))
    .join('\n')
    .trim();
  const diagnostics = parseDiagnostics(log);

  if (!program) {
    const reason = {
      exited: 'The compiler refused this program.',
      crashed: `The compiler stopped in the emulator: ${build.message}`,
      'time-limit': 'The compiler reached its time limit.',
      'output-limit': 'The compiler wrote too much output.',
    }[build.end];
    const refused = build.end === 'exited' && build.exitCode !== 0;
    return {
      state: refused ? 'compile-error' : 'unavailable',
      snapshot: snapshot(false, reason, {
        durationMs: build.durationMs,
        diagnostics,
        rawLog: log || reason,
      }),
    };
  }

  const stopped = {
    exited: '',
    crashed: `The program stopped: ${program.message}`,
    'time-limit': 'The program was stopped at the 10 s time limit.',
    'output-limit': 'The program was stopped because it wrote more than 256 KB.',
  }[program.end];
  return {
    state: stopped ? 'program-stopped' : 'ran',
    snapshot: snapshot(true, stopped ? `${stopped} ${NOT_PROVED}` : NOT_PROVED, {
      durationMs: build.durationMs,
      diagnostics,
      stdout: program.stdout + (program.stderr ? `[stderr]\n${program.stderr}` : ''),
      returnStatus: program.exitCode,
      rawLog: [log, stopped].filter(Boolean).join('\n'),
    }),
  };
}

function toolchainUrl(): string {
  return new URL(`${import.meta.env.BASE_URL || '/'}toolchain/`, window.location.href).href;
}

/** Returns `null` where this site has no packed toolchain, or the browser lacks what it needs. */
export async function findBrowserCompiler(): Promise<ToolchainManifest | null> {
  if (typeof Worker === 'undefined' || typeof DecompressionStream === 'undefined' || !globalThis.crypto?.subtle) {
    return null;
  }
  try {
    const response = await fetch(`${toolchainUrl()}manifest.json`, { cache: 'no-cache' });
    if (!response.ok) return null;
    const manifest = (await response.json()) as ToolchainManifest;
    return downloadBytes(manifest) > 0 ? manifest : null;
  } catch {
    return null;
  }
}

/** Keeps one worker, which holds the loaded toolchain between runs. */
export class BrowserCompiler {
  private worker: Worker | null = null;
  private cancelRun: (() => void) | null = null;

  constructor(
    private readonly manifest: ToolchainManifest,
    private readonly createWorker: () => Worker = () =>
      new Worker(new URL('../browser-compiler/worker.ts', import.meta.url), { type: 'module' }),
  ) {}

  get isRunning(): boolean {
    return this.cancelRun !== null;
  }

  /** Stops the run by ending its worker. The next run loads the toolchain from the cache. */
  cancel(): void {
    this.cancelRun?.();
  }

  async run(
    lesson: TourLesson,
    files: LessonFile[],
    onStage: (stage: BrowserStage) => void,
  ): Promise<RunExecutionResult> {
    this.cancel();
    const { state, snapshot: result } = await this.request(lesson, files, onStage);
    return {
      matchedPresetId: null,
      isCustomEdit: false,
      isLiveResult: false,
      browserBuild: state,
      changedFiles: [],
      snapshot: result,
      cliCommand: buildLocalCliCommand(lesson),
    };
  }

  private request(
    lesson: TourLesson,
    files: LessonFile[],
    onStage: (stage: BrowserStage) => void,
  ): Promise<{ state: BrowserBuildState; snapshot: VerificationSnapshot }> {
    return new Promise((resolve) => {
      const finish = (state: BrowserBuildState, result: VerificationSnapshot, endWorker: boolean) => {
        if (endWorker) {
          this.worker?.terminate();
          this.worker = null;
        }
        this.cancelRun = null;
        resolve({ state, snapshot: result });
      };
      const fail = (message: string) =>
        finish('unavailable', snapshot(false, message, { rawLog: message }), true);

      this.cancelRun = () =>
        finish('cancelled', snapshot(false, 'You stopped this run.', { rawLog: 'You stopped this run.' }), true);

      try {
        this.worker ??= this.createWorker();
      } catch (error: unknown) {
        fail(error instanceof Error ? error.message : String(error));
        return;
      }
      this.worker.onerror = (event) => fail(event.message || 'The browser could not start the compiler.');
      this.worker.onmessage = ({ data }: MessageEvent<WorkerReply>) => {
        if (data.kind === 'failed') {
          fail(data.message);
        } else if (data.kind === 'done') {
          const summary = summarizeOutcome(data.outcome);
          finish(summary.state, summary.snapshot, false);
        } else {
          onStage(data);
        }
      };
      const message: WorkerRequest = {
        baseUrl: toolchainUrl(),
        manifest: this.manifest,
        crateName: lesson.crateName,
        files,
      };
      this.worker.postMessage(message);
    });
  }
}

import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { GuestResult } from '../src/browser-compiler/emulator.ts';
import type { ToolchainManifest } from '../src/browser-compiler/toolchain.ts';
import type { WorkerReply } from '../src/browser-compiler/worker.ts';
import { OutputDeck } from '../src/components/OutputDeck.tsx';
import { BrowserCompiler, summarizeOutcome } from '../src/services/browserCompiler.ts';
import type { TourLesson } from '../src/types/tour.ts';

const lesson: TourLesson = JSON.parse(
  readFileSync(join(process.cwd(), 'public', 'data', 'lessons', '03-operators-are-goals.json'), 'utf8'),
);
const note = 'note: this build checks no proof, so no theorem covers it\n';

function guest(overrides: Partial<GuestResult> = {}): GuestResult {
  return {
    end: 'exited',
    exitCode: 0,
    message: '',
    stdout: '',
    stderr: '',
    written: null,
    durationMs: 200,
    ...overrides,
  };
}

class FakeWorker {
  onmessage: ((event: { data: WorkerReply }) => void) | null = null;
  onerror: ((event: { message: string }) => void) | null = null;
  terminated = false;
  constructor(private readonly replies: WorkerReply[]) {}
  postMessage() {
    queueMicrotask(() => this.replies.forEach((data) => this.onmessage?.({ data })));
  }
  terminate() {
    this.terminated = true;
  }
}

function compilerWith(...workers: FakeWorker[]): BrowserCompiler {
  return new BrowserCompiler({} as ToolchainManifest, () => workers.shift() as unknown as Worker);
}

function show(execution: Awaited<ReturnType<BrowserCompiler['run']>>) {
  render(<OutputDeck execution={execution} onJumpToLocation={() => {}} onOpenRunnerModal={() => {}} />);
}

describe('Browser compiler results', () => {
  it('never shows a build that ran as proved', async () => {
    const worker = new FakeWorker([
      { kind: 'compiling' },
      { kind: 'running' },
      { kind: 'done', outcome: { build: guest({ stderr: note }), program: guest({ exitCode: 22, stdout: 'hi\n' }) } },
    ]);
    const stages: string[] = [];
    const execution = await compilerWith(worker).run(lesson, lesson.files, (stage) => stages.push(stage.kind));

    expect(stages).toEqual(['compiling', 'running']);
    expect(execution.browserBuild).toBe('ran');
    expect(execution.snapshot).toMatchObject({ mode: 'unproved', returnStatus: 22, verifiedByCi: false, diagnostics: [] });
    expect(execution.snapshot.verdict.status).toBe('unproved');
    expect(worker.terminated).toBe(false);

    show(execution);
    expect(screen.getByText('COMPILED AND RAN — NOT PROVED')).toBeInTheDocument();
    expect(screen.getByText('hi')).toBeInTheDocument();
    expect(screen.queryByText(/VERDICT|obligations|discharged|verified/i)).toBeNull();
  });

  it('shows compiler errors with their location', () => {
    const stderr = 'error: expected `u32`, found `&str`\n  --> /crate/src/main.rt:19:20\n\nfound 1 error\n';
    const { state, snapshot } = summarizeOutcome({ build: guest({ exitCode: 1, stderr }), program: null });
    expect(state).toBe('compile-error');
    expect(snapshot.passed).toBe(false);
    expect(snapshot.diagnostics).toEqual([
      { severity: 'error', file: 'src/main.rt', line: 19, message: 'expected `u32`, found `&str`' },
    ]);
  });

  it('reports a program that reached the time limit', () => {
    const { state, snapshot } = summarizeOutcome({
      build: guest(),
      program: guest({ end: 'time-limit', exitCode: null }),
    });
    expect(state).toBe('program-stopped');
    expect(snapshot.verdict.guarantee).toContain('10 s time limit');
    expect(snapshot.verdict.guarantee).toContain('Not proved');
  });

  it('does not blame the program if the compiler itself crashed', () => {
    const { state } = summarizeOutcome({
      build: guest({ end: 'crashed', exitCode: null, message: 'unsupported instruction' }),
      program: null,
    });
    expect(state).toBe('unavailable');
  });

  it('ends the worker when a run is stopped, and starts a new one for the next run', async () => {
    const silent = new FakeWorker([]);
    const next = new FakeWorker([{ kind: 'done', outcome: { build: guest(), program: guest() } }]);
    const compiler = compilerWith(silent, next);
    const run = compiler.run(lesson, lesson.files, () => {});
    compiler.cancel();
    expect((await run).browserBuild).toBe('cancelled');
    expect(silent.terminated).toBe(true);
    expect(compiler.isRunning).toBe(false);
    expect((await compiler.run(lesson, lesson.files, () => {})).browserBuild).toBe('ran');
  });

  it('keeps the runner available when the toolchain does not load', async () => {
    const worker = new FakeWorker([{ kind: 'failed', message: 'could not allocate 640 MiB of guest memory' }]);
    const execution = await compilerWith(worker).run(lesson, lesson.files, () => {});
    expect(worker.terminated).toBe(true);
    show(execution);
    expect(screen.getByText('THE BROWSER COMPILER COULD NOT RUN')).toBeInTheDocument();
    expect(screen.getByText(/could not allocate 640 MiB/)).toBeInTheDocument();
    expect(screen.getByText(/Launch Live in GitHub Codespaces/)).toBeInTheDocument();
  });
});

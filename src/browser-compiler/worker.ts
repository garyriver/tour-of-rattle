import { compileAndRun, type CompileOutcome, type CompileRequest } from './compile.ts';
import { loadToolchain, type Toolchain, type ToolchainManifest } from './toolchain.ts';

export interface WorkerRequest extends CompileRequest {
  baseUrl: string;
  manifest: ToolchainManifest;
}

export type WorkerReply =
  | { kind: 'download'; loadedBytes: number; totalBytes: number }
  | { kind: 'compiling' }
  | { kind: 'running' }
  | { kind: 'done'; outcome: Omit<CompileOutcome, 'executable'> }
  | { kind: 'failed'; message: string };

const scope = self as unknown as {
  postMessage(reply: WorkerReply): void;
  onmessage: ((event: MessageEvent<WorkerRequest>) => void) | null;
};

let toolchain: Toolchain | null = null;

scope.onmessage = async ({ data }) => {
  try {
    toolchain ??= await loadToolchain(data.baseUrl, data.manifest, (loadedBytes, totalBytes) =>
      scope.postMessage({ kind: 'download', loadedBytes, totalBytes }),
    );
    scope.postMessage({ kind: 'compiling' });
    const { build, program } = await compileAndRun(toolchain, data, () =>
      scope.postMessage({ kind: 'running' }),
    );
    scope.postMessage({
      kind: 'done',
      outcome: { build: { ...build, written: null }, program },
    });
  } catch (error: unknown) {
    scope.postMessage({ kind: 'failed', message: error instanceof Error ? error.message : String(error) });
  }
};

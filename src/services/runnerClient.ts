import type { LessonFile, TourLesson, VerificationSnapshot } from '../types/tour.ts';

export interface RunExecutionResult {
  matchedPresetId: string | null;
  isCustomEdit: boolean;
  changedFiles: string[];
  snapshot: VerificationSnapshot;
  cliCommand: string;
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

export function runWorkspace(lesson: TourLesson, currentFiles: LessonFile[]): RunExecutionResult {
  const cliCommand = buildLocalCliCommand(lesson);

  for (const variant of lesson.variants) {
    if (filesEqual(currentFiles, variant.files)) {
      const snap = lesson.snapshots[variant.id];
      if (snap) {
        return {
          matchedPresetId: variant.id,
          isCustomEdit: false,
          changedFiles: [],
          snapshot: snap,
          cliCommand,
        };
      }
    }
  }

  // Compute diff against default verified files
  const baseMap = new Map(lesson.files.map((f) => [f.path, normalizeText(f.content)]));
  const changedFiles = currentFiles
    .filter((f) => baseMap.get(f.path) !== normalizeText(f.content))
    .map((f) => f.path);

  return {
    matchedPresetId: null,
    isCustomEdit: true,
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
          'Custom browser edit — static GitHub Pages mode verifies precomputed presets in CI. Run the local x86-64 CLI command below to prove custom edits.',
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
        message: `Modified from verified preset. Use Reset or switch presets for CI-recorded verdicts, or run \`${cliCommand}\` on x86-64 Linux.`,
      })),
      stdout: '',
      returnStatus: null,
      assembly: '',
      rawLog: `# Static GitHub Pages Mode\n# Modified files: ${changedFiles.join(', ')}\n# Run locally on x86-64 Linux:\n${cliCommand}`,
      verifiedByCi: false,
    },
    cliCommand,
  };
}

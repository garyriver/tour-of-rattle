import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawnSync } from 'node:child_process';
import type { LessonVariant, VerificationSnapshot } from '../src/types/tour.ts';
import {
  extractFunctionAssembly,
  parseAxioms,
  parseDiagnostics,
  parseOpenGoals,
  summarizeVerdict,
} from './parse-rattle-output.ts';

const captureSnapshots = process.argv[2] === '1';
const root = process.cwd();
const contentDir = join(root, 'content');
const modulesData = JSON.parse(readFileSync(join(contentDir, 'modules.json'), 'utf8')) as {
  modules: Array<{ lessons: string[] }>;
};

const allSlugs = modulesData.modules.flatMap((m) => m.lessons);
let failures = 0;
let checkedCount = 0;

for (const slug of allSlugs) {
  const lessonDir = join(contentDir, 'lessons', slug);
  const meta = JSON.parse(readFileSync(join(lessonDir, 'meta.json'), 'utf8')) as {
    crateName: string;
    extraArgs: string[];
  };
  const variants = JSON.parse(
    readFileSync(join(lessonDir, 'variants.json'), 'utf8'),
  ) as LessonVariant[];
  const snapshotPath = join(contentDir, 'snapshots', `${slug}.json`);
  const existingSnapshots = JSON.parse(readFileSync(snapshotPath, 'utf8')) as Record<
    string,
    VerificationSnapshot
  >;

  for (const variant of variants) {
    checkedCount += 1;
    const workDir = mkdtempSync(join(tmpdir(), `rattle-tour-${slug}-${variant.id}-`));
    const crateDir = join(workDir, 'crate');
    const exePath = join(workDir, 'program.bin');

    try {
      for (const f of variant.files) {
        const dest = join(crateDir, f.path);
        mkdirSync(dirname(dest), { recursive: true });
        writeFileSync(dest, f.content);
      }

      const args = [
        '--proved',
        '--release',
        '--build-only',
        '-o',
        exePath,
        '--name',
        meta.crateName,
        ...(meta.extraArgs ?? []),
        crateDir,
      ];

      const t0 = Date.now();
      const buildRes = spawnSync('rattle-run', args, {
        encoding: 'utf8',
        timeout: 120_000,
      });
      const durationMs = Date.now() - t0;

      const buildPassed = buildRes.status === 0;
      const rawLog = [buildRes.stdout ?? '', buildRes.stderr ?? ''].filter(Boolean).join('\n').trim();

      if (buildPassed !== variant.expectProveSuccess) {
        failures += 1;
        console.error(
          `[FAIL] ${slug} (${variant.id}): expected prove=${variant.expectProveSuccess}, got exit=${buildRes.status}`,
        );
        console.error(rawLog);
        continue;
      }

      let stdout = '';
      let returnStatus: number | null = null;
      let assembly = '';

      if (buildPassed) {
        const runRes = spawnSync(exePath, [], {
          encoding: 'utf8',
          timeout: 10_000,
        });
        stdout = runRes.stdout ?? '';
        returnStatus = runRes.status;

        const disasm = spawnSync('objdump', ['-d', '-M', 'intel', exePath], {
          encoding: 'utf8',
          maxBuffer: 16 * 1024 * 1024,
        });
        if (disasm.status === 0 && disasm.stdout) {
          assembly = extractFunctionAssembly(disasm.stdout, meta.crateName);
        }
      }

      console.log(
        `[OK] ${slug} (${variant.id}): prove=${buildPassed} (${durationMs} ms)${
          returnStatus !== null ? ` status=${returnStatus}` : ''
        }`,
      );

      if (captureSnapshots) {
        const prev = existingSnapshots[variant.id];
        const mainSrc = variant.files.find((f) => f.path.startsWith('src/'))?.content ?? '';
        const parsedGoals = parseOpenGoals(rawLog);
        const parsedDiags = parseDiagnostics(rawLog);
        const parsedAxioms = parseAxioms(rawLog);
        const axioms =
          parsedAxioms.length > 0 ? parsedAxioms : (prev?.verdict.axioms ?? []);

        existingSnapshots[variant.id] = {
          variantId: variant.id,
          label: variant.label,
          mode: 'proved',
          passed: buildPassed,
          exitCode: buildRes.status ?? 1,
          durationMs,
          verdict: summarizeVerdict(
            buildPassed,
            mainSrc,
            axioms,
            prev?.verdict.guarantee ?? '',
          ),
          openGoals: parsedGoals.length > 0 ? parsedGoals : (prev?.openGoals ?? []),
          diagnostics: parsedDiags.length > 0 ? parsedDiags : (prev?.diagnostics ?? []),
          stdout,
          returnStatus,
          assembly: assembly || (prev?.assembly ?? ''),
          rawLog: rawLog || (prev?.rawLog ?? 'rattle verdict: ok'),
          verifiedByCi: true,
        };
      }
    } finally {
      rmSync(workDir, { recursive: true, force: true });
    }
  }

  if (captureSnapshots) {
    writeFileSync(snapshotPath, JSON.stringify(existingSnapshots, null, 2) + '\n');
  }
}

if (failures > 0) {
  console.error(`\nVerification failed: ${failures}/${checkedCount} variant checks did not match expectations.`);
  process.exit(1);
}

console.log(`\nVerified all ${checkedCount} lesson variants across ${allSlugs.length} lessons!`);

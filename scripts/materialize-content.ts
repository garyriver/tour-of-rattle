import { mkdirSync, rmSync, writeFileSync, existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { MODULES_METADATA, PART1_LESSONS } from './curriculum-data/part1.ts';
import { PART2_LESSONS } from './curriculum-data/part2.ts';
import { PART3_LESSONS } from './curriculum-data/part3.ts';
import type { VerificationSnapshot } from '../src/types/tour.ts';

const ROOT = process.cwd();
const CONTENT_DIR = join(ROOT, 'content');
const LESSONS_DIR = join(CONTENT_DIR, 'lessons');
const SNAPSHOTS_DIR = join(CONTENT_DIR, 'snapshots');

const ALL_LESSONS = [...PART1_LESSONS, ...PART2_LESSONS, ...PART3_LESSONS];

mkdirSync(LESSONS_DIR, { recursive: true });
mkdirSync(SNAPSHOTS_DIR, { recursive: true });

const modulesJson = {
  title: 'A Tour of Rattle',
  subtitle:
    "An interactive tour of Anthropic's formally verified Rust-like language and the AnTT proof assistant.",
  upstreamCommit: '3237c1496bb7566637d2bacf51c67d8c984d4e56',
  modules: MODULES_METADATA.map((m) => ({
    ...m,
    lessons: ALL_LESSONS.filter((l) => l.module === m.id).map((l) => l.slug),
  })),
};

writeFileSync(join(CONTENT_DIR, 'modules.json'), JSON.stringify(modulesJson, null, 2) + '\n');

for (const lesson of ALL_LESSONS) {
  const lessonDir = join(LESSONS_DIR, lesson.slug);
  const crateDir = join(lessonDir, 'crate');
  rmSync(crateDir, { recursive: true, force: true });
  mkdirSync(crateDir, { recursive: true });

  writeFileSync(join(lessonDir, 'lesson.md'), lesson.markdown.trim() + '\n');

  const meta = {
    slug: lesson.slug,
    module: lesson.module,
    title: lesson.title,
    summary: lesson.summary,
    readingMinutes: lesson.readingMinutes,
    crateName: lesson.crateName,
    extraArgs: lesson.extraArgs ?? [],
    challengeTitle: lesson.challengeTitle,
    challengePrompt: lesson.challengePrompt,
  };
  writeFileSync(join(lessonDir, 'meta.json'), JSON.stringify(meta, null, 2) + '\n');

  for (const file of lesson.files) {
    const abs = join(crateDir, file.path);
    mkdirSync(dirname(abs), { recursive: true });
    writeFileSync(abs, file.content);
  }

  const variants = lesson.variants.map((v) => ({
    id: v.id,
    label: v.label,
    kind: v.kind,
    description: v.description,
    expectProveSuccess: v.expectProveSuccess,
    files: v.files,
  }));
  writeFileSync(join(lessonDir, 'variants.json'), JSON.stringify(variants, null, 2) + '\n');

  const snapshotPath = join(SNAPSHOTS_DIR, `${lesson.slug}.json`);
  let existing: Record<string, VerificationSnapshot> = {};
  if (existsSync(snapshotPath)) {
    try {
      existing = JSON.parse(readFileSync(snapshotPath, 'utf8'));
    } catch {
      existing = {};
    }
  }

  const snapshots: Record<string, VerificationSnapshot> = {};
  for (const v of lesson.variants) {
    if (existing[v.id]?.verifiedByCi) {
      snapshots[v.id] = existing[v.id];
    } else {
      snapshots[v.id] = {
        variantId: v.id,
        label: v.label,
        ...v.fallbackSnapshot,
      };
    }
  }
  writeFileSync(snapshotPath, JSON.stringify(snapshots, null, 2) + '\n');
}

console.log(`Materialized ${ALL_LESSONS.length} lessons across ${MODULES_METADATA.length} modules.`);

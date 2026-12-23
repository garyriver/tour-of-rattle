import { mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { extname, join, relative } from 'node:path';
import { marked } from 'marked';
import type {
  CurriculumIndex,
  FileLanguage,
  LessonFile,
  LessonVariant,
  TourLesson,
  TourModule,
  VerificationSnapshot,
} from '../src/types/tour.ts';

interface RawModulesFile {
  title: string;
  subtitle: string;
  upstreamCommit: string;
  modules: Array<{
    id: string;
    number: number;
    title: string;
    description: string;
    lessons: string[];
  }>;
}

interface LessonMeta {
  slug: string;
  module: string;
  title: string;
  summary: string;
  readingMinutes: number;
  crateName: string;
  extraArgs: string[];
  challengeTitle: string;
  challengePrompt: string;
}

function detectLanguage(path: string): FileLanguage {
  const ext = extname(path);
  if (ext === '.antt') return 'antt';
  if (ext === '.bazel' || path.endsWith('BUILD.bazel')) return 'bazel';
  return 'rattle';
}

function collectCrateFiles(dir: string, rootDir = dir): LessonFile[] {
  const entries = readdirSync(dir).sort();
  const out: LessonFile[] = [];
  for (const name of entries) {
    const full = join(dir, name);
    const st = statSync(full);
    if (st.isDirectory()) {
      out.push(...collectCrateFiles(full, rootDir));
    } else {
      const rel = relative(rootDir, full).replace(/\\/g, '/');
      out.push({
        path: rel,
        language: detectLanguage(rel),
        content: readFileSync(full, 'utf8'),
      });
    }
  }
  // Keep src/main.rt first, then specs/, then proofs/
  return out.sort((a, b) => {
    const rank = (p: string) => (p.startsWith('src/') ? 0 : p.startsWith('specs/') ? 1 : 2);
    return rank(a.path) - rank(b.path) || a.path.localeCompare(b.path);
  });
}

export function buildContent(root = process.cwd()): CurriculumIndex {
  const contentDir = join(root, 'content');
  const outDir = join(root, 'public', 'data');
  const lessonsOutDir = join(outDir, 'lessons');
  mkdirSync(lessonsOutDir, { recursive: true });

  const rawModules: RawModulesFile = JSON.parse(
    readFileSync(join(contentDir, 'modules.json'), 'utf8'),
  );

  const flatSlugs = rawModules.modules.flatMap((m) => m.lessons);
  const totalLessons = flatSlugs.length;

  const builtModules: TourModule[] = [];
  let globalIndex = 0;

  for (const mod of rawModules.modules) {
    const summaries = [];
    for (let i = 0; i < mod.lessons.length; i++) {
      globalIndex += 1;
      const slug = mod.lessons[i];
      const lessonDir = join(contentDir, 'lessons', slug);
      const meta: LessonMeta = JSON.parse(readFileSync(join(lessonDir, 'meta.json'), 'utf8'));
      const markdown = readFileSync(join(lessonDir, 'lesson.md'), 'utf8');
      const html = marked.parse(markdown, { async: false }) as string;
      const files = collectCrateFiles(join(lessonDir, 'crate'));
      const variants: LessonVariant[] = JSON.parse(
        readFileSync(join(lessonDir, 'variants.json'), 'utf8'),
      );
      const snapshots: Record<string, VerificationSnapshot> = JSON.parse(
        readFileSync(join(contentDir, 'snapshots', `${slug}.json`), 'utf8'),
      );

      if (files.length === 0) {
        throw new Error(`Lesson ${slug} has no crate files`);
      }
      if (!files.some((f) => f.path === 'src/main.rt' || f.path === 'src/main.rs')) {
        throw new Error(`Lesson ${slug} is missing src/main.rt`);
      }
      if (variants.length < 2) {
        throw new Error(`Lesson ${slug} must define at least 2 variants`);
      }

      const posInAll = flatSlugs.indexOf(slug);
      const lessonData: TourLesson = {
        slug,
        module: mod.id,
        moduleNumber: mod.number,
        moduleTitle: mod.title,
        index: globalIndex,
        totalLessons,
        stepInModule: i + 1,
        moduleLessonCount: mod.lessons.length,
        title: meta.title,
        summary: meta.summary,
        readingMinutes: meta.readingMinutes,
        crateName: meta.crateName,
        extraArgs: meta.extraArgs ?? [],
        markdown,
        html,
        challengeTitle: meta.challengeTitle,
        challengePrompt: meta.challengePrompt,
        files,
        variants,
        snapshots,
        prevSlug: posInAll > 0 ? flatSlugs[posInAll - 1] : null,
        nextSlug: posInAll < flatSlugs.length - 1 ? flatSlugs[posInAll + 1] : null,
      };

      writeFileSync(join(lessonsOutDir, `${slug}.json`), JSON.stringify(lessonData, null, 2) + '\n');
      summaries.push({
        slug,
        index: globalIndex,
        stepInModule: i + 1,
        title: meta.title,
        summary: meta.summary,
        readingMinutes: meta.readingMinutes,
      });
    }

    builtModules.push({
      id: mod.id,
      number: mod.number,
      title: mod.title,
      description: mod.description,
      lessons: summaries,
    });
  }

  const curriculum: CurriculumIndex = {
    title: rawModules.title,
    subtitle: rawModules.subtitle,
    upstreamCommit: rawModules.upstreamCommit,
    totalModules: builtModules.length,
    totalLessons,
    modules: builtModules,
  };

  writeFileSync(join(outDir, 'curriculum.json'), JSON.stringify(curriculum, null, 2) + '\n');
  return curriculum;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const index = buildContent();
  console.log(
    `Built static curriculum bundle: ${index.totalModules} modules, ${index.totalLessons} lessons.`,
  );
}

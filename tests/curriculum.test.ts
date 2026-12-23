import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { CurriculumIndex, TourLesson } from '../src/types/tour.ts';

const root = process.cwd();
const dataDir = join(root, 'public', 'data');

describe('Curriculum & 20 Lesson Bundles', () => {
  const curriculum: CurriculumIndex = JSON.parse(
    readFileSync(join(dataDir, 'curriculum.json'), 'utf8'),
  );

  it('defines 6 modules and 20 ordered lessons', () => {
    expect(curriculum.totalModules).toBe(6);
    expect(curriculum.totalLessons).toBe(20);
    expect(curriculum.modules).toHaveLength(6);
    const all = curriculum.modules.flatMap((m) => m.lessons);
    expect(all).toHaveLength(20);
    expect(all[0].slug).toBe('01-hello-dialect');
    expect(all[19].slug).toBe('20-threat-model');
  });

  it('validates every lesson bundle, crate layout, variants, and prev/next chain', () => {
    const slugs = curriculum.modules.flatMap((m) => m.lessons.map((l) => l.slug));

    slugs.forEach((slug, idx) => {
      const lesson: TourLesson = JSON.parse(
        readFileSync(join(dataDir, 'lessons', `${slug}.json`), 'utf8'),
      );
      expect(lesson.slug).toBe(slug);
      expect(lesson.index).toBe(idx + 1);
      expect(lesson.prevSlug).toBe(idx === 0 ? null : slugs[idx - 1]);
      expect(lesson.nextSlug).toBe(idx === slugs.length - 1 ? null : slugs[idx + 1]);
      expect(lesson.html.length).toBeGreaterThan(80);
      expect(lesson.files.some((f) => f.path === 'src/main.rt')).toBe(true);

      const verified = lesson.variants.find((v) => v.id === 'verified');
      expect(verified).toBeDefined();
      expect(verified?.expectProveSuccess).toBe(true);
      expect(lesson.snapshots.verified?.passed).toBe(true);

      const broken = lesson.variants.find((v) => !v.expectProveSuccess);
      expect(broken).toBeDefined();
      expect(lesson.snapshots[broken!.id]?.passed).toBe(false);
    });
  });
});

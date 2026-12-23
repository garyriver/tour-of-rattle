import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { TourLesson } from '../src/types/tour.ts';
import { runWorkspace } from '../src/services/runnerClient.ts';
import { parseHashRoute } from '../src/router.ts';

const lesson04: TourLesson = JSON.parse(
  readFileSync(join(process.cwd(), 'public', 'data', 'lessons', '04-first-contract.json'), 'utf8'),
);

describe('Runner Client & Router', () => {
  it('routes empty hash to lesson 01 and #/list to directory', () => {
    expect(parseHashRoute('')).toEqual({ kind: 'lesson', slug: '01-hello-dialect' });
    expect(parseHashRoute('#/list')).toEqual({ kind: 'list' });
    expect(parseHashRoute('#/tour/list')).toEqual({ kind: 'list' });
    expect(parseHashRoute('#/lesson/04-first-contract')).toEqual({
      kind: 'lesson',
      slug: '04-first-contract',
    });
  });

  it('matches Verified and Broken presets and detects custom edits', () => {
    const okRes = runWorkspace(lesson04, lesson04.files);
    expect(okRes.matchedPresetId).toBe('verified');
    expect(okRes.isCustomEdit).toBe(false);
    expect(okRes.snapshot.passed).toBe(true);
    expect(okRes.snapshot.returnStatus).toBe(42);

    const brokenVariant = lesson04.variants.find((v) => v.id === 'broken')!;
    const failRes = runWorkspace(lesson04, brokenVariant.files);
    expect(failRes.matchedPresetId).toBe('broken');
    expect(failRes.snapshot.passed).toBe(false);

    const edited = lesson04.files.map((f) =>
      f.path === 'src/main.rt' ? { ...f, content: f.content + '\n// custom edit\n' } : f,
    );
    const customRes = runWorkspace(lesson04, edited);
    expect(customRes.isCustomEdit).toBe(true);
    expect(customRes.changedFiles).toEqual(['src/main.rt']);
    expect(customRes.cliCommand).toContain('rattle-run --proved --release --name first_contract');
  });
});

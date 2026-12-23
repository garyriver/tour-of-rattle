import type { LessonFile, VerificationSnapshot } from '../../src/types/tour.ts';

export interface SeedVariant {
  id: string;
  label: string;
  kind: 'verified' | 'broken-code' | 'broken-proof' | 'weak-contract';
  description: string;
  expectProveSuccess: boolean;
  files: LessonFile[];
  fallbackSnapshot: Omit<VerificationSnapshot, 'variantId' | 'label'>;
}

export interface SeedLesson {
  slug: string;
  module: string;
  title: string;
  summary: string;
  readingMinutes: number;
  crateName: string;
  extraArgs?: string[];
  markdown: string;
  challengeTitle: string;
  challengePrompt: string;
  files: LessonFile[];
  variants: SeedVariant[];
}

export interface SeedModule {
  id: string;
  number: number;
  title: string;
  description: string;
}

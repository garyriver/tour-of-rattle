export type FileLanguage = 'rattle' | 'antt' | 'bazel';

export interface LessonFile {
  path: string;
  language: FileLanguage;
  content: string;
}

export interface OpenGoal {
  name: string;
  location?: string;
  context: string[];
  target: string;
  hint?: string;
}

export interface CompilerDiagnostic {
  severity: 'error' | 'warning' | 'note';
  file: string;
  line: number;
  message: string;
}

export interface VerdictInfo {
  status: 'proved' | 'unproved' | 'failed';
  guarantee: string;
  total: boolean;
  neverPanics: boolean;
  ioPolicy: string;
  axioms: string[];
}

export interface VerificationSnapshot {
  variantId: string;
  label: string;
  mode: 'proved' | 'unproved';
  passed: boolean;
  exitCode: number;
  durationMs: number;
  verdict: VerdictInfo;
  openGoals: OpenGoal[];
  diagnostics: CompilerDiagnostic[];
  stdout: string;
  returnStatus: number | null;
  assembly: string;
  rawLog: string;
  verifiedByCi: boolean;
}

export interface LessonVariant {
  id: string;
  label: string;
  kind: 'verified' | 'broken-code' | 'broken-proof' | 'weak-contract';
  description: string;
  expectProveSuccess: boolean;
  files: LessonFile[];
}

export interface TourLessonSummary {
  slug: string;
  index: number;
  stepInModule: number;
  title: string;
  summary: string;
  readingMinutes: number;
}

export interface TourModule {
  id: string;
  number: number;
  title: string;
  description: string;
  lessons: TourLessonSummary[];
}

export interface TourLesson {
  slug: string;
  module: string;
  moduleNumber: number;
  moduleTitle: string;
  index: number;
  totalLessons: number;
  stepInModule: number;
  moduleLessonCount: number;
  title: string;
  summary: string;
  readingMinutes: number;
  crateName: string;
  extraArgs: string[];
  markdown: string;
  html: string;
  challengeTitle: string;
  challengePrompt: string;
  files: LessonFile[];
  variants: LessonVariant[];
  snapshots: Record<string, VerificationSnapshot>;
  prevSlug: string | null;
  nextSlug: string | null;
}

export interface CurriculumIndex {
  title: string;
  subtitle: string;
  upstreamCommit: string;
  totalModules: number;
  totalLessons: number;
  modules: TourModule[];
}

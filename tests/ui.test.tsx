import { describe, expect, it } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { CurriculumIndex, TourLesson } from '../src/types/tour.ts';
import { LessonList } from '../src/components/LessonList.tsx';
import { OutputDeck } from '../src/components/OutputDeck.tsx';
import { runWorkspace } from '../src/services/runnerClient.ts';

const curriculum: CurriculumIndex = JSON.parse(
  readFileSync(join(process.cwd(), 'public', 'data', 'curriculum.json'), 'utf8'),
);
const lesson19: TourLesson = JSON.parse(
  readFileSync(join(process.cwd(), 'public', 'data', 'lessons', '19-ffi-axioms.json'), 'utf8'),
);

describe('Tour UI Components', () => {
  it('renders /list directory with all 6 modules and progress', () => {
    render(<LessonList curriculum={curriculum} visited={new Set(['01-hello-dialect'])} />);
    expect(screen.getByText('A Tour of Rattle')).toBeInTheDocument();
    expect(screen.getByText('Welcome & The Rust Dialect')).toBeInTheDocument();
    expect(screen.getByText('Verified x86-64 & The Trust Boundary')).toBeInTheDocument();
    expect(screen.getByText(/1 of 20 lessons/i)).toBeInTheDocument();
  });

  it('renders OutputDeck verdict, axioms, and tabs', () => {
    const exec = runWorkspace(lesson19, lesson19.files);
    render(
      <OutputDeck
        execution={exec}
        onJumpToLocation={() => {}}
        onOpenRunnerModal={() => {}}
      />,
    );
    expect(screen.getByText(/VERDICT: PROVED \(1 AXIOM\)/i)).toBeInTheDocument();
    expect(screen.getByText(/axioms: Prim\.Axiom\.lem/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('tab', { name: /x86-64 O3 ASM/i }));
    expect(screen.getByText(/--axiom Prim\.Axiom\.lem/i)).toBeInTheDocument();
  });

  it('shows 1-click Codespaces and Runner connection actions on custom edits in static mode', () => {
    const edited = lesson19.files.map((f) =>
      f.path === 'src/main.rt' ? { ...f, content: f.content + '\n// edited\n' } : f,
    );
    const exec = runWorkspace(lesson19, edited);
    render(
      <OutputDeck
        execution={exec}
        onJumpToLocation={() => {}}
        onOpenRunnerModal={() => {}}
      />,
    );
    expect(screen.getByText(/Launch Live in GitHub Codespaces/i)).toBeInTheDocument();
    expect(screen.getByText(/Connect Docker \/ Remote Runner/i)).toBeInTheDocument();
  });
});

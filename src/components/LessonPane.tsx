import { ChevronLeft, ChevronRight, Flame, List } from 'lucide-react';
import type { TourLesson } from '../types/tour.ts';
import { navigateToLesson, navigateToList } from '../router.ts';

interface LessonPaneProps {
  lesson: TourLesson;
  activePresetId: string | null;
  onSelectPreset: (variantId: string) => void;
}

export function LessonPane({ lesson, activePresetId, onSelectPreset }: LessonPaneProps) {
  const challengeVariant =
    lesson.variants.find((v) => v.id !== 'verified') ?? lesson.variants[0];

  return (
    <section className="lesson-pane" aria-label="Lesson instructions">
      <div className="lesson-scroll">
        <div className="lesson-meta-header">
          <span className="lesson-module-pill">
            Module {lesson.moduleNumber} · Step {lesson.stepInModule} of {lesson.moduleLessonCount}
          </span>
          <span className="lesson-crate-tag">
            crate: <code>{lesson.crateName}</code>
          </span>
        </div>

        <h1 className="lesson-title">{lesson.title}</h1>
        <p className="lesson-lead">{lesson.summary}</p>

        <div
          className="lesson-prose"
          dangerouslySetInnerHTML={{ __html: lesson.html }}
        />

        <div className="challenge-card">
          <div className="challenge-header">
            <Flame size={16} />
            <span>Try Break It: {lesson.challengeTitle}</span>
          </div>
          <p>{lesson.challengePrompt}</p>
          {challengeVariant && (
            <div className="challenge-actions">
              <button
                type="button"
                className={`challenge-btn ${activePresetId === challengeVariant.id ? 'active' : ''}`}
                onClick={() => onSelectPreset(challengeVariant.id)}
              >
                Load “{challengeVariant.label}”
              </button>
              {activePresetId !== 'verified' && (
                <button
                  type="button"
                  className="challenge-btn secondary"
                  onClick={() => onSelectPreset('verified')}
                >
                  Restore Verified Solution
                </button>
              )}
            </div>
          )}
        </div>
      </div>

      <footer className="lesson-nav-footer">
        <button
          type="button"
          className="footer-nav-btn"
          disabled={!lesson.prevSlug}
          onClick={() => lesson.prevSlug && navigateToLesson(lesson.prevSlug)}
          title="Previous lesson (Alt+Left)"
        >
          <ChevronLeft size={16} />
          <span>Prev</span>
        </button>

        <button
          type="button"
          className="footer-list-btn"
          onClick={navigateToList}
          title="Table of contents"
        >
          <List size={15} />
          <span>
            {lesson.index} / {lesson.totalLessons}
          </span>
        </button>

        <button
          type="button"
          className="footer-nav-btn primary"
          disabled={!lesson.nextSlug}
          onClick={() => lesson.nextSlug && navigateToLesson(lesson.nextSlug)}
          title="Next lesson (Alt+Right)"
        >
          <span>Next</span>
          <ChevronRight size={16} />
        </button>
      </footer>
    </section>
  );
}

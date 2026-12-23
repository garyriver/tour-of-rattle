import { ArrowRight, CheckCircle2, Circle, Clock, ShieldAlert } from 'lucide-react';
import type { CurriculumIndex } from '../types/tour.ts';
import { navigateToLesson } from '../router.ts';

interface LessonListProps {
  curriculum: CurriculumIndex;
  visited: Set<string>;
}

export function LessonList({ curriculum, visited }: LessonListProps) {
  const allLessons = curriculum.modules.flatMap((m) => m.lessons);
  const nextUnvisited = allLessons.find((l) => !visited.has(l.slug)) ?? allLessons[0];
  const progressPct =
    curriculum.totalLessons > 0
      ? Math.round((visited.size / curriculum.totalLessons) * 100)
      : 0;

  return (
    <main className="list-page">
      <div className="list-container">
        <section className="list-hero">
          <div className="hero-eyebrow">
            <span className="eyebrow-tag">Interactive Guide</span>
            <span className="eyebrow-commit">
              Upstream <code>anthropics/rattle@{curriculum.upstreamCommit.slice(0, 9)}</code>
            </span>
          </div>
          <h1>{curriculum.title}</h1>
          <p className="hero-subtitle">{curriculum.subtitle}</p>

          <div className="hero-actions">
            {nextUnvisited && (
              <button
                type="button"
                className="primary-cta"
                onClick={() => navigateToLesson(nextUnvisited.slug)}
              >
                <span>
                  {visited.size === 0 ? 'Start the Tour' : `Continue: ${nextUnvisited.title}`}
                </span>
                <ArrowRight size={16} />
              </button>
            )}
            <div className="hero-progress-card">
              <div className="hero-progress-label">
                <span>Progress</span>
                <strong>
                  {visited.size} of {curriculum.totalLessons} lessons ({progressPct}%)
                </strong>
              </div>
              <div className="hero-progress-bar">
                <div className="hero-progress-fill" style={{ width: `${progressPct}%` }} />
              </div>
            </div>
          </div>

          <div className="disclaimer-strip">
            <ShieldAlert size={16} />
            <span>
              Independent educational site (not affiliated with Anthropic). Upstream Rattle and AnTT
              are unaudited research previews—do not use in production.
            </span>
          </div>
        </section>

        <section className="modules-grid" aria-label="Tour Modules">
          {curriculum.modules.map((mod) => (
            <article key={mod.id} className="module-card">
              <div className="module-header">
                <span className="module-num">Module {mod.number}</span>
                <h2>{mod.title}</h2>
                <p>{mod.description}</p>
              </div>

              <ol className="module-lessons">
                {mod.lessons.map((lesson) => {
                  const done = visited.has(lesson.slug);
                  return (
                    <li key={lesson.slug}>
                      <a
                        href={`#/lesson/${lesson.slug}`}
                        className={`lesson-row ${done ? 'is-visited' : ''}`}
                        onClick={(e) => {
                          e.preventDefault();
                          navigateToLesson(lesson.slug);
                        }}
                      >
                        <span className="lesson-status-icon" aria-hidden="true">
                          {done ? <CheckCircle2 size={16} /> : <Circle size={16} />}
                        </span>
                        <div className="lesson-row-body">
                          <div className="lesson-row-top">
                            <span className="lesson-index">
                              {String(lesson.index).padStart(2, '0')}
                            </span>
                            <span className="lesson-row-title">{lesson.title}</span>
                            <span className="lesson-minutes">
                              <Clock size={12} />
                              {lesson.readingMinutes}m
                            </span>
                          </div>
                          <p className="lesson-row-summary">{lesson.summary}</p>
                        </div>
                      </a>
                    </li>
                  );
                })}
              </ol>
            </article>
          ))}
        </section>
      </div>
    </main>
  );
}

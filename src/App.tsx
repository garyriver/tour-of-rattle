import { useCallback, useEffect, useRef, useState } from 'react';
import type { CurriculumIndex, LessonFile, TourLesson } from './types/tour.ts';
import { navigateToLesson, parseHashRoute, type Route } from './router.ts';
import {
  applyThemeMode,
  loadThemeMode,
  loadVisitedSlugs,
  markSlugVisited,
  type ThemeMode,
} from './storage.ts';
import { runWorkspace, type RunExecutionResult } from './services/runnerClient.ts';
import { TopBar } from './components/TopBar.tsx';
import { LessonList } from './components/LessonList.tsx';
import { LessonPane } from './components/LessonPane.tsx';
import { WorkspaceEditor } from './components/WorkspaceEditor.tsx';
import { OutputDeck } from './components/OutputDeck.tsx';

const lessonCache = new Map<string, TourLesson>();

export function App() {
  const [curriculum, setCurriculum] = useState<CurriculumIndex | null>(null);
  const [route, setRoute] = useState<Route>(() => parseHashRoute(window.location.hash));
  const [lesson, setLesson] = useState<TourLesson | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [files, setFiles] = useState<LessonFile[]>([]);
  const [activeFilePath, setActiveFilePath] = useState<string>('src/main.rt');
  const [activePresetId, setActivePresetId] = useState<string | null>('verified');
  const [execution, setExecution] = useState<RunExecutionResult | null>(null);
  const [jumpTarget, setJumpTarget] = useState<{ file: string; line: number; seq: number } | null>(
    null,
  );

  const [visited, setVisited] = useState<Set<string>>(() => loadVisitedSlugs());
  const [themeMode, setThemeMode] = useState<ThemeMode>(() => loadThemeMode());
  const [resolvedDark, setResolvedDark] = useState<boolean>(
    () => applyThemeMode(loadThemeMode()) === 'dark',
  );

  const filesRef = useRef(files);
  const lessonRef = useRef(lesson);
  filesRef.current = files;
  lessonRef.current = lesson;

  // Load curriculum index once
  useEffect(() => {
    const base = import.meta.env.BASE_URL || '/';
    fetch(`${base}data/curriculum.json`)
      .then((res) => {
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        return res.json() as Promise<CurriculumIndex>;
      })
      .then(setCurriculum)
      .catch((err: unknown) => {
        setLoadError(err instanceof Error ? err.message : String(err));
      });
  }, []);

  // Listen to URL hash changes
  useEffect(() => {
    const onHash = () => setRoute(parseHashRoute(window.location.hash));
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);

  // Keyboard Alt+Left / Alt+Right lesson navigation
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!e.altKey || !lessonRef.current) return;
      if (e.key === 'ArrowLeft' && lessonRef.current.prevSlug) {
        e.preventDefault();
        navigateToLesson(lessonRef.current.prevSlug);
      } else if (e.key === 'ArrowRight' && lessonRef.current.nextSlug) {
        e.preventDefault();
        navigateToLesson(lessonRef.current.nextSlug);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const applyLessonState = useCallback((loaded: TourLesson) => {
    const initialFiles = loaded.files.map((f) => ({ ...f }));
    setLesson(loaded);
    setFiles(initialFiles);
    setActiveFilePath(initialFiles[0]?.path ?? 'src/main.rt');
    setActivePresetId('verified');
    setExecution(runWorkspace(loaded, initialFiles));
    setVisited(markSlugVisited(loaded.slug));
    document.title = `${loaded.title} — A Tour of Rattle`;
  }, []);

  // Load active lesson JSON when route changes
  useEffect(() => {
    if (route.kind === 'list') {
      setLesson(null);
      document.title = 'Contents — A Tour of Rattle';
      return;
    }

    const cached = lessonCache.get(route.slug);
    if (cached) {
      applyLessonState(cached);
      return;
    }

    const base = import.meta.env.BASE_URL || '/';
    fetch(`${base}data/lessons/${route.slug}.json`)
      .then((res) => {
        if (!res.ok) throw new Error(`Lesson "${route.slug}" not found`);
        return res.json() as Promise<TourLesson>;
      })
      .then((data) => {
        lessonCache.set(route.slug, data);
        applyLessonState(data);
      })
      .catch((err: unknown) => {
        setLoadError(err instanceof Error ? err.message : String(err));
      });
  }, [route, applyLessonState]);

  const handleCycleTheme = () => {
    const order: ThemeMode[] = ['dark', 'light', 'auto'];
    const next = order[(order.indexOf(themeMode) + 1) % order.length];
    setThemeMode(next);
    setResolvedDark(applyThemeMode(next) === 'dark');
  };

  const handleChangeFileContent = useCallback((path: string, content: string) => {
    setFiles((prev) => prev.map((f) => (f.path === path ? { ...f, content } : f)));
    setActivePresetId(null);
  }, []);

  const handleSelectPreset = useCallback(
    (variantId: string) => {
      if (!lesson) return;
      const found = lesson.variants.find((v) => v.id === variantId);
      if (!found) return;
      const nextFiles = found.files.map((f) => ({ ...f }));
      setFiles(nextFiles);
      if (!nextFiles.some((f) => f.path === activeFilePath)) {
        setActiveFilePath(nextFiles[0]?.path ?? 'src/main.rt');
      }
      setActivePresetId(found.id);
      setExecution(runWorkspace(lesson, nextFiles));
    },
    [lesson, activeFilePath],
  );

  const handleReset = useCallback(() => {
    handleSelectPreset('verified');
  }, [handleSelectPreset]);

  const handleProveAndRun = useCallback(() => {
    if (!lessonRef.current) return;
    const res = runWorkspace(lessonRef.current, filesRef.current);
    setActivePresetId(res.matchedPresetId);
    setExecution(res);
  }, []);

  const handleJumpToLocation = useCallback(
    (file: string, line: number) => {
      if (files.some((f) => f.path === file)) {
        setActiveFilePath(file);
      }
      setJumpTarget((prev) => ({ file, line, seq: (prev?.seq ?? 0) + 1 }));
    },
    [files],
  );

  if (loadError) {
    return (
      <div className="app-shell">
        <div className="loading-box error">
          <h2>Failed to Load Tour Data</h2>
          <p>{loadError}</p>
          <button
            type="button"
            className="primary-cta"
            onClick={() => {
              setLoadError(null);
              window.location.hash = '#/list';
            }}
          >
            Open Lesson Index
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <TopBar
        currentLesson={route.kind === 'lesson' ? lesson : null}
        visitedCount={visited.size}
        totalLessons={curriculum?.totalLessons ?? 20}
        themeMode={themeMode}
        onCycleTheme={handleCycleTheme}
      />

      {route.kind === 'list' ? (
        curriculum ? (
          <LessonList curriculum={curriculum} visited={visited} />
        ) : (
          <div className="loading-box">Loading curriculum…</div>
        )
      ) : lesson && execution ? (
        <div className="tour-split">
          <LessonPane
            lesson={lesson}
            activePresetId={activePresetId}
            onSelectPreset={handleSelectPreset}
          />
          <div className="workspace-column">
            <WorkspaceEditor
              files={files}
              baselineFiles={lesson.files}
              activeFilePath={activeFilePath}
              activePresetId={activePresetId}
              variants={lesson.variants}
              isDark={resolvedDark}
              jumpTarget={jumpTarget}
              onSelectFile={setActiveFilePath}
              onChangeFileContent={handleChangeFileContent}
              onSelectPreset={handleSelectPreset}
              onReset={handleReset}
              onProveAndRun={handleProveAndRun}
            />
            <OutputDeck execution={execution} onJumpToLocation={handleJumpToLocation} />
          </div>
        </div>
      ) : (
        <div className="loading-box">Loading lesson…</div>
      )}
    </div>
  );
}

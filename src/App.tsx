import { useCallback, useEffect, useRef, useState } from 'react';
import type { CurriculumIndex, LessonFile, TourLesson } from './types/tour.ts';
import { navigateToLesson, parseHashRoute, type Route } from './router.ts';
import {
  applyThemeMode,
  loadStoredRunnerUrl,
  loadThemeMode,
  loadVisitedSlugs,
  markSlugVisited,
  saveStoredRunnerUrl,
  type ThemeMode,
} from './storage.ts';
import {
  checkRunnerEndpoint,
  discoverRunner,
  runWorkspace,
  runWorkspaceLive,
  type RunExecutionResult,
  type RunnerStatus,
} from './services/runnerClient.ts';
import {
  BrowserCompiler,
  describeStage,
  findBrowserCompiler,
  type BrowserStage,
} from './services/browserCompiler.ts';
import { downloadBytes, type ToolchainManifest } from './browser-compiler/toolchain.ts';
import { TopBar } from './components/TopBar.tsx';
import { LessonList } from './components/LessonList.tsx';
import { LessonPane } from './components/LessonPane.tsx';
import { WorkspaceEditor } from './components/WorkspaceEditor.tsx';
import { OutputDeck } from './components/OutputDeck.tsx';
import { RunnerModal } from './components/RunnerModal.tsx';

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
  const [isRunning, setIsRunning] = useState<boolean>(false);
  const [jumpTarget, setJumpTarget] = useState<{ file: string; line: number; seq: number } | null>(
    null,
  );

  const [runnerStatus, setRunnerStatus] = useState<RunnerStatus>({
    connected: false,
    baseUrl: null,
  });
  const [storedRunnerUrl, setStoredRunnerUrl] = useState<string>(() => loadStoredRunnerUrl());
  const [runnerModalOpen, setRunnerModalOpen] = useState<boolean>(false);

  const [browserToolchain, setBrowserToolchain] = useState<ToolchainManifest | null>(null);
  const [browserStage, setBrowserStage] = useState<BrowserStage | null>(null);
  const browserCompilerRef = useRef<BrowserCompiler | null>(null);
  // A result is shown only if its run is still the latest one.
  const browserRunRef = useRef(0);

  const [visited, setVisited] = useState<Set<string>>(() => loadVisitedSlugs());
  const [themeMode, setThemeMode] = useState<ThemeMode>(() => loadThemeMode());
  const [resolvedDark, setResolvedDark] = useState<boolean>(
    () => applyThemeMode(loadThemeMode()) === 'dark',
  );

  const filesRef = useRef(files);
  const lessonRef = useRef(lesson);
  const runnerStatusRef = useRef(runnerStatus);
  filesRef.current = files;
  lessonRef.current = lesson;
  runnerStatusRef.current = runnerStatus;

  // Auto-discover live runner (Codespaces same-origin, VITE_RUNNER_URL, or local 127.0.0.1:8787)
  useEffect(() => {
    discoverRunner(storedRunnerUrl).then((status) => {
      setRunnerStatus(status);
    });
  }, [storedRunnerUrl]);

  useEffect(() => {
    void findBrowserCompiler().then((manifest) => {
      browserCompilerRef.current = manifest && new BrowserCompiler(manifest);
      setBrowserToolchain(manifest);
    });
    return () => browserCompilerRef.current?.cancel();
  }, []);

  const abandonBrowserRun = useCallback(() => {
    if (!browserCompilerRef.current?.isRunning) return;
    browserRunRef.current += 1;
    browserCompilerRef.current.cancel();
    setBrowserStage(null);
    setIsRunning(false);
  }, []);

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

  useEffect(() => {
    const onHash = () => setRoute(parseHashRoute(window.location.hash));
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);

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

  useEffect(() => {
    abandonBrowserRun();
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
  }, [route, applyLessonState, abandonBrowserRun]);

  const handleCycleTheme = () => {
    const order: ThemeMode[] = ['dark', 'light', 'auto'];
    const next = order[(order.indexOf(themeMode) + 1) % order.length];
    setThemeMode(next);
    setResolvedDark(applyThemeMode(next) === 'dark');
  };

  const handleConnectUrl = async (url: string): Promise<boolean> => {
    const status = await checkRunnerEndpoint(url);
    if (status.connected) {
      saveStoredRunnerUrl(url);
      setStoredRunnerUrl(url.trim().replace(/\/+$/, ''));
      setRunnerStatus(status);
      return true;
    }
    return false;
  };

  const handleDisconnectRunner = () => {
    saveStoredRunnerUrl('');
    setStoredRunnerUrl('');
    setRunnerStatus({ connected: false, baseUrl: null });
  };

  const handleChangeFileContent = useCallback((path: string, content: string) => {
    // The editor also reports a preset that the page has just put into it.
    if (filesRef.current.find((f) => f.path === path)?.content === content) return;
    setFiles((prev) => prev.map((f) => (f.path === path ? { ...f, content } : f)));
    setActivePresetId(null);
  }, []);

  const handleSelectPreset = useCallback(
    (variantId: string) => {
      if (!lesson) return;
      const found = lesson.variants.find((v) => v.id === variantId);
      if (!found) return;
      abandonBrowserRun();
      const nextFiles = found.files.map((f) => ({ ...f }));
      setFiles(nextFiles);
      if (!nextFiles.some((f) => f.path === activeFilePath)) {
        setActiveFilePath(nextFiles[0]?.path ?? 'src/main.rt');
      }
      setActivePresetId(found.id);
      setExecution(runWorkspace(lesson, nextFiles));
    },
    [lesson, activeFilePath, abandonBrowserRun],
  );

  const handleReset = useCallback(() => {
    handleSelectPreset('verified');
  }, [handleSelectPreset]);

  const executeWithMode = useCallback(async (mode: 'proved' | 'unproved') => {
    const currentLesson = lessonRef.current;
    if (!currentLesson) return;

    const currentFiles = filesRef.current;
    const presetCheck = runWorkspace(currentLesson, currentFiles);

    // Instant response if unmodified preset in proved mode and not forcing unproved
    if (mode === 'proved' && !presetCheck.isCustomEdit) {
      setActivePresetId(presetCheck.matchedPresetId);
      setExecution(presetCheck);
      return;
    }

    const live = runnerStatusRef.current;
    if (live.connected && live.baseUrl !== null) {
      setIsRunning(true);
      try {
        const liveRes = await runWorkspaceLive(
          currentLesson,
          currentFiles,
          mode,
          live.baseUrl,
        );
        setActivePresetId(null);
        setExecution(liveRes);
      } catch (err: unknown) {
        const msg = err instanceof Error ? err.message : String(err);
        setExecution({
          ...presetCheck,
          isCustomEdit: false,
          isLiveResult: true,
          snapshot: {
            ...presetCheck.snapshot,
            passed: false,
            verdict: {
              ...presetCheck.snapshot.verdict,
              status: 'failed',
              guarantee: `Runner request failed: ${msg}`,
            },
            diagnostics: [{ severity: 'error', file: 'src/main.rt', line: 1, message: msg }],
          },
        });
      } finally {
        setIsRunning(false);
      }
      return;
    }

    // Without a runner, a custom edit compiles in the browser. That checks no proof.
    const browserCompiler = browserCompilerRef.current;
    if (browserCompiler && presetCheck.isCustomEdit) {
      if (browserCompiler.isRunning) return;
      const run = ++browserRunRef.current;
      setIsRunning(true);
      setBrowserStage({ kind: 'compiling' });
      const result = await browserCompiler.run(currentLesson, currentFiles, (stage) => {
        if (run === browserRunRef.current) setBrowserStage(stage);
      });
      if (run !== browserRunRef.current) return;
      setBrowserStage(null);
      setIsRunning(false);
      setActivePresetId(null);
      setExecution(result);
      return;
    }

    // Static fallback when nothing can compile the edit
    setActivePresetId(presetCheck.matchedPresetId);
    setExecution(presetCheck);
  }, []);

  const handleProveAndRun = useCallback(() => {
    void executeWithMode('proved');
  }, [executeWithMode]);

  const handleFastRun = useCallback(() => {
    void executeWithMode('unproved');
  }, [executeWithMode]);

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
        runnerStatus={runnerStatus}
        onCycleTheme={handleCycleTheme}
        onOpenRunnerModal={() => setRunnerModalOpen(true)}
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
              isLiveConnected={runnerStatus.connected}
              isRunning={isRunning}
              compilesInBrowser={
                !runnerStatus.connected && browserToolchain !== null && activePresetId === null
              }
              browserDownloadBytes={browserToolchain ? downloadBytes(browserToolchain) : 0}
              onStop={browserStage ? () => browserCompilerRef.current?.cancel() : null}
              jumpTarget={jumpTarget}
              onSelectFile={setActiveFilePath}
              onChangeFileContent={handleChangeFileContent}
              onSelectPreset={handleSelectPreset}
              onReset={handleReset}
              onProveAndRun={handleProveAndRun}
              onFastRun={handleFastRun}
            />
            <OutputDeck
              execution={execution}
              progress={browserStage && describeStage(browserStage)}
              onJumpToLocation={handleJumpToLocation}
              onOpenRunnerModal={() => setRunnerModalOpen(true)}
            />
          </div>
        </div>
      ) : (
        <div className="loading-box">Loading lesson…</div>
      )}

      <RunnerModal
        open={runnerModalOpen}
        runnerStatus={runnerStatus}
        compilesInBrowser={browserToolchain !== null}
        initialUrl={storedRunnerUrl}
        onClose={() => setRunnerModalOpen(false)}
        onConnectUrl={handleConnectUrl}
        onDisconnect={handleDisconnectRunner}
      />
    </div>
  );
}

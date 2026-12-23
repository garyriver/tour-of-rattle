import { BookOpen, Github, Moon, Sun, Monitor, Server, ShieldCheck } from 'lucide-react';
import type { TourLesson } from '../types/tour.ts';
import type { ThemeMode } from '../storage.ts';
import type { RunnerStatus } from '../services/runnerClient.ts';
import { navigateToList } from '../router.ts';

interface TopBarProps {
  currentLesson: TourLesson | null;
  visitedCount: number;
  totalLessons: number;
  themeMode: ThemeMode;
  runnerStatus: RunnerStatus;
  onCycleTheme: () => void;
  onOpenRunnerModal: () => void;
}

export function TopBar({
  currentLesson,
  visitedCount,
  totalLessons,
  themeMode,
  runnerStatus,
  onCycleTheme,
  onOpenRunnerModal,
}: TopBarProps) {
  const ThemeIcon = themeMode === 'dark' ? Moon : themeMode === 'light' ? Sun : Monitor;
  const themeLabel =
    themeMode === 'dark' ? 'Dark theme' : themeMode === 'light' ? 'Light theme' : 'System theme';

  return (
    <header className="topbar">
      <div className="topbar-left">
        <a
          href="#/list"
          className="brand-link"
          onClick={(e) => {
            e.preventDefault();
            navigateToList();
          }}
        >
          <span className="brand-mark" aria-hidden="true">
            <ShieldCheck size={17} />
          </span>
          <span className="brand-title">A Tour of Rattle</span>
        </a>

        {currentLesson && (
          <div className="topbar-crumb">
            <span className="crumb-sep">/</span>
            <span className="crumb-module">
              {currentLesson.moduleNumber}. {currentLesson.moduleTitle}
            </span>
            <span className="crumb-badge">
              {currentLesson.index} / {currentLesson.totalLessons}
            </span>
          </div>
        )}
      </div>

      <div className="topbar-right">
        <button
          type="button"
          className={`runner-pill ${runnerStatus.connected ? 'connected' : 'disconnected'}`}
          onClick={onOpenRunnerModal}
          title={
            runnerStatus.connected
              ? 'Connected to live x86-64 Rattle compiler & AnTT prover'
              : 'Connect a live x86-64 Rattle runner or launch in GitHub Codespaces'
          }
        >
          <span className="runner-dot" />
          <Server size={13} />
          <span>{runnerStatus.connected ? 'Live x86-64 Runner' : 'Connect Runner'}</span>
        </button>

        <span className="progress-pill" title="Lessons explored in this browser">
          {visitedCount}/{totalLessons} explored
        </span>

        <button
          type="button"
          className="nav-btn"
          onClick={navigateToList}
          title="View all modules and lessons (/list)"
        >
          <BookOpen size={15} />
          <span>Contents</span>
        </button>

        <button
          type="button"
          className="icon-btn"
          onClick={onCycleTheme}
          aria-label={themeLabel}
          title={themeLabel}
        >
          <ThemeIcon size={16} />
        </button>

        <a
          href="https://github.com/garyriver/tour-of-rattle"
          target="_blank"
          rel="noreferrer"
          className="icon-btn"
          aria-label="GitHub repository"
          title="garyriver/tour-of-rattle on GitHub"
        >
          <Github size={16} />
        </a>
      </div>
    </header>
  );
}

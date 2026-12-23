import { useEffect, useRef } from 'react';
import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers, highlightActiveLine, highlightActiveLineGutter } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { Play, RotateCcw, Square, Zap } from 'lucide-react';
import type { LessonFile, LessonVariant } from '../types/tour.ts';
import { createEditorExtensions } from '../editor/syntax.ts';

const ANTT_SYMBOLS: Array<{ sym: string; tip: string }> = [
  { sym: 'ℕ', tip: 'Natural numbers (u8..u64, usize)' },
  { sym: 'ℤ', tip: 'Signed integers (i8..i64)' },
  { sym: '≡', tip: 'Propositional equality' },
  { sym: '≢', tip: 'Not equal' },
  { sym: '≤', tip: 'Less than or equal' },
  { sym: '≥', tip: 'Greater than or equal' },
  { sym: '×', tip: 'And / product type' },
  { sym: '⊎', tip: 'Or / disjoint union' },
  { sym: '→', tip: 'Implies / function arrow' },
  { sym: 'λ', tip: 'Lambda binder' },
  { sym: '∷', tip: 'List cons' },
  { sym: '?', tip: 'Proof hole (inspect goal)' },
];

interface WorkspaceEditorProps {
  files: LessonFile[];
  baselineFiles: LessonFile[];
  activeFilePath: string;
  activePresetId: string | null;
  variants: LessonVariant[];
  isDark: boolean;
  isLiveConnected: boolean;
  isRunning: boolean;
  /** The next run compiles in the browser, without proofs. */
  compilesInBrowser: boolean;
  browserDownloadBytes: number;
  onStop: (() => void) | null;
  jumpTarget: { file: string; line: number; seq: number } | null;
  onSelectFile: (path: string) => void;
  onChangeFileContent: (path: string, content: string) => void;
  onSelectPreset: (variantId: string) => void;
  onReset: () => void;
  onProveAndRun: () => void;
  onFastRun: () => void;
}

export function WorkspaceEditor({
  files,
  baselineFiles,
  activeFilePath,
  activePresetId,
  variants,
  isDark,
  isLiveConnected,
  isRunning,
  compilesInBrowser,
  browserDownloadBytes,
  onStop,
  jumpTarget,
  onSelectFile,
  onChangeFileContent,
  onSelectPreset,
  onReset,
  onProveAndRun,
  onFastRun,
}: WorkspaceEditorProps) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const runCallbackRef = useRef(onProveAndRun);
  const changeCallbackRef = useRef(onChangeFileContent);
  const activePathRef = useRef(activeFilePath);

  runCallbackRef.current = onProveAndRun;
  changeCallbackRef.current = onChangeFileContent;
  activePathRef.current = activeFilePath;

  const activeFile = files.find((f) => f.path === activeFilePath) ?? files[0];
  const baseMap = new Map(baselineFiles.map((f) => [f.path, f.content]));

  useEffect(() => {
    if (!hostRef.current || !activeFile) return;

    viewRef.current?.destroy();

    const state = EditorState.create({
      doc: activeFile.content,
      extensions: [
        lineNumbers(),
        highlightActiveLineGutter(),
        highlightActiveLine(),
        history(),
        keymap.of([
          {
            key: 'Mod-Enter',
            run: () => {
              runCallbackRef.current();
              return true;
            },
          },
          ...defaultKeymap,
          ...historyKeymap,
        ]),
        ...createEditorExtensions(activeFile.language, isDark),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            changeCallbackRef.current(activePathRef.current, update.state.doc.toString());
          }
        }),
      ],
    });

    const view = new EditorView({
      state,
      parent: hostRef.current,
    });
    viewRef.current = view;

    return () => {
      view.destroy();
      viewRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeFile?.path, activeFile?.language, isDark]);

  useEffect(() => {
    const view = viewRef.current;
    if (!view || !activeFile) return;
    const currentDoc = view.state.doc.toString();
    if (currentDoc !== activeFile.content) {
      view.dispatch({
        changes: { from: 0, to: currentDoc.length, insert: activeFile.content },
      });
    }
  }, [activeFile?.content, activeFile]);

  useEffect(() => {
    if (!jumpTarget || !viewRef.current) return;
    if (jumpTarget.file !== activeFilePath) return;
    const view = viewRef.current;
    const lineCount = view.state.doc.lines;
    const clamped = Math.max(1, Math.min(lineCount, jumpTarget.line));
    const lineInfo = view.state.doc.line(clamped);
    view.dispatch({
      selection: { anchor: lineInfo.from },
      effects: EditorView.scrollIntoView(lineInfo.from, { y: 'center' }),
    });
    view.focus();
  }, [jumpTarget, activeFilePath]);

  const insertSymbol = (sym: string) => {
    const view = viewRef.current;
    if (!view) return;
    const { from, to } = view.state.selection.main;
    view.dispatch({
      changes: { from, to, insert: sym },
      selection: { anchor: from + sym.length },
    });
    view.focus();
  };

  return (
    <div className="editor-panel">
      <div className="editor-toolbar">
        <div className="file-tabs" role="tablist" aria-label="Crate files">
          {files.map((file) => {
            const isModified = baseMap.get(file.path) !== file.content;
            const isActive = file.path === activeFile?.path;
            return (
              <button
                key={file.path}
                type="button"
                role="tab"
                aria-selected={isActive}
                className={`file-tab ${isActive ? 'active' : ''}`}
                onClick={() => onSelectFile(file.path)}
              >
                <span className={`lang-dot lang-${file.language}`} />
                <span>{file.path}</span>
                {isModified && (
                  <span className="modified-dot" title="Modified from Verified baseline" />
                )}
              </button>
            );
          })}
        </div>

        <div className="editor-actions">
          <div className="preset-group" aria-label="Lesson presets">
            {variants.map((v) => (
              <button
                key={v.id}
                type="button"
                className={`preset-pill kind-${v.kind} ${activePresetId === v.id ? 'active' : ''}`}
                onClick={() => onSelectPreset(v.id)}
                title={v.description}
              >
                {v.label}
              </button>
            ))}
          </div>

          <button
            type="button"
            className="toolbar-icon-btn"
            onClick={onReset}
            disabled={isRunning}
            title="Reset crate to Verified baseline"
          >
            <RotateCcw size={14} />
            <span>Reset</span>
          </button>

          {isLiveConnected && (
            <button
              type="button"
              className="toolbar-icon-btn fast-run-btn"
              onClick={onFastRun}
              disabled={isRunning}
              title="Compile & run quickly with --unproved (~50ms, skips AnTT proofs)"
            >
              <Zap size={14} />
              <span>Fast Run</span>
            </button>
          )}

          {onStop ? (
            <button type="button" className="prove-run-btn" onClick={onStop}>
              <Square size={13} fill="currentColor" />
              <span>Stop</span>
            </button>
          ) : (
            <button
              type="button"
              className="prove-run-btn"
              onClick={onProveAndRun}
              disabled={isRunning}
              title={
                compilesInBrowser
                  ? `Compile and run in this browser, without proofs (Ctrl+Enter). The first run downloads ${Math.round(browserDownloadBytes / 1e6)} MB.`
                  : 'Verify contracts with AnTT and run binary (Ctrl+Enter)'
              }
            >
              <Play size={14} fill="currentColor" />
              <span>
                {isRunning ? 'Proving…' : compilesInBrowser ? 'Compile & Run' : 'Prove & Run'}
              </span>
            </button>
          )}
        </div>
      </div>

      <div className="symbol-bar" aria-label="Insert AnTT math symbol">
        <span className="symbol-bar-label">AnTT:</span>
        {ANTT_SYMBOLS.map(({ sym, tip }) => (
          <button
            key={sym}
            type="button"
            className="sym-btn"
            onClick={() => insertSymbol(sym)}
            title={`${sym} — ${tip}`}
          >
            {sym}
          </button>
        ))}
      </div>

      <div className="codemirror-host" ref={hostRef} />
    </div>
  );
}

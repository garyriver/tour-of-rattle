import { StreamLanguage, HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { tags } from '@lezer/highlight';
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import type { FileLanguage } from '../types/tour.ts';

const RATTLE_KEYWORDS = new Set([
  'fn', 'pub', 'let', 'mut', 'struct', 'enum', 'impl', 'trait', 'type', 'const',
  'static', 'mod', 'use', 'as', 'where', 'if', 'else', 'match', 'for', 'in',
  'while', 'loop', 'return', 'break', 'continue', 'unsafe', 'extern', 'safe',
  'async', 'await', 'move', 'ref', 'self', 'Self', 'true', 'false', 'pin', 'dyn',
]);

const RATTLE_SPEC_KEYWORDS = new Set([
  'requires', 'ensures', 'always', 'ghost', 'total_if', 'panics_only_if',
  'result', 'old', 'new', 'now', 'specs', 'types', 'io',
]);

const RATTLE_TYPES = new Set([
  'u8', 'u16', 'u32', 'u64', 'usize', 'i8', 'i16', 'i32', 'i64', 'isize',
  'f32', 'f64', 'bool', 'char', 'str', 'String', 'Vec', 'Option', 'Some', 'None',
  'Result', 'Ok', 'Err', 'Box', 'Arc', 'Mutex', 'MutexGuard', 'Drop', 'Copy',
  'Clone', 'PartialEq', 'Eq', 'Ord', 'PartialOrd', 'Model', 'Value',
]);

const ANTT_KEYWORDS = new Set([
  'from', 'use', 'as', 'mod', 'where', 'pub', 'abbrev', 'unfoldable', 'ruleset',
  'record', 'elim', 'let', 'in', 'do', 'unfolding', 'axiom', 'mutual', 'data', 'open',
]);

const ANTT_TACTICS = new Set([
  'auto', 'omega', 'grind', 'grind_qf', 'simp', 'cc', 'refl', 'absurd',
  'search', 'grw', 'rw', 'assumption', 'hlevel', 'first_of', 'only',
]);

export const rattleLanguage = StreamLanguage.define({
  startState: () => ({ inBlockComment: false }),
  token(stream, state) {
    if (state.inBlockComment) {
      if (stream.skipTo('*/')) {
        stream.next();
        stream.next();
        state.inBlockComment = false;
      } else {
        stream.skipToEnd();
      }
      return 'comment';
    }
    if (stream.eatSpace()) return null;
    if (stream.match('//')) {
      stream.skipToEnd();
      return 'comment';
    }
    if (stream.match('/*')) {
      state.inBlockComment = true;
      return 'comment';
    }
    if (stream.match(/^#!?\[[^\]]*\]/)) {
      return 'meta';
    }
    if (stream.match(/^"(?:[^"\\]|\\.)*"/)) {
      return 'string';
    }
    if (stream.match(/^\b\d[\d_]*([uif]\d+|usize|isize)?\b/)) {
      return 'number';
    }
    if (stream.match(/^(prove!|println!|write!|format!|vec!|assert!)/)) {
      return 'macroName';
    }
    if (stream.match(/^[ℕℤ≡≢≤≥×⊎→↔λ∷⊢⊤⊥¬]/)) {
      return 'operator';
    }
    if (stream.match(/^[A-Za-z_][A-Za-z0-9_-]*/)) {
      const w = stream.current();
      if (RATTLE_SPEC_KEYWORDS.has(w)) return 'atom';
      if (RATTLE_KEYWORDS.has(w)) return 'keyword';
      if (RATTLE_TYPES.has(w) || /^[A-Z]/.test(w)) return 'typeName';
      return 'variableName';
    }
    stream.next();
    return null;
  },
});

export const anttLanguage = StreamLanguage.define({
  startState: () => ({ depth: 0 }),
  token(stream, state) {
    if (state.depth > 0) {
      while (!stream.eol()) {
        if (stream.match('{-')) state.depth += 1;
        else if (stream.match('-}')) {
          state.depth -= 1;
          if (state.depth === 0) break;
        } else stream.next();
      }
      return 'comment';
    }
    if (stream.eatSpace()) return null;
    if (stream.match('--')) {
      stream.skipToEnd();
      return 'comment';
    }
    if (stream.match('{-')) {
      state.depth = 1;
      return 'comment';
    }
    if (stream.match(/^"(?:[^"\\]|\\.)*"/)) {
      return 'string';
    }
    if (stream.match(/^\?[A-Za-z0-9_-]*/)) {
      return 'invalid';
    }
    if (stream.match(/^\b\d+\b/)) {
      return 'number';
    }
    if (stream.match(/^(ℕ|ℤ|Type|Bool|List|Option|Some|None|ThisTarget)\b/)) {
      return 'typeName';
    }
    if (stream.match(/^[≡≢≤≥×⊎→↔λ∷⊢⊤⊥¬⦃⦄↦∙∗]/)) {
      return 'operator';
    }
    if (stream.match(/^[A-Za-z_][A-Za-z0-9_?'-]*/)) {
      const w = stream.current();
      if (ANTT_KEYWORDS.has(w)) return 'keyword';
      if (ANTT_TACTICS.has(w)) return 'atom';
      if (/^[A-Z]/.test(w)) return 'typeName';
      return 'variableName';
    }
    stream.next();
    return null;
  },
});

export function createEditorExtensions(language: FileLanguage, isDark: boolean): Extension[] {
  const langExt = language === 'antt' ? anttLanguage : rattleLanguage;

  const highlight = HighlightStyle.define(
    isDark
      ? [
          { tag: tags.keyword, color: '#f59e0b', fontWeight: '600' },
          { tag: tags.atom, color: '#38bdf8', fontWeight: '600' },
          { tag: tags.typeName, color: '#a78bfa' },
          { tag: tags.macroName, color: '#fb923c', fontWeight: '600' },
          { tag: tags.meta, color: '#34d399' },
          { tag: tags.string, color: '#86efac' },
          { tag: tags.number, color: '#fda4af' },
          { tag: tags.operator, color: '#67e8f9', fontWeight: '600' },
          { tag: tags.comment, color: '#71717a', fontStyle: 'italic' },
          { tag: tags.invalid, color: '#f87171', fontWeight: '700' },
        ]
      : [
          { tag: tags.keyword, color: '#b45309', fontWeight: '600' },
          { tag: tags.atom, color: '#0369a1', fontWeight: '600' },
          { tag: tags.typeName, color: '#6d28d9' },
          { tag: tags.macroName, color: '#c2410c', fontWeight: '600' },
          { tag: tags.meta, color: '#047857' },
          { tag: tags.string, color: '#15803d' },
          { tag: tags.number, color: '#be123c' },
          { tag: tags.operator, color: '#0e7490', fontWeight: '600' },
          { tag: tags.comment, color: '#71717a', fontStyle: 'italic' },
          { tag: tags.invalid, color: '#dc2626', fontWeight: '700' },
        ],
  );

  const baseTheme = EditorView.theme(
    {
      '&': {
        height: '100%',
        fontSize: '13.5px',
        backgroundColor: isDark ? '#121215' : '#ffffff',
        color: isDark ? '#e4e4e7' : '#18181b',
      },
      '.cm-scroller': {
        fontFamily: "'JetBrains Mono', 'Noto Sans Math', monospace",
        lineHeight: '1.58',
      },
      '.cm-gutters': {
        backgroundColor: isDark ? '#16161a' : '#f4f4f5',
        color: isDark ? '#52525b' : '#a1a1aa',
        borderRight: isDark ? '1px solid #27272a' : '1px solid #e4e4e7',
      },
      '.cm-activeLine': {
        backgroundColor: isDark ? 'rgba(217, 119, 54, 0.07)' : 'rgba(217, 119, 54, 0.06)',
      },
      '.cm-activeLineGutter': {
        backgroundColor: isDark ? '#1f1f24' : '#e4e4e7',
        color: isDark ? '#f4f4f5' : '#18181b',
      },
      '.cm-selectionBackground, ::selection': {
        backgroundColor: isDark ? 'rgba(217, 119, 54, 0.28) !important' : 'rgba(217, 119, 54, 0.22) !important',
      },
      '.cm-cursor': {
        borderLeftColor: '#D97736',
      },
    },
    { dark: isDark },
  );

  return [langExt, syntaxHighlighting(highlight), baseTheme];
}

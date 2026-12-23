const VISITED_KEY = 'tour-of-rattle:visited-v1';
const THEME_KEY = 'tour-of-rattle:theme-v1';

export type ThemeMode = 'dark' | 'light' | 'auto';

export function loadVisitedSlugs(): Set<string> {
  try {
    const raw = window.localStorage.getItem(VISITED_KEY);
    if (!raw) return new Set();
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? new Set(parsed.filter((x) => typeof x === 'string')) : new Set();
  } catch {
    return new Set();
  }
}

export function markSlugVisited(slug: string): Set<string> {
  const next = loadVisitedSlugs();
  next.add(slug);
  try {
    window.localStorage.setItem(VISITED_KEY, JSON.stringify([...next]));
  } catch {
    // ignore storage quota errors
  }
  return next;
}

export function loadThemeMode(): ThemeMode {
  try {
    const val = window.localStorage.getItem(THEME_KEY);
    if (val === 'dark' || val === 'light' || val === 'auto') return val;
  } catch {
    // ignore
  }
  return 'dark';
}

export function applyThemeMode(mode: ThemeMode): 'dark' | 'light' {
  try {
    window.localStorage.setItem(THEME_KEY, mode);
  } catch {
    // ignore
  }
  const prefersDark =
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-color-scheme: dark)').matches;
  const resolved: 'dark' | 'light' = mode === 'auto' ? (prefersDark ? 'dark' : 'light') : mode;
  document.documentElement.setAttribute('data-theme', resolved);
  return resolved;
}

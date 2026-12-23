export type Route =
  | { kind: 'list' }
  | { kind: 'lesson'; slug: string };

export function parseHashRoute(hash: string, defaultSlug = '01-hello-dialect'): Route {
  const cleaned = hash.replace(/^#\/?/, '').trim();
  if (!cleaned) {
    return { kind: 'lesson', slug: defaultSlug };
  }
  if (cleaned === 'list' || cleaned === 'tour/list') {
    return { kind: 'list' };
  }
  const lessonMatch = cleaned.match(/^lesson\/([a-z0-9-]+)$/i);
  if (lessonMatch) {
    return { kind: 'lesson', slug: lessonMatch[1] };
  }
  return { kind: 'list' };
}

export function navigateToList(): void {
  window.location.hash = '#/list';
}

export function navigateToLesson(slug: string): void {
  window.location.hash = `#/lesson/${slug}`;
}

import type { CompilerDiagnostic, OpenGoal, VerdictInfo } from '../src/types/tour.ts';

export function parseDiagnostics(rawLog: string): CompilerDiagnostic[] {
  const diagnostics: CompilerDiagnostic[] = [];
  const lines = rawLog.split(/\r?\n/);

  for (const line of lines) {
    // Match standard compiler style: path/to/file.rt:12:5: error: message
    const locMatch = line.match(
      /(?:^|\s)([^\s:]+\.(?:rt|rs|antt)):(\d+)(?::\d+)?:\s*(error|warning|note):\s*(.+)$/i,
    );
    if (locMatch) {
      const file = locMatch[1].replace(/^.*\/(src|specs|proofs)\//, '$1/');
      diagnostics.push({
        severity: locMatch[3].toLowerCase() as 'error' | 'warning' | 'note',
        file,
        line: Number(locMatch[2]),
        message: locMatch[4].trim(),
      });
      continue;
    }

    // Match plain `error: ...` lines
    const plainErr = line.match(/^\s*(error|warning):\s*(.+)$/i);
    if (plainErr) {
      diagnostics.push({
        severity: plainErr[1].toLowerCase() as 'error' | 'warning',
        file: 'src/main.rt',
        line: 1,
        message: plainErr[2].trim(),
      });
    }
  }

  return diagnostics;
}

export function parseOpenGoals(rawLog: string): OpenGoal[] {
  const goals: OpenGoal[] = [];
  const lines = rawLog.split(/\r?\n/);

  let current: OpenGoal | null = null;
  for (const line of lines) {
    const goalHeader = line.match(/^\s*goal\s+([^\s:]+)(?:\s+at\s+([^\s:]+:\d+(?::\d+)?))?/);
    if (goalHeader) {
      if (current) goals.push(current);
      current = {
        name: goalHeader[1],
        location: goalHeader[2]?.replace(/^.*\/(src|specs|proofs)\//, '$1/'),
        context: [],
        target: '',
      };
      continue;
    }

    if (current) {
      const turnstile = line.match(/⊢\s*(.+)$/);
      if (turnstile) {
        current.target = turnstile[1].trim();
        goals.push(current);
        current = null;
      } else if (line.trim().length > 0 && !line.startsWith('error')) {
        current.context.push(line.trim());
      }
    }
  }
  if (current) goals.push(current);
  return goals;
}

export function parseAxioms(rawLog: string): string[] {
  const axioms = new Set<string>();
  for (const line of rawLog.split(/\r?\n/)) {
    const m = line.match(/\b(Prim\.Axiom\.[A-Za-z0-9_.-]+|[A-Z][A-Za-z0-9_]*\.[A-Za-z0-9_.-]+)\b/);
    if (m && (line.includes('axiom') || m[1].startsWith('Prim.Axiom.'))) {
      axioms.add(m[1]);
    }
  }
  return [...axioms];
}

export function extractFunctionAssembly(objdumpText: string, preferredSymbol?: string): string {
  if (!objdumpText.trim()) return '';
  const blocks = objdumpText.split(/\n(?=[0-9a-fA-F]+ <[^>]+>:)/);
  const pick =
    (preferredSymbol && blocks.find((b) => b.includes(preferredSymbol))) ||
    blocks.find((b) => /<[^>]*(dot4|max|at_checked|transfer|small|find|redeem|main)[^>]*>:/.test(b)) ||
    blocks[0] ||
    '';

  const trimmed = pick
    .split(/\r?\n/)
    .slice(0, 28)
    .map((line) => line.replace(/^\s*[0-9a-f]+:\s+(?:[0-9a-f]{2}\s+)+/i, '  '))
    .join('\n')
    .trim();

  return trimmed;
}

export function summarizeVerdict(
  passed: boolean,
  sourceText: string,
  axioms: string[],
  fallbackGuarantee: string,
): VerdictInfo {
  if (!passed) {
    return {
      status: 'failed',
      guarantee: fallbackGuarantee || 'Verification failed — no executable emitted',
      total: false,
      neverPanics: false,
      ioPolicy: sourceText.includes('#![dialect(Rust)]') ? 'unconfined' : 'NoIo',
      axioms: [],
    };
  }
  const isDialect = sourceText.includes('#![dialect(Rust)]');
  const isTotal = sourceText.includes('#![total]') || sourceText.includes('#[total]');
  return {
    status: 'proved',
    guarantee: fallbackGuarantee,
    total: isTotal && !isDialect,
    neverPanics: isTotal && !isDialect,
    ioPolicy: isDialect ? 'unconfined' : 'NoIo',
    axioms,
  };
}

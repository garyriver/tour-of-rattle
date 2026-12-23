import type { CompilerDiagnostic, OpenGoal, VerdictInfo } from '../src/types/tour.ts';

function normalizeCratePath(rawPath: string): string {
  return rawPath.replace(/^.*\/(src|specs|proofs)\//, '$1/');
}

export function parseDiagnostics(rawLog: string): CompilerDiagnostic[] {
  const diagnostics: CompilerDiagnostic[] = [];
  const lines = rawLog.split(/\r?\n/);

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];

    // Style 1: path/to/file.rt:12:5: error: message
    const locMatch = line.match(
      /(?:^|\s)([^\s:]+\.(?:rt|rs|antt)):(\d+)(?::\d+)?:\s*(error|warning|note):\s*(.+)$/i,
    );
    if (locMatch) {
      diagnostics.push({
        severity: locMatch[3].toLowerCase() as 'error' | 'warning' | 'note',
        file: normalizeCratePath(locMatch[1]),
        line: Number(locMatch[2]),
        message: locMatch[4].trim(),
      });
      continue;
    }

    // Style 2 (Rattle/Rustc): `error: message` followed by `  --> path/to/file.rt:12:5`
    const rustcErr = line.match(/^\s*(error|warning|note)(?:\[[^\]]+\])?:\s*(.+)$/i);
    if (rustcErr) {
      let file = 'src/main.rt';
      let lineNum = 1;
      const nextArrow = lines[i + 1]?.match(/^\s*-->\s*([^\s:]+\.(?:rt|rs|antt)):(\d+)/);
      if (nextArrow) {
        file = normalizeCratePath(nextArrow[1]);
        lineNum = Number(nextArrow[2]);
        i += 1;
      }
      diagnostics.push({
        severity: rustcErr[1].toLowerCase() as 'error' | 'warning' | 'note',
        file,
        line: lineNum,
        message: rustcErr[2].trim(),
      });
    }
  }

  return diagnostics;
}

export function parseOpenGoals(rawLog: string): OpenGoal[] {
  const goals: OpenGoal[] = [];
  const lines = rawLog.split(/\r?\n/);

  let currentFile = 'src/main.rt';
  let current: OpenGoal | null = null;

  for (const line of lines) {
    const arrowMatch = line.match(/^\s*-->\s*([^\s:]+\.(?:rt|rs|antt)):(\d+)/);
    if (arrowMatch) {
      currentFile = normalizeCratePath(arrowMatch[1]);
    }

    // Rattle prover style: `    goal returns, line 27 : ⟦result ≡ 2⟧ where ...`
    const rattleGoal = line.match(/^\s*goal\s+([^,:]+),\s*line\s+(\d+)\s*:\s*(.+)$/);
    if (rattleGoal) {
      if (current) goals.push(current);
      goals.push({
        name: rattleGoal[1].trim(),
        location: `${currentFile}:${rattleGoal[2]}`,
        context: [],
        target: rattleGoal[3].trim(),
      });
      current = null;
      continue;
    }

    // AnTT hole style: `goal NAME at path:line:col` ... `⊢ target`
    const goalHeader = line.match(/^\s*goal\s+([^\s:,]+)(?:\s+at\s+([^\s:]+:\d+(?::\d+)?))?/);
    if (goalHeader) {
      if (current) goals.push(current);
      current = {
        name: goalHeader[1],
        location: goalHeader[2] ? normalizeCratePath(goalHeader[2]) : undefined,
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
  if (current && current.target) goals.push(current);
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
    blocks.find((b) =>
      /<[^>]*(dot4|max|at_checked|transfer|small|find|redeem|count_zeros|main)[^>]*>:/.test(b),
    ) ||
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

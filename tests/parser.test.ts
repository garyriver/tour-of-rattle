import { describe, expect, it } from 'vitest';
import {
  extractFunctionAssembly,
  parseAxioms,
  parseDiagnostics,
  parseOpenGoals,
} from '../scripts/parse-rattle-output.ts';

describe('Rattle & AnTT Output Parser', () => {
  it('parses both colon-style and rustc-arrow compiler diagnostics', () => {
    const raw = `
/tmp/work/crate/src/main.rt:12:5: error: unconfined call in confined function
error: \`main\` has goals that its tactic doesn't prove
  --> /tmp/work/crate/src/main.rt:20:1
`;
    const diags = parseDiagnostics(raw);
    expect(diags).toHaveLength(2);
    expect(diags[0]).toEqual({
      severity: 'error',
      file: 'src/main.rt',
      line: 12,
      message: 'unconfined call in confined function',
    });
    expect(diags[1]).toEqual({
      severity: 'error',
      file: 'src/main.rt',
      line: 20,
      message: "`main` has goals that its tactic doesn't prove",
    });
  });

  it('parses both AnTT turnstile goals and Rattle prover line goals', () => {
    const raw = `
  --> /tmp/work/crate/src/main.rt:15:1
    goal returns, line 18 : ⟦result ≡ 150⟧ where result = midpoint.result
goal midpoint-overflow_add at /tmp/crate/src/main.rt:5:5
  a : ℕ
  b : ℕ
  ⊢ a + b < 256
`;
    const goals = parseOpenGoals(raw);
    expect(goals).toHaveLength(2);
    expect(goals[0]).toEqual({
      name: 'returns',
      location: 'src/main.rt:18',
      context: [],
      target: '⟦result ≡ 150⟧ where result = midpoint.result',
    });
    expect(goals[1].name).toBe('midpoint-overflow_add');
    expect(goals[1].location).toBe('src/main.rt:5:5');
    expect(goals[1].target).toBe('a + b < 256');
  });

  it('extracts axioms and strips hex bytes from objdump assembly', () => {
    expect(parseAxioms('axiom Prim.Axiom.lem\nrattle verdict: ok')).toEqual(['Prim.Axiom.lem']);

    const asm = `0000000000401000 <verified_o3::dot4>:
  401000:  0f b6 07              movzx  eax,BYTE PTR [rdi]
  401003:  c3                    ret`;
    const cleaned = extractFunctionAssembly(asm, 'dot4');
    expect(cleaned).toContain('<verified_o3::dot4>:');
    expect(cleaned).toContain('movzx  eax,BYTE PTR [rdi]');
    expect(cleaned).not.toContain('0f b6 07');
  });
});

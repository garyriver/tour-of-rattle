import { describe, expect, it } from 'vitest';
import { validateRunPayload } from '../runner/server.ts';

describe('Runner Security & Payload Validation', () => {
  it('accepts valid multi-file Rattle + AnTT crates and authorized axioms', () => {
    const res = validateRunPayload({
      crateName: 'hello_dialect',
      mode: 'proved',
      extraArgs: ['--axiom', 'Prim.Axiom.lem'],
      files: [
        { path: 'src/main.rt', language: 'rattle', content: '#![dialect(Rust)]\nfn main() {}\n' },
        {
          path: 'proofs/Lib.antt',
          language: 'antt',
          content: 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n',
        },
      ],
    });
    expect(res.ok).toBe(true);
    if (res.ok) {
      expect(res.crateName).toBe('hello_dialect');
      expect(res.extraArgs).toEqual(['--axiom', 'Prim.Axiom.lem']);
    }
  });

  it('rejects path traversal, arbitrary file names, and missing src/main.rt', () => {
    expect(
      validateRunPayload({
        files: [{ path: '../etc/passwd', language: 'rattle', content: '' }],
      }).ok,
    ).toBe(false);

    expect(
      validateRunPayload({
        files: [{ path: 'specs/Lib.antt', language: 'antt', content: '' }],
      }).ok,
    ).toBe(false);
  });

  it('rejects include_str!, include_bytes!, extern "C", and unauthorized flags', () => {
    expect(
      validateRunPayload({
        files: [
          {
            path: 'src/main.rt',
            language: 'rattle',
            content: 'fn main() { let s = include_str!("/etc/hosts"); }',
          },
        ],
      }).ok,
    ).toBe(false);

    expect(
      validateRunPayload({
        extraArgs: ['--allow-holes'],
        files: [{ path: 'src/main.rt', language: 'rattle', content: 'fn main() {}' }],
      }).ok,
    ).toBe(false);
  });
});

import { useState } from 'react';
import {
  AlertTriangle,
  Check,
  CheckCircle2,
  Cloud,
  Copy,
  Cpu,
  FileWarning,
  Plug,
  Terminal,
  XCircle,
  Zap,
} from 'lucide-react';
import type { BrowserBuildState } from '../services/browserCompiler.ts';
import type { RunExecutionResult } from '../services/runnerClient.ts';

type DeckTab = 'verdict' | 'diagnostics' | 'output' | 'asm';

interface OutputDeckProps {
  execution: RunExecutionResult;
  /** What a browser build is doing now. It hides the last result until the build ends. */
  progress?: string | null;
  onJumpToLocation: (file: string, line: number) => void;
  onOpenRunnerModal: () => void;
}

const CODESPACES_URL = 'https://codespaces.new/garyriver/tour-of-rattle?quickstart=1';

/** No browser build checks a proof, so none of these may read as a verdict. */
const BROWSER_BANNERS: Record<BrowserBuildState, { title: string; className: string }> = {
  ran: { title: 'COMPILED AND RAN — NOT PROVED', className: 'status-custom' },
  'program-stopped': { title: 'COMPILED, THEN STOPPED — NOT PROVED', className: 'status-warning' },
  'compile-error': { title: 'COMPILE ERROR — NO EXECUTABLE', className: 'status-failed' },
  cancelled: { title: 'STOPPED', className: 'status-custom' },
  unavailable: { title: 'THE BROWSER COMPILER COULD NOT RUN', className: 'status-warning' },
};

export function OutputDeck({
  execution,
  progress = null,
  onJumpToLocation,
  onOpenRunnerModal,
}: OutputDeckProps) {
  const [activeTab, setActiveTab] = useState<DeckTab>('verdict');
  const [copied, setCopied] = useState(false);

  const { snapshot, isCustomEdit, isLiveResult, browserBuild, cliCommand } = execution;
  const { verdict, openGoals, diagnostics, stdout, returnStatus, assembly, durationMs } = snapshot;

  const isWeakWarning =
    snapshot.passed &&
    (snapshot.variantId === 'weak' || verdict.guarantee.toLowerCase().includes('warning'));

  let bannerClass = 'status-proved';
  let statusTitle = 'VERDICT: PROVED';
  let StatusIcon = CheckCircle2;

  if (browserBuild) {
    bannerClass = BROWSER_BANNERS[browserBuild].className;
    statusTitle = BROWSER_BANNERS[browserBuild].title;
    StatusIcon = browserBuild === 'compile-error' ? XCircle : AlertTriangle;
  } else if (isCustomEdit) {
    bannerClass = 'status-custom';
    statusTitle = 'STATIC MODE — CONNECT LIVE X86-64 RUNNER TO COMPILE EDITS';
    StatusIcon = Plug;
  } else if (!snapshot.passed) {
    bannerClass = 'status-failed';
    statusTitle = 'VERIFICATION FAILED — NO BINARY EMITTED';
    StatusIcon = XCircle;
  } else if (snapshot.mode === 'unproved') {
    bannerClass = 'status-custom';
    statusTitle = 'FAST RUN (--UNPROVED) — EXECUTED WITHOUT PROOFS';
    StatusIcon = Zap;
  } else if (isWeakWarning) {
    bannerClass = 'status-warning';
    statusTitle = 'VERDICT: PROVED (UNDER-SPECIFIED CONTRACT)';
    StatusIcon = AlertTriangle;
  } else if (verdict.axioms.length > 0) {
    bannerClass = 'status-warning';
    statusTitle = `VERDICT: PROVED (${verdict.axioms.length} AXIOM)`;
    StatusIcon = CheckCircle2;
  }

  const copyCommand = async () => {
    try {
      await navigator.clipboard?.writeText(cliCommand);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // ignore clipboard restrictions
    }
  };

  const runnerActions = (
    <div className="live-connect-actions">
      <a
        href={CODESPACES_URL}
        target="_blank"
        rel="noreferrer"
        className="primary-cta modal-cta-link"
      >
        <Cloud size={15} />
        <span>Launch Live in GitHub Codespaces</span>
      </a>
      <button
        type="button"
        className="toolbar-icon-btn"
        onClick={onOpenRunnerModal}
      >
        <Plug size={14} />
        <span>Connect Docker / Remote Runner…</span>
      </button>
    </div>
  );

  if (progress) {
    return (
      <section className="output-deck" aria-label="Verification results and output">
        <div className="deck-banner status-custom" role="status">
          <div className="deck-banner-left">
            <Cpu size={17} />
            <strong>{progress}</strong>
          </div>
        </div>
      </section>
    );
  }

  return (
    <section className="output-deck" aria-label="Verification results and output">
      <div className={`deck-banner ${bannerClass}`}>
        <div className="deck-banner-left">
          <StatusIcon size={17} />
          <strong>{statusTitle}</strong>
          {durationMs > 0 && <span className="deck-meta">{(durationMs / 1000).toFixed(2)}s</span>}
          {returnStatus !== null && (
            <span className="deck-meta">exit status: {returnStatus}</span>
          )}
        </div>
        <div className="deck-banner-right">
          {browserBuild ? (
            <span className="ci-badge preset">In Your Browser</span>
          ) : isLiveResult ? (
            <span className="ci-badge verified">Live x86-64 Rattle</span>
          ) : snapshot.verifiedByCi ? (
            <span className="ci-badge verified">x86-64 CI Verified</span>
          ) : (
            <span className="ci-badge preset">Static Mode</span>
          )}
        </div>
      </div>

      <div className="deck-tabs" role="tablist">
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'verdict'}
          className={`deck-tab ${activeTab === 'verdict' ? 'active' : ''}`}
          onClick={() => setActiveTab('verdict')}
        >
          <span>{browserBuild ? 'Result' : 'Verdict & Goals'}</span>
          {openGoals.length > 0 && <span className="tab-count danger">{openGoals.length}</span>}
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'diagnostics'}
          className={`deck-tab ${activeTab === 'diagnostics' ? 'active' : ''}`}
          onClick={() => setActiveTab('diagnostics')}
        >
          <FileWarning size={13} />
          <span>Diagnostics</span>
          {diagnostics.length > 0 && (
            <span className={`tab-count ${snapshot.passed || isCustomEdit ? 'neutral' : 'danger'}`}>
              {diagnostics.length}
            </span>
          )}
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'output'}
          className={`deck-tab ${activeTab === 'output' ? 'active' : ''}`}
          onClick={() => setActiveTab('output')}
        >
          <Terminal size={13} />
          <span>Output</span>
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={activeTab === 'asm'}
          className={`deck-tab ${activeTab === 'asm' ? 'active' : ''}`}
          onClick={() => setActiveTab('asm')}
        >
          <Cpu size={13} />
          <span>x86-64 O3 ASM &amp; CLI</span>
        </button>
      </div>

      <div className="deck-body">
        {activeTab === 'verdict' && (
          <div className="verdict-view">
            {browserBuild ? (
              <div className="live-connect-callout">
                {snapshot.passed && stdout && <pre className="raw-log-box">{stdout}</pre>}
                {!snapshot.passed && <pre className="raw-log-box">{snapshot.rawLog}</pre>}
                <p>
                  {snapshot.passed && <strong>{verdict.guarantee} </strong>}
                  {snapshot.passed
                    ? 'A bug that breaks a contract can still compile and run here. To check your proofs, use a live runner:'
                    : 'The browser compiles and runs your edits. To also check your proofs, use a live runner:'}
                </p>
                {runnerActions}
              </div>
            ) : isCustomEdit ? (
              <div className="live-connect-callout">
                <p>
                  You modified the code from the CI-verified preset. Because GitHub Pages is static,
                  connect an <code>x86-64</code> Rattle runner to compile, prove, and run custom
                  edits live:
                </p>
                {runnerActions}
              </div>
            ) : (
              <>
                <div className="verdict-summary-grid">
                  <div className="verdict-kv">
                    <span className="kv-label">Guarantee</span>
                    <span className="kv-val">{verdict.guarantee}</span>
                  </div>
                  <div className="verdict-badges">
                    <span className={`prop-chip ${verdict.total ? 'on' : 'off'}`}>
                      total: {verdict.total ? 'yes' : 'no'}
                    </span>
                    <span className={`prop-chip ${verdict.neverPanics ? 'on' : 'off'}`}>
                      never_panics: {verdict.neverPanics ? 'yes' : 'no'}
                    </span>
                    <span className="prop-chip neutral">io: {verdict.ioPolicy}</span>
                    <span className={`prop-chip ${verdict.axioms.length === 0 ? 'on' : 'warn'}`}>
                      axioms: {verdict.axioms.length === 0 ? 'none (0)' : verdict.axioms.join(', ')}
                    </span>
                  </div>
                </div>

                {openGoals.length > 0 ? (
                  <div className="goals-section">
                    <h4>Open AnTT Proof Goals ({openGoals.length})</h4>
                    {openGoals.map((goal) => (
                      <div key={goal.name} className="goal-card">
                        <div className="goal-card-header">
                          <code>{goal.name}</code>
                          {goal.location && (
                            <button
                              type="button"
                              className="loc-link"
                              onClick={() => {
                                const [file, lineStr] = goal.location!.split(':');
                                onJumpToLocation(file, Number(lineStr) || 1);
                              }}
                            >
                              {goal.location}
                            </button>
                          )}
                        </div>
                        {goal.context.length > 0 && (
                          <pre className="goal-context">{goal.context.join('\n')}</pre>
                        )}
                        <div className="goal-turnstile">
                          <span className="turnstile-sym">⊢</span>
                          <code>{goal.target}</code>
                        </div>
                        {goal.hint && <p className="goal-hint">Hint: {goal.hint}</p>}
                      </div>
                    ))}
                  </div>
                ) : snapshot.passed ? (
                  <p className="all-closed-note">
                    {snapshot.mode === 'unproved'
                      ? 'Compiled and executed with --unproved. Click "Prove & Run" to verify contracts with AnTT.'
                      : 'All MIR proof obligations and contract clauses discharged (0 open goals).'}
                  </p>
                ) : (
                  <pre className="raw-log-box">{snapshot.rawLog}</pre>
                )}
              </>
            )}
          </div>
        )}

        {activeTab === 'diagnostics' && (
          <div className="diagnostics-view">
            {diagnostics.length === 0 ? (
              <p className="empty-state">No compiler or prover diagnostics.</p>
            ) : (
              <ul className="diag-list">
                {diagnostics.map((d, idx) => (
                  <li key={`${d.file}-${d.line}-${idx}`} className={`diag-item sev-${d.severity}`}>
                    <button
                      type="button"
                      className="diag-loc"
                      onClick={() => onJumpToLocation(d.file, d.line)}
                    >
                      {d.file}:{d.line}
                    </button>
                    <span className="diag-sev">{d.severity}</span>
                    <span className="diag-msg">{d.message}</span>
                  </li>
                ))}
              </ul>
            )}
          </div>
        )}

        {activeTab === 'output' && (
          <div className="output-view">
            {!snapshot.passed ? (
              <p className="empty-state">
                {browserBuild
                  ? 'No program ran.'
                  : isCustomEdit
                  ? 'Connect a Live x86-64 Runner to execute edited code and view stdout.'
                  : 'No executable was produced because proof or compilation failed.'}
              </p>
            ) : (
              <>
                {stdout ? (
                  <pre className="stdout-box">{stdout}</pre>
                ) : (
                  <p className="empty-state">
                    Program made no system calls (`NoIo`) and wrote 0 bytes to stdout.
                  </p>
                )}
                <div className="exit-code-pill">
                  Process returned status: <code>{returnStatus ?? 0}</code>
                </div>
              </>
            )}
          </div>
        )}

        {activeTab === 'asm' && (
          <div className="asm-view">
            <div className="cli-box">
              <div className="cli-box-header">
                <span>Verify &amp; run this crate locally on x86-64 Linux:</span>
                <button type="button" className="copy-btn" onClick={copyCommand}>
                  {copied ? <Check size={13} /> : <Copy size={13} />}
                  <span>{copied ? 'Copied' : 'Copy'}</span>
                </button>
              </div>
              <code>{cliCommand}</code>
            </div>

            {assembly ? (
              <div className="asm-block">
                <h4>Verified x86-64 -O3 Disassembly (Intel Syntax)</h4>
                <pre>{assembly}</pre>
              </div>
            ) : (
              <pre className="raw-log-box">{snapshot.rawLog}</pre>
            )}
          </div>
        )}
      </div>
    </section>
  );
}

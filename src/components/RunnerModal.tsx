import { useState } from 'react';
import { Check, Cloud, Copy, Plug, Server, Unplug, X } from 'lucide-react';
import type { RunnerStatus } from '../services/runnerClient.ts';

interface RunnerModalProps {
  open: boolean;
  runnerStatus: RunnerStatus;
  compilesInBrowser: boolean;
  initialUrl: string;
  onClose: () => void;
  onConnectUrl: (url: string) => Promise<boolean>;
  onDisconnect: () => void;
}

const DOCKER_CMD = 'docker run --rm -p 8787:8787 ghcr.io/garyriver/tour-of-rattle:latest';
const CODESPACES_URL = 'https://codespaces.new/garyriver/tour-of-rattle?quickstart=1';

export function RunnerModal({
  open,
  runnerStatus,
  compilesInBrowser,
  initialUrl,
  onClose,
  onConnectUrl,
  onDisconnect,
}: RunnerModalProps) {
  const [urlInput, setUrlInput] = useState(initialUrl || 'http://127.0.0.1:8787');
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  if (!open) return null;

  const handleConnect = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setErrorMsg(null);
    const ok = await onConnectUrl(urlInput);
    setBusy(false);
    if (ok) {
      onClose();
    } else {
      setErrorMsg(
        `Could not reach ${urlInput}/api/health. Make sure the x86-64 runner container is running.`,
      );
    }
  };

  const copyDocker = async () => {
    try {
      await navigator.clipboard?.writeText(DOCKER_CMD);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // ignore
    }
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-card"
        role="dialog"
        aria-modal="true"
        aria-labelledby="runner-modal-title"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <div className="modal-title-row">
            <Server size={18} />
            <h2 id="runner-modal-title">Live x86-64 Rattle Runner</h2>
          </div>
          <button type="button" className="icon-btn" onClick={onClose} aria-label="Close">
            <X size={16} />
          </button>
        </div>

        <div className="modal-body">
          <div className={`runner-state-box ${runnerStatus.connected ? 'is-live' : 'is-static'}`}>
            <strong>
              {runnerStatus.connected
                ? `Connected: ${runnerStatus.baseUrl || 'same-origin'} (${runnerStatus.compiler || 'rattle'})`
                : compilesInBrowser
                  ? 'No runner connected. Your edits compile and run in this browser, but no proof is checked.'
                  : 'Currently in Static GitHub Pages Mode (pre-verified presets only)'}
            </strong>
            <p>
              Anthropic&apos;s Rattle compiler targets <code>x86-64</code> Linux with AVX2. Connect a
              live runner below to compile, prove, and execute arbitrary code edits in the browser.
            </p>
          </div>

          <div className="runner-option-block">
            <h3>1. One-Click Cloud Mode (GitHub Codespaces)</h3>
            <p>
              Opens this tour inside a free GitHub Codespaces <code>x86-64</code> Linux VM with
              Rattle <code>3237c1496</code> pre-installed and auto-connected:
            </p>
            <a
              href={CODESPACES_URL}
              target="_blank"
              rel="noreferrer"
              className="primary-cta modal-cta-link"
            >
              <Cloud size={15} />
              <span>Launch Live Tour in GitHub Codespaces</span>
            </a>
          </div>

          <div className="runner-option-block">
            <h3>2. Local or Remote Docker Runner</h3>
            <p>
              Run the prebuilt <code>linux/amd64</code> sandbox container (serves both the UI at{' '}
              <code>http://127.0.0.1:8787/tour-of-rattle/</code> and <code>/api/run</code>):
            </p>
            <div className="cli-box">
              <div className="cli-box-header">
                <span>Docker command (x86-64 Linux):</span>
                <button type="button" className="copy-btn" onClick={copyDocker}>
                  {copied ? <Check size={13} /> : <Copy size={13} />}
                  <span>{copied ? 'Copied' : 'Copy'}</span>
                </button>
              </div>
              <code>{DOCKER_CMD}</code>
            </div>

            <form className="runner-url-form" onSubmit={handleConnect}>
              <label htmlFor="runner-url-input">Runner API Base URL:</label>
              <div className="runner-url-row">
                <input
                  id="runner-url-input"
                  type="url"
                  value={urlInput}
                  onChange={(e) => setUrlInput(e.target.value)}
                  placeholder="http://127.0.0.1:8787"
                  required
                />
                <button type="submit" className="prove-run-btn" disabled={busy}>
                  <Plug size={14} />
                  <span>{busy ? 'Checking…' : 'Connect'}</span>
                </button>
                {runnerStatus.connected && (
                  <button
                    type="button"
                    className="toolbar-icon-btn"
                    onClick={() => {
                      onDisconnect();
                      onClose();
                    }}
                  >
                    <Unplug size={14} />
                    <span>Disconnect</span>
                  </button>
                )}
              </div>
              {errorMsg && <p className="runner-err-msg">{errorMsg}</p>}
            </form>
          </div>
        </div>
      </div>
    </div>
  );
}

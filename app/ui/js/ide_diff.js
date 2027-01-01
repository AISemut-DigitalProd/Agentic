const IDE_TERM_MAX_ENTRIES = 400;
let ideTermElapsedTimer = null;

function ideTermShortCwd(state) {
  const cwd = String(state.termCwd || state.workspace || '').replace(/[\\/]+$/, '');
  const ws = String(state.workspace || '').replace(/[\\/]+$/, '');
  if (!cwd) return 'terminal';
  if (ws && cwd === ws) return ideProjectName(ws);
  if (ws && cwd.startsWith(ws + '/')) return ideProjectName(ws) + '/' + cwd.slice(ws.length + 1);
  return cwd.split(/[\\/]/).pop() || cwd;
}

function ideTermFormatElapsed(ms) {
  const s = Math.max(0, ms) / 1000;
  if (s < 60) return s.toFixed(1) + 's';
  const m = Math.floor(s / 60);
  const rest = Math.floor(s % 60);
  return m + 'm ' + rest + 's';
}

function ideTermStopTimer() {
  if (ideTermElapsedTimer) {
    clearInterval(ideTermElapsedTimer);
    ideTermElapsedTimer = null;
  }
}

function ideTermStartTimer(state) {
  ideTermStopTimer();
  if (!state.termStartedAt) state.termStartedAt = Date.now();
  ideTermElapsedTimer = setInterval(() => {
    if (!state.termRunning) return ideTermStopTimer();
    const text = ideTermFormatElapsed(Date.now() - (state.termStartedAt || Date.now()));
    const statusEl = document.getElementById('ide-term-elapsed');
    if (statusEl) statusEl.textContent = text;
    const rowEl = document.getElementById('ide-term-run-elapsed');
    if (rowEl) rowEl.textContent = text;
  }, 100);
}

const IDE_ANSI_RE = /\x1b\[[0-9;]*[A-Za-z]/g;
const IDE_URL_RE = /https?:\/\/[^\s<>"'`\])},;]+/g;

function ideStripAnsi(text) {
  return String(text == null ? '' : text).replace(IDE_ANSI_RE, '');
}

function ideFormatTermText(raw) {
  const clean = ideStripAnsi(raw);
  let out = '';
  let last = 0;
  for (const m of clean.matchAll(IDE_URL_RE)) {
    const start = m.index || 0;
    let url = m[0];
    // Trim trailing punctuation like ".", ":", "," that isn't part of the URL
    while (/[.,:!?;]$/.test(url) && !(url.endsWith('/') && url.length < 10)) {
      url = url.slice(0, -1);
    }
    if (!url || !/^https?:\/\//i.test(url)) continue;
    out += escHtml(clean.slice(last, start));
    out += '<a href="#" class="ide-term-link" data-term-url="' + escHtml(url) + '" title="Open preview tab in IDE (⌘+click for Browser tab)">' + escHtml(url) + '</a>';
    last = start + url.length;
  }
  out += escHtml(clean.slice(last));
  return out;
}

function ideOpenTermUrl(url, openExternal) {
  if (!url || !/^https?:\/\//i.test(url)) return;
  const title = url.replace(/^https?:\/\//i, '').replace(/\/+$/, '').slice(0, 28) || 'Preview';
  if (openExternal) {
    send({ op: 'agentOpenOutput', id: 'term-' + Date.now(), title, kind: 'web', url });
    return;
  }
  if (typeof window.ideOpenPreviewTab === 'function') {
    window.ideOpenPreviewTab({ id: 'term-' + url, title, kind: 'web', url });
  } else {
    send({ op: 'agentOpenOutput', id: 'term-' + Date.now(), title, kind: 'web', url });
  }
}

function ideRenderTermEntries(entries, state) {
  const items = entries || [];
  const welcome = !items.length
    ? '<div class="ide-term-welcome">zsh · VS Code Integrated Terminal ready. Try <kbd>ls</kbd>, <kbd>cd</kbd>, <kbd>npm run dev</kbd>, <kbd>cargo test</kbd>. Use <kbd>↑/↓</kbd> history, <kbd>Ctrl+C</kbd> stop, <kbd>⌘K</kbd>/<kbd>Ctrl+L</kbd> clear.</div>'
    : '';
  const body = items.map(e => {
    if (e.kind === 'cmd') {
      const dotCls = e.status === 'ok' ? 'ok' : e.status === 'err' ? 'err' : '';
      const dot = e.status === 'running'
        ? '<span class="ide-spin" aria-label="Running"></span>'
        : '<span class="ide-term-dot ' + dotCls + '"></span>';
      return '<div class="ide-term-row cmd">' +
        '<span class="ide-term-gutter">' + dot + '</span>' +
        '<div class="ide-term-body ide-term-line-cmd"><span class="ide-term-line-prompt">' + escHtml(e.prompt) + ' %</span>' + escHtml(e.text) + '</div>' +
      '</div>';
    }
    if (e.kind === 'stderr') {
      return '<div class="ide-term-row"><span class="ide-term-gutter"></span><div class="ide-term-body ide-term-line-err">' + ideFormatTermText(e.text) + '</div></div>';
    }
    if (e.kind === 'meta') {
      return '<div class="ide-term-meta-line ' + (e.tone || '') + '">' + escHtml(e.text) + '</div>';
    }
    return '<div class="ide-term-row"><span class="ide-term-gutter"></span><div class="ide-term-body">' + ideFormatTermText(e.text) + '</div></div>';
  }).join('');
  const runningRow = state && state.termRunning
    ? '<div class="ide-term-running-row"><span class="ide-spin"></span><span>Executing…</span><span id="ide-term-run-elapsed">' +
        ideTermFormatElapsed(Date.now() - (state.termStartedAt || Date.now())) +
      '</span></div>'
    : '';
  return welcome + body + runningRow;
}

function ideTermAppend(state, entry) {
  if (!Array.isArray(state.termEntries)) state.termEntries = [];
  const last = state.termEntries[state.termEntries.length - 1];
  if (last && (entry.kind === 'stdout' || entry.kind === 'stderr') && last.kind === entry.kind) {
    last.text += entry.text;
    if (last.text.length > 48000) last.text = last.text.slice(-48000);
  } else {
    state.termEntries.push(entry);
    if (state.termEntries.length > IDE_TERM_MAX_ENTRIES) {
      state.termEntries.splice(0, state.termEntries.length - IDE_TERM_MAX_ENTRIES);
    }
  }
  const scroll = document.getElementById('ide-term-scroll');
  if (scroll) {
    scroll.innerHTML = ideRenderTermEntries(state.termEntries, state);
    scroll.scrollTop = scroll.scrollHeight;
  }
}

function ideTermMarkLastCmd(state, status) {
  const entries = state.termEntries || [];
  for (let i = entries.length - 1; i >= 0; i--) {
    if (entries[i].kind === 'cmd') {
      entries[i].status = status;
      break;
    }
  }
}

function ideRenderDiffOverlay(state) {
  const prop = state.proposal;
  if (!prop) return '';
  const diff = prop.diff || { added: 0, removed: 0, lines: [] };
  const rows = (diff.lines || []).slice(0, 600).map(l => {
    const cls = l.kind === 'add' ? 'add' : l.kind === 'del' ? 'del' : 'ctx';
    const sign = l.kind === 'add' ? '+' : l.kind === 'del' ? '-' : ' ';
    return '<div class="ide-diff-row ' + cls + '">' +
      '<span class="ln">' + (l.old_line || '') + '</span>' +
      '<span class="ln">' + (l.new_line || '') + '</span>' +
      '<span>' + sign + '</span><span>' + escHtml(l.text) + '</span></div>';
  }).join('');
  return '<div class="ide-diff-overlay">' +
    '<div class="ide-diff-head">' +
      '<div style="display:flex;align-items:center;gap:8px"><b>' + escHtml(prop.title || 'Visual Diff') + '</b> ' +
        '<span class="pg-badge ok">+' + diff.added + '</span> ' +
        '<span class="pg-badge danger">-' + diff.removed + '</span></div>' +
      '<div style="display:flex;gap:8px">' +
        '<button type="button" class="ide-btn primary sm" id="ide-diff-accept">' + ideIcon('check', 13) + '<span>Accept & Save</span></button>' +
        '<button type="button" class="ide-btn sm" id="ide-diff-reject">' + ideIcon('x', 13) + '<span>Reject</span></button>' +
      '</div>' +
    '</div>' +
    '<div class="ide-diff-body">' + (rows || '<div class="pg-meta" style="padding:16px">No changes detected.</div>') + '</div>' +
  '</div>';
}

function ideRenderDrawer(state) {
  if (!state.drawerOpen) return '';
  const diagCount = state.diagnostics.length;
  const tab = state.drawerTab;
  let body = '';
  let extraActs = '';
  if (tab === 'problems') {
    if (!diagCount) {
      body = '<div class="pg-meta">' + escHtml(state.diagSummary || 'Click "Check" to run cargo / tsc / node / python diagnostics.') + '</div>';
    } else {
      body = '<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px">' +
        '<span class="pg-meta">' + escHtml(state.diagSummary) + '</span>' +
        '<button type="button" class="ide-btn primary sm" id="ide-autofix-btn">' + ideIcon('sparkles', 13) + '<span>AI Auto-Fix Active File</span></button>' +
      '</div>' + state.diagnostics.map((d, idx) =>
        '<div class="ide-diag-row" data-diag-idx="' + idx + '">' +
          '<span class="pg-badge ' + (d.severity === 'error' ? 'danger' : 'warn') + '">' + escHtml(d.severity) + '</span>' +
          '<b>' + escHtml((d.file || 'file') + ':' + d.line) + '</b>' +
          '<span class="pg-meta">' + escHtml(d.message) + '</span>' +
        '</div>'
      ).join('');
    }
  } else if (tab === 'terminal') {
    const running = Boolean(state.termRunning);
    extraActs =
      (running
        ? '<button type="button" class="ide-btn danger sm" id="ide-term-kill" title="Interrupt command (Ctrl+C)">' + ideIcon('x', 12) + '<span>Stop</span></button>'
        : '') +
      '<button type="button" class="ide-btn ghost icon sm" id="ide-term-clear" title="Clear terminal (⌘K / Ctrl+L)">' + ideIcon('trash', 13) + '</button>' +
      '<button type="button" class="ide-btn ghost icon sm" id="ide-term-reset" title="Restart shell at project root">' + ideIcon('refresh', 13) + '</button>';
    const statusBadge = running
      ? '<span class="ide-term-status running"><span class="ide-spin"></span><span>Running</span> <span id="ide-term-elapsed">' + ideTermFormatElapsed(Date.now() - (state.termStartedAt || Date.now())) + '</span></span>'
      : '<span class="ide-term-status ready">● Ready</span>';
    body = '<div class="ide-term-shell' + (running ? ' is-running' : '') + '">' +
      '<div class="ide-term-progress" aria-hidden="true"></div>' +
      '<div class="ide-term-subbar">' +
        '<span class="ide-term-shell-tag">' + ideIcon('terminal', 12) + '<span>zsh</span></span>' +
        '<span class="ide-term-cwd" title="' + escHtml(state.termCwd || state.workspace || '') + '">' + escHtml(state.termCwd || state.workspace || '') + '</span>' +
        statusBadge +
      '</div>' +
      '<div class="ide-term-scroll" id="ide-term-scroll">' + ideRenderTermEntries(state.termEntries, state) + '</div>' +
      '<form class="ide-term-input-row' + (running ? ' is-running' : '') + '" id="ide-term-form">' +
        '<span class="ide-term-prompt-dot" aria-hidden="true"></span>' +
        (running ? '<span class="ide-spin ide-term-prompt-spin" aria-hidden="true"></span>' : '') +
        '<span class="ide-term-prompt" id="ide-term-prompt">' + escHtml(ideTermShortCwd(state)) + ' %</span>' +
        '<input id="ide-term-cmd" placeholder="' + (running ? 'Running… Ctrl+C or Stop to interrupt' : 'Type command and press Enter…') + '" autocomplete="off" spellcheck="false" />' +
      '</form>' +
    '</div>';
  } else if (tab === 'gitdiff') {
    body = '<pre class="ide-term-out">' + escHtml(state.gitDiffText || 'Select a modified file in Source Control to inspect its diff.') + '</pre>';
  } else {
    const cps = state.checkpoints || [];
    body = cps.length ? cps.map(c =>
      '<div class="ide-diag-row">' +
        '<span class="pg-badge acc">Step #' + c.step + '</span>' +
        '<span style="flex:1">' + escHtml((c.files || []).join(', ')) + '</span>' +
        '<button type="button" class="ide-btn sm" data-ide-rollback="' + c.step + '">' + ideIcon('history', 12) + '<span>Restore</span></button>' +
      '</div>'
    ).join('') : '<div class="pg-meta">No Shadow Rollback checkpoints yet. Save or accept an AI edit to create one.</div>';
  }
  const termSpin = state.termRunning ? '<span class="ide-spin" aria-hidden="true"></span>' : '';
  return '<div class="ide-drawer' + (state.drawerMax ? ' is-max' : '') + '">' +
    '<div class="ide-drawer-tabs">' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'problems' ? ' on' : '') + '" data-ide-drawer="problems"><span>Problems</span><span class="ide-tab-count">' + diagCount + '</span></button>' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'terminal' ? ' on' : '') + '" data-ide-drawer="terminal">' + termSpin + '<span>Terminal</span></button>' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'gitdiff' ? ' on' : '') + '" data-ide-drawer="gitdiff"><span>Git Diff</span></button>' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'shadow' ? ' on' : '') + '" data-ide-drawer="shadow"><span>Shadow</span><span class="ide-tab-count">' + (state.checkpoints || []).length + '</span></button>' +
      '<div class="ide-drawer-acts">' +
        extraActs +
        '<button type="button" class="ide-btn ghost icon sm" id="ide-drawer-max" title="' + (state.drawerMax ? 'Restore panel size' : 'Maximize panel size') + '">' + ideIcon(state.drawerMax ? 'minimize' : 'maximize', 13) + '</button>' +
        '<button type="button" class="ide-btn ghost icon sm" id="ide-drawer-close" title="Close panel (⌘J)">' + ideIcon('x', 14) + '</button>' +
      '</div>' +
    '</div>' +
    '<div class="ide-drawer-body' + (tab === 'terminal' ? ' is-term' : '') + '">' + body + '</div>' +
  '</div>';
}

function ideWireDiffAndDrawer(root, state, actions) {
  root.querySelector('#ide-diff-accept')?.addEventListener('click', actions.acceptProposal);
  root.querySelector('#ide-diff-reject')?.addEventListener('click', actions.rejectProposal);
  root.querySelectorAll('[data-ide-drawer]').forEach(btn => {
    btn.addEventListener('click', () => {
      state.drawerTab = btn.dataset.ideDrawer;
      actions.render();
      if (state.drawerTab === 'terminal') {
        const s = document.getElementById('ide-term-scroll');
        if (s) s.scrollTop = s.scrollHeight;
        document.getElementById('ide-term-cmd')?.focus();
      }
    });
  });
  root.querySelector('#ide-drawer-max')?.addEventListener('click', () => {
    state.drawerMax = !state.drawerMax;
    actions.render();
    if (state.drawerTab === 'terminal') document.getElementById('ide-term-cmd')?.focus();
  });
  root.querySelector('#ide-drawer-close')?.addEventListener('click', () => {
    state.drawerOpen = false;
    actions.render();
  });
  root.querySelector('#ide-autofix-btn')?.addEventListener('click', actions.runAutoFix);
  root.querySelectorAll('[data-diag-idx]').forEach(row => {
    row.addEventListener('click', () => {
      const item = state.diagnostics[Number(row.dataset.diagIdx)];
      if (item && item.file) actions.openFile(item.file, item.line);
    });
  });
  root.querySelectorAll('[data-ide-rollback]').forEach(btn => {
    btn.addEventListener('click', () => ideSend({ op: 'ideRollback', step: Number(btn.dataset.ideRollback) }));
  });
  root.querySelector('#ide-term-kill')?.addEventListener('click', () => ideSend({ op: 'ideTermKill' }));
  root.querySelector('#ide-term-clear')?.addEventListener('click', () => {
    state.termEntries = [];
    actions.render();
    document.getElementById('ide-term-cmd')?.focus();
  });
  root.querySelector('#ide-term-reset')?.addEventListener('click', () => {
    ideTermStopTimer();
    state.termEntries = [];
    state.termRunning = false;
    ideSend({ op: 'ideTermReset' });
  });

  const scroll = root.querySelector('#ide-term-scroll');
  if (scroll) {
    scroll.scrollTop = scroll.scrollHeight;
    scroll.addEventListener('click', ev => {
      const link = ev.target.closest?.('.ide-term-link');
      if (link && link.dataset.termUrl) {
        ev.preventDefault();
        ev.stopPropagation();
        ideOpenTermUrl(link.dataset.termUrl, ev.metaKey || ev.ctrlKey);
        return;
      }
      const sel = window.getSelection?.()?.toString();
      if (!sel) document.getElementById('ide-term-cmd')?.focus();
    });
  }

  if (state.termRunning) ideTermStartTimer(state);
  else ideTermStopTimer();

  const cmdInput = root.querySelector('#ide-term-cmd');
  if (cmdInput) {
    cmdInput.addEventListener('keydown', ev => {
      if (ev.ctrlKey && ev.key.toLowerCase() === 'c' && state.termRunning) {
        ev.preventDefault();
        ideSend({ op: 'ideTermKill' });
        return;
      }
      if ((ev.ctrlKey && ev.key.toLowerCase() === 'l') || (ev.metaKey && ev.key.toLowerCase() === 'k')) {
        ev.preventDefault();
        state.termEntries = [];
        actions.render();
        document.getElementById('ide-term-cmd')?.focus();
        return;
      }
      const hist = state.termHistory || [];
      if (ev.key === 'ArrowUp' && hist.length) {
        ev.preventDefault();
        if (state.termHistIdx < 0) state.termHistIdx = hist.length - 1;
        else if (state.termHistIdx > 0) state.termHistIdx--;
        cmdInput.value = hist[state.termHistIdx] || '';
        setTimeout(() => cmdInput.setSelectionRange(cmdInput.value.length, cmdInput.value.length), 0);
      } else if (ev.key === 'ArrowDown' && state.termHistIdx >= 0) {
        ev.preventDefault();
        state.termHistIdx++;
        if (state.termHistIdx >= hist.length) {
          state.termHistIdx = -1;
          cmdInput.value = '';
        } else {
          cmdInput.value = hist[state.termHistIdx] || '';
        }
      }
    });
  }

  root.querySelector('#ide-term-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const cmd = cmdInput?.value.trim();
    if (!cmd || state.termRunning) return;
    if (!Array.isArray(state.termHistory)) state.termHistory = [];
    if (state.termHistory[state.termHistory.length - 1] !== cmd) {
      state.termHistory.push(cmd);
      if (state.termHistory.length > 100) state.termHistory.shift();
    }
    state.termHistIdx = -1;
    state.termLastCmd = cmd;
    state.termStartedAt = Date.now();
    state.termRunning = true;
    ideTermAppend(state, { kind: 'cmd', prompt: ideTermShortCwd(state), text: cmd, status: 'running' });
    if (cmdInput) cmdInput.value = '';
    actions.render();
    document.getElementById('ide-term-cmd')?.focus();
    ideSend({ op: 'ideTermExec', command: cmd });
  });
}

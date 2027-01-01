const IDE_TERM_MAX_ENTRIES = 400;

function ideTermShortCwd(state) {
  const cwd = String(state.termCwd || state.workspace || '').replace(/[\\/]+$/, '');
  const ws = String(state.workspace || '').replace(/[\\/]+$/, '');
  if (!cwd) return 'terminal';
  if (ws && cwd === ws) return ideProjectName(ws);
  if (ws && cwd.startsWith(ws + '/')) return ideProjectName(ws) + '/' + cwd.slice(ws.length + 1);
  return cwd.split(/[\\/]/).pop() || cwd;
}

function ideRenderTermEntries(entries) {
  if (!entries || !entries.length) {
    return '<div class="ide-term-line-meta">Interactive shell ready. Supports cd, ls, git, npm, node, python3, cargo, ↑/↓ history, Ctrl+C stop, Ctrl+L clear.</div>';
  }
  return entries.map(e => {
    if (e.kind === 'cmd') return '<div class="ide-term-line-cmd">' + escHtml(e.prompt + ' ❯ ' + e.text) + '</div>';
    if (e.kind === 'stderr') return '<span class="ide-term-line-err">' + escHtml(e.text) + '</span>';
    if (e.kind === 'meta') return '<div class="ide-term-line-meta ' + (e.tone || '') + '">' + escHtml(e.text) + '</div>';
    return '<span>' + escHtml(e.text) + '</span>';
  }).join('');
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
    scroll.innerHTML = ideRenderTermEntries(state.termEntries);
    scroll.scrollTop = scroll.scrollHeight;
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
    extraActs =
      (state.termRunning
        ? '<button type="button" class="ide-btn danger sm" id="ide-term-kill" title="Stop running command (Ctrl+C)">' + ideIcon('x', 12) + '<span>Stop</span></button>'
        : '') +
      '<button type="button" class="ide-btn ghost icon sm" id="ide-term-clear" title="Clear terminal (Ctrl+L)">' + ideIcon('trash', 13) + '</button>' +
      '<button type="button" class="ide-btn ghost icon sm" id="ide-term-reset" title="Reset shell to workspace root">' + ideIcon('refresh', 13) + '</button>';
    body = '<div class="ide-term-shell">' +
      '<div class="ide-term-scroll" id="ide-term-scroll">' + ideRenderTermEntries(state.termEntries) + '</div>' +
      '<form class="ide-term-input-row" id="ide-term-form">' +
        '<span class="ide-term-prompt" id="ide-term-prompt">' + escHtml(ideTermShortCwd(state)) + ' ❯</span>' +
        '<input id="ide-term-cmd" placeholder="' + (state.termRunning ? 'Running… press Ctrl+C or Stop to interrupt' : 'Type command (cd, ls, npm, git, cargo, python3)…') + '" autocomplete="off" spellcheck="false" />' +
        '<button class="ide-btn primary sm" type="submit"' + (state.termRunning ? ' disabled' : '') + '>' + ideIcon('play', 11) + '<span>Run</span></button>' +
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
  return '<div class="ide-drawer">' +
    '<div class="ide-drawer-tabs">' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'problems' ? ' on' : '') + '" data-ide-drawer="problems">' + ideIcon('alert', 13) + '<span>Problems (' + diagCount + ')</span></button>' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'terminal' ? ' on' : '') + '" data-ide-drawer="terminal">' + ideIcon('terminal', 13) + '<span>Terminal</span></button>' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'gitdiff' ? ' on' : '') + '" data-ide-drawer="gitdiff">' + ideIcon('diff', 13) + '<span>Git Diff</span></button>' +
      '<button type="button" class="ide-drawer-tab' + (tab === 'shadow' ? ' on' : '') + '" data-ide-drawer="shadow">' + ideIcon('history', 13) + '<span>Shadow (' + (state.checkpoints || []).length + ')</span></button>' +
      '<div class="ide-drawer-acts">' +
        extraActs +
        '<button type="button" class="ide-btn ghost icon sm" id="ide-drawer-close" title="Hide panel (⌘J)">' + ideIcon('x', 14) + '</button>' +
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
  root.querySelector('#ide-drawer-close')?.addEventListener('click', () => { state.drawerOpen = false; actions.render(); });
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
    state.termEntries = [];
    ideSend({ op: 'ideTermReset' });
  });

  const scroll = root.querySelector('#ide-term-scroll');
  if (scroll) scroll.scrollTop = scroll.scrollHeight;

  const cmdInput = root.querySelector('#ide-term-cmd');
  if (cmdInput) {
    cmdInput.addEventListener('keydown', ev => {
      if (ev.ctrlKey && ev.key.toLowerCase() === 'c' && state.termRunning) {
        ev.preventDefault();
        ideSend({ op: 'ideTermKill' });
        return;
      }
      if (ev.ctrlKey && ev.key.toLowerCase() === 'l') {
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
    ideTermAppend(state, { kind: 'cmd', prompt: ideTermShortCwd(state), text: cmd });
    if (cmdInput) cmdInput.value = '';
    ideSend({ op: 'ideTermExec', command: cmd });
  });
}

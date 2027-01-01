function ideRenderDiffOverlay(state, container) {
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
      '<div><b>' + escHtml(prop.title || 'Visual Diff') + '</b> ' +
        '<span class="pg-badge ok">+' + diff.added + '</span> ' +
        '<span class="pg-badge danger">-' + diff.removed + '</span></div>' +
      '<div style="display:flex;gap:8px">' +
        '<button class="btn primary sm" id="ide-diff-accept">Accept & Save</button>' +
        '<button class="btn sm" id="ide-diff-reject">Reject</button>' +
      '</div>' +
    '</div>' +
    '<div class="ide-diff-body">' + (rows || '<div class="pg-meta" style="padding:16px">No changes detected.</div>') + '</div>' +
  '</div>';
}

function ideRenderDrawer(state) {
  const diagCount = state.diagnostics.length;
  const tab = state.drawerTab;
  let body = '';
  if (tab === 'problems') {
    if (!diagCount) {
      body = '<div class="pg-meta">' + escHtml(state.diagSummary || 'Click "Check" to run cargo / tsc / node / python diagnostics.') + '</div>';
    } else {
      body = '<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px">' +
        '<span class="pg-meta">' + escHtml(state.diagSummary) + '</span>' +
        '<button class="btn primary sm" id="ide-autofix-btn">AI Auto-Fix Active File</button>' +
      '</div>' + state.diagnostics.map((d, idx) =>
        '<div class="ide-diag-row" data-diag-idx="' + idx + '">' +
          '<span class="pg-badge ' + (d.severity === 'error' ? 'danger' : 'warn') + '">' + escHtml(d.severity) + '</span>' +
          '<b>' + escHtml((d.file || 'file') + ':' + d.line) + '</b>' +
          '<span class="pg-meta">' + escHtml(d.message) + '</span>' +
        '</div>'
      ).join('');
    }
  } else if (tab === 'terminal') {
    body = '<form class="ide-term-form" id="ide-term-form">' +
      '<input id="ide-term-cmd" placeholder="$ git status, cargo test, ls -la..." value="' + escHtml(state.termLastCmd) + '" />' +
      '<button class="btn primary sm" type="submit">Run</button>' +
    '</form>' +
    '<pre class="ide-term-out">' + escHtml(state.termOutput || 'Sandboxed workspace terminal ready.') + '</pre>';
  } else {
    const cps = state.checkpoints || [];
    body = cps.length ? cps.map(c =>
      '<div class="ide-diag-row">' +
        '<span class="pg-badge acc">Step #' + c.step + '</span>' +
        '<span style="flex:1">' + escHtml((c.files || []).join(', ')) + '</span>' +
        '<button class="btn sm" data-ide-rollback="' + c.step + '">Restore</button>' +
      '</div>'
    ).join('') : '<div class="pg-meta">No Shadow Rollback checkpoints yet. Save or accept an AI edit to create one.</div>';
  }
  return '<div class="ide-drawer">' +
    '<div class="ide-drawer-tabs">' +
      '<button class="btn sm' + (tab === 'problems' ? ' primary' : '') + '" data-ide-drawer="problems">Problems (' + diagCount + ')</button>' +
      '<button class="btn sm' + (tab === 'terminal' ? ' primary' : '') + '" data-ide-drawer="terminal">Terminal</button>' +
      '<button class="btn sm' + (tab === 'shadow' ? ' primary' : '') + '" data-ide-drawer="shadow">Shadow Rollback (' + (state.checkpoints || []).length + ')</button>' +
    '</div>' +
    '<div class="ide-drawer-body">' + body + '</div>' +
  '</div>';
}

function ideWireDiffAndDrawer(root, state, actions) {
  root.querySelector('#ide-diff-accept')?.addEventListener('click', actions.acceptProposal);
  root.querySelector('#ide-diff-reject')?.addEventListener('click', actions.rejectProposal);
  root.querySelectorAll('[data-ide-drawer]').forEach(btn => {
    btn.addEventListener('click', () => { state.drawerTab = btn.dataset.ideDrawer; actions.render(); });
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
  root.querySelector('#ide-term-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const cmd = root.querySelector('#ide-term-cmd')?.value.trim();
    if (!cmd) return;
    state.termLastCmd = cmd;
    state.termOutput = '$ ' + cmd + '\nRunning in sandbox...';
    actions.render();
    ideSend({ op: 'ideTerminal', command: cmd });
  });
}

function ideRenderSymbolsBar(state) {
  if (!state.symOpen) return '';
  const rows = (state.symbols || []).map(s =>
    '<div class="ide-diag-row" data-sym-jump="' + escHtml(s.path) + '" data-sym-line="' + s.line + '">' +
      '<b>' + escHtml(s.path + ':' + s.line) + '</b><span class="pg-meta">' + escHtml(s.label) + '</span></div>'
  ).join('');
  return '<div class="ide-inline-bar">' +
    '<input id="ide-sym-input" value="' + escHtml(state.symQuery) + '" placeholder="Jump to symbol or file (⌘P)..." />' +
    '<button class="btn sm" id="ide-sym-close">Close</button></div>' +
    '<div style="max-height:140px;overflow:auto;padding:4px 10px;border-bottom:1px solid var(--line)">' +
    (rows || '<div class="pg-meta">No symbols matched.</div>') + '</div>';
}

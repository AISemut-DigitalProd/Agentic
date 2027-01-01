const ideState = {
  workspace: '', tree: [], filter: '', tabs: [], activePath: '',
  checkpoints: [], fastModel: '', fimAuto: true, fimSeq: 0, fimPending: false,
  ghost: null, inlineOpen: false, inlineDraft: '', proposal: null,
  diagnostics: [], diagSummary: '', drawerTab: 'problems', pendingLine: 0,
  symOpen: false, symQuery: '', symbols: [],
  termLastCmd: '', termOutput: '', busy: false, notice: '', error: ''
};

const ideDrafts = new Map();
let ideSaveSeq = 0;

function ideSend(payload) {
  send({ ...payload, workspace: ideState.workspace });
}

function ideSaveTab(tab, close = false) {
  if (!tab || tab.saving) return;
  const requestId = ++ideSaveSeq;
  tab.saving = { requestId, content: tab.content, close };
  ideState.closing = '';
  ideSend({ op: 'ideSaveFile', path: tab.path, content: tab.content, original: tab.original, requestId });
}

function ideCloseTab(path, discard = false) {
  const tab = ideState.tabs.find(t => t.path === path);
  if (!tab || tab.saving) return;
  if (tab.dirty && !discard) {
    ideState.closing = path;
  } else {
    ideState.closing = '';
    ideState.tabs = ideState.tabs.filter(t => t !== tab);
    if (ideState.activePath === path) ideSelectTab(ideState, ideState.tabs[0]?.path || '');
  }
  ideRenderPage();
}

function ideCanChangeFile() {
  const tab = ideState.tabs.find(t => t.path === ideState.activePath);
  if (!tab) return false;
  if (!tab.dirty && !tab.saving) return true;
  ideState.error = 'Save your changes first.';
  ideRenderPage();
  return false;
}

const IDE_PAGE = {
  name: 'ide', group: 'automation', icon: 'terminal', title: 'IDE Studio',
  description: 'Tab Supercomplete FIM, ⌘I Inline Command, ⌘P Symbol Jump, Visual Diff, Shadow Rollback, Auto-Fix, and Terminal.',
  setup(view) {
    this.badge = pgEl('span', 'pg-badge acc', 'FIM: Auto');
    view.actions.append(this.badge, pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.host = pgEl('div', 'ide-host');
    view.body.append(this.host);
  },
  open() { ideSend({ op: 'idePage' }); }
};

function ideRenderPage() {
  const host = IDE_PAGE.host;
  if (!host) return;
  if (IDE_PAGE.badge) IDE_PAGE.badge.textContent = 'FIM: ' + (ideState.fastModel || 'Auto');
  const old = host.querySelector('#ide-ta');
  const restore = old && old.dataset.path === ideState.activePath && !ideState.pendingLine;
  const focused = restore && document.activeElement === old;
  const q = ideState.filter.toLowerCase();
  const nodes = (ideState.tree || []).filter(n => !q || n.path.toLowerCase().includes(q));
  const treeHtml = nodes.map(n => {
    const cls = 'ide-node' + (n.is_dir ? ' dir' : '') + (n.path === ideState.activePath ? ' active' : '');
    const pad = 8 + (n.depth || 0) * 12;
    return '<div class="' + cls + '" style="padding-left:' + pad + 'px" ' +
      (n.is_dir ? '' : 'data-ide-open="' + escHtml(n.path) + '"') + '>' +
      (n.is_dir ? '▸ ' : '• ') + escHtml(n.name) + '</div>';
  }).join('');
  const banner = ideState.error
    ? '<span class="pg-badge danger">' + escHtml(ideState.error) + '</span>'
    : ideState.notice ? '<span class="pg-badge ok">' + escHtml(ideState.notice) + '</span>' : '';
  host.innerHTML = '<div class="ide-shell">' +
    '<div class="ide-bar">' +
      '<input class="ide-ws" id="ide-ws-input" value="' + escHtml(ideState.workspace) + '" placeholder="/path/to/workspace" />' +
      '<button class="btn sm" id="ide-ws-open">Open</button>' +
      '<button class="btn sm" id="ide-check-btn">Check</button>' +
      '<button class="btn sm" id="ide-sym-btn">⌘P Symbols</button>' +
      '<button class="btn sm" id="ide-inline-btn">⌘I Inline</button>' +
      '<button class="btn sm' + (ideState.fimAuto ? ' primary' : '') + '" id="ide-fim-toggle">Tab FIM: ' + (ideState.fimAuto ? 'On' : 'Off') + '</button>' +
      '<button class="btn primary sm" id="ide-save-btn">Save ⌘S</button>' +
      '<button class="btn sm" id="ide-undo-btn">Undo Shadow</button>' + banner +
    '</div>' + ideRenderSymbolsBar(ideState) +
    '<div class="ide-main">' +
      '<div class="ide-tree">' +
        '<div style="display:flex;gap:4px;padding:6px 8px 0"><button class="btn sm" id="ide-new-file">+ New</button><button class="btn sm" id="ide-ren-file">Ren</button><button class="btn sm" id="ide-del-file">Del</button></div>' +
        '<input class="ide-tree-filter" id="ide-tree-filter" value="' + escHtml(ideState.filter) + '" placeholder="Filter files..." />' +
        '<div class="ide-tree-list">' + (treeHtml || '<div class="pg-meta" style="padding:8px">Empty workspace</div>') + '</div>' +
      '</div>' +
      '<div class="ide-center">' + ideRenderEditorArea(ideState) + ideRenderDrawer(ideState) + '</div>' +
    '</div></div>';

  const actions = {
    render: ideRenderPage,
    openFile(path, line) {
      if (line) ideState.pendingLine = Number(line) || 0;
      if (ideState.tabs.some(t => t.path === path)) { ideSelectTab(ideState, path); return ideRenderPage(); }
      ideSend({ op: 'ideReadFile', path });
    },
    saveActive() {
      const t = ideState.tabs.find(x => x.path === ideState.activePath);
      ideSaveTab(t);
    },
    acceptProposal() {
      if (!ideState.proposal) return;
      const p = ideState.proposal;
      const t = ideState.tabs.find(x => x.path === p.path);
      if (!t || t.saving || p.path !== ideState.activePath || p.workspace !== ideState.workspace || t.content !== p.original) {
        ideState.proposal = null;
        ideState.error = 'This file changed. Generate a new diff.';
        return ideRenderPage();
      }
      ideCancelFim(ideState);
      t.content = p.proposed;
      t.dirty = true;
      ideState.proposal = null; ideState.inlineOpen = false;
      ideSaveTab(t);
      ideRenderPage();
    },
    rejectProposal() { ideState.proposal = null; ideRenderPage(); },
    runAutoFix() {
      const t = ideState.tabs.find(x => x.path === ideState.activePath);
      if (!t || !ideState.diagnostics.length) return;
      ideState.busy = true; ideState.notice = 'Generating Diagnostic Auto-Fix...';
      ideRenderPage();
      ideSend({ op: 'ideAutoFix', path: t.path, content: t.content, diagnostics: ideState.diagnostics });
    }
  };
  host.querySelector('#ide-ws-open')?.addEventListener('click', () => ideSend({ op: 'ideSetWorkspace', path: host.querySelector('#ide-ws-input')?.value.trim() }));
  host.querySelector('#ide-tree-filter')?.addEventListener('input', ev => {
    ideState.filter = ev.target.value; ideRenderPage();
    const inp = document.getElementById('ide-tree-filter');
    if (inp) { inp.focus(); inp.setSelectionRange(inp.value.length, inp.value.length); }
  });
  host.querySelectorAll('[data-ide-open]').forEach(el => el.addEventListener('click', () => actions.openFile(el.dataset.ideOpen)));
  host.querySelector('#ide-check-btn')?.addEventListener('click', () => {
    ideState.notice = 'Running diagnostics...'; ideState.drawerTab = 'problems'; ideRenderPage();
    ideSend({ op: 'ideDiagnostics', path: ideState.activePath });
  });
  host.querySelector('#ide-inline-btn')?.addEventListener('click', () => {
    ideState.inlineOpen = !ideState.inlineOpen; ideRenderPage(); host.querySelector('#ide-inline-input')?.focus();
  });
  host.querySelector('#ide-fim-toggle')?.addEventListener('click', () => { ideCancelFim(ideState); ideState.fimAuto = !ideState.fimAuto; ideRenderPage(); });
  host.querySelector('#ide-save-btn')?.addEventListener('click', actions.saveActive);
  host.querySelector('#ide-undo-btn')?.addEventListener('click', () => ideSend({ op: 'ideRollback', step: 0 }));
  host.querySelector('#ide-sym-btn')?.addEventListener('click', () => {
    ideState.symOpen = !ideState.symOpen;
    if (ideState.symOpen) ideSend({ op: 'ideSymbols', query: ideState.symQuery });
    ideRenderPage();
  });
  host.querySelector('#ide-sym-close')?.addEventListener('click', () => { ideState.symOpen = false; ideRenderPage(); });
  host.querySelector('#ide-sym-input')?.addEventListener('input', ev => { ideState.symQuery = ev.target.value; ideSend({ op: 'ideSymbols', query: ideState.symQuery }); });
  host.querySelectorAll('[data-sym-jump]').forEach(r => r.addEventListener('click', () => { ideState.symOpen = false; actions.openFile(r.dataset.symJump, r.dataset.symLine); }));
  host.querySelector('#ide-new-file')?.addEventListener('click', () => { const p = window.prompt('New file relative path:'); if (p) ideSend({ op: 'ideCreateFile', path: p.trim() }); });
  host.querySelector('#ide-ren-file')?.addEventListener('click', () => { if (!ideCanChangeFile()) return; const to = window.prompt('Rename to:', ideState.activePath); if (to && to !== ideState.activePath) ideSend({ op: 'ideRenameFile', from: ideState.activePath, to: to.trim() }); });
  host.querySelector('#ide-del-file')?.addEventListener('click', () => { if (ideCanChangeFile() && window.confirm('Delete ' + ideState.activePath + '?')) ideSend({ op: 'ideDeleteFile', path: ideState.activePath }); });
  host.querySelector('#ide-close-save')?.addEventListener('click', () => {
    ideSaveTab(ideState.tabs.find(t => t.path === ideState.closing), true);
    ideRenderPage();
  });
  host.querySelector('#ide-close-discard')?.addEventListener('click', () => ideCloseTab(ideState.closing, true));
  host.querySelector('#ide-close-cancel')?.addEventListener('click', () => { ideState.closing = ''; ideRenderPage(); });
  const ta = host.querySelector('#ide-ta');
  if (ta) {
    ta.dataset.path = ideState.activePath;
    ta.value = ideState.tabs.find(t => t.path === ideState.activePath)?.content || '';
    if (restore) {
      if (focused) ta.focus();
      ta.setSelectionRange(old.selectionStart, old.selectionEnd);
      ta.scrollTop = old.scrollTop;
      ta.scrollLeft = old.scrollLeft;
    }
  }
  ideWireEditor(host, ideState, actions);
  ideWireDiffAndDrawer(host, ideState, actions);
}

window.ideRender = p => {
  if (ideState.workspace !== p.workspace) {
    ideDrafts.set(ideState.workspace, ideState.tabs.filter(t => t.dirty || t.saving));
    const tabs = ideDrafts.get(p.workspace) || [];
    ideDrafts.delete(p.workspace);
    ideSelectTab(ideState, tabs[0]?.path || '');
    Object.assign(ideState, { tabs, diagnostics: [], diagSummary: '', symbols: [], symOpen: false,
      symQuery: '', termOutput: '', termLastCmd: '', filter: '', closing: '', pendingLine: 0 });
  }
  ideState.workspace = p.workspace || ''; ideState.tree = p.tree || []; ideState.checkpoints = p.checkpoints || [];
  ideState.fastModel = p.fastModel || ''; ideState.notice = p.notice || ''; ideState.error = p.error || '';
  ideRenderPage();
};
window.ideFileLoaded = p => {
  if (p.workspace !== ideState.workspace) return;
  if (!p.ok) { ideState.error = p.error || 'Failed to read file.'; return ideRenderPage(); }
  const f = p.file;
  const ex = ideState.tabs.find(t => t.path === f.path);
  if (ex?.dirty || ex?.saving) return;
  const tab = { ...f, original: f.content, dirty: false };
  if (ex) Object.assign(ex, tab);
  else ideState.tabs.push(tab);
  ideSelectTab(ideState, f.path);
  ideState.error = '';
  ideRenderPage();
};
window.ideFileChanged = p => {
  if (p.workspace !== ideState.workspace) return;
  ideCloseTab(p.from);
  if (p.to) ideSend({ op: 'ideReadFile', path: p.to });
};
window.ideFileSaved = p => {
  const current = p.workspace === ideState.workspace;
  const tabs = current ? ideState.tabs : ideDrafts.get(p.workspace);
  const t = tabs?.find(x => x.path === p.path);
  if (p.requestId != null) {
    if (!t?.saving || t.saving.requestId !== p.requestId) return;
    const { content, close } = t.saving;
    t.saving = null;
    if (p.ok) {
      t.original = content;
      t.dirty = t.content !== content;
      if (!t.dirty && close && current) return ideCloseTab(t.path);
    } else t.dirty = true;
  }
  if (!current) return;
  if (!p.ok) ideState.error = p.error || 'Save failed.';
  ideRenderPage();
};
window.ideCompletion = p => {
  const pending = ideState.fimPending;
  if (!pending || p.workspace !== ideState.workspace || p.requestId !== ideState.fimSeq) return;
  ideState.fimPending = false;
  if (!p.ok || !p.suggestion || p.path !== pending.path ||
      !ideFimMatches(ideState, IDE_PAGE.host?.querySelector('#ide-ta'), pending)) return;
  ideState.ghost = { ...pending, suggestion: p.suggestion, model: p.model };
  ideRenderPage();
};
window.ideProposal = p => {
  if (p.workspace !== ideState.workspace || (p.path && p.path !== ideState.activePath)) return;
  ideState.busy = false;
  if (!p.ok) { ideState.error = p.error || 'Edit proposal failed.'; return ideRenderPage(); }
  if (ideState.tabs.find(t => t.path === p.path)?.content !== p.original) return ideRenderPage();
  ideState.proposal = p; ideState.error = ''; ideState.notice = ''; ideRenderPage();
};
window.ideDiagnosticsResult = p => {
  if (p.workspace !== ideState.workspace) return;
  const rep = p.report;
  ideState.diagnostics = rep ? (rep.items || []) : [];
  ideState.diagSummary = rep ? (rep.tool + ': ' + rep.raw_summary) : 'Diagnostics failed.';
  ideState.notice = ''; ideState.drawerTab = 'problems'; ideRenderPage();
};
window.ideTerminalResult = p => {
  if (p.workspace !== ideState.workspace) return;
  ideState.termOutput = '$ ' + (p.command || ideState.termLastCmd) + '  [exit ' + (p.exitCode ?? '?') + ']\n' + (p.stdout || '') + (p.stderr ? '\n' + p.stderr : '');
  ideState.drawerTab = 'terminal'; ideRenderPage();
};
window.ideRolledBack = p => { if (p.workspace === ideState.workspace && p.ok && ideState.activePath) ideSend({ op: 'ideReadFile', path: ideState.activePath }); };
window.ideSymbolsResult = p => {
  if (p.workspace !== ideState.workspace) return;
  ideState.symbols = p?.items || []; ideRenderPage();
  const inp = document.getElementById('ide-sym-input');
  if (inp) { inp.focus(); inp.setSelectionRange(inp.value.length, inp.value.length); }
};

pgRegister(IDE_PAGE);

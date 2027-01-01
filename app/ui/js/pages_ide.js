const ideState = {
  workspace: '', tree: [], filter: '', tabs: [], activePath: '',
  checkpoints: [], fastModel: '', fimAuto: true, fimSeq: 0, fimPending: false,
  ghost: null, inlineOpen: false, inlineDraft: '', proposal: null,
  diagnostics: [], diagSummary: '', drawerTab: 'problems',
  termLastCmd: '', termOutput: '', busy: false, notice: '', error: ''
};

const IDE_PAGE = {
  name: 'ide',
  group: 'automation',
  icon: 'terminal',
  title: 'IDE Studio',
  description: 'Tab Supercomplete FIM, ⌘I Inline Command, Visual Diff, Shadow Rollback, Diagnostic Auto-Fix, and Terminal.',
  setup(view) {
    this.badge = pgEl('span', 'pg-badge acc', 'FIM: Auto');
    view.actions.append(this.badge, pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.host = pgEl('div', 'ide-host');
    view.body.append(this.host);
  },
  open() { send({ op: 'idePage' }); }
};

function ideRenderPage() {
  const host = IDE_PAGE.host;
  if (!host) return;
  if (IDE_PAGE.badge) IDE_PAGE.badge.textContent = 'FIM: ' + (ideState.fastModel || 'Auto');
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
      '<button class="btn sm" id="ide-inline-btn">⌘I Inline</button>' +
      '<button class="btn sm' + (ideState.fimAuto ? ' primary' : '') + '" id="ide-fim-toggle">Tab FIM: ' + (ideState.fimAuto ? 'On' : 'Off') + '</button>' +
      '<button class="btn primary sm" id="ide-save-btn">Save ⌘S</button>' +
      '<button class="btn sm" id="ide-undo-btn">Undo Shadow</button>' +
      banner +
    '</div>' +
    '<div class="ide-main">' +
      '<div class="ide-tree">' +
        '<input class="ide-tree-filter" id="ide-tree-filter" value="' + escHtml(ideState.filter) + '" placeholder="Filter files..." />' +
        '<div class="ide-tree-list">' + (treeHtml || '<div class="pg-meta" style="padding:8px">Empty workspace</div>') + '</div>' +
      '</div>' +
      '<div class="ide-center">' + ideRenderEditorArea(ideState) + ideRenderDrawer(ideState) + '</div>' +
    '</div>' +
  '</div>';

  const actions = {
    render: ideRenderPage,
    openFile(path) { send({ op: 'ideReadFile', path }); },
    saveActive() {
      const t = ideState.tabs.find(x => x.path === ideState.activePath);
      if (t) send({ op: 'ideSaveFile', path: t.path, content: t.content });
    },
    acceptProposal() {
      if (!ideState.proposal) return;
      const p = ideState.proposal;
      const t = ideState.tabs.find(x => x.path === p.path);
      if (t) { t.content = p.proposed; t.dirty = false; }
      ideState.proposal = null;
      ideState.inlineOpen = false;
      send({ op: 'ideSaveFile', path: p.path, content: p.proposed });
      ideRenderPage();
    },
    rejectProposal() { ideState.proposal = null; ideRenderPage(); },
    runAutoFix() {
      const t = ideState.tabs.find(x => x.path === ideState.activePath);
      if (!t || !ideState.diagnostics.length) return;
      ideState.busy = true;
      ideState.notice = 'Generating Diagnostic Auto-Fix...';
      ideRenderPage();
      send({ op: 'ideAutoFix', path: t.path, content: t.content, diagnostics: ideState.diagnostics });
    }
  };
  host.querySelector('#ide-ws-open')?.addEventListener('click', () => {
    send({ op: 'ideSetWorkspace', path: host.querySelector('#ide-ws-input')?.value.trim() });
  });
  host.querySelector('#ide-tree-filter')?.addEventListener('input', ev => {
    ideState.filter = ev.target.value;
    ideRenderPage();
    const inp = document.getElementById('ide-tree-filter');
    if (inp) { inp.focus(); inp.setSelectionRange(inp.value.length, inp.value.length); }
  });
  host.querySelectorAll('[data-ide-open]').forEach(el => {
    el.addEventListener('click', () => actions.openFile(el.dataset.ideOpen));
  });
  host.querySelector('#ide-check-btn')?.addEventListener('click', () => {
    ideState.notice = 'Running diagnostics...';
    ideState.drawerTab = 'problems';
    ideRenderPage();
    send({ op: 'ideDiagnostics', path: ideState.activePath });
  });
  host.querySelector('#ide-inline-btn')?.addEventListener('click', () => {
    ideState.inlineOpen = !ideState.inlineOpen;
    ideRenderPage();
    host.querySelector('#ide-inline-input')?.focus();
  });
  host.querySelector('#ide-fim-toggle')?.addEventListener('click', () => {
    ideState.fimAuto = !ideState.fimAuto;
    ideRenderPage();
  });
  host.querySelector('#ide-save-btn')?.addEventListener('click', actions.saveActive);
  host.querySelector('#ide-undo-btn')?.addEventListener('click', () => send({ op: 'ideRollback', step: 0 }));
  ideWireEditor(host, ideState, actions);
  ideWireDiffAndDrawer(host, ideState, actions);
}

window.ideRender = function (p) {
  ideState.workspace = p.workspace || '';
  ideState.tree = p.tree || [];
  ideState.checkpoints = p.checkpoints || [];
  ideState.fastModel = p.fastModel || '';
  ideState.notice = p.notice || '';
  ideState.error = p.error || '';
  ideRenderPage();
};

window.ideFileLoaded = function (p) {
  if (!p.ok) { ideState.error = p.error || 'Failed to read file.'; return ideRenderPage(); }
  const f = p.file;
  const existing = ideState.tabs.find(t => t.path === f.path);
  if (existing) { existing.content = f.content; existing.dirty = false; }
  else { ideState.tabs.push({ path: f.path, content: f.content, language: f.language, dirty: false }); }
  ideState.activePath = f.path;
  ideState.error = '';
  ideState.ghost = null;
  ideRenderPage();
};

window.ideFileSaved = function (p) {
  const t = ideState.tabs.find(x => x.path === p.path);
  if (p.ok && t) t.dirty = false;
  if (!p.ok) ideState.error = p.error || 'Save failed.';
  ideRenderPage();
};

window.ideCompletion = function (p) {
  ideState.fimPending = false;
  if (!p.ok || p.requestId !== ideState.fimSeq || !p.suggestion) return;
  ideState.ghost = { path: p.path, suggestion: p.suggestion, model: p.model };
  ideRenderPage();
};

window.ideProposal = function (p) {
  ideState.busy = false;
  if (!p.ok) { ideState.error = p.error || 'Edit proposal failed.'; return ideRenderPage(); }
  ideState.proposal = p;
  ideState.error = '';
  ideState.notice = '';
  ideRenderPage();
};

window.ideDiagnosticsResult = function (p) {
  const rep = p.report;
  ideState.diagnostics = rep ? (rep.items || []) : [];
  ideState.diagSummary = rep ? (rep.tool + ': ' + rep.raw_summary) : 'Diagnostics failed.';
  ideState.notice = '';
  ideState.drawerTab = 'problems';
  ideRenderPage();
};

window.ideTerminalResult = function (p) {
  const head = '$ ' + (p.command || ideState.termLastCmd) + '  [exit ' + (p.exitCode ?? '?') + ']\n';
  ideState.termOutput = head + (p.stdout || '') + (p.stderr ? '\n' + p.stderr : '');
  ideState.drawerTab = 'terminal';
  ideRenderPage();
};

window.ideRolledBack = function (p) {
  if (p.ok && ideState.activePath) send({ op: 'ideReadFile', path: ideState.activePath });
};

pgRegister(IDE_PAGE);

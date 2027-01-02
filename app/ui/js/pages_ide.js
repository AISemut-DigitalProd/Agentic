const IDE_AUTOSAVE_KEY = 'mochiagent.ideAutoSave';
function ideLoadAutoSave() {
  try { return window.localStorage?.getItem(IDE_AUTOSAVE_KEY) !== 'false'; } catch (_) { return true; }
}

const ideState = {
  workspace: '', tree: [], collapsedDirs: new Set(), filter: '', tabs: [], activePath: '',
  checkpoints: [], fastModel: '', fimAuto: true, fimSeq: 0, fimPending: false,
  autoSave: ideLoadAutoSave(), autoSaveStatus: 'Saved',
  ghost: null, inlineOpen: false, inlineDraft: '', proposal: null,
  diagnostics: [], diagSummary: '', drawerTab: 'terminal', drawerOpen: true, pendingLine: 0,
  symOpen: false, symQuery: '', symbols: [],
  activity: 'explorer', sidebarOpen: true, aiOpen: true,
  projects: [], searchQuery: '', searchHits: [],
  gitIsRepo: false, gitBranch: '', gitFiles: [], gitStaged: [], gitUnstaged: [], gitCommits: [],
  gitHasRemote: false, gitRemoteUrl: '', gitAhead: 0, gitBehind: 0,
  gitChangedCount: 0, gitDiffText: '', gitCommitMsg: '', gitNotice: '', gitNoticeErr: false, gitGenBusy: false,
  cursorLine: 1, cursorCol: 1,
  termCwd: '', termRunning: false, termEntries: [], termHistory: [], termHistIdx: -1,
  termLastCmd: '', termOutput: '', busy: false, notice: '', error: ''
};

const ideDrafts = new Map();
let ideSaveSeq = 0;
let ideAutoSaveTimer = null;
let ideStreamRaf = 0;
let ideStreamJob = null;

function ideSend(payload) {
  send({ ...payload, workspace: ideState.workspace });
}

function ideSetAutoSaveStatus(label) {
  ideState.autoSaveStatus = label;
  const el = document.getElementById('ide-st-autosave');
  if (el) el.textContent = label;
}

function ideScheduleAutoSave(tab) {
  clearTimeout(ideAutoSaveTimer);
  if (!ideState.autoSave || !tab || tab.kind === 'preview' || tab.streaming) return;
  ideSetAutoSaveStatus('Saving…');
  ideAutoSaveTimer = setTimeout(() => {
    if (!ideState.autoSave) return;
    const cur = ideState.tabs.find(t => t.path === tab.path);
    if (cur && cur.dirty && !cur.saving && !cur.streaming) {
      ideSaveTab(cur, false, true);
    }
  }, 800);
}

function ideFlushAutoSave() {
  clearTimeout(ideAutoSaveTimer);
  if (!ideState.autoSave) return;
  const cur = ideState.tabs.find(t => t.path === ideState.activePath);
  if (cur && cur.dirty && !cur.saving && !cur.streaming) {
    ideSaveTab(cur, false, true);
  }
}

function ideToggleAutoSave() {
  ideState.autoSave = !ideState.autoSave;
  try { window.localStorage?.setItem(IDE_AUTOSAVE_KEY, String(ideState.autoSave)); } catch (_) {}
  ideSetAutoSaveStatus(ideState.autoSave ? 'Auto Save' : 'Auto Save: Off');
  if (ideState.autoSave) ideFlushAutoSave();
}

function ideSaveTab(tab, close = false, autoSave = false) {
  if (!tab || tab.saving || tab.kind === 'preview') return;
  clearTimeout(ideAutoSaveTimer);
  const requestId = ++ideSaveSeq;
  tab.saving = { requestId, content: tab.content, close, autoSave };
  ideState.closing = '';
  ideSetAutoSaveStatus('Saving…');
  ideSend({ op: 'ideSaveFile', path: tab.path, content: tab.content, original: tab.original, requestId, autoSave });
}

function ideCloseTab(path, discard = false) {
  const tab = ideState.tabs.find(t => t.path === path);
  if (!tab || tab.saving) return;
  if (tab.dirty && !discard) {
    ideState.closing = path;
  } else {
    if (ideStreamJob && ideStreamJob.path === path) ideFinishLiveStream();
    ideState.closing = '';
    ideState.tabs = ideState.tabs.filter(t => t !== tab);
    if (ideState.activePath === path) ideSelectTab(ideState, ideState.tabs[0]?.path || '');
  }
  ideRenderPage();
}

function ideCanChangeFile() {
  if (!ideState.activePath) {
    ideState.error = 'Open a file first.';
    ideRenderPage();
    return false;
  }
  const tab = ideState.tabs.find(t => t.path === ideState.activePath);
  if (!tab) {
    ideState.error = 'Open a file first.';
    ideRenderPage();
    return false;
  }
  if (!tab.dirty && !tab.saving) return true;
  ideState.error = 'Save your changes first.';
  ideRenderPage();
  return false;
}

function ideFinishLiveStream() {
  if (ideStreamRaf) {
    cancelAnimationFrame(ideStreamRaf);
    ideStreamRaf = 0;
  }
  if (!ideStreamJob) return;
  const job = ideStreamJob;
  ideStreamJob = null;
  const tab = ideState.tabs.find(t => t.path === job.path);
  if (tab) {
    tab.content = job.full;
    tab.original = job.full;
    tab.dirty = false;
    tab.streaming = false;
  }
}

function ideEnsureTreeEntry(relPath) {
  const clean = String(relPath || '').replace(/^\/+/, '');
  if (!clean) return;
  const parts = clean.split('/');
  const existing = new Set((ideState.tree || []).map(n => n.path));
  let changed = false;
  for (let i = 0; i < parts.length; i++) {
    const p = parts.slice(0, i + 1).join('/');
    if (!existing.has(p)) {
      ideState.tree.push({
        name: parts[i],
        path: p,
        is_dir: i < parts.length - 1,
        depth: i
      });
      existing.add(p);
      changed = true;
    }
  }
  if (changed) {
    ideState.tree.sort((a, b) => a.path.localeCompare(b.path));
  }
}

function ideStartLiveStream(tab, fullContent) {
  ideFinishLiveStream();
  const full = ideNormalizeText(fullContent);
  tab.streaming = true;
  tab.dirty = false;
  tab.original = fullContent;
  tab.content = '';
  const total = full.length;
  if (!total) {
    tab.streaming = false;
    ideRenderPage();
    return;
  }
  // Stream smoothly over ~0.8s–1.8s depending on file length
  const targetFrames = Math.max(12, Math.min(75, Math.ceil(total / 28)));
  const stepSize = Math.max(16, Math.ceil(total / targetFrames));
  ideStreamJob = { path: tab.path, full, pos: 0, stepSize };

  ideRenderPage();
  const tick = () => {
    if (!ideStreamJob) return;
    const job = ideStreamJob;
    job.pos = Math.min(job.full.length, job.pos + job.stepSize);
    const cur = ideState.tabs.find(t => t.path === job.path);
    if (!cur) {
      ideStreamJob = null;
      return;
    }
    cur.content = job.full.slice(0, job.pos);
    const ta = document.getElementById('ide-ta');
    const hl = document.getElementById('ide-hl');
    const gutter = document.getElementById('ide-gutter');
    if (ta && ta.dataset.path === job.path && ideState.activePath === job.path) {
      ta.value = cur.content;
      ta.scrollTop = ta.scrollHeight;
      if (typeof ideSyncEditorOverlay === 'function') {
        ideSyncEditorOverlay(ta, hl, gutter, cur.language);
      }
      if (gutter) gutter.scrollTop = ta.scrollTop;
      if (hl) { hl.scrollTop = ta.scrollTop; hl.scrollLeft = ta.scrollLeft; }
    }
    if (job.pos < job.full.length) {
      ideStreamRaf = requestAnimationFrame(tick);
    } else {
      cur.streaming = false;
      cur.content = job.full;
      ideStreamJob = null;
      ideStreamRaf = 0;
      const pill = document.querySelector('.ide-tab.active .ide-live-pill');
      if (pill) pill.remove();
    }
  };
  ideStreamRaf = requestAnimationFrame(tick);
}

const IDE_PAGE = {
  name: 'ide', group: 'automation', icon: 'terminal', title: 'IDE Studio',
  description: 'VSCode-style workbench with native folder picker, live code streaming, syntax themes, git, and interactive terminal.',
  setup(view) {
    this.badge = pgEl('span', 'pg-badge acc', 'FIM: Auto');
    view.actions.append(
      this.badge,
      pgButton('New Project', 'secondary small', () => ideOpenNewProjectModal(), 'plus'),
      pgButton('IDE Mode', 'primary small', () => ideEnterFullMode(), 'terminal'),
      pgButton('Refresh', 'secondary small', () => this.open(), 'refresh')
    );
    this.host = pgEl('div', 'ide-host');
    view.body.append(this.host);
  },
  open() { ideSend({ op: 'idePage' }); }
};

function ideRenderSidePanel() {
  if (!ideState.sidebarOpen) return '';
  const act = ideState.activity;
  if (act === 'search') {
    const hitsHtml = (ideState.searchHits || []).map(h =>
      '<button type="button" class="ide-hit-row" data-ide-hit="' + escHtml(h.path) + '" data-ide-line="' + h.line + '">' +
        '<b>' + escHtml(h.path + ':' + h.line) + '</b>' +
        '<small>' + escHtml(h.preview) + '</small>' +
      '</button>'
    ).join('');
    return '<aside class="ide-tree">' +
      '<div class="ide-side-head"><span>Search</span></div>' +
      '<form class="ide-search-form" id="ide-search-form">' +
        '<input class="ide-tree-filter" id="ide-search-input" value="' + escHtml(ideState.searchQuery) + '" placeholder="Find in workspace files…" />' +
      '</form>' +
      '<div class="ide-tree-list">' + (hitsHtml || '<div class="pg-meta" style="padding:8px">' + (ideState.searchQuery ? 'No matches found.' : 'Type a query and press Enter.') + '</div>') + '</div>' +
    '</aside>';
  }
  if (act === 'git') {
    return ideRenderGitPanel(ideState);
  }
  if (act === 'symbols') {
    const rows = (ideState.symbols || []).map(s =>
      '<button type="button" class="ide-hit-row" data-sym-jump="' + escHtml(s.path) + '" data-sym-line="' + s.line + '">' +
        '<b>' + escHtml(s.label) + '</b>' +
        '<small>' + escHtml(s.path + ':' + s.line) + '</small>' +
      '</button>'
    ).join('');
    return '<aside class="ide-tree">' +
      '<div class="ide-side-head"><span>Symbols</span></div>' +
      '<input class="ide-tree-filter" id="ide-sym-input" value="' + escHtml(ideState.symQuery) + '" placeholder="Filter symbols (⌘P)…" />' +
      '<div class="ide-tree-list">' + (rows || '<div class="pg-meta" style="padding:8px">No symbols loaded.</div>') + '</div>' +
    '</aside>';
  }
  if (act === 'shadow') {
    const cps = (ideState.checkpoints || []).map(c =>
      '<div class="ide-shadow-row">' +
        '<div><span class="pg-badge acc">#' + c.step + '</span> <small>' + escHtml((c.files || []).join(', ')) + '</small></div>' +
        '<button type="button" class="ide-btn sm" data-ide-rollback="' + c.step + '">' + ideIcon('history', 12) + '<span>Restore</span></button>' +
      '</div>'
    ).join('');
    return '<aside class="ide-tree">' +
      '<div class="ide-side-head"><span>Shadow History</span></div>' +
      '<div class="ide-tree-list">' + (cps || '<div class="pg-meta" style="padding:8px">No checkpoints yet.</div>') + '</div>' +
    '</aside>';
  }
  const q = ideState.filter.toLowerCase();
  const collapsed = ideState.collapsedDirs || (ideState.collapsedDirs = new Set());
  const isHiddenByCollapse = fullPath => {
    if (q) return false;
    const parts = String(fullPath || '').split('/');
    for (let i = 1; i < parts.length; i++) {
      if (collapsed.has(parts.slice(0, i).join('/'))) return true;
    }
    return false;
  };
  const nodes = (ideState.tree || []).filter(n => (!q || n.path.toLowerCase().includes(q)) && !isHiddenByCollapse(n.path));
  const treeHtml = nodes.map(n => {
    const isCollapsed = n.is_dir && !q && collapsed.has(n.path);
    const cls = 'ide-node' + (n.is_dir ? ' dir' + (isCollapsed ? ' collapsed' : ' expanded') : '') + (n.path === ideState.activePath ? ' active' : '');
    const pad = 6 + (n.depth || 0) * 12;
    const chev = n.is_dir
      ? '<span class="ide-chev">' + ideIcon(isCollapsed ? 'chevron-right' : 'chevron-down', 12) + '</span>'
      : '<span class="ide-chev spacer"></span>';
    const ico = n.is_dir ? ideIcon(isCollapsed ? 'folder' : 'folder-open', 14) : ideFileIcon(n.name, false);
    const attr = n.is_dir
      ? 'data-ide-dir="' + escHtml(n.path) + '" aria-expanded="' + String(!isCollapsed) + '"'
      : 'data-ide-open="' + escHtml(n.path) + '"';
    return '<div class="' + cls + '" style="padding-left:' + pad + 'px" ' + attr + '>' +
      chev +
      '<span class="ide-ico ' + ideFileIconClass(n.name, n.is_dir) + '">' + ico + '</span>' +
      '<span class="ide-node-name">' + escHtml(n.name) + '</span></div>';
  }).join('');
  return '<aside class="ide-tree">' +
    '<div class="ide-side-head"><span>Explorer</span>' +
      '<div class="ide-side-acts">' +
        '<button type="button" id="ide-new-file" title="New file">' + ideIcon('file-plus', 14) + '</button>' +
        '<button type="button" id="ide-new-folder" title="New folder">' + ideIcon('folder-plus', 14) + '</button>' +
        '<button type="button" id="ide-ren-file" title="Rename active file">' + ideIcon('pencil', 13) + '</button>' +
        '<button type="button" id="ide-del-file" title="Delete active file">' + ideIcon('trash', 13) + '</button>' +
        '<button type="button" id="ide-tree-collapse" title="Collapse all folders">' + ideIcon('minimize', 13) + '</button>' +
        '<button type="button" id="ide-tree-refresh" title="Refresh workspace tree">' + ideIcon('refresh', 13) + '</button>' +
      '</div>' +
    '</div>' +
    '<input class="ide-tree-filter" id="ide-tree-filter" value="' + escHtml(ideState.filter) + '" placeholder="Filter files…" />' +
    '<div class="ide-tree-list">' + (treeHtml || '<div class="pg-meta" style="padding:8px">Empty workspace</div>') + '</div>' +
  '</aside>';
}

function ideRenderPage() {
  const host = IDE_PAGE.host;
  if (!host) return;
  const isFull = document.body.classList.contains('ide-full');
  if (IDE_PAGE.badge) IDE_PAGE.badge.textContent = 'AI Tab: ' + (ideState.fastModel || 'Auto');

  const prevFocusedId = document.activeElement?.id || '';
  const prevSelStart = document.activeElement?.selectionStart;
  const prevSelEnd = document.activeElement?.selectionEnd;

  const old = host.querySelector('#ide-ta');
  const restore = old && old.dataset.path === ideState.activePath && !ideState.pendingLine;
  const focused = restore && document.activeElement === old;
  const active = ideState.tabs.find(t => t.path === ideState.activePath);

  const projOpts = (ideState.projects || []).map(p =>
    '<option value="' + escHtml(p.path) + '"' + (p.path === ideState.workspace ? ' selected' : '') + '>' + escHtml(p.name) + '</option>'
  ).join('');
  const curOpt = (ideState.projects || []).some(p => p.path === ideState.workspace)
    ? ''
    : '<option value="' + escHtml(ideState.workspace) + '" selected>' + escHtml(ideProjectName(ideState.workspace)) + '</option>';

  const banner = ideState.error
    ? '<span class="ide-banner danger" title="' + escHtml(ideState.error) + '">' + ideIcon('alert', 12) + ' ' + escHtml(ideState.error) + '</span>'
    : ideState.notice ? '<span class="ide-banner ok" title="' + escHtml(ideState.notice) + '">' + ideIcon('check', 12) + ' ' + escHtml(ideState.notice) + '</span>' : '';

  const actBtn = (id, label, iconName, badge) =>
    '<button type="button" class="ide-act-btn' + (ideState.sidebarOpen && ideState.activity === id ? ' on' : '') + '" data-ide-act="' + id + '" title="' + label + '" aria-label="' + label + '">' +
      ideIcon(iconName, 19) + (badge ? '<i class="ide-act-badge">' + badge + '</i>' : '') +
    '</button>';

  const curTheme = ideGetTheme();
  const themeMeta = ideGetThemeMeta(curTheme);
  const themeOpts = IDE_THEMES.map(t =>
    '<option value="' + escHtml(t.id) + '"' + (t.id === curTheme ? ' selected' : '') + '>' + escHtml(t.label) + '</option>'
  ).join('');
  const chatVisible = isFull ? !document.body.classList.contains('ide-chat-hidden') : false;

  host.innerHTML = '<div class="ide-shell' + (isFull ? ' is-full' : '') + '" data-ide-theme="' + escHtml(curTheme) + '">' +
    '<div class="ide-bar">' +
      '<button type="button" class="ide-btn ghost icon" id="ide-menu-btn" title="Open navigation menu" aria-label="Menu">' + ideIcon('menu', 16) + '</button>' +
      '<button type="button" class="ide-btn ghost" id="ide-home-btn" title="Back to Home">' + ideIcon('home', 14) + '<span>Home</span></button>' +
      '<span class="ide-bar-sep"></span>' +
      '<select class="ide-proj-select" id="ide-proj-select" title="Switch project">' + curOpt + projOpts + '</select>' +
      '<button type="button" class="ide-btn icon" id="ide-new-proj-btn" title="New Code Project">' + ideIcon('plus', 15) + '</button>' +
      '<button type="button" class="ide-btn icon" id="ide-pick-folder-btn" title="Pick project folder…">' + ideIcon('folder-open', 14) + '</button>' +
      '<button type="button" class="ide-btn icon" id="ide-del-proj-btn" title="Delete or remove project">' + ideIcon('trash', 13) + '</button>' +
      '<span class="ide-bar-sep"></span>' +
      '<input class="ide-ws" id="ide-ws-input" value="' + escHtml(ideState.workspace) + '" placeholder="/path/to/workspace" />' +
      '<button type="button" class="ide-btn sm" id="ide-ws-open" title="Open workspace path">Open</button>' +
      banner +
      '<span class="ide-bar-spacer"></span>' +
      '<select class="ide-theme-select" id="ide-theme-select" title="Editor color theme">' + themeOpts + '</select>' +
      '<button type="button" class="ide-btn icon" id="ide-preview-btn" title="Open Browser Preview tab in IDE">' + ideIcon('globe', 14) + '</button>' +
      '<button type="button" class="ide-btn icon" id="ide-palette-btn" title="Command Palette (⌘⇧P)">' + ideIcon('command', 14) + '</button>' +
      '<button type="button" class="ide-btn" id="ide-run-btn" title="Run project in integrated terminal">' + ideIcon('play', 12) + '<span>Run</span></button>' +
      '<button type="button" class="ide-btn" id="ide-check-btn" title="Run workspace diagnostics">' + ideIcon('check', 13) + '<span>Check</span></button>' +
      '<button type="button" class="ide-btn' + (ideState.fimAuto ? ' on' : '') + '" id="ide-fim-toggle" title="Toggle AI Fill-in-the-Middle Autocomplete (Tab to accept, Ctrl+Space to trigger)">' + ideIcon('sparkles', 13) + '<span>AI Tab</span></button>' +
      '<span class="ide-bar-sep"></span>' +
      '<button type="button" class="ide-btn' + (chatVisible ? ' on' : '') + '" id="ide-ai-toggle" title="Toggle live Project Chat panel (⌘⇧L)">' + ideIcon('chat', 13) + '<span>Chat</span></button>' +
      '<button type="button" class="ide-btn" id="ide-full-toggle" title="' + (isFull ? 'Switch back to Browser + Chat view' : 'Open IDE + Chat view') + '">' + ideIcon(isFull ? 'minimize' : 'maximize', 13) + '<span>' + (isFull ? 'Browser' : 'IDE Mode') + '</span></button>' +
    '</div>' +
    '<div class="ide-main">' +
      '<nav class="ide-activity" aria-label="IDE Activity Bar">' +
        actBtn('explorer', 'Explorer (⌘B)', 'files') +
        actBtn('search', 'Search (⌘⇧F)', 'search') +
        actBtn('git', 'Source Control (⌘⇧G)', 'git', ideState.gitChangedCount || 0) +
        actBtn('symbols', 'Symbols (⌘P)', 'symbols') +
        actBtn('shadow', 'Shadow History', 'history') +
        '<div class="ide-act-spacer"></div>' +
        '<button type="button" class="ide-act-btn' + (ideState.drawerOpen ? ' on' : '') + '" id="ide-term-toggle" title="Toggle Terminal Drawer (⌘J)" aria-label="Terminal">' + ideIcon('terminal', 19) + '</button>' +
      '</nav>' +
      ideRenderSidePanel() +
      '<div class="ide-center">' + ideRenderEditorArea(ideState) + ideRenderDrawer(ideState) + '</div>' +
    '</div>' +
    '<footer class="ide-statusbar">' +
      '<span class="ide-st-item acc">' + ideIcon('folder', 12) + '<span>' + escHtml(ideProjectName(ideState.workspace)) + '</span></span>' +
      (ideState.gitIsRepo ? '<span class="ide-st-item">' + ideIcon('branch', 12) + '<span>' + escHtml(ideState.gitBranch || 'HEAD') + (ideState.gitChangedCount ? ' *' + ideState.gitChangedCount : '') + '</span></span>' : '') +
      '<button type="button" class="ide-st-btn" id="ide-st-diag" title="Open Problems">' + ideIcon('alert', 12) + '<span>' + ideState.diagnostics.length + '</span></button>' +
      '<span class="ide-st-spacer"></span>' +
      '<button type="button" class="ide-st-btn" id="ide-st-autosave" title="Toggle VS Code-style Auto Save (also saves on ⌘S)">' + escHtml(ideState.autoSave ? (ideState.autoSaveStatus || 'Auto Save') : 'Auto Save: Off') + '</button>' +
      '<button type="button" class="ide-st-btn theme" id="ide-st-theme" title="Click to cycle editor color theme">' + ideIcon('palette', 12) + '<span>' + escHtml(themeMeta.label) + '</span></button>' +
      '<button type="button" class="ide-st-btn" id="ide-status-cursor" title="Go to Line (⌘G)">Ln ' + ideState.cursorLine + ', Col ' + ideState.cursorCol + '</button>' +
      '<span class="ide-st-item">' + escHtml(ideLangLabel(active?.language || 'text')) + '</span>' +
      '<span class="ide-st-item">UTF-8</span>' +
      '<span class="ide-st-item">' + escHtml(ideState.fastModel || 'Auto') + '</span>' +
    '</footer>' +
  '</div>';

  const actions = {
    render: ideRenderPage,
    openFile(path, line) {
      if (line) ideState.pendingLine = Number(line) || 0;
      if (ideState.tabs.some(t => t.path === path)) { ideSelectTab(ideState, path); return ideRenderPage(); }
      ideSend({ op: 'ideReadFile', path });
    },
    saveActive() {
      const t = ideState.tabs.find(x => x.path === ideState.activePath && x.kind !== 'preview');
      if (!t) {
        ideState.error = 'Open a file first to save.';
        return ideRenderPage();
      }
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
      if (!ideState.diagnostics.length) return;
      let t = ideState.tabs.find(x => x.path === ideState.activePath && x.kind !== 'preview');
      const diagForActive = t && ideState.diagnostics.some(d => d.file === t.path);
      if (!t || !diagForActive) {
        const firstErr = ideState.diagnostics.find(d => d.severity === 'error' && d.file) || ideState.diagnostics.find(d => d.file);
        if (firstErr && firstErr.file) {
          actions.openFile(firstErr.file, firstErr.line);
          ideState.notice = 'Opened ' + firstErr.file + ' — click AI Auto-Fix again once loaded.';
          return ideRenderPage();
        }
        ideState.error = 'Open a code file with diagnostics first.';
        return ideRenderPage();
      }
      ideState.busy = true; ideState.notice = 'Generating Diagnostic Auto-Fix...';
      ideRenderPage();
      ideSend({ op: 'ideAutoFix', path: t.path, content: t.content, diagnostics: ideState.diagnostics });
    },
    goToLine() {
      const t = ideState.tabs.find(x => x.path === ideState.activePath && x.kind !== 'preview');
      if (!t) {
        ideState.error = 'Open a file first to jump to a line.';
        return ideRenderPage();
      }
      idePromptModal({
        title: 'Go to Line',
        desc: 'Enter line number in ' + t.path,
        value: String(ideState.cursorLine || 1),
        placeholder: '1',
        okLabel: 'Jump',
        onSubmit(raw) {
          const line = Math.max(1, parseInt(raw, 10) || 1);
          ideState.pendingLine = line;
          ideRenderPage();
        }
      });
    },
    collapseAll() {
      const set = new Set();
      (ideState.tree || []).forEach(n => { if (n.is_dir) set.add(n.path); });
      ideState.collapsedDirs = set;
      ideRenderPage();
    },
    runProject() {
      if (ideState.termRunning) {
        ideState.drawerOpen = true;
        ideState.drawerTab = 'terminal';
        ideState.notice = 'Terminal is busy. Stop the running command first (Ctrl+C).';
        return ideRenderPage();
      }
      const names = new Set((ideState.tree || []).map(n => n.path));
      let cmd = '';
      if (names.has('package.json')) cmd = 'npm run dev';
      else if (names.has('Cargo.toml')) cmd = 'cargo run';
      else if (names.has('main.py')) cmd = 'python3 main.py';
      else if (names.has('app.py')) cmd = 'python3 app.py';
      else if (names.has('index.html')) cmd = 'python3 -m http.server 5173';
      ideState.drawerOpen = true;
      ideState.drawerTab = 'terminal';
      if (!cmd) {
        ideState.notice = 'Type a run command in the terminal below.';
        ideRenderPage();
        return document.getElementById('ide-term-cmd')?.focus();
      }
      if (!Array.isArray(ideState.termHistory)) ideState.termHistory = [];
      if (ideState.termHistory[ideState.termHistory.length - 1] !== cmd) ideState.termHistory.push(cmd);
      ideState.termHistIdx = -1;
      ideState.termLastCmd = cmd;
      ideState.termStartedAt = Date.now();
      ideState.termRunning = true;
      ideTermAppend(ideState, { kind: 'cmd', prompt: ideTermShortCwd(ideState), text: cmd, status: 'running' });
      ideRenderPage();
      document.getElementById('ide-term-cmd')?.focus();
      ideSend({ op: 'ideTermExec', command: cmd });
    }
  };

  host.querySelector('#ide-menu-btn')?.addEventListener('click', () => { if (typeof toggleSidebar === 'function') toggleSidebar(); });
  host.querySelector('#ide-home-btn')?.addEventListener('click', () => ideGoHome());
  host.querySelector('#ide-proj-select')?.addEventListener('change', e => {
    const path = e.target.value;
    const found = (ideState.projects || []).find(p => p.path === path);
    ideOpenProjectByPath(path, found?.name, isFull);
  });
  host.querySelector('#ide-new-proj-btn')?.addEventListener('click', () => ideOpenNewProjectModal());
  host.querySelector('#ide-pick-folder-btn')?.addEventListener('click', () => {
    send({ op: 'idePickFolder', target: 'workspace', prompt: 'Choose project folder', openAfter: true, openFullIde: isFull });
  });
  host.querySelector('#ide-del-proj-btn')?.addEventListener('click', () => {
    const cur = (ideState.projects || []).find(p => p.path === ideState.workspace);
    if (!cur) {
      ideState.error = 'Current folder is not in the saved project list.';
      return ideRenderPage();
    }
    ideOpenDeleteProjectModal(cur);
  });
  host.querySelector('#ide-ws-open')?.addEventListener('click', () => ideSend({ op: 'ideSetWorkspace', path: host.querySelector('#ide-ws-input')?.value.trim() }));
  host.querySelector('#ide-ws-input')?.addEventListener('keydown', e => {
    if (e.key === 'Enter') { e.preventDefault(); ideSend({ op: 'ideSetWorkspace', path: e.target.value.trim() }); }
  });
  host.querySelector('#ide-theme-select')?.addEventListener('change', e => ideSetTheme(e.target.value));
  host.querySelector('#ide-st-theme')?.addEventListener('click', () => ideCycleTheme());
  host.querySelector('#ide-preview-btn')?.addEventListener('click', () => {
    idePromptModal({
      title: 'Open Browser Preview Tab',
      desc: 'Enter a localhost dev server or web URL to preview inside the IDE.',
      value: 'http://localhost:5173',
      placeholder: 'http://localhost:5173',
      okLabel: 'Open Preview',
      onSubmit(raw) {
        const url = /^https?:\/\/|^agentic-artifact:\/\//i.test(raw) ? raw : 'http://' + raw;
        window.ideOpenPreviewTab({ id: 'url-' + Date.now(), title: url.replace(/^https?:\/\//, '').slice(0, 26), kind: 'web', url });
      }
    });
  });
  host.querySelector('#ide-palette-btn')?.addEventListener('click', () => ideOpenCommandPalette(actions));
  host.querySelector('#ide-run-btn')?.addEventListener('click', actions.runProject);
  host.querySelector('#ide-check-btn')?.addEventListener('click', () => {
    ideState.notice = 'Running workspace diagnostics...'; ideState.drawerOpen = true; ideState.drawerTab = 'problems'; ideRenderPage();
    ideSend({ op: 'ideDiagnostics', path: '' });
  });
  host.querySelector('#ide-status-cursor')?.addEventListener('click', actions.goToLine);
  host.querySelector('#ide-fim-toggle')?.addEventListener('click', () => { ideCancelFim(ideState); ideState.fimAuto = !ideState.fimAuto; ideRenderPage(); });
  host.querySelector('#ide-st-autosave')?.addEventListener('click', () => ideToggleAutoSave());
  host.querySelector('#ide-ai-toggle')?.addEventListener('click', () => ideToggleChat());
  host.querySelector('#ide-full-toggle')?.addEventListener('click', () => isFull ? ideExitFullMode() : ideEnterFullMode());
  host.querySelector('#ide-term-toggle')?.addEventListener('click', () => { ideState.drawerOpen = !ideState.drawerOpen; ideRenderPage(); });
  host.querySelector('#ide-st-diag')?.addEventListener('click', () => { ideState.drawerOpen = true; ideState.drawerTab = 'problems'; ideRenderPage(); });

  host.querySelectorAll('[data-ide-act]').forEach(btn => {
    btn.addEventListener('click', () => {
      const next = btn.dataset.ideAct;
      if (ideState.sidebarOpen && ideState.activity === next) ideState.sidebarOpen = false;
      else { ideState.sidebarOpen = true; ideState.activity = next; }
      if (next === 'git') ideSend({ op: 'ideGitStatus' });
      if (next === 'symbols') ideSend({ op: 'ideSymbols', query: ideState.symQuery || '' });
      ideRenderPage();
    });
  });

  host.querySelector('#ide-tree-filter')?.addEventListener('input', ev => {
    ideState.filter = ev.target.value; ideRenderPage();
    const inp = document.getElementById('ide-tree-filter');
    if (inp) { inp.focus(); inp.setSelectionRange(inp.value.length, inp.value.length); }
  });
  host.querySelectorAll('[data-ide-dir]').forEach(el => el.addEventListener('click', () => {
    const dir = el.dataset.ideDir;
    const set = ideState.collapsedDirs || (ideState.collapsedDirs = new Set());
    if (set.has(dir)) set.delete(dir);
    else set.add(dir);
    ideRenderPage();
  }));
  host.querySelectorAll('[data-ide-open]').forEach(el => el.addEventListener('click', () => actions.openFile(el.dataset.ideOpen)));
  host.querySelector('#ide-new-file')?.addEventListener('click', () => {
    idePromptModal({
      title: 'New File',
      placeholder: 'src/app.js',
      okLabel: 'Create',
      onSubmit: p => ideSend({ op: 'ideCreateFile', path: p })
    });
  });
  host.querySelector('#ide-new-folder')?.addEventListener('click', () => {
    idePromptModal({
      title: 'New Folder',
      placeholder: 'src/components',
      okLabel: 'Create',
      onSubmit: p => ideSend({ op: 'ideCreateFolder', path: p })
    });
  });
  host.querySelector('#ide-ren-file')?.addEventListener('click', () => {
    if (!ideCanChangeFile()) return;
    idePromptModal({
      title: 'Rename File',
      value: ideState.activePath,
      okLabel: 'Rename',
      onSubmit: to => { if (to !== ideState.activePath) ideSend({ op: 'ideRenameFile', from: ideState.activePath, to }); }
    });
  });
  host.querySelector('#ide-del-file')?.addEventListener('click', () => {
    if (!ideCanChangeFile()) return;
    ideConfirmModal({
      title: 'Delete File',
      desc: 'Permanently delete "' + ideState.activePath + '"?',
      okLabel: 'Delete',
      danger: true,
      onConfirm: () => ideSend({ op: 'ideDeleteFile', path: ideState.activePath })
    });
  });

  host.querySelector('#ide-tree-collapse')?.addEventListener('click', actions.collapseAll);
  host.querySelector('#ide-tree-refresh')?.addEventListener('click', () => ideSend({ op: 'idePage' }));
  host.querySelector('#ide-search-form')?.addEventListener('submit', e => {
    e.preventDefault();
    ideState.searchQuery = host.querySelector('#ide-search-input')?.value.trim() || '';
    ideSend({ op: 'ideSearch', query: ideState.searchQuery });
  });
  host.querySelectorAll('[data-ide-hit]').forEach(btn => btn.addEventListener('click', () => actions.openFile(btn.dataset.ideHit, btn.dataset.ideLine)));

  if (ideState.sidebarOpen && ideState.activity === 'git') {
    ideWireGitPanel(host, ideState, actions);
  }

  host.querySelector('#ide-sym-input')?.addEventListener('input', ev => { ideState.symQuery = ev.target.value; ideSend({ op: 'ideSymbols', query: ideState.symQuery }); });
  host.querySelectorAll('[data-sym-jump]').forEach(r => r.addEventListener('click', () => actions.openFile(r.dataset.symJump, r.dataset.symLine)));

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

  // Never steal focus away from Chat composer (#prompt) when IDE re-renders!
  if (prevFocusedId === 'prompt') {
    const pEl = document.getElementById('prompt');
    if (pEl) {
      pEl.focus();
      if (prevSelStart != null && prevSelEnd != null) {
        try { pEl.setSelectionRange(prevSelStart, prevSelEnd); } catch (_) {}
      }
    }
  }
  IDE_PAGE.__actions = actions;
}

document.addEventListener('keydown', ev => {
  const pane = document.getElementById('pane-ide');
  if (!pane || pane.hidden) return;
  const mod = ev.metaKey || ev.ctrlKey;
  if (!mod) return;
  const k = ev.key.toLowerCase();
  if (ev.shiftKey && k === 'p') { ev.preventDefault(); ideOpenCommandPalette(IDE_PAGE.__actions); }
  else if (ev.shiftKey && k === 'f') { ev.preventDefault(); ideState.sidebarOpen = true; ideState.activity = 'search'; ideRenderPage(); setTimeout(() => document.getElementById('ide-search-input')?.focus(), 20); }
  else if (ev.shiftKey && k === 'g') { ev.preventDefault(); ideState.sidebarOpen = true; ideState.activity = 'git'; ideSend({ op: 'ideGitStatus' }); ideRenderPage(); }
  else if (ev.shiftKey && k === 'l') { ev.preventDefault(); ideToggleChat(); }
  else if (k === 'b') { ev.preventDefault(); ideState.sidebarOpen = !ideState.sidebarOpen; ideRenderPage(); }
  else if (k === 'j') { ev.preventDefault(); ideState.drawerOpen = !ideState.drawerOpen; ideRenderPage(); }
  else if (k === '\\') { ev.preventDefault(); document.body.classList.contains('ide-full') ? ideExitFullMode() : ideEnterFullMode(); }
  else if (k === 'g') { ev.preventDefault(); IDE_PAGE.__actions?.goToLine?.(); }
  else if (k === 'p') { ev.preventDefault(); ideState.sidebarOpen = true; ideState.activity = 'symbols'; ideSend({ op: 'ideSymbols', query: ideState.symQuery || '' }); ideRenderPage(); setTimeout(() => document.getElementById('ide-sym-input')?.focus(), 20); }
});

window.ideRender = p => {
  if (ideState.workspace !== p.workspace) {
    ideFinishLiveStream();
    ideDrafts.set(ideState.workspace, ideState.tabs.filter(t => t.dirty || t.saving));
    const tabs = ideDrafts.get(p.workspace) || [];
    ideDrafts.delete(ideState.workspace);
    ideSelectTab(ideState, tabs[0]?.path || '');
    Object.assign(ideState, { tabs, diagnostics: [], diagSummary: '', symbols: [], symOpen: false,
      symQuery: '', termOutput: '', termLastCmd: '', termEntries: [], termRunning: false,
      collapsedDirs: new Set(), filter: '', closing: '', pendingLine: 0, searchHits: [], gitFiles: [], gitDiffText: '' });
  }
  ideState.workspace = p.workspace || ''; ideState.tree = p.tree || []; ideState.checkpoints = p.checkpoints || [];
  ideState.fastModel = p.fastModel || ''; ideState.notice = p.notice || ''; ideState.error = p.error || '';
  if (p.termCwd) ideState.termCwd = p.termCwd;
  if (Array.isArray(p.projects)) {
    ideState.projects = p.projects;
    if (typeof ideProjectsState !== 'undefined') {
      ideProjectsState.list = p.projects;
      if (p.defaultRoot) ideProjectsState.defaultRoot = p.defaultRoot;
      ideProjectsState.activeWorkspace = ideState.workspace;
      if (typeof ideRenderSidebarProjects === 'function') ideRenderSidebarProjects();
    }
  }
  if (typeof p.gitIsRepo === 'boolean') ideState.gitIsRepo = p.gitIsRepo;
  if (p.gitBranch != null) ideState.gitBranch = p.gitBranch;
  if (typeof p.gitChangedCount === 'number') ideState.gitChangedCount = p.gitChangedCount;
  ideRenderPage();
};

window.ideOpenPreviewTab = function (item) {
  if (!item || !item.url) return;
  const tabPath = '__preview__:' + String(item.id || item.url);
  const existing = ideState.tabs.find(t => t.path === tabPath);
  const badgeMap = { html: 'HTML', openui: 'OpenUI', '3d': '3D', diagram: 'Diagram', image: 'Image', web: 'Browser' };
  const badge = badgeMap[String(item.kind || 'html').toLowerCase()] || 'Preview';
  if (existing) {
    existing.url = item.url;
    existing.title = String(item.title || existing.title || 'Preview');
    existing.badge = badge;
  } else {
    ideState.tabs.push({
      path: tabPath,
      kind: 'preview',
      outId: String(item.id || ''),
      outKind: String(item.kind || 'html'),
      title: String(item.title || 'Preview'),
      badge,
      url: String(item.url),
      dirty: false
    });
  }
  ideSelectTab(ideState, tabPath);
  ideRenderPage();
};

window.ideRefreshPreviewTab = function (id, freshUrl) {
  const tabPath = '__preview__:' + String(id || '');
  const existing = ideState.tabs.find(t => t.path === tabPath);
  if (!existing) return;
  existing.url = freshUrl;
  if (ideState.activePath === tabPath) {
    const frame = document.getElementById('ide-preview-frame');
    if (frame) frame.src = freshUrl;
  }
};

window.ideLiveFile = p => {
  if (!p || !p.path) return;
  if (p.workspace && ideState.workspace && p.workspace !== ideState.workspace) {
    ideState.workspace = p.workspace;
  }
  ideEnsureTreeEntry(p.path);
  if (ideState.collapsedDirs) {
    const segs = String(p.path || '').replace(/^\/+/, '').split('/');
    for (let i = 1; i < segs.length; i++) ideState.collapsedDirs.delete(segs.slice(0, i).join('/'));
  }
  let tab = ideState.tabs.find(t => t.path === p.path);
  const lang = p.language || tab?.language || 'text';
  if (!tab) {
    tab = { path: p.path, language: lang, content: '', original: p.content || '', dirty: false, streaming: true };
    ideState.tabs.push(tab);
  } else {
    tab.language = lang;
  }
  ideSelectTab(ideState, p.path);
  ideState.notice = (p.op === 'patch' ? 'Updated ' : 'Created ') + p.path;
  ideState.error = '';
  ideState.sidebarOpen = true;
  ideState.activity = 'explorer';
  ideStartLiveStream(tab, p.content || '');
  // Refresh full workspace tree/git count silently
  ideSend({ op: 'idePage' });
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
  ideCloseTab(p.from, true);
  if (p.to) ideSend({ op: 'ideReadFile', path: p.to });
};
window.ideFileSaved = p => {
  const current = p.workspace === ideState.workspace;
  const tabs = current ? ideState.tabs : ideDrafts.get(p.workspace);
  const t = tabs?.find(x => x.path === p.path);
  let wasAuto = Boolean(p.autoSave);
  if (p.requestId != null) {
    if (!t?.saving || t.saving.requestId !== p.requestId) return;
    const { content, close, autoSave } = t.saving;
    wasAuto = wasAuto || Boolean(autoSave);
    t.saving = null;
    if (p.ok) {
      t.original = content;
      t.dirty = t.content !== content;
      if (!t.dirty && close && current) return ideCloseTab(t.path);
    } else t.dirty = true;
  }
  if (!current) return;
  if (!p.ok) {
    ideState.error = p.error || 'Save failed.';
    ideSetAutoSaveStatus('Save failed');
    return ideRenderPage();
  }
  ideSetAutoSaveStatus(ideState.autoSave ? 'Saved' : 'Auto Save: Off');
  if (wasAuto) {
    const label = document.querySelector('.ide-tab[data-ide-tab="' + CSS.escape(p.path) + '"] .ide-tab-label');
    if (label && t) label.textContent = t.path.split('/').pop() + (t.dirty ? ' •' : '');
    return;
  }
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
  ideState.notice = ''; ideState.drawerOpen = true; ideState.drawerTab = 'problems'; ideRenderPage();
};
window.ideTermChunk = p => {
  if (!p || (p.workspace && p.workspace !== ideState.workspace)) return;
  ideState.drawerOpen = true;
  ideState.drawerTab = 'terminal';
  ideTermAppend(ideState, { kind: p.stream === 'stderr' ? 'stderr' : 'stdout', text: p.text || '' });
};
window.ideTermState = p => {
  if (!p || (p.workspace && p.workspace !== ideState.workspace)) return;
  if (p.cwd) ideState.termCwd = p.cwd;
  const wasRunning = ideState.termRunning;
  ideState.termRunning = Boolean(p.running);
  if (ideState.termRunning) {
    if (!wasRunning || !ideState.termStartedAt) ideState.termStartedAt = Date.now();
    ideTermStartTimer(ideState);
  } else {
    ideTermStopTimer();
  }
  if (p.cleared) {
    ideState.termEntries = [];
  } else if (!p.running && p.exitCode != null) {
    const dur = ideState.termStartedAt ? ' · ' + ideTermFormatElapsed(Date.now() - ideState.termStartedAt) : '';
    const tone = p.exitCode === 0 ? 'ok' : 'err';
    ideTermMarkLastCmd(ideState, p.exitCode === 0 ? 'ok' : 'err');
    const label = p.killed ? 'Interrupted (exit 130)' + dur : (p.exitCode === 0 ? 'Done' + dur : 'Exited with code ' + p.exitCode + dur);
    ideTermAppend(ideState, { kind: 'meta', tone, text: label });
  }
  if (ideState.drawerTab === 'terminal' && ideState.drawerOpen) {
    ideRenderPage();
    document.getElementById('ide-term-cmd')?.focus();
  }
};
window.ideTerminalResult = p => {
  if (p.workspace !== ideState.workspace) return;
  if (p.stdout) ideTermAppend(ideState, { kind: 'stdout', text: p.stdout });
  if (p.stderr) ideTermAppend(ideState, { kind: 'stderr', text: p.stderr });
  ideState.termRunning = false;
  ideState.drawerOpen = true; ideState.drawerTab = 'terminal'; ideRenderPage();
  document.getElementById('ide-term-cmd')?.focus();
};
window.ideRolledBack = p => {
  if (p.workspace !== ideState.workspace || !p.ok) return;
  const removed = Array.isArray(p.removed) ? p.removed : [];
  if (removed.length) {
    ideState.tabs = ideState.tabs.filter(t => t.kind === 'preview' || !removed.some(r => r === t.path || r.endsWith('/' + t.path)));
    if (ideState.activePath && !ideState.tabs.some(t => t.path === ideState.activePath)) {
      ideSelectTab(ideState, ideState.tabs[0]?.path || '');
    }
  }
  const activeTab = ideState.tabs.find(t => t.path === ideState.activePath && t.kind !== 'preview');
  if (activeTab) ideSend({ op: 'ideReadFile', path: activeTab.path });
  else ideRenderPage();
};
window.ideSymbolsResult = p => {
  if (p.workspace !== ideState.workspace) return;
  const old = document.getElementById('ide-sym-input');
  const selStart = old?.selectionStart;
  const selEnd = old?.selectionEnd;
  ideState.symbols = p?.items || [];
  ideRenderPage();
  const inp = document.getElementById('ide-sym-input');
  if (inp) { inp.focus(); inp.setSelectionRange(selStart ?? inp.value.length, selEnd ?? inp.value.length); }
};
window.ideSearchResult = p => {
  if (p.workspace !== ideState.workspace) return;
  const old = document.getElementById('ide-search-input');
  const selStart = old?.selectionStart;
  const selEnd = old?.selectionEnd;
  ideState.searchHits = p?.hits || [];
  ideRenderPage();
  const inp = document.getElementById('ide-search-input');
  if (inp) { inp.focus(); inp.setSelectionRange(selStart ?? inp.value.length, selEnd ?? inp.value.length); }
};
window.ideGitStatusResult = p => {
  if (p.workspace !== ideState.workspace || !p.status) return;
  const gitInp = document.getElementById('ide-git-msg');
  const wasFocused = document.activeElement === gitInp;
  const selStart = gitInp?.selectionStart;
  const selEnd = gitInp?.selectionEnd;
  ideState.gitIsRepo = Boolean(p.status.is_repo);
  ideState.gitBranch = p.status.branch || '';
  ideState.gitFiles = p.status.files || [];
  ideState.gitStaged = p.status.staged_files || [];
  ideState.gitUnstaged = p.status.unstaged_files || [];
  ideState.gitCommits = p.status.commits || [];
  ideState.gitHasRemote = Boolean(p.status.has_remote);
  ideState.gitRemoteUrl = p.status.remote_url || '';
  ideState.gitAhead = p.status.ahead || 0;
  ideState.gitBehind = p.status.behind || 0;
  ideState.gitChangedCount = ideState.gitStaged.length + ideState.gitUnstaged.length;
  ideRenderPage();
  if (wasFocused) {
    const inp = document.getElementById('ide-git-msg');
    if (inp) { inp.focus(); inp.setSelectionRange(selStart ?? inp.value.length, selEnd ?? inp.value.length); }
  }
};
window.ideGitActionResult = p => {
  if (p.workspace !== ideState.workspace) return;
  if (p.ok) { ideState.gitNotice = p.message || 'Done.'; ideState.gitNoticeErr = false; }
  else { ideState.gitNotice = p.error || 'Git action failed.'; ideState.gitNoticeErr = true; }
  ideRenderPage();
};
window.ideGitMessageGenerated = p => {
  if (p.workspace !== ideState.workspace) return;
  ideState.gitGenBusy = false;
  if (p.ok && p.message) { ideState.gitCommitMsg = p.message; ideState.gitNotice = ''; ideState.gitNoticeErr = false; }
  else { ideState.gitNotice = p.error || 'Could not generate commit message.'; ideState.gitNoticeErr = true; }
  ideRenderPage();
  document.getElementById('ide-git-msg')?.focus();
};
window.ideGitDiffResult = p => {
  if (p.workspace !== ideState.workspace) return;
  ideState.gitDiffText = p.ok ? (p.diff || 'No diff for ' + p.path) : ('Error: ' + (p.error || 'diff failed'));
  ideState.drawerOpen = true;
  ideState.drawerTab = 'gitdiff';
  ideRenderPage();
};
window.ideGitCommitResult = p => {
  if (p.workspace !== ideState.workspace) return;
  if (p.ok) { ideState.gitCommitMsg = ''; ideState.gitNotice = p.message || 'Committed.'; ideState.gitNoticeErr = false; }
  else { ideState.gitNotice = p.error || 'Commit failed.'; ideState.gitNoticeErr = true; }
  ideRenderPage();
};

pgRegister(IDE_PAGE);

const OB_FILTER_ITEMS = [
  ['all', 'All', '#64748b'],
  ['hub', 'Hub', OB_COLORS.hub],
  ['memory', 'Memories', OB_COLORS.memory],
  ['project', 'Projects', OB_COLORS.project],
  ['agent', 'Agents', OB_COLORS.agent],
  ['mcp', 'MCP', OB_COLORS.mcp],
  ['skill', 'Skills', OB_COLORS.skill],
  ['note', 'Notes', OB_COLORS.note]
];

const OBSIDIAN_PAGE = {
  name: 'obsidian',
  group: 'knowledge',
  icon: 'brain',
  title: 'Obsidian Hub',
  description: 'Cross-agent memory, skills & MCP brain synced with Obsidian Vault, with an interactive knowledge graph.',
  activeKind: 'all',
  selectedNode: null,
  setup(view) {
    view.actions.append(
      pgButton('Sync Vault', 'primary small', () => this.sync(), 'refresh'),
      pgButton('+ Remember', 'secondary small', () => { this.remCard.hidden = !this.remCard.hidden; }, 'plus')
    );
    this.statsRow = pgEl('div', 'pg-stats');
    this.remCard = this.buildRememberCard();
    this.remCard.hidden = true;
    const topBar = pgEl('div', 'ob-top');
    this.search = pgInput('search', 'Search & focus node in graph...');
    this.search.oninput = () => this.graph && this.graph.setFilter(this.activeKind, this.search.value);
    const optBar = pgEl('div', 'ob-opt-bar');
    this.optOrphans = pgEl('button', 'ob-opt on', 'Orphans');
    this.optOrphans.type = 'button';
    this.optOrphans.onclick = () => {
      const next = !this.graph.showOrphans;
      this.optOrphans.classList.toggle('on', next);
      this.graph.setOptions({ showOrphans: next });
      this.graph.fitToView();
    };
    this.optLabels = pgEl('button', 'ob-opt', 'Labels');
    this.optLabels.type = 'button';
    this.optLabels.onclick = () => {
      const next = !this.graph.showLabels;
      this.optLabels.classList.toggle('on', next);
      this.graph.setOptions({ showLabels: next });
    };
    this.optArrows = pgEl('button', 'ob-opt', 'Arrows');
    this.optArrows.type = 'button';
    this.optArrows.onclick = () => {
      const next = !this.graph.showArrows;
      this.optArrows.classList.toggle('on', next);
      this.graph.setOptions({ showArrows: next });
    };
    optBar.append(this.optOrphans, this.optLabels, this.optArrows);
    topBar.append(this.search, optBar, pgButton('Fit view', 'secondary small', () => this.graph && this.graph.fitToView(), 'target'));
    this.filters = pgEl('div', 'ob-filters');
    this.renderFilters();
    this.stage = pgEl('div', 'ob-stage');
    const wrap = pgEl('div', 'ob-canvas-wrap');
    this.canvas = document.createElement('canvas');
    this.canvas.className = 'ob-canvas';
    this.hud = pgEl('div', 'ob-hud', 'Drag nodes · Scroll to zoom · Click a node to inspect');
    wrap.append(this.canvas, this.hud);
    this.noteCard = this.buildNotePanel();
    this.noteCard.hidden = true;
    this.stage.append(wrap, this.noteCard);
    this.graph = new ObsidianGraphCanvas(this.canvas, node => this.selectNode(node));
    this.cfgCard = this.buildConfigCard();
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(this.statsRow, this.remCard, topBar, this.filters, this.stage, this.cfgCard);
    view.body.append(stack);
  },
  buildRememberCard() {
    const card = pgCard('Save Shared Memory to Obsidian', 'Synced across MochiAgent, Antigravity, Hermes, Kilo & Codex (secrets auto-redacted).');
    this.remTitle = pgInput('text', 'Decision or project memory title');
    this.remProject = pgInput('text', 'Project name (e.g. MochiAgent, Slancar)');
    this.remTags = pgInput('text', 'Tags (comma-separated)');
    this.remBody = pgEl('textarea', 'pg-input');
    this.remBody.placeholder = 'Write concise durable knowledge, architecture decisions, or commands...';
    const grid = pgEl('div', 'pg-grid');
    grid.append(pgField('Title', this.remTitle), pgField('Project', this.remProject), pgField('Tags', this.remTags));
    const acts = pgEl('div', 'pg-actions');
    acts.append(
      pgButton('Save to Vault', 'primary', () => this.saveMemory(), 'check'),
      pgButton('Cancel', 'ghost', () => { this.remCard.hidden = true; })
    );
    card.append(grid, pgField('Content', this.remBody), acts);
    return card;
  },
  buildNotePanel() {
    const box = pgEl('div', 'ob-note');
    const head = pgEl('div', 'ob-note-head');
    this.noteTitle = pgEl('div', 'pg-card-title', 'Note');
    head.append(this.noteTitle, pgIconButton('x', 'Close', () => this.closeNote()));
    this.noteMeta = pgEl('div', 'pg-hint');
    this.noteEditor = pgEl('textarea', 'pg-input ob-note-editor');
    const acts = pgEl('div', 'pg-actions');
    this.noteSaveBtn = pgButton('Save note', 'primary small', () => {
      if (!this.selectedNode?.path) return;
      send({ op: 'obsidianSaveNote', path: this.selectedNode.path, content: this.noteEditor.value });
    }, 'check');
    this.noteOpenBtn = pgButton('Open in Obsidian', 'secondary small', () => {
      if (this.selectedNode?.path) send({ op: 'obsidianOpen', path: this.selectedNode.path });
    }, 'link');
    acts.append(this.noteSaveBtn, this.noteOpenBtn);
    box.append(head, this.noteMeta, this.noteEditor, acts);
    return box;
  },
  buildConfigCard() {
    const card = pgCard('Vault configuration', 'Path to your shared Obsidian Vault directory.');
    this.vaultPath = pgInput('text', '/Users/.../Documents/Obsidian Vault');
    this.autoSync = pgToggle('Auto-sync shared memories', 'Keep MochiAgent synced with Obsidian cross-agent hub.');
    const row = pgEl('div', 'hb-add');
    row.append(this.vaultPath, pgButton('Save path', 'secondary', () => send({ op: 'obsidianConfig', vaultPath: this.vaultPath.value.trim(), autoSync: this.autoSync.input.checked }), 'check'));
    card.append(row, this.autoSync.row);
    return card;
  },
  renderFilters() {
    this.filters.replaceChildren(...OB_FILTER_ITEMS.map(([id, label, color]) => {
      const chip = pgEl('button', 'ob-chip' + (this.activeKind === id ? ' on' : ''));
      chip.type = 'button';
      const dot = pgEl('span', 'ob-dot');
      dot.style.background = color;
      chip.append(dot, document.createTextNode(label));
      chip.onclick = () => {
        this.activeKind = id;
        this.renderFilters();
        if (this.graph) this.graph.setFilter(id, this.search.value);
      };
      return chip;
    }));
  },
  selectNode(node) {
    this.selectedNode = node;
    this.noteTitle.textContent = node.label;
    this.noteMeta.textContent = [node.kind, node.project, node.agent, node.degree + ' links'].filter(Boolean).join(' · ');
    this.noteCard.hidden = false;
    this.stage.classList.add('with-note');
    this.graph.draw();
    if (node.path) {
      this.noteEditor.disabled = false;
      this.noteEditor.value = 'Loading ' + node.path + '...';
      this.noteSaveBtn.hidden = false;
      this.noteOpenBtn.hidden = false;
      send({ op: 'obsidianRead', path: node.path });
    } else {
      this.noteEditor.disabled = true;
      this.noteEditor.value = 'Virtual cluster node (' + node.kind + '). Click a connected Memory, MCP, Skill, or Note node to view/edit its Markdown file.';
      this.noteSaveBtn.hidden = true;
      this.noteOpenBtn.hidden = true;
    }
  },
  closeNote() {
    this.noteCard.hidden = true;
    this.stage.classList.remove('with-note');
    this.selectedNode = null;
    this.graph.draw();
  },
  saveMemory() {
    const title = this.remTitle.value.trim();
    const content = this.remBody.value.trim();
    if (!title || !content) return pgToast('Title and content are required.', 'danger');
    send({ op: 'obsidianRemember', title, content, project: this.remProject.value.trim() || 'MochiAgent', tags: this.remTags.value.trim() });
    this.remTitle.value = '';
    this.remBody.value = '';
    this.remCard.hidden = true;
  },
  sync() {
    pgToast('Syncing Obsidian cross-agent hub...', 'info');
    send({ op: 'obsidianSync' });
  },
  render(payload) {
    if (payload.error) pgToast(payload.error, 'danger');
    else if (payload.notice) pgToast(payload.notice, 'ok');
    this.vaultPath.value = payload.vaultPath || '';
    this.autoSync.input.checked = payload.autoSync !== false;
    const g = payload.graph || { stats: {}, nodes: [], edges: [] };
    const s = g.stats || {};
    this.statsRow.replaceChildren(
      pgStat('Memories', String(s.memories || 0), 'acc'),
      pgStat('Projects', String(s.projects || 0)),
      pgStat('Agents', String(s.agents || 0)),
      pgStat('MCP', String(s.mcpServers || 0)),
      pgStat('Skills', String(s.skills || 0)),
      pgStat('Graph', (g.nodes?.length || 0) + ' / ' + (g.edges?.length || 0))
    );
    this.graph.setData(g);
  },
  renderNote(payload) {
    if (!payload) return;
    this.noteEditor.value = payload.ok ? String(payload.content || '') : ('Error: ' + (payload.error || 'unreadable'));
  },
  open() { send({ op: 'obsidianPage' }); }
};

window.obsidianRender = payload => { if (payload) OBSIDIAN_PAGE.render(payload); };
window.obsidianNoteRender = payload => { if (payload) OBSIDIAN_PAGE.renderNote(payload); };
pgRegister(OBSIDIAN_PAGE);

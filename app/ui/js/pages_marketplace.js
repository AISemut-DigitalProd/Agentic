const MK_TABS = [
  { id: 'plugins', label: 'Plugins Catalog' },
  { id: 'discover', label: 'Discover Skills' },
  { id: 'installed', label: 'Installed Skills' },
  { id: 'memory', label: 'Memory Packs' },
  { id: 'mcp', label: 'MCP Hub' }
];
const MK_CATEGORIES = ['All', 'Hermes Ops', 'Coding', 'Design & UI', 'Research', 'Video & 3D', 'Data & Finance', 'Automation', 'General'];
const MK_SOURCES = [
  { id: 'all', label: 'All Sources' },
  { id: 'antigravity', label: 'Antigravity' },
  { id: 'codex', label: 'Codex' },
  { id: 'mcp-registry', label: 'MCP Registry' }
];
const MK_PLUGIN_STATES = [
  { id: 'all', label: 'All' },
  { id: 'installable', label: 'Installable' },
  { id: 'installed', label: 'Installed' },
  { id: 'missing', label: 'Not Installed' },
  { id: 'oss', label: 'Open Source' }
];

const MARKETPLACE_PAGE = {
  name: 'marketplace',
  group: 'knowledge',
  icon: 'layers',
  title: 'Marketplace',
  description: 'Unified catalog of Antigravity, Codex, OpenAI Skills, Obsidian Skills, and Official MCP Registry servers.',
  tab: 'plugins',
  category: 'All',
  pluginSource: 'all',
  pluginState: 'all',
  query: '',
  page: 1,
  pageSize: 12,
  syncing: false,
  data: {
    pluginsCatalog: [],
    onlineSyncedAt: 0,
    discoverSkills: [],
    installedSkills: [],
    catalogMcps: [],
    localMcps: [],
    memories: { memory: [], user: [] }
  },
  setup(view) {
    this.syncBtn = pgButton('Sync Online', 'primary small', () => this.syncOnline(), 'globe');
    view.actions.append(this.syncBtn, pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.stats = pgEl('div', 'pg-stats');
    this.tabs = pgTabs(MK_TABS, id => { this.tab = id; this.page = 1; this.renderView(); });
    const tabBar = pgEl('div', 'sm-tabs-bar');
    tabBar.append(this.tabs.bar);
    this.search = pgInput('search', 'Search plugins, skills, repos, licenses, or MCP servers...');
    this.search.oninput = () => { this.query = this.search.value.trim(); this.page = 1; this.renderView(); };
    this.catBar = pgEl('div', 'ob-filters');
    this.pluginBar = pgEl('div', 'mk-toolbar');
    this.previewBox = pgEl('div', 'mk-preview');
    this.previewBox.hidden = true;
    this.body = pgEl('div', 'pg-stack-list');
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(this.stats, tabBar, this.search, this.pluginBar, this.catBar, this.previewBox, this.body);
    view.body.append(stack);
    this.tabs.select(this.tab);
  },
  syncOnline() {
    if (this.syncing) return;
    this.syncing = true;
    this.syncBtn.disabled = true;
    pgButtonContent(this.syncBtn, 'Syncing…', 'refresh');
    send({ op: 'marketplaceSyncOnline' });
  },
  renderFilters() {
    this.catBar.hidden = this.tab !== 'discover';
    this.pluginBar.hidden = this.tab !== 'plugins';
    if (!this.catBar.hidden) {
      this.catBar.replaceChildren(...MK_CATEGORIES.map(cat => {
        const btn = pgEl('button', 'ob-chip' + (this.category === cat ? ' on' : ''), cat);
        btn.type = 'button';
        btn.onclick = () => { this.category = cat; this.page = 1; this.renderFilters(); this.renderView(); };
        return btn;
      }));
    }
    if (!this.pluginBar.hidden) {
      const srcGroup = pgEl('div', 'mk-filter-group');
      MK_SOURCES.forEach(s => {
        const btn = pgEl('button', 'ob-chip' + (this.pluginSource === s.id ? ' on' : ''), s.label);
        btn.type = 'button';
        btn.onclick = () => { this.pluginSource = s.id; this.page = 1; this.renderFilters(); this.renderView(); };
        srcGroup.append(btn);
      });
      const stGroup = pgEl('div', 'mk-filter-group');
      MK_PLUGIN_STATES.forEach(st => {
        const btn = pgEl('button', 'ob-chip' + (this.pluginState === st.id ? ' on' : ''), st.label);
        btn.type = 'button';
        btn.onclick = () => { this.pluginState = st.id; this.page = 1; this.renderFilters(); this.renderView(); };
        stGroup.append(btn);
      });
      const note = this.data.onlineSyncedAt
        ? pgEl('span', 'mk-sync-note', 'Online sync: ' + pgTime(this.data.onlineSyncedAt))
        : pgEl('span', 'mk-sync-note', 'Click Sync Online to pull MCP Registry');
      this.pluginBar.replaceChildren(srcGroup, stGroup, note);
    }
  },
  renderView() {
    this.renderFilters();
    const d = this.data;
    const pagerState = {
      page: this.page,
      pageSize: this.pageSize,
      onPage: p => { this.page = p; this.renderView(); },
      onSize: n => { this.pageSize = n; this.page = 1; this.renderView(); }
    };
    if (this.tab === 'plugins') mkRenderPlugins(this.body, d.pluginsCatalog, d.localMcps, this.query, this.pluginSource, this.pluginState, pagerState);
    else if (this.tab === 'discover') mkRenderDiscover(this.body, d.discoverSkills, this.query, this.category, pagerState);
    else if (this.tab === 'installed') mkRenderInstalled(this.body, d.installedSkills, this.query, pagerState);
    else if (this.tab === 'memory') mkRenderMemory(this.body, d.memories, this.query, pagerState);
    else mkRenderMcp(this.body, d.catalogMcps, d.localMcps, this.query, pagerState);
  },
  render(payload) {
    this.syncing = false;
    if (this.syncBtn) {
      this.syncBtn.disabled = false;
      pgButtonContent(this.syncBtn, 'Sync Online', 'globe');
    }
    this.data = { ...this.data, ...payload };
    const plugins = Array.isArray(this.data.pluginsCatalog) ? this.data.pluginsCatalog : [];
    const memCount = (this.data.memories?.memory?.length || 0) + (this.data.memories?.user?.length || 0);
    const localCount = plugins.filter(p => p.installed).length;
    this.stats.replaceChildren(
      pgStat('Plugins Catalog', String(plugins.length), 'info'),
      pgStat('Installed Locally', String(localCount), 'ok'),
      pgStat('Discover Skills', String(this.data.discoverSkills?.length || 0), 'acc'),
      pgStat('Memories / MCP', memCount + ' / ' + String(this.data.catalogMcps?.length || 0))
    );
    this.renderView();
    if (payload.error) pgToast(payload.error, 'danger');
    else if (payload.notice) pgToast(payload.notice, 'ok');
  },
  renderPreview(payload) {
    if (!payload?.ok) return pgToast(payload?.error || 'Could not preview skill.', 'danger');
    const head = pgEl('div', 'mk-card-top');
    head.append(pgEl('span', 'pg-card-title', payload.name + ' — SKILL.md'), pgIconButton('x', 'Close', () => { this.previewBox.hidden = true; }));
    const editor = pgEl('textarea', 'pg-input mk-editor');
    editor.value = String(payload.markdown || '');
    const acts = pgEl('div', 'pg-actions');
    if (payload.path) {
      acts.append(pgButton('Install to MochiAgent', 'primary small', () => {
        send({ op: 'marketplaceInstallSkill', name: payload.name, path: payload.path });
        this.previewBox.hidden = true;
      }, 'plus'));
    } else {
      acts.append(pgButton('Save SKILL.md', 'primary small', () => {
        send({ op: 'marketplaceSaveSkill', name: payload.name, markdown: editor.value });
        this.previewBox.hidden = true;
      }, 'check'));
    }
    this.previewBox.replaceChildren(head, editor, acts);
    this.previewBox.hidden = false;
    this.previewBox.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  },
  open() { this.previewBox.hidden = true; send({ op: 'marketplacePage' }); }
};

window.marketplaceRender = payload => { if (payload) MARKETPLACE_PAGE.render(payload); };
window.marketplaceSkillPreview = payload => { if (payload) MARKETPLACE_PAGE.renderPreview(payload); };
pgRegister(MARKETPLACE_PAGE);

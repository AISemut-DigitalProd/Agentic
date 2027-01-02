const MK_TABS = [
  { id: 'discover', label: 'Discover Skills' },
  { id: 'installed', label: 'Installed Skills' },
  { id: 'memory', label: 'Memory Packs' },
  { id: 'mcp', label: 'MCP Hub' }
];
const MK_CATEGORIES = ['All', 'Hermes Ops', 'Coding', 'Design & UI', 'Research', 'Video & 3D', 'Data & Finance', 'Automation', 'General'];

const MARKETPLACE_PAGE = {
  name: 'marketplace',
  group: 'knowledge',
  icon: 'layers',
  title: 'Marketplace',
  description: 'Interactive hub for cross-agent Skills, Memory Packs, and MCP Servers synced with Obsidian.',
  tab: 'discover',
  category: 'All',
  query: '',
  page: 1,
  pageSize: 12,
  data: { discoverSkills: [], installedSkills: [], catalogMcps: [], localMcps: [], memories: { memory: [], user: [] } },
  setup(view) {
    view.actions.append(pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.stats = pgEl('div', 'pg-stats');
    this.tabs = pgTabs(MK_TABS, id => { this.tab = id; this.page = 1; this.renderView(); });
    const tabBar = pgEl('div', 'sm-tabs-bar');
    tabBar.append(this.tabs.bar);
    this.search = pgInput('search', 'Search skills, memories, or MCP servers...');
    this.search.oninput = () => { this.query = this.search.value.trim(); this.page = 1; this.renderView(); };
    this.catBar = pgEl('div', 'ob-filters');
    this.previewBox = pgEl('div', 'mk-preview');
    this.previewBox.hidden = true;
    this.body = pgEl('div', 'pg-stack-list');
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(this.stats, tabBar, this.search, this.catBar, this.previewBox, this.body);
    view.body.append(stack);
    this.tabs.select(this.tab);
  },
  renderCategories() {
    this.catBar.hidden = this.tab !== 'discover';
    if (this.catBar.hidden) return;
    this.catBar.replaceChildren(...MK_CATEGORIES.map(cat => {
      const btn = pgEl('button', 'ob-chip' + (this.category === cat ? ' on' : ''), cat);
      btn.type = 'button';
      btn.onclick = () => { this.category = cat; this.page = 1; this.renderCategories(); this.renderView(); };
      return btn;
    }));
  },
  renderView() {
    this.renderCategories();
    const d = this.data;
    const pagerState = {
      page: this.page,
      pageSize: this.pageSize,
      onPage: p => { this.page = p; this.renderView(); },
      onSize: n => { this.pageSize = n; this.page = 1; this.renderView(); }
    };
    if (this.tab === 'discover') mkRenderDiscover(this.body, d.discoverSkills, this.query, this.category, pagerState);
    else if (this.tab === 'installed') mkRenderInstalled(this.body, d.installedSkills, this.query, pagerState);
    else if (this.tab === 'memory') mkRenderMemory(this.body, d.memories, this.query, pagerState);
    else mkRenderMcp(this.body, d.catalogMcps, d.localMcps, this.query, pagerState);
  },
  render(payload) {
    this.data = { ...this.data, ...payload };
    const memCount = (this.data.memories?.memory?.length || 0) + (this.data.memories?.user?.length || 0);
    this.stats.replaceChildren(
      pgStat('Discover Skills', String(this.data.discoverSkills?.length || 0), 'acc'),
      pgStat('Installed Skills', String(this.data.installedSkills?.length || 0), 'ok'),
      pgStat('Memories', String(memCount)),
      pgStat('MCP Catalog', String(this.data.catalogMcps?.length || 0))
    );
    this.renderView();
    if (payload.error) pgToast(payload.error, 'danger');
    else if (payload.notice) pgToast(payload.notice, 'ok');
  },
  renderPreview(payload) {
    if (!payload?.ok) return pgToast(payload?.error || 'Could not preview skill.', 'danger');
    const head = pgEl('div', 'mk-card-head');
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

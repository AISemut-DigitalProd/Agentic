const PROJECTS_PAGE = {
  name: 'projects',
  group: 'projects',
  icon: 'folder',
  title: 'Projects',
  description: 'Manage your code projects, open them in IDE Mode, or remove/delete old folders.',
  query: '',
  page: 1,
  pageSize: 12,
  setup(view) {
    this.view = view;
    view.actions.append(
      pgButton('New Project', 'primary small', () => ideOpenNewProjectModal(), 'plus'),
      pgButton('Open Folder…', 'secondary small', () => {
        send({ op: 'idePickFolder', target: 'workspace', prompt: 'Choose project folder', openAfter: true, openFullIde: true });
      }, 'folder'),
      pgButton('Refresh', 'secondary small', () => this.open(), 'refresh')
    );
    const search = pgSearchBar('Search projects…', q => {
      this.query = q;
      this.page = 1;
      this.render();
    });
    view.head.after(search.bar);
  },
  open() {
    send({ op: 'ideProjectsList' });
    this.render();
  },
  render() {
    if (!this.view) return;
    const body = this.view.body;
    const list = (typeof ideProjectsState !== 'undefined' && Array.isArray(ideProjectsState.list))
      ? ideProjectsState.list
      : [];
    const active = (typeof ideProjectsState !== 'undefined' && ideProjectsState.activeWorkspace) || '';
    const q = (this.query || '').trim().toLowerCase();
    const filtered = list.filter(p =>
      !q ||
      String(p.name || '').toLowerCase().includes(q) ||
      String(p.path || '').toLowerCase().includes(q) ||
      String(p.template || '').toLowerCase().includes(q)
    );
    if (!list.length) {
      const empty = pgEmpty(
        'No projects yet',
        'Create a new code project or open an existing folder to start coding with MochiAgent IDE.',
        'folder'
      );
      body.replaceChildren(empty);
      return;
    }
    if (!filtered.length) {
      body.replaceChildren(pgEmpty('No matching projects', 'Try another keyword.', 'search'));
      return;
    }
    const card = pgCard();
    card.classList.add('pg-grid-list');
    card.append(pgSection('Code Projects', filtered.length));
    const slice = pgPageSlice(filtered, this.page, this.pageSize);
    this.page = slice.page;
    slice.items.forEach(p => {
      const isActive = Boolean(active) && p.path === active;
      const tpl = String(p.template || 'blank').toUpperCase();
      const meta = tpl + (p.lastOpenedAt ? ' · ' + pgTime(p.lastOpenedAt) : '') + (isActive ? ' · Active' : '') + ' · ' + p.path;
      const openIdeBtn = pgButton('Open IDE', isActive ? 'primary small' : 'secondary small', e => {
        e.stopPropagation();
        ideOpenProjectByPath(p.path, p.name, true);
      }, 'terminal');
      const delBtn = pgIconButton('trash', 'Delete or remove project', e => {
        e.stopPropagation();
        ideOpenDeleteProjectModal(p);
      }, 'danger');
      const row = pgRow(p.name || ideProjectName(p.path), meta, [openIdeBtn, delBtn], 'folder');
      row.classList.add('pg-click');
      row.title = p.path;
      row.onclick = () => ideOpenProjectByPath(p.path, p.name, true);
      card.append(row);
    });
    card.append(pgPagerBar(slice, p => { this.page = p; this.render(); }, n => { this.pageSize = n; this.page = 1; this.render(); }, [12, 24, 48]));
    body.replaceChildren(card);
  }
};

pgRegister(PROJECTS_PAGE);

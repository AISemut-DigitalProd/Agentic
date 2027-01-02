const SKILL_MARKDOWN_MARKS = /[`*]+/g;
const SKILLS_PROVENANCE_LABELS = {
  'agent-made': { text: 'Agent-made', tone: 'acc' },
  'user-requested': { text: 'User-requested', tone: 'ok' },
  imported: { text: 'Imported', tone: 'info' },
  dicontohkan: { text: 'Dicontohkan', tone: 'warn' },
  manual: { text: 'Manual', tone: '' }
};
const SKILLS_FALLBACK_PROVENANCE = SKILLS_PROVENANCE_LABELS.manual;

const SKILLS_PAGE = {
  name: 'skills',
  group: 'knowledge',
  icon: 'star',
  title: 'Skills',
  description: 'Learned agent procedures: view, import, export, or delete.',
  skills: [],
  exportDir: '',
  query: '',
  page: 1,
  pageSize: 12,
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search skills…', q => {
      this.query = q.toLowerCase();
      this.page = 1;
      this.render();
    });
    view.head.after(search.bar);
    this.list = pgEl('div', 'pg-skills-grid');
    this.detail = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Reload', 'secondary small', () => this.open(), 'refresh'));
    const transferRow = pgEl('div', 'pg-two-col');
    transferRow.append(skillsTransferImportCard(), skillsTransferExportCard());
    view.body.append(this.list, this.detail, transferRow);
  },
  open() {
    this.detail.replaceChildren();
    send({ op: 'skillsList' });
  },
  render() {
    if (!this.skills.length) {
      this.list.replaceChildren(pgEmpty('No skills yet', 'Skills appear after the agent learns them or you import them.', 'star'));
      return;
    }
    const q = this.query || '';
    const filtered = this.skills.filter(s =>
      !q || String(s.name || '').toLowerCase().includes(q) || String(s.description || '').toLowerCase().includes(q)
    );
    if (!filtered.length) {
      this.list.replaceChildren(pgEmpty('No matching skills', 'Try another keyword.', 'search'));
      return;
    }
    const slice = pgPageSlice(filtered, this.page, this.pageSize);
    this.page = slice.page;
    const pager = pgPagerBar(slice, p => { this.page = p; this.render(); }, n => { this.pageSize = n; this.page = 1; this.render(); }, [12, 24, 48]);
    this.list.replaceChildren(pgSection('Saved skills', filtered.length), ...slice.items.map(skillsRow), pager);
  }
};

function skillsProvenanceBadge(skill) {
  const label = SKILLS_PROVENANCE_LABELS[skill.provenance] || SKILLS_FALLBACK_PROVENANCE;
  const text = skill.importedFrom ? label.text + ' · ' + skill.importedFrom : label.text;
  return pgBadge(text, label.tone);
}

function skillsRow(skill) {
  const card = pgEl('article', 'skill-card');
  const head = pgEl('div', 'skill-card-head');
  const ico = pgEl('span', 'skill-card-ico');
  ico.innerHTML = uiIcon('star', 14);
  const title = pgEl('h4', 'skill-card-title', skill.name);
  title.title = skill.name;
  head.append(ico, title);

  const descText = String(skill.description || '').replace(SKILL_MARKDOWN_MARKS, '').trim() || 'No description provided.';
  const desc = pgEl('p', 'skill-card-desc', descText);
  desc.title = descText;

  const foot = pgEl('div', 'skill-card-foot');
  const btns = pgEl('div', 'skill-card-actions');
  btns.append(
    pgIconButton('eye', 'View SKILL.md', () => send({ op: 'skillsView', name: skill.name })),
    pgIconButton('upload', 'Export skill', () => skillsTransferExport(skill.name)),
    pgIconButton('trash', 'Delete skill', () => skillsConfirmDelete(skill.name), 'danger')
  );
  foot.append(skillsProvenanceBadge(skill), btns);
  card.append(head, desc, foot);
  return card;
}

function skillsConfirmDelete(name) {
  pgConfirm('Delete skill?', 'Skill "' + name + '" will be permanently deleted.', 'Delete', () => send({ op: 'skillsDelete', name }));
}

function skillsRenderListed(payload) {
  SKILLS_PAGE.skills = Array.isArray(payload?.skills) ? payload.skills : [];
  SKILLS_PAGE.exportDir = String(payload?.exportDir ?? '');
  skillsTransferSetExportDir(SKILLS_PAGE.exportDir);
  SKILLS_PAGE.render();
}

function skillsCloseModal() {
  const existing = document.getElementById('skillViewScrim');
  if (existing) {
    if (existing._onKey) document.removeEventListener('keydown', existing._onKey);
    existing.remove();
  }
}

function skillsRenderViewed(payload) {
  if (!payload || payload.ok === false) {
    pgToast(String(payload?.error ?? 'Failed to read skill.'), 'danger');
    return;
  }
  skillsCloseModal();
  const scrim = pgEl('div', 'pg-scrim skill-modal-scrim');
  scrim.id = 'skillViewScrim';
  const dialog = pgEl('div', 'pg-dialog skill-modal-dialog');
  dialog.setAttribute('role', 'dialog');
  dialog.setAttribute('aria-modal', 'true');
  dialog.setAttribute('aria-label', String(payload.name || 'SKILL.md'));

  const head = pgEl('div', 'skill-modal-head');
  const titles = pgEl('div', 'skill-modal-titles');
  titles.append(
    pgEl('h3', 'pg-card-title', String(payload.name || 'Skill')),
    pgEl('span', 'pg-meta', 'SKILL.md')
  );
  const closeIcon = pgIconButton('x', 'Close', skillsCloseModal);
  head.append(titles, closeIcon);

  const pre = pgEl('pre', 'pg-detail skill-modal-pre', String(payload.markdown || ''));
  const foot = pgEl('div', 'pg-actions pg-dialog-actions');
  foot.append(pgButton('Close', 'secondary small', skillsCloseModal, 'x'));

  dialog.append(head, pre, foot);
  scrim.append(dialog);

  scrim.addEventListener('click', e => {
    if (e.target === scrim) skillsCloseModal();
  });
  const onKey = e => {
    if (e.key === 'Escape') {
      e.preventDefault();
      skillsCloseModal();
    }
  };
  scrim._onKey = onKey;
  document.addEventListener('keydown', onKey);
  document.body.append(scrim);
  closeIcon.focus();
}

function skillsRenderDeleted(payload) {
  if (payload?.ok === false) {
    pgToast(String(payload.error ?? 'Failed to delete skill.'), 'danger');
    return;
  }
  pgToast('Skill deleted.', 'ok');
  SKILLS_PAGE.open();
}

pgRegister(SKILLS_PAGE);
pgListen('skillsListed', skillsRenderListed);
pgListen('skillsViewed', skillsRenderViewed);
pgListen('skillsDeleted', skillsRenderDeleted);

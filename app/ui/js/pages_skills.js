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
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-skills-grid');
    this.detail = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Reload', 'secondary small', () => this.open(), 'refresh'));
    view.body.append(this.list, this.detail, skillsTransferImportCard(), skillsTransferExportCard());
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
    this.list.replaceChildren(pgSection('Saved skills', this.skills.length), ...this.skills.map(skillsRow));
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

function skillsRenderViewed(payload) {
  if (!payload || payload.ok === false) {
    pgToast(String(payload?.error ?? 'Failed to read skill.'), 'danger');
    return;
  }
  const card = pgCard(payload.name, 'SKILL.md contents');
  const close = pgButton('Close', 'ghost small', () => SKILLS_PAGE.detail.replaceChildren(), 'x');
  card.append(pgEl('pre', 'pg-detail', payload.markdown), close);
  SKILLS_PAGE.detail.replaceChildren(card);
  card.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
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

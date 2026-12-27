const SKILL_MARKDOWN_MARKS = /[`*]+/g;
const SKILLS_PROVENANCE_LABELS = {
  'agent-made': { text: 'Buatan agen', tone: 'acc' },
  'user-requested': { text: 'Permintaan pengguna', tone: 'ok' },
  imported: { text: 'Diimpor', tone: 'info' },
  dicontohkan: { text: 'Dicontohkan', tone: 'warn' },
  manual: { text: 'Manual', tone: '' }
};
const SKILLS_FALLBACK_PROVENANCE = SKILLS_PROVENANCE_LABELS.manual;

const SKILLS_PAGE = {
  name: 'skills',
  group: 'knowledge',
  icon: 'star',
  title: 'Skill',
  description: 'Prosedur yang dipelajari agent: lihat, impor dari agen lain, ekspor, atau hapus.',
  skills: [],
  exportDir: '',
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    this.detail = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Muat ulang', 'secondary small', () => this.open(), 'refresh'));
    view.body.append(this.list, this.detail, skillsTransferImportCard(), skillsTransferExportCard());
  },
  open() {
    this.detail.replaceChildren();
    send({ op: 'skillsList' });
  },
  render() {
    if (!this.skills.length) {
      this.list.replaceChildren(pgEmpty('Belum ada skill', 'Skill muncul setelah agent mempelajarinya atau Anda mengimpornya.', 'star'));
      return;
    }
    this.list.replaceChildren(pgSection('Skill tersimpan', this.skills.length), ...this.skills.map(skillsRow));
  }
};

function skillsProvenanceBadge(skill) {
  const label = SKILLS_PROVENANCE_LABELS[skill.provenance] || SKILLS_FALLBACK_PROVENANCE;
  const text = skill.importedFrom ? label.text + ' · ' + skill.importedFrom : label.text;
  return pgBadge(text, label.tone);
}

function skillsRow(skill) {
  const actions = [
    skillsProvenanceBadge(skill),
    pgIconButton('eye', 'Lihat SKILL.md', () => send({ op: 'skillsView', name: skill.name })),
    pgIconButton('upload', 'Ekspor skill', () => skillsTransferExport(skill.name)),
    pgIconButton('trash', 'Hapus skill', () => skillsConfirmDelete(skill.name), 'danger')
  ];
  return pgRow(skill.name, String(skill.description || '').replace(SKILL_MARKDOWN_MARKS, ''), actions, 'star');
}

function skillsConfirmDelete(name) {
  pgConfirm('Hapus skill?', 'Skill "' + name + '" dihapus permanen dari pustaka.', 'Hapus', () => send({ op: 'skillsDelete', name }));
}

function skillsRenderListed(payload) {
  SKILLS_PAGE.skills = Array.isArray(payload?.skills) ? payload.skills : [];
  SKILLS_PAGE.exportDir = String(payload?.exportDir ?? '');
  skillsTransferSetExportDir(SKILLS_PAGE.exportDir);
  SKILLS_PAGE.render();
}

function skillsRenderViewed(payload) {
  if (!payload || payload.ok === false) {
    pgToast(String(payload?.error ?? 'Gagal membaca skill.'), 'danger');
    return;
  }
  const card = pgCard(payload.name, 'Isi SKILL.md');
  const close = pgButton('Tutup', 'ghost small', () => SKILLS_PAGE.detail.replaceChildren(), 'x');
  card.append(pgEl('pre', 'pg-detail', payload.markdown), close);
  SKILLS_PAGE.detail.replaceChildren(card);
  card.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
}

function skillsRenderDeleted(payload) {
  if (payload?.ok === false) {
    pgToast(String(payload.error ?? 'Gagal menghapus skill.'), 'danger');
    return;
  }
  pgToast('Skill dihapus.', 'ok');
  SKILLS_PAGE.open();
}

pgRegister(SKILLS_PAGE);
pgListen('skillsListed', skillsRenderListed);
pgListen('skillsViewed', skillsRenderViewed);
pgListen('skillsDeleted', skillsRenderDeleted);

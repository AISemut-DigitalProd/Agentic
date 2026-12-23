const REMOVE_ICON = '<path d="M18 6 6 18M6 6l12 12"/>';
const REMOVE_ICON_SIZE = 14;
const APPROVALS_PAGE = {
  name: 'permissions',
  group: 'safety',
  icon: 'shield',
  description: 'Izin yang diingat, tulisan yang menunggu, dan log audit.',
  title: 'Persetujuan',
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Lupakan semua', 'danger small', () => {
      pgConfirm('Lupakan semua izin?', 'Agent akan bertanya lagi untuk setiap aksi berisiko.', 'Lupakan', () => send({ op: 'apprForgetAll' }));
    }, 'trash'));
  },
  open() { send({ op: 'apprPage' }); }
};

function approvalRuleRow(rule) {
  const row = pgEl('div', 'pg-item');
  const text = pgEl('div', 'mem-txt');
  const verdict = rule.allow ? 'selalu izinkan' : 'selalu tolak';
  text.append(pgEl('div', 'pg-title', rule.tool), pgEl('div', 'pg-meta', (rule.host || 'semua situs') + ' · ' + verdict));
  const remove = pgEl('button', 'mem-del');
  remove.type = 'button';
  remove.innerHTML = pgIcon(REMOVE_ICON, REMOVE_ICON_SIZE);
  remove.title = 'Tanya setiap kali';
  remove.setAttribute('aria-label', 'Tanya setiap kali');
  remove.onclick = () => send({ op: 'apprRemove', tool: rule.tool, host: rule.host });
  row.append(text, remove);
  return row;
}

function pendingWriteRow(write) {
  const row = pgEl('div', 'pg-item');
  const text = pgEl('div', 'mem-txt');
  const origin = write.background ? 'tinjauan latar belakang' : 'saat agent berjalan';
  text.append(pgEl('div', 'pg-title', write.summary), pgEl('div', 'pg-meta', write.subsystem + ' · ' + origin));
  const approve = pgEl('button', 'subp-danger', 'Setujui');
  approve.type = 'button';
  approve.onclick = () => send({ op: 'apprWriteApprove', id: write.id, subsystem: write.subsystem });
  const discard = pgEl('button', 'mem-del');
  discard.type = 'button';
  discard.innerHTML = pgIcon(REMOVE_ICON, REMOVE_ICON_SIZE);
  discard.title = 'Buang';
  discard.setAttribute('aria-label', 'Buang');
  discard.onclick = () => send({ op: 'apprWriteDiscard', id: write.id, subsystem: write.subsystem });
  row.append(text, approve, discard);
  return row;
}

function approvalAuditRow(entry) {
  const verdict = entry.approved ? (entry.ok ? 'berhasil' : 'gagal') : 'ditolak';
  const line = pgTime(entry.at) + ' · ' + entry.tool + ' · ' + entry.risk + ' · ' + verdict + ' · ' + entry.ms + ' ms';
  return pgEl('div', 'pg-audit', line);
}

function approvalAuditCard(audit) {
  const card = pgCard('Aksi terbaru');
  if (!audit.length) card.append(pgEl('span', 'pg-meta', 'Belum ada aksi tercatat.'));
  else card.append(...audit.map(approvalAuditRow));
  return card;
}

window.apprRender = function (page) {
  const rules = Array.isArray(page?.rules) ? page.rules : [];
  const audit = Array.isArray(page?.audit) ? page.audit : [];
  const pending = Array.isArray(page?.pending) ? page.pending : [];
  const parts = [];
  if (page?.status) parts.push(pgEl('div', 'pg-status', page.status));
  if (pending.length) {
    parts.push(pgEl('div', 'pg-section', 'Menunggu persetujuan'));
    parts.push(...pending.map(pendingWriteRow));
  }
  parts.push(pgEl('div', 'pg-section', 'Izin tersimpan'));
  parts.push(...(rules.length ? rules.map(approvalRuleRow) : [pgEmpty('Belum ada izin tersimpan', 'Agent bertanya dulu sebelum aksi berisiko.')]));
  parts.push(approvalAuditCard(audit));
  APPROVALS_PAGE.view.body.replaceChildren(...parts);
};

pgRegister(APPROVALS_PAGE);

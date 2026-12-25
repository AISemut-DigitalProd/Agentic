const APPROVAL_PARENTAL_PREFIX = 'parental.';
const APPROVAL_RISK_LABELS = { read: 'baca', write: 'ubah', external: 'eksternal' };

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
  const verdict = rule.allow ? pgBadge('Selalu izinkan', 'ok') : pgBadge('Selalu tolak', 'danger');
  const remove = pgIconButton('x', 'Tanya setiap kali', () => send({ op: 'apprRemove', tool: rule.tool, host: rule.host }));
  return pgRow(rule.tool, rule.host || 'semua situs', [verdict, remove], rule.allow ? 'unlock' : 'lock');
}

function pendingWriteRow(write) {
  const origin = write.background ? 'tinjauan latar belakang' : 'saat agent berjalan';
  const approve = pgButton('Setujui', 'primary small', () => send({ op: 'apprWriteApprove', id: write.id, subsystem: write.subsystem }), 'check');
  const discard = pgIconButton('trash', 'Buang', () => {
    pgConfirm('Buang tulisan ini?', 'Perubahan yang diusulkan agent tidak akan disimpan.', 'Buang', () => send({ op: 'apprWriteDiscard', id: write.id, subsystem: write.subsystem }));
  }, 'danger');
  return pgRow(write.summary, write.subsystem + ' · ' + origin, [approve, discard], 'note');
}

function approvalAgentVerdict(entry) {
  if (entry.approved) return entry.ok ? ['Disetujui', 'ok'] : ['Gagal', 'danger'];
  return entry.ok ? ['Otomatis', 'ok'] : ['Ditahan', 'warn'];
}

function approvalParentalVerdict(entry) {
  if (!entry.ok) return ['Gagal', 'danger'];
  return entry.approved ? ['Diizinkan', 'ok'] : ['Diblokir', 'warn'];
}

function approvalAuditRow(entry) {
  const parental = String(entry.tool).startsWith(APPROVAL_PARENTAL_PREFIX);
  const [verdict, tone] = parental ? approvalParentalVerdict(entry) : approvalAgentVerdict(entry);
  const risk = APPROVAL_RISK_LABELS[entry.risk] || entry.risk;
  const meta = pgTime(entry.at) + ' · ' + risk + ' · ' + entry.ms + ' ms';
  return pgRow(entry.tool, meta, [pgBadge(verdict, tone)], 'clock');
}

function approvalGroup(title, rows, emptyText) {
  const card = pgCard();
  card.append(pgSection(title, rows.length));
  if (rows.length) card.append(...rows);
  else card.append(pgEl('span', 'pg-meta', emptyText));
  return card;
}

window.apprRender = function (page) {
  const rules = Array.isArray(page?.rules) ? page.rules : [];
  const audit = Array.isArray(page?.audit) ? page.audit : [];
  const pending = Array.isArray(page?.pending) ? page.pending : [];
  const parts = [];
  if (page?.status) parts.push(pgEl('div', 'pg-status', page.status));
  if (pending.length) parts.push(approvalGroup('Menunggu persetujuan', pending.map(pendingWriteRow)));
  parts.push(rules.length
    ? approvalGroup('Izin tersimpan', rules.map(approvalRuleRow))
    : pgEmpty('Belum ada izin tersimpan', 'Agent bertanya dulu sebelum aksi berisiko.', 'shield'));
  parts.push(approvalGroup('Aksi terbaru', audit.map(approvalAuditRow), 'Belum ada aksi tercatat.'));
  APPROVALS_PAGE.view.body.replaceChildren(...parts);
};

pgRegister(APPROVALS_PAGE);

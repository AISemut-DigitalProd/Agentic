const PARENTAL_KIND_LABELS = {
  purchase: 'Pembelian', download: 'Unduhan', send_message: 'Kirim pesan',
  personal_data: 'Data pribadi', outside_allow_list: 'Situs baru'
};
const PARENTAL_STATUS_TONES = { pending: 'warn', approved: 'ok', denied: 'danger', expired: '', used: '' };
const PARENTAL_STATUS_LABELS = { pending: 'Menunggu', approved: 'Diizinkan', denied: 'Ditolak', expired: 'Kedaluwarsa', used: 'Terpakai' };

let parentalQueueList = null;
let parentalReportBox = null;

function parentalQueueCard() {
  const card = pgCard('Permintaan izin', 'Hal yang diminta anak dan menunggu keputusan Anda.');
  parentalQueueList = pgEl('div', 'pg-stack-list');
  card.append(parentalQueueList);
  return card;
}

function parentalReportCard() {
  const card = pgCard('Laporan harian', 'Situs yang dikunjungi, pertanyaan, yang diblokir, dan lama pemakaian.');
  parentalReportBox = pgEl('div', 'pg-stack-list');
  const actions = pgEl('div', 'pg-actions');
  actions.append(pgButton('Lihat laporan hari ini', 'secondary', () => send({ op: 'parentalReport' }), 'note'));
  card.append(actions, parentalReportBox);
  return card;
}

function parentalQueueRow(item) {
  const actions = [pgBadge(PARENTAL_STATUS_LABELS[item.status] || item.status, PARENTAL_STATUS_TONES[item.status])];
  if (item.status === 'pending') {
    actions.push(
      pgButton('Izinkan', 'primary small', () => send({ op: 'parentalDecide', id: item.id, allow: true }), 'check'),
      pgButton('Tolak', 'ghost small', () => send({ op: 'parentalDecide', id: item.id, allow: false }), 'x')
    );
  }
  const meta = (PARENTAL_KIND_LABELS[item.kind] || item.kind) + ' · ' + pgTime(item.createdAt);
  return pgRow(item.detail, meta, actions, 'alert');
}

function parentalRenderReport(report) {
  const stats = pgEl('div', 'pg-stats');
  stats.append(
    pgStat('Pemakaian', report.usageMinutes + ' mnt'),
    pgStat('Situs', String((report.sites || []).length)),
    pgStat('Diblokir', String((report.blocked || []).length), (report.blocked || []).length ? 'danger' : ''),
    pgStat('Izin diminta', String((report.approvalsRequested || []).length))
  );
  parentalReportBox.replaceChildren(stats, pgEl('div', 'pg-detail', report.text || ''));
}

pgListen('parentalQueue', payload => {
  if (!parentalQueueList || !payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  const queue = payload.queue || [];
  parentalQueueList.replaceChildren(...(queue.length ? queue.map(parentalQueueRow) : [pgEmpty('Tidak ada permintaan', 'Permintaan anak muncul di sini.', 'check')]));
});
pgListen('parentalReport', payload => {
  if (!parentalReportBox || !payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  parentalRenderReport(payload.report || {});
});
pgListen('parentalReportReady', () => shellSetBadge('parental', 1));

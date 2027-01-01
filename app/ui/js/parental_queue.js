const PARENTAL_KIND_LABELS = {
  purchase: 'Purchase', download: 'Download', send_message: 'Send message',
  personal_data: 'Personal data', outside_allow_list: 'New site'
};
const PARENTAL_STATUS_TONES = { pending: 'warn', approved: 'ok', denied: 'danger', expired: '', used: '' };
const PARENTAL_STATUS_LABELS = { pending: 'Pending', approved: 'Approved', denied: 'Denied', expired: 'Expired', used: 'Used' };

let parentalQueueList = null;
let parentalReportBox = null;

function parentalQueueCard() {
  const card = pgCard('Approval requests', 'Requests from the child waiting for your decision.');
  parentalQueueList = pgEl('div', 'pg-stack-list');
  card.append(parentalQueueList);
  return card;
}

function parentalReportCard() {
  const card = pgCard('Daily report', 'Visited sites, questions, blocked items, and screen time.');
  parentalReportBox = pgEl('div', 'pg-stack-list');
  const actions = pgEl('div', 'pg-actions');
  actions.append(pgButton('View today\'s report', 'secondary', () => send({ op: 'parentalReport' }), 'note'));
  card.append(actions, parentalReportBox);
  return card;
}

function parentalQueueRow(item) {
  const actions = [pgBadge(PARENTAL_STATUS_LABELS[item.status] || item.status, PARENTAL_STATUS_TONES[item.status])];
  if (item.status === 'pending') {
    actions.push(
      pgButton('Allow', 'primary small', () => send({ op: 'parentalDecide', id: item.id, allow: true }), 'check'),
      pgButton('Deny', 'ghost small', () => send({ op: 'parentalDecide', id: item.id, allow: false }), 'x')
    );
  }
  const meta = (PARENTAL_KIND_LABELS[item.kind] || item.kind) + ' · ' + pgTime(item.createdAt);
  return pgRow(item.detail, meta, actions, 'alert');
}

function parentalRenderReport(report) {
  const stats = pgEl('div', 'pg-stats');
  stats.append(
    pgStat('Pemakaian', report.usageMinutes + ' mnt'),
    pgStat('Sites', String((report.sites || []).length)),
    pgStat('Blocked', String((report.blocked || []).length), (report.blocked || []).length ? 'danger' : ''),
    pgStat('Approvals requested', String((report.approvalsRequested || []).length))
  );
  parentalReportBox.replaceChildren(stats, pgEl('div', 'pg-detail', report.text || ''));
}

pgListen('parentalQueue', payload => {
  if (!parentalQueueList || !payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  const queue = payload.queue || [];
  parentalQueueList.replaceChildren(...(queue.length ? queue.map(parentalQueueRow) : [pgEmpty('No requests', 'Child requests will appear here.', 'check')]));
});
pgListen('parentalReport', payload => {
  if (!parentalReportBox || !payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  parentalRenderReport(payload.report || {});
});
pgListen('parentalReportReady', () => shellSetBadge('parental', 1));

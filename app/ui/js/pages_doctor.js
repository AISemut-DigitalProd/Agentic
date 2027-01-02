const DOCTOR_RELEASE_URL_KEY = 'mochiagent.releaseUrl';
const DOCTOR_DEFAULT_RELEASE_URL = 'https://api.github.com/repos/AISemut-DigitalProd/Agentic/releases/latest';
const DOCTOR_FIX_PREFIX = 'Saran: ';

const DOCTOR_PAGE = {
  name: 'doctor',
  group: 'system',
  icon: 'stethoscope',
  title: 'System health',
  description: 'Check whether all MochiAgent components are ready and check for updates.',
  setup(view) {
    this.view = view;
    this.report = pgEl('div', 'pg-stack-list');
    this.update = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Re-check', 'primary small', () => this.open(), 'refresh'));
    view.body.append(this.report, this.buildUpdateCard());
  },
  buildUpdateCard() {
    const card = pgCard('Updates', 'Check whether a newer version of MochiAgent is available.');
    this.urlInput = pgInput('url', 'https://…/releases/latest', doctorStoredUrl());
    const check = pgButton('Check for updates', 'secondary', () => this.checkUpdate(), 'download');
    const row = pgEl('div', 'pg-inline-row');
    row.append(this.urlInput, check);
    const field = pgEl('div', 'pg-field');
    field.append(pgEl('span', 'pg-label', 'Release URL'), row, pgEl('span', 'pg-hint', 'Latest release JSON URL. Default: GitHub Releases.'));
    card.append(field, this.update);
    return card;
  },
  checkUpdate() {
    const url = this.urlInput.value.trim();
    if (!url) return pgToast('Enter a release URL first.', 'danger');
    doctorStoreUrl(url);
    this.update.replaceChildren(pgEl('span', 'pg-meta', 'Checking…'));
    send({ op: 'updateCheck', url });
  },
  open() {
    this.report.replaceChildren(pgEl('span', 'pg-meta', 'Checking system…'));
    send({ op: 'doctorRun', browserConnected: true });
  }
};

function doctorStoredUrl() {
  try { return localStorage.getItem(DOCTOR_RELEASE_URL_KEY) || DOCTOR_DEFAULT_RELEASE_URL; } catch { return DOCTOR_DEFAULT_RELEASE_URL; }
}

function doctorStoreUrl(url) {
  try { localStorage.setItem(DOCTOR_RELEASE_URL_KEY, url); } catch { return; }
}

function doctorCheckRow(check) {
  const tone = check.passed ? 'ok' : (check.fix ? 'warn' : 'danger');
  const label = check.passed ? 'Pass' : (check.fix ? 'Needs attention' : 'Fail');
  const row = pgRow(check.label, check.detail, [pgBadge(label, tone)], check.passed ? 'check' : 'alert');
  if (check.fix) row.querySelector('.pg-item-text').append(pgEl('div', 'pg-meta sys-fix', DOCTOR_FIX_PREFIX + check.fix));
  return row;
}

function doctorSummary(report) {
  const failing = report.checks.filter(check => !check.passed).length;
  const tone = report.healthy ? 'ok' : 'warn';
  const text = report.healthy ? 'All good' : failing + ' issue(s) need attention';
  const stats = pgEl('div', 'pg-stats');
  stats.append(pgStat('Status', text, tone), pgStat('Checked', report.checks.length));
  return stats;
}

function doctorRender(report) {
  if (!report || report.ok === false) {
    DOCTOR_PAGE.report.replaceChildren(pgEmpty('Check failed', String(report?.error || 'Please try again later.'), 'alert'));
    return;
  }
  const card = pgCard('Check results');
  card.classList.add('pg-grid-list');
  card.append(...report.checks.map(doctorCheckRow));
  DOCTOR_PAGE.report.replaceChildren(doctorSummary(report), card);
}

function doctorRenderUpdate(status) {
  if (!status || status.ok === false) {
    DOCTOR_PAGE.update.replaceChildren(pgBadge('Check failed: ' + (status?.error || 'unknown'), 'danger'));
    return;
  }
  const row = status.updateAvailable
    ? pgRow('Version ' + status.version + ' available', 'Your version is ' + status.current, [pgBadge('New', 'acc')], 'download')
    : pgRow('Up to date', 'Version ' + status.current, [pgBadge('Latest', 'ok')], 'check');
  const parts = [row];
  if (status.notes) parts.push(pgEl('div', 'pg-detail', status.notes));
  DOCTOR_PAGE.update.replaceChildren(...parts);
}

pgRegister(DOCTOR_PAGE);
pgListen('doctorReport', doctorRender);
pgListen('updateStatus', doctorRenderUpdate);

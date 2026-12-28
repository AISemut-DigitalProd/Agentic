const DOCTOR_RELEASE_URL_KEY = 'aisemut.releaseUrl';
const DOCTOR_DEFAULT_RELEASE_URL = 'https://api.github.com/repos/AISemut-DigitalProd/Agentic/releases/latest';
const DOCTOR_FIX_PREFIX = 'Saran: ';

const DOCTOR_PAGE = {
  name: 'doctor',
  group: 'system',
  icon: 'stethoscope',
  title: 'Kesehatan sistem',
  description: 'Periksa apakah semua komponen AISemut siap dipakai dan cek pembaruan.',
  setup(view) {
    this.view = view;
    this.report = pgEl('div', 'pg-stack-list');
    this.update = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Periksa ulang', 'primary small', () => this.open(), 'refresh'));
    view.body.append(this.report, this.buildUpdateCard());
  },
  buildUpdateCard() {
    const card = pgCard('Pembaruan', 'Cek apakah ada versi AISemut yang lebih baru.');
    this.urlInput = pgInput('url', 'https://…/releases/latest', doctorStoredUrl());
    const check = pgButton('Cek pembaruan', 'secondary', () => this.checkUpdate(), 'download');
    card.append(pgField('Alamat rilis', this.urlInput, 'Alamat JSON rilis terbaru. Bawaan: GitHub Releases AISemut Agentic.'), check, this.update);
    return card;
  },
  checkUpdate() {
    const url = this.urlInput.value.trim();
    if (!url) return pgToast('Isi alamat rilis dulu.', 'danger');
    doctorStoreUrl(url);
    this.update.replaceChildren(pgEl('span', 'pg-meta', 'Memeriksa…'));
    send({ op: 'updateCheck', url });
  },
  open() {
    this.report.replaceChildren(pgEl('span', 'pg-meta', 'Memeriksa sistem…'));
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
  const label = check.passed ? 'Lolos' : (check.fix ? 'Perlu perhatian' : 'Gagal');
  const row = pgRow(check.label, check.detail, [pgBadge(label, tone)], check.passed ? 'check' : 'alert');
  if (check.fix) row.querySelector('.pg-item-text').append(pgEl('div', 'pg-meta sys-fix', DOCTOR_FIX_PREFIX + check.fix));
  return row;
}

function doctorSummary(report) {
  const failing = report.checks.filter(check => !check.passed).length;
  const tone = report.healthy ? 'ok' : 'warn';
  const text = report.healthy ? 'Semua baik' : failing + ' hal perlu perhatian';
  const stats = pgEl('div', 'pg-stats');
  stats.append(pgStat('Status', text, tone), pgStat('Diperiksa', report.checks.length));
  return stats;
}

function doctorRender(report) {
  if (!report || report.ok === false) {
    DOCTOR_PAGE.report.replaceChildren(pgEmpty('Pemeriksaan gagal', String(report?.error || 'Coba lagi nanti.'), 'alert'));
    return;
  }
  const card = pgCard('Hasil pemeriksaan');
  card.append(...report.checks.map(doctorCheckRow));
  DOCTOR_PAGE.report.replaceChildren(doctorSummary(report), card);
}

function doctorRenderUpdate(status) {
  if (!status || status.ok === false) {
    DOCTOR_PAGE.update.replaceChildren(pgBadge('Gagal cek: ' + (status?.error || 'tidak diketahui'), 'danger'));
    return;
  }
  const row = status.updateAvailable
    ? pgRow('Versi ' + status.version + ' tersedia', 'Versi Anda ' + status.current, [pgBadge('Baru', 'acc')], 'download')
    : pgRow('Sudah terbaru', 'Versi ' + status.current, [pgBadge('Terbaru', 'ok')], 'check');
  const parts = [row];
  if (status.notes) parts.push(pgEl('div', 'pg-detail', status.notes));
  DOCTOR_PAGE.update.replaceChildren(...parts);
}

pgRegister(DOCTOR_PAGE);
pgListen('doctorReport', doctorRender);
pgListen('updateStatus', doctorRenderUpdate);

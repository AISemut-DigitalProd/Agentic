const ROLLBACK_PAGE = {
  name: 'rollback',
  group: 'safety',
  icon: 'undo',
  title: 'Rollback',
  description: 'Kembalikan file ke kondisi sebelum agent mengubahnya, per langkah.',
  runs: [],
  expanded: null,
  checkpoints: {},
  lastReport: null,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Muat ulang', 'ghost small', () => this.open(), 'refresh'));
  },
  open() { send({ op: 'rollbackRuns' }); },
  render() {
    const blocks = [];
    if (this.lastReport) blocks.push(rollbackReportCard(this.lastReport));
    if (this.runs.length) blocks.push(pgSection('Run dengan titik pulih', this.runs.length), ...this.runs.map(rollbackRunCard));
    else blocks.push(pgEmpty('Belum ada titik pulih', 'Titik pulih dibuat otomatis sebelum agent mengubah file.', 'undo'));
    this.view.body.replaceChildren(...blocks);
  }
};

function rollbackToggleRun(run) {
  const closing = ROLLBACK_PAGE.expanded === run.session;
  ROLLBACK_PAGE.expanded = closing ? null : run.session;
  if (!closing) send({ op: 'listCheckpoints', session: run.session });
  ROLLBACK_PAGE.render();
}

function rollbackRunCard(run) {
  const open = ROLLBACK_PAGE.expanded === run.session;
  const meta = [pgTime(run.at), run.checkpoints + ' titik pulih'].filter(Boolean).join(' · ');
  const toggle = pgButton(open ? 'Tutup' : 'Lihat titik', 'ghost small', () => rollbackToggleRun(run));
  const card = pgCard();
  card.append(pgRow(run.task || 'Run tanpa judul', meta, [toggle], 'undo'));
  if (open) card.append(...rollbackStepRows(run));
  return card;
}

function rollbackStepRows(run) {
  const entries = ROLLBACK_PAGE.checkpoints[run.session];
  if (!entries) return [pgEl('span', 'pg-meta', 'Memuat…')];
  return entries.map(entry => rollbackStepRow(run, entry));
}

function rollbackStepRow(run, entry) {
  const restore = pgButton('Pulihkan', 'danger small', () => {
    pgConfirm(
      'Pulihkan ke sebelum langkah ' + entry.step + '?',
      'File yang diubah sejak langkah itu akan dikembalikan. Perubahan setelahnya hilang.',
      'Pulihkan',
      () => send({ op: 'rollbackToStep', session: run.session, step: entry.step })
    );
  });
  return pgRow('Sebelum langkah ' + entry.step, entry.files.length + ' file dilindungi', [restore], 'clock');
}

function rollbackReportCard(report) {
  const card = pgCard('Hasil pemulihan', 'Langkah ' + report.step);
  const stats = pgEl('div', 'pg-stats');
  stats.append(
    pgStat('Dipulihkan', report.report.restored.length, 'ok'),
    pgStat('Dihapus', report.report.removed.length),
    pgStat('Gagal', report.report.failed.length, report.report.failed.length ? 'danger' : ''),
    pgStat('Tidak bisa dibatalkan', report.report.cannot_undo.length, report.report.cannot_undo.length ? 'warn' : '')
  );
  card.append(stats);
  return card;
}

pgRegister(ROLLBACK_PAGE);
pgListen('rollbackRuns', payload => {
  ROLLBACK_PAGE.runs = payload && Array.isArray(payload.runs) ? payload.runs : [];
  ROLLBACK_PAGE.render();
});
pgListen('checkpointList', payload => {
  autoReport(payload);
  if (payload && payload.ok) ROLLBACK_PAGE.checkpoints[payload.session] = payload.checkpoints;
  ROLLBACK_PAGE.render();
});
pgListen('rollbackResult', payload => {
  autoReport(payload, 'File berhasil dipulihkan.');
  if (payload && payload.ok) ROLLBACK_PAGE.lastReport = payload;
  ROLLBACK_PAGE.render();
});

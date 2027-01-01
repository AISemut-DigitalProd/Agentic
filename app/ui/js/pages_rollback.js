const ROLLBACK_PAGE = {
  name: 'rollback',
  group: 'safety',
  icon: 'undo',
  title: 'Rollback',
  description: 'Restore files to their state before the agent modified them, step by step.',
  runs: [],
  expanded: null,
  checkpoints: {},
  lastReport: null,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Reload', 'ghost small', () => this.open(), 'refresh'));
  },
  open() { send({ op: 'rollbackRuns' }); },
  render() {
    const blocks = [];
    if (this.lastReport) blocks.push(rollbackReportCard(this.lastReport));
    if (this.runs.length) blocks.push(pgSection('Runs with checkpoints', this.runs.length), ...this.runs.map(rollbackRunCard));
    else blocks.push(pgEmpty('No checkpoints yet', 'Checkpoints are created automatically before the agent edits files.', 'undo'));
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
  const toggle = pgButton(open ? 'Close' : 'View points', 'ghost small', () => rollbackToggleRun(run));
  const card = pgCard();
  card.append(pgRow(run.task || 'Untitled run', meta, [toggle], 'undo'));
  if (open) card.append(...rollbackStepRows(run));
  return card;
}

function rollbackStepRows(run) {
  const entries = ROLLBACK_PAGE.checkpoints[run.session];
  if (!entries) return [pgEl('span', 'pg-meta', 'Loading…')];
  return entries.map(entry => rollbackStepRow(run, entry));
}

function rollbackStepRow(run, entry) {
  const restore = pgButton('Restore', 'danger small', () => {
    pgConfirm(
      'Restore to before step ' + entry.step + '?',
      'Files modified since that step will be restored. Later changes will be lost.',
      'Restore',
      () => send({ op: 'rollbackToStep', session: run.session, step: entry.step })
    );
  });
  return pgRow('Before step ' + entry.step, entry.files.length + ' file(s) protected', [restore], 'clock');
}

function rollbackReportCard(report) {
  const card = pgCard('Restore result', 'Step ' + report.step);
  const stats = pgEl('div', 'pg-stats');
  stats.append(
    pgStat('Restored', report.report.restored.length, 'ok'),
    pgStat('Removed', report.report.removed.length),
    pgStat('Failed', report.report.failed.length, report.report.failed.length ? 'danger' : ''),
    pgStat('Irreversible', report.report.cannot_undo.length, report.report.cannot_undo.length ? 'warn' : '')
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
  autoReport(payload, 'Files restored.');
  if (payload && payload.ok) ROLLBACK_PAGE.lastReport = payload;
  ROLLBACK_PAGE.render();
});

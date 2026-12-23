const REPLAY_BYTES_PER_MB = 1048576;
const REPLAY_MB_DECIMALS = 1;
const REPLAY_PREVIEW_CHARS = 160;

const REPLAY_PAGE = {
  name: 'replay',
  group: 'automation',
  icon: 'rewind',
  title: 'Putar ulang',
  description: 'Lihat setiap langkah agent, batalkan perubahan file, atau lanjutkan dari langkah tertentu.',
  runId: null,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Semua run', 'ghost small', () => this.open(), 'back'));
  },
  open() {
    this.runId = null;
    send({ op: 'replayList' });
  },
  renderRuns(runs) {
    if (!runs.length) {
      this.view.body.replaceChildren(pgEmpty('Belum ada rekaman', 'Langkah agent direkam otomatis saat menjalankan tugas.', 'rewind'));
      return;
    }
    this.view.body.replaceChildren(pgSection('Run terekam', runs.length), ...runs.map(replayRunRow));
  },
  renderSteps(payload) {
    this.runId = payload.run_id;
    const steps = payload.steps || [];
    const head = pgCard('Run ' + payload.run_id, steps.length + ' langkah terekam. Membatalkan hanya memulihkan file; aksi di web tidak bisa dibatalkan.');
    this.view.body.replaceChildren(head, ...steps.map(step => replayStepCard(payload.run_id, step)));
  }
};

function replayRunRow(run) {
  const size = (run.bytes / REPLAY_BYTES_PER_MB).toFixed(REPLAY_MB_DECIMALS) + ' MB';
  const meta = pgTime(run.newest_at) + ' · ' + run.step_count + ' langkah · ' + size;
  const open = pgButton('Lihat', 'secondary small', () => send({ op: 'replaySteps', runId: run.run_id }), 'eye');
  return pgRow(run.task || 'Run tanpa judul', meta, [open], 'play');
}

function replayStepActions(runId, step) {
  const undo = pgButton('Batalkan sampai sini', 'ghost small', () => {
    pgConfirm('Batalkan perubahan file?', 'File yang diubah sejak langkah ' + step.index + ' dikembalikan ke kondisi sebelumnya.', 'Batalkan', () => send({ op: 'replayUndo', runId, step: step.index }));
  }, 'undo');
  const resume = pgButton('Lanjutkan dari sini', 'primary small', () => {
    send({ op: 'replayResume', runId, step: step.index });
    window.plPane(SHELL_AGENT_PANE);
  }, 'play');
  return [undo, resume];
}

function replayStepCard(runId, step) {
  const card = pgEl('section', 'pg-card replay-step');
  if (step.thumbnail) {
    const image = pgEl('img', 'replay-thumb');
    image.src = step.thumbnail;
    image.alt = 'Tangkapan layar langkah ' + step.index;
    card.append(image);
  }
  const text = pgEl('div', 'replay-text');
  const title = pgEl('div', 'replay-title');
  title.append(pgBadge('#' + step.index, 'acc'), pgEl('b', '', step.action_name));
  if (step.irreversible) title.append(pgBadge('tak bisa dibatalkan', 'warn'));
  if (step.file_count) title.append(pgBadge(step.file_count + ' file'));
  text.append(title, pgEl('div', 'pg-meta', pgTime(step.at) + (step.url ? ' · ' + step.url : '')));
  if (step.observation_preview) text.append(pgEl('p', 'replay-preview', String(step.observation_preview).slice(0, REPLAY_PREVIEW_CHARS)));
  const actions = pgEl('div', 'pg-actions');
  actions.append(...replayStepActions(runId, step));
  text.append(actions);
  card.append(text);
  return card;
}

function replayUndoSummary(report) {
  return report.restored.length + ' dipulihkan, ' + report.removed.length + ' dihapus, ' + report.failed.length + ' gagal, ' + report.cannot_undo.length + ' tak bisa dibatalkan';
}

pgRegister(REPLAY_PAGE);
pgListen('replayList', payload => {
  if (!payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  REPLAY_PAGE.renderRuns(payload.runs || []);
});
pgListen('replaySteps', payload => {
  if (!payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  REPLAY_PAGE.renderSteps(payload);
});
pgListen('replayUndo', payload => {
  if (!payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  pgToast(replayUndoSummary(payload.report), 'ok');
});
pgListen('replayResume', payload => {
  if (payload && payload.ok === false) pgToast(payload.error, 'danger');
});

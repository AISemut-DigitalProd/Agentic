const SETTINGS_CURATOR_CARD = { title: 'Kurator skill', description: 'Merapikan skill yang jarang dipakai secara berkala saat agent menganggur.', advanced: true };
const SETTINGS_CURATOR_PAUSE_LABEL = 'Jeda kurator';
const SETTINGS_CURATOR_PAUSE_HINT = 'Kurator tidak berjalan otomatis selama dijeda.';
const SETTINGS_CURATOR_RUN_LABEL = 'Jalankan sekarang';
const SETTINGS_CURATOR_NEVER = 'belum pernah';
const SETTINGS_CURATOR_RESULT_LABELS = [
  ['checked', 'diperiksa'], ['seeded', 'didaftarkan'], ['markedStale', 'usang'], ['archived', 'diarsipkan'], ['reactivated', 'diaktifkan lagi']
];

const SETTINGS_CURATOR = {
  setup(card) {
    this.status = pgEl('div', 'pg-status');
    this.pause = pgToggle(SETTINGS_CURATOR_PAUSE_LABEL, SETTINGS_CURATOR_PAUSE_HINT);
    this.pause.input.onchange = () => send({ op: 'curatorSetPaused', paused: this.pause.input.checked });
    const actions = pgEl('div', 'pg-actions');
    actions.append(pgButton(SETTINGS_CURATOR_RUN_LABEL, 'secondary', () => send({ op: 'curatorRunNow' }), 'refresh'));
    card.append(this.status, this.pause.row, actions);
  },
  render(payload) {
    this.pause.input.checked = Boolean(payload.paused);
    const lastRun = payload.lastRunAt ? pgTime(payload.lastRunAt) : SETTINGS_CURATOR_NEVER;
    const result = payload.lastResult
      ? ' — ' + SETTINGS_CURATOR_RESULT_LABELS.map(([key, label]) => payload.lastResult[key] + ' ' + label).join(', ')
      : '';
    this.status.textContent = 'Terakhir berjalan: ' + lastRun + ' (' + (payload.runCount || 0) + 'x)' + result;
  }
};

pgListen('curatorStatus', payload => { if (payload) SETTINGS_CURATOR.render(payload); });

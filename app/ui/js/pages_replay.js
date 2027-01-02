const REPLAY_BYTES_PER_MB = 1048576;
const REPLAY_MB_DECIMALS = 1;
const REPLAY_PREVIEW_CHARS = 160;
const REPLAY_UNTITLED = 'Untitled run';
const REPLAY_UNDO_NOTE = 'Undo restores files only; web actions cannot be undone.';

const REPLAY_PAGE = {
  name: 'replay',
  group: 'automation',
  icon: 'rewind',
  title: 'Replay',
  description: 'Inspect each agent step, undo file changes, or resume from a specific step.',
  runId: null,
  runs: [],
  query: '',
  page: 1,
  pageSize: 12,
  setup(view) {
    this.view = view;
    this.search = pgSearchBar('Search recorded runs…', q => {
      this.query = q.toLowerCase();
      this.page = 1;
      if (!this.runId) this.drawRuns();
    });
    view.head.after(this.search.bar);
    this.backButton = pgButton('All runs', 'ghost small', () => this.open(), 'back');
    view.actions.append(this.backButton);
  },
  open() {
    this.runId = null;
    this.backButton.hidden = true;
    this.search.bar.hidden = false;
    send({ op: 'replayList' });
  },
  renderRuns(runs) {
    this.runs = runs;
    this.drawRuns();
  },
  drawRuns() {
    this.search.bar.hidden = false;
    if (!this.runs.length) {
      this.view.body.replaceChildren(pgEmpty('No recordings yet', 'Agent steps are recorded automatically during runs.', 'rewind'));
      return;
    }
    const q = this.query || '';
    const filtered = this.runs.filter(r => !q || String(r.task || '').toLowerCase().includes(q) || String(r.run_id || '').toLowerCase().includes(q));
    if (!filtered.length) {
      this.view.body.replaceChildren(pgEmpty('No matching recordings', 'Try another keyword.', 'search'));
      return;
    }
    const slice = pgPageSlice(filtered, this.page, this.pageSize);
    this.page = slice.page;
    const pager = pgPagerBar(slice, p => { this.page = p; this.drawRuns(); }, n => { this.pageSize = n; this.page = 1; this.drawRuns(); }, [12, 24, 48]);
    this.view.body.replaceChildren(pgSection('Recorded runs', filtered.length), ...slice.items.map(replayRunRow), pager);
  },
  renderSteps(payload) {
    this.runId = payload.run_id;
    this.backButton.hidden = false;
    this.search.bar.hidden = true;
    const steps = payload.steps || [];
    const run = this.runs.find(item => item.run_id === payload.run_id);
    const head = pgCard((run && run.task) || REPLAY_UNTITLED, steps.length + ' steps recorded. ' + REPLAY_UNDO_NOTE);
    this.view.body.replaceChildren(head, ...steps.map(step => replayStepCard(payload.run_id, step)));
  }
};

function replayRunRow(run) {
  const size = (run.bytes / REPLAY_BYTES_PER_MB).toFixed(REPLAY_MB_DECIMALS) + ' MB';
  const meta = pgTime(run.newest_at) + ' · ' + run.step_count + ' steps · ' + size;
  const open = pgButton('View', 'secondary small', () => send({ op: 'replaySteps', runId: run.run_id }), 'eye');
  return pgRow(run.task || REPLAY_UNTITLED, meta, [open], 'play');
}

function replayStepActions(runId, step) {
  const undo = pgButton('Undo to here', 'ghost small', () => {
    pgConfirm('Undo file changes?', 'Files modified since step ' + step.index + ' will be restored.', 'Undo', () => send({ op: 'replayUndo', runId, step: step.index }));
  }, 'undo');
  const resume = pgButton('Resume from here', 'primary small', () => {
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
    image.alt = 'Step ' + step.index + ' screenshot';
    card.append(image);
  }
  const text = pgEl('div', 'replay-text');
  const title = pgEl('div', 'replay-title');
  title.append(pgBadge('#' + step.index, 'acc'), pgEl('b', '', step.action_name));
  if (step.irreversible) title.append(pgBadge('irreversible', 'warn'));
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
  return report.restored.length + ' restored, ' + report.removed.length + ' removed, ' + report.failed.length + ' failed, ' + report.cannot_undo.length + ' irreversible';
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

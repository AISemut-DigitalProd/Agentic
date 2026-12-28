const RUNS_PAGE = {
  name: 'runs',
  group: 'automation',
  icon: 'play',
  description: 'Run agent yang tersimpan, lanjutkan yang belum selesai.',
  title: 'Riwayat run',
  setup(view) { this.view = view; },
  open() { send({ op: 'agentRuns' }); }
};

function runRow(run) {
  const state = run.done ? pgBadge('Selesai', 'ok') : pgBadge('Belum selesai', 'warn');
  const actions = [state];
  if (!run.done) {
    actions.push(pgButton('Lanjutkan', 'primary small', () => {
      send({ op: 'agentRunResume', path: String(run.path) });
      window.plPane('agent');
    }, 'play'));
  }
  return pgRow(run.task || 'Run tanpa judul', pgTime(run.at) + ' · langkah ' + run.step, actions, 'play');
}

window.agentRunsRender = function (runs) {
  const list = Array.isArray(runs) ? runs : [];
  const body = RUNS_PAGE.view.body;
  if (!list.length) {
    body.replaceChildren(pgEmpty('Belum ada run tersimpan', 'Run muncul di sini setelah agent mengerjakan tugas.', 'play'));
    return;
  }
  const card = pgCard();
  card.append(pgSection('Run tersimpan', list.length), ...list.map(runRow));
  body.replaceChildren(card);
};

pgRegister(RUNS_PAGE);

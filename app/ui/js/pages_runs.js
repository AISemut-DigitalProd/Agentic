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
  const row = pgEl('div', 'pg-item');
  const text = pgEl('div', 'mem-txt');
  text.append(pgEl('div', 'pg-title', run.task || 'Run tanpa judul'));
  const state = run.done ? 'selesai' : 'belum selesai';
  text.append(pgEl('div', 'pg-meta', pgTime(run.at) + ' · langkah ' + run.step + ' · ' + state));
  row.append(text);
  if (!run.done) {
    row.append(pgButton('Lanjutkan', 'primary small', () => {
      send({ op: 'agentRunResume', path: String(run.path) });
      window.plPane('agent');
    }));
  }
  return row;
}

window.agentRunsRender = function (runs) {
  const list = Array.isArray(runs) ? runs : [];
  const body = RUNS_PAGE.view.body;
  if (!list.length) {
    body.replaceChildren(pgEmpty('Belum ada run tersimpan', 'Run muncul di sini setelah agent mengerjakan tugas.'));
    return;
  }
  body.replaceChildren(...list.map(runRow));
};

pgRegister(RUNS_PAGE);

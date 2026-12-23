const RUNS_PAGE = {
  name: 'runs',
  title: 'Riwayat run',
  setup(view) { this.view = view; },
  open() { send({ op: 'agentRuns' }); }
};

function runRow(run) {
  const row = pgEl('div', 'mem-card pg-row');
  const text = pgEl('div', 'mem-txt');
  text.append(pgEl('div', 'pg-title', run.task || 'Untitled run'));
  const state = run.done ? 'done' : 'unfinished';
  text.append(pgEl('div', 'pg-meta', pgTime(run.at) + ' · step ' + run.step + ' · ' + state));
  row.append(text);
  if (!run.done) {
    const resume = pgEl('button', 'hbtn', 'Resume');
    resume.onclick = () => {
      send({ op: 'agentRunResume', path: String(run.path) });
      window.plPane('agent');
    };
    row.append(resume);
  }
  return row;
}

window.agentRunsRender = function (runs) {
  const list = Array.isArray(runs) ? runs : [];
  const body = RUNS_PAGE.view.body;
  if (!list.length) {
    body.replaceChildren(pgEmpty('No saved runs', 'Runs appear here after the agent works on a task.'));
    return;
  }
  body.replaceChildren(...list.map(runRow));
};

pgRegister(RUNS_PAGE);

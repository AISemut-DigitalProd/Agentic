const RUNS_PAGE = {
  name: 'runs',
  group: 'automation',
  icon: 'play',
  description: 'Saved agent runs. Resume unfinished tasks anytime.',
  title: 'Run history',
  setup(view) { this.view = view; },
  open() { send({ op: 'agentRuns' }); }
};

function runRow(run) {
  const state = run.done ? pgBadge('Done', 'ok') : pgBadge('Unfinished', 'warn');
  const actions = [state];
  if (!run.done) {
    actions.push(pgButton('Resume', 'primary small', () => {
      send({ op: 'agentRunResume', path: String(run.path) });
      window.plPane('agent');
    }, 'play'));
  }
  return pgRow(run.task || 'Untitled run', pgTime(run.at) + ' · step ' + run.step, actions, 'play');
}

window.agentRunsRender = function (runs) {
  const list = Array.isArray(runs) ? runs : [];
  const body = RUNS_PAGE.view.body;
  if (!list.length) {
    body.replaceChildren(pgEmpty('No saved runs yet', 'Runs appear here after the agent works on tasks.', 'play'));
    return;
  }
  const card = pgCard();
  card.append(pgSection('Saved runs', list.length), ...list.map(runRow));
  body.replaceChildren(card);
};

pgRegister(RUNS_PAGE);

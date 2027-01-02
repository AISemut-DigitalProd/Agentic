const RUNS_PAGE = {
  name: 'runs',
  group: 'automation',
  icon: 'play',
  description: 'Saved agent runs. Resume unfinished tasks anytime.',
  title: 'Run history',
  runs: [],
  query: '',
  page: 1,
  pageSize: 12,
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search runs…', q => {
      this.query = q.toLowerCase();
      this.page = 1;
      this.render();
    });
    view.head.after(search.bar);
  },
  open() { send({ op: 'agentRuns' }); },
  render() {
    const body = this.view.body;
    const list = this.runs || [];
    if (!list.length) {
      body.replaceChildren(pgEmpty('No saved runs yet', 'Runs appear here after the agent works on tasks.', 'play'));
      return;
    }
    const q = this.query || '';
    const filtered = list.filter(r => !q || String(r.task || '').toLowerCase().includes(q) || String(r.path || '').toLowerCase().includes(q));
    if (!filtered.length) {
      body.replaceChildren(pgEmpty('No matching runs', 'Try another keyword.', 'search'));
      return;
    }
    const slice = pgPageSlice(filtered, this.page, this.pageSize);
    this.page = slice.page;
    const card = pgCard();
    card.append(pgSection('Saved runs', filtered.length), ...slice.items.map(runRow));
    card.append(pgPagerBar(slice, p => { this.page = p; this.render(); }, n => { this.pageSize = n; this.page = 1; this.render(); }, [12, 24, 48]));
    body.replaceChildren(card);
  }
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
  RUNS_PAGE.runs = Array.isArray(runs) ? runs : [];
  RUNS_PAGE.render();
};

pgRegister(RUNS_PAGE);

const ORC_TABS = [
  { id: 'parallel', label: 'Parallel Subagents' },
  { id: 'workflow', label: 'Workflows (DAG)' },
  { id: 'swarm', label: 'Swarm Board' }
];

const orcState = {
  tab: 'parallel',
  models: [],
  subagents: [],
  workflows: [],
  swarm: { title: '', members: [], messages: [] },
  maxConc: 3,
  draftTasks: [
    { role: 'researcher', model: '', goal: '' },
    { role: 'reviewer', model: '', goal: '' }
  ],
  workflowJson: JSON.stringify(ORC_WORKFLOW_PRESETS.audit, null, 2),
  notice: '',
  error: ''
};

const ORCHESTRATE_PAGE = {
  name: 'orchestrate',
  group: 'automation',
  icon: 'cpu',
  title: 'Orchestrator',
  description: 'Parallel Subagents, DAG Workflows (run_workflow), and Multi-Agent Swarm Board synced live with Chat.',
  setup(view) {
    this.status = pgEl('span', 'pg-badge acc', 'Max 3 Workers');
    view.actions.append(this.status, pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.tabs = pgTabs(ORC_TABS, id => { orcState.tab = id; orcRender(); });
    const tabBar = pgEl('div', 'sm-tabs-bar');
    tabBar.append(this.tabs.bar);
    this.noticeBox = pgEl('div', 'orc-row');
    this.host = pgEl('div', 'pg-stack-list');
    const wrap = pgEl('div', 'pg-stack-list');
    wrap.append(tabBar, this.noticeBox, this.host);
    view.body.append(wrap);
    this.tabs.select(orcState.tab);
  },
  open() { send({ op: 'orchestratePage' }); }
};

function orcRender() {
  const host = ORCHESTRATE_PAGE.host;
  if (!host) return;
  const activeCount = (orcState.subagents || []).filter(s => s.state === 'running').length;
  const liveSwarm = (orcState.swarm?.members || []).filter(m => m.state !== 'killed').length;
  if (ORCHESTRATE_PAGE.status) {
    ORCHESTRATE_PAGE.status.textContent = activeCount + ' running · ' + liveSwarm + ' swarm';
  }
  ORCHESTRATE_PAGE.noticeBox.innerHTML = orcState.error
    ? '<span class="pg-badge danger">' + escHtml(orcState.error) + '</span>'
    : orcState.notice ? '<span class="pg-badge ok">' + escHtml(orcState.notice) + '</span>' : '';

  if (orcState.tab === 'parallel') host.innerHTML = orcRenderParallel(orcState);
  else if (orcState.tab === 'workflow') host.innerHTML = orcRenderWorkflow(orcState);
  else host.innerHTML = orcRenderSwarm(orcState);

  orcWireEvents(host);
}

function orcWireEvents(host) {
  host.querySelectorAll('[data-pt-role]').forEach(el => {
    el.addEventListener('change', () => { orcState.draftTasks[Number(el.dataset.ptRole)].role = el.value; });
  });
  host.querySelectorAll('[data-pt-model]').forEach(el => {
    el.value = orcState.draftTasks[Number(el.dataset.ptModel)].model || '';
    el.addEventListener('change', () => { orcState.draftTasks[Number(el.dataset.ptModel)].model = el.value; });
  });
  host.querySelectorAll('[data-pt-goal]').forEach(el => {
    el.addEventListener('input', () => { orcState.draftTasks[Number(el.dataset.ptGoal)].goal = el.value; });
  });
  host.querySelectorAll('[data-pt-del]').forEach(btn => {
    btn.addEventListener('click', () => {
      orcState.draftTasks.splice(Number(btn.dataset.ptDel), 1);
      orcRender();
    });
  });
  host.querySelector('#orc-max-conc')?.addEventListener('change', ev => { orcState.maxConc = Number(ev.target.value) || 3; });
  host.querySelector('#orc-add-task')?.addEventListener('click', () => {
    if (orcState.draftTasks.length < 4) orcState.draftTasks.push({ role: 'coder', model: '', goal: '' });
    orcRender();
  });
  host.querySelector('#orc-launch-parallel')?.addEventListener('click', () => {
    const tasks = orcState.draftTasks.filter(t => t.goal.trim());
    send({ op: 'orchestrateRunParallel', tasks, maxConcurrency: orcState.maxConc });
  });

  host.querySelectorAll('[data-wf-preset]').forEach(btn => {
    btn.addEventListener('click', () => {
      const p = ORC_WORKFLOW_PRESETS[btn.dataset.wfPreset];
      if (p) { orcState.workflowJson = JSON.stringify(p, null, 2); orcRender(); }
    });
  });
  host.querySelector('#orc-wf-json')?.addEventListener('input', ev => { orcState.workflowJson = ev.target.value; });
  host.querySelector('#orc-run-wf')?.addEventListener('click', () => {
    send({ op: 'orchestrateRunWorkflow', spec: orcState.workflowJson });
  });

  host.querySelector('#orc-sw-set-title')?.addEventListener('click', () => {
    const title = host.querySelector('#orc-sw-title')?.value.trim() || '';
    send({ op: 'orchestrateSwarm', action: 'title', title });
  });
  host.querySelector('#orc-sw-clear')?.addEventListener('click', () => {
    send({ op: 'orchestrateSwarm', action: 'clear' });
  });
  host.querySelector('#orc-sw-add')?.addEventListener('click', () => {
    send({
      op: 'orchestrateSwarm',
      action: 'add',
      name: host.querySelector('#orc-sw-name')?.value.trim() || '',
      role: host.querySelector('#orc-sw-role')?.value || 'worker',
      model: host.querySelector('#orc-sw-model')?.value || '',
      brief: host.querySelector('#orc-sw-brief')?.value.trim() || ''
    });
  });
  host.querySelectorAll('[data-sw-kill]').forEach(btn => {
    btn.addEventListener('click', () => send({ op: 'orchestrateSwarm', action: 'kill', name: btn.dataset.swKill }));
  });
  host.querySelector('#orc-sw-post-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const inp = host.querySelector('#orc-sw-msg');
    const message = inp?.value.trim() || '';
    if (!message) return;
    inp.value = '';
    send({ op: 'orchestrateSwarm', action: 'post', from: 'coordinator', message });
  });
}

window.orchestrateRender = function (p) {
  if (!p) return;
  orcState.swarm = p.swarm || orcState.swarm;
  orcState.subagents = p.subagents || [];
  orcState.workflows = p.workflows || [];
  orcState.models = p.models || [];
  orcState.notice = p.notice || '';
  orcState.error = p.error || '';
  orcRender();
};

pgRegister(ORCHESTRATE_PAGE);

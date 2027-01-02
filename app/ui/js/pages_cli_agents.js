const CLI_DETECTED_LABEL = 'Found';
const CLI_MISSING_LABEL = 'Not found';
const CLI_COMMAND_REQUIRED_LABEL = 'Command required';

const CLI_AGENTS_PAGE = {
  name: 'cliAgents',
  group: 'system',
  icon: 'terminal',
  description: 'External CLI agents MochiAgent can use as models.',
  title: 'CLI Agents',
  rows: [],
  page: 1,
  pageSize: 10,
  setup(view) {
    this.search = pgInput('search', 'Search by agent name');
    this.search.addEventListener('input', () => { this.page = 1; this.filter(); });
    this.list = pgEl('div', 'pg-stack-list');
    this.pager = pgEl('div', 'pg-pager-host');
    this.empty = pgEmpty('No matching CLI agents', 'Try another agent name.', 'terminal');
    this.empty.hidden = true;
    const actions = pgEl('div', 'pg-actions');
    actions.append(pgButton('Save', 'primary', () => send({ op: 'cliAgentsSave', configs: this.configs() }), 'check'));
    view.body.append(pgField('Search agents', this.search), actions, this.list, this.pager, this.empty);
  },
  filter() {
    const query = this.search.value.trim().toLowerCase();
    const matched = this.rows.filter(row => row.searchText.includes(query));
    const slice = pgPageSlice(matched, this.page, this.pageSize);
    this.page = slice.page;
    const visible = new Set(slice.items);
    for (const row of this.rows) row.box.hidden = !visible.has(row);
    this.empty.hidden = !this.rows.length || matched.length > 0;
    if (matched.length) {
      this.pager.replaceChildren(pgPagerBar(slice, p => { this.page = p; this.filter(); }, n => { this.pageSize = n; this.page = 1; this.filter(); }, [10, 20, 50]));
    } else {
      this.pager.replaceChildren();
    }
  },
  configs() {
    return this.rows.map(row => ({
      id: row.id,
      enabled: row.enabled.checked,
      command: row.command.value.trim(),
      extra_args: row.extraArgs.value.trim()
    }));
  },
  open() { send({ op: 'cliAgentsPage' }); }
};

function cliAgentHead(agent, row) {
  const head = pgEl('div', 'cli-head');
  const dot = pgEl('span', 'cli-dot');
  dot.style.background = agent.color;
  row.enabled = pgEl('input', 'pg-switch');
  row.enabled.type = 'checkbox';
  row.enabled.checked = Boolean(agent.enabled);
  row.enabled.title = 'Enable ' + agent.label;
  row.enabled.setAttribute('aria-label', row.enabled.title);
  const commandRequired = !agent.defaultCommand && !agent.command?.trim();
  const found = agent.detected ? CLI_DETECTED_LABEL : CLI_MISSING_LABEL;
  const detected = pgBadge(commandRequired ? CLI_COMMAND_REQUIRED_LABEL : found, agent.detected ? 'ok' : 'danger');
  head.append(dot, pgEl('b', 'pg-title', agent.label), detected, row.enabled);
  return head;
}

function cliAgentRow(agent) {
  const row = { id: agent.id, box: pgCard(), searchText: (agent.label + ' ' + agent.id).toLowerCase() };
  const commandHint = agent.defaultCommand
    ? 'Leave blank to use ' + agent.defaultCommand + '.'
    : 'Enter the executable name or full path to the wrapper.';
  const takesModel = agent.id === 'ollama' || agent.id === 'lmstudio';
  row.command = pgInput('text', agent.defaultCommand ?? '/path/to/wrapper', agent.command ?? '');
  row.extraArgs = pgInput('text', takesModel ? 'Model ID' : '--model example', agent.extraArgs ?? '');
  const test = pgButton('Check command', 'secondary small', () => send({ op: 'cliAgentsTest', agent: agent.id, command: row.command.value.trim() }), 'terminal');
  const actions = pgEl('div', 'pg-actions');
  actions.append(test);
  row.box.append(cliAgentHead(agent, row), pgEl('div', 'pg-meta', agent.hint),
    pgField('Command', row.command, commandHint),
    pgField('Extra arguments', row.extraArgs), actions);
  return row;
}

window.cliAgentsRender = function (payload) {
  const agents = Array.isArray(payload?.agents) ? payload.agents : [];
  window.__cliAgents = agents;
  const rows = agents.map(cliAgentRow);
  CLI_AGENTS_PAGE.rows = rows;
  if (!rows.length) {
    CLI_AGENTS_PAGE.list.replaceChildren(pgEmpty('No CLI agents yet', 'Supported CLI agents will appear here.', 'terminal'));
  } else {
    CLI_AGENTS_PAGE.list.replaceChildren(...rows.map(row => row.box));
  }
  CLI_AGENTS_PAGE.filter();
  window.cliBadgeRefresh();
};

window.cliAgentsStatus = function (payload) {
  const text = String(payload?.text ?? '');
  if (text) pgToast(text, payload?.ok === false ? 'danger' : 'ok');
  if (payload?.ok) send({ op: 'agentModels' });
};

pgRegister(CLI_AGENTS_PAGE);

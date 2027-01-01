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
  setup(view) {
    this.search = pgInput('search', 'Search by agent name');
    this.search.addEventListener('input', () => this.filter());
    this.list = pgEl('div', 'pg-stack-list');
    this.empty = pgEmpty('No matching CLI agents', 'Try another agent name.', 'terminal');
    this.empty.hidden = true;
    const actions = pgEl('div', 'pg-actions');
    actions.append(pgButton('Save', 'primary', () => send({ op: 'cliAgentsSave', configs: this.configs() }), 'check'));
    view.body.append(pgField('Search agents', this.search), actions, this.list, this.empty);
  },
  filter() {
    const query = this.search.value.trim().toLowerCase();
    for (const row of this.rows) row.box.hidden = !row.searchText.includes(query);
    this.empty.hidden = !this.rows.length || this.rows.some(row => !row.box.hidden);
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

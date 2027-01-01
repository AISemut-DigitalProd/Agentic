const CLI_DETECTED_LABEL = 'Found';
const CLI_MISSING_LABEL = 'Not found';
const CLI_COMMAND_PLACEHOLDER = 'blank = default command';
const CLI_ARGS_PLACEHOLDER = 'mis. --model terbaik';

const CLI_AGENTS_PAGE = {
  name: 'cliAgents',
  group: 'system',
  icon: 'terminal',
  description: 'External CLI agents MochiAgent can use as models.',
  title: 'CLI Agents',
  rows: [],
  setup(view) {
    this.list = pgEl('div', 'pg-stack-list');
    const actions = pgEl('div', 'pg-actions');
    actions.append(pgButton('Save', 'primary', () => send({ op: 'cliAgentsSave', configs: this.configs() }), 'check'));
    view.body.append(this.list, actions);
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
  const detected = pgBadge(agent.detected ? CLI_DETECTED_LABEL : CLI_MISSING_LABEL, agent.detected ? 'ok' : 'danger');
  head.append(dot, pgEl('b', 'pg-title', agent.label), detected, row.enabled);
  return head;
}

function cliAgentRow(agent) {
  const row = { id: agent.id };
  const box = pgCard();
  row.command = pgInput('text', CLI_COMMAND_PLACEHOLDER, agent.command ?? '');
  row.extraArgs = pgInput('text', CLI_ARGS_PLACEHOLDER, agent.extraArgs ?? '');
  const test = pgButton('Tes', 'secondary small', () => send({ op: 'cliAgentsTest', agent: agent.id, command: row.command.value.trim() }), 'terminal');
  const actions = pgEl('div', 'pg-actions');
  actions.append(test);
  box.append(cliAgentHead(agent, row), pgEl('div', 'pg-meta', agent.hint),
    pgField('Command', row.command, 'Leave blank to use the default command.'),
    pgField('Extra arguments', row.extraArgs), actions);
  return { row, box };
}

window.cliAgentsRender = function (payload) {
  const agents = Array.isArray(payload?.agents) ? payload.agents : [];
  window.__cliAgents = agents;
  const built = agents.map(cliAgentRow);
  CLI_AGENTS_PAGE.rows = built.map(entry => entry.row);
  if (!built.length) {
    CLI_AGENTS_PAGE.list.replaceChildren(pgEmpty('No CLI agents yet', 'Supported CLI agents will appear here.', 'terminal'));
  } else {
    CLI_AGENTS_PAGE.list.replaceChildren(...built.map(entry => entry.box));
  }
  window.cliBadgeRefresh();
};

window.cliAgentsStatus = function (payload) {
  const text = String(payload?.text ?? '');
  if (text) pgToast(text, payload?.ok === false ? 'danger' : 'ok');
  if (payload?.ok) send({ op: 'agentModels' });
};

pgRegister(CLI_AGENTS_PAGE);

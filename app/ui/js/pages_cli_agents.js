const CLI_DETECTED_LABEL = 'Ditemukan';
const CLI_MISSING_LABEL = 'Tidak ditemukan';
const CLI_COMMAND_PLACEHOLDER = 'perintah (kosong = bawaan)';
const CLI_ARGS_PLACEHOLDER = 'argumen tambahan';

const CLI_AGENTS_PAGE = {
  name: 'cliAgents',
  title: 'CLI Agents',
  rows: [],
  setup(view) {
    this.list = pgEl('div', 'pg-form');
    const actions = pgEl('div', 'pg-tabs');
    const save = pgEl('button', 'hbtn', 'Simpan');
    save.onclick = () => send({ op: 'cliAgentsSave', configs: this.configs() });
    actions.append(save);
    this.status = pgEl('div', 'pg-status');
    this.status.hidden = true;
    view.body.append(this.list, actions, this.status);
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

function cliAgentRow(agent) {
  const row = { id: agent.id };
  const box = pgEl('div', 'cli-row');
  const head = pgEl('div', 'cli-head');
  const dot = pgEl('span', 'cli-dot');
  dot.style.background = agent.color;
  row.enabled = pgEl('input');
  row.enabled.type = 'checkbox';
  row.enabled.checked = Boolean(agent.enabled);
  const detected = pgEl('span', 'cli-detected' + (agent.detected ? ' on' : ''),
    agent.detected ? CLI_DETECTED_LABEL : CLI_MISSING_LABEL);
  head.append(dot, pgEl('b', 'pg-title', agent.label), detected, row.enabled);
  row.command = pgEl('input', 'dl-search pg-input');
  row.command.placeholder = CLI_COMMAND_PLACEHOLDER;
  row.command.value = agent.command ?? '';
  row.extraArgs = pgEl('input', 'dl-search pg-input');
  row.extraArgs.placeholder = CLI_ARGS_PLACEHOLDER;
  row.extraArgs.value = agent.extraArgs ?? '';
  const test = pgEl('button', 'hbtn', 'Test');
  test.onclick = () => send({ op: 'cliAgentsTest', agent: agent.id, command: row.command.value.trim() });
  box.append(head, pgEl('div', 'pg-meta', agent.hint), row.command, row.extraArgs, test);
  return { row, box };
}

window.cliAgentsRender = function (payload) {
  const agents = Array.isArray(payload?.agents) ? payload.agents : [];
  window.__cliAgents = agents;
  const built = agents.map(cliAgentRow);
  CLI_AGENTS_PAGE.rows = built.map(entry => entry.row);
  CLI_AGENTS_PAGE.list.replaceChildren(...built.map(entry => entry.box));
  window.cliBadgeRefresh();
};

window.cliAgentsStatus = function (payload) {
  const text = String(payload?.text ?? '');
  CLI_AGENTS_PAGE.status.hidden = !text;
  CLI_AGENTS_PAGE.status.textContent = text;
  CLI_AGENTS_PAGE.status.classList.toggle('pg-error', payload?.ok === false);
  if (payload?.ok) send({ op: 'agentModels' });
};

pgRegister(CLI_AGENTS_PAGE);

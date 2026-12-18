const APPROVALS_PAGE = {
  name: 'permissions',
  title: 'Permissions',
  setup(view) {
    this.view = view;
    const reset = pgEl('button', 'subp-danger', 'Forget all');
    reset.onclick = () => send({ op: 'apprForgetAll' });
    view.head.append(reset);
  },
  open() { send({ op: 'apprPage' }); }
};

function approvalRuleRow(rule) {
  const row = pgEl('div', 'mem-card pg-row');
  const text = pgEl('div', 'mem-txt');
  text.append(pgEl('div', 'pg-title', rule.tool), pgEl('div', 'pg-meta', (rule.host || 'any site') + ' · ' + (rule.allow ? 'always allow' : 'always deny')));
  const remove = pgEl('button', 'mem-del', '✕');
  remove.title = 'Ask every time';
  remove.onclick = () => send({ op: 'apprRemove', tool: rule.tool, host: rule.host });
  row.append(text, remove);
  return row;
}

function approvalAuditRow(entry) {
  const verdict = entry.approved ? (entry.ok ? 'ok' : 'failed') : 'denied';
  const line = pgTime(entry.at) + ' · ' + entry.tool + ' · ' + entry.risk + ' · ' + verdict + ' · ' + entry.ms + ' ms';
  return pgEl('div', 'pg-audit', line);
}

window.apprRender = function (page) {
  const rules = Array.isArray(page?.rules) ? page.rules : [];
  const audit = Array.isArray(page?.audit) ? page.audit : [];
  const parts = [];
  if (page?.status) parts.push(pgEl('div', 'pg-status', page.status));
  parts.push(pgEl('div', 'pg-section', 'Saved permissions'));
  parts.push(...(rules.length ? rules.map(approvalRuleRow) : [pgEmpty('No saved permissions', 'Agent asks before risky actions.')]));
  parts.push(pgEl('div', 'pg-section', 'Recent actions'), ...audit.map(approvalAuditRow));
  APPROVALS_PAGE.view.body.replaceChildren(...parts);
};

pgRegister(APPROVALS_PAGE);

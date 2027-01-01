const APPROVAL_PARENTAL_PREFIX = 'parental.';
const APPROVAL_RISK_LABELS = { read: 'read', write: 'write', external: 'external' };
const APPROVAL_TOOL_LABELS = {
  'browser.navigate': 'Open page',
  'browser.click': 'Click on page',
  'browser.open_tab': 'Open new tab',
  'browser.batch': 'Batch page actions',
  'browser.type': 'Type on page',
  click_mark: 'Click marked element',
  inspect_visual: 'Inspect page visually',
  web_search: 'Search the web',
  web_extract: 'Extract page content',
  ask_user: 'Ask user',
  assert: 'Verify result',
  done: 'Finish task'
};

const APPROVALS_PAGE = {
  name: 'permissions',
  group: 'safety',
  icon: 'shield',
  description: 'Remembered permissions, pending writes, and audit log.',
  title: 'Approvals',
  setup(view) {
    this.view = view;
    this.forgetButton = pgButton('Forget all', 'danger small', () => {
      pgConfirm('Forget all permissions?', 'The agent will ask again before every risky action.', 'Forget', () => send({ op: 'apprForgetAll' }));
    }, 'trash');
    view.actions.append(this.forgetButton);
  },
  open() { send({ op: 'apprPage' }); }
};

function approvalToolRow(tool, meta, actions, icon) {
  const row = pgRow(APPROVAL_TOOL_LABELS[tool] || String(tool), meta, actions, icon);
  row.title = String(tool);
  return row;
}

function approvalRuleRow(rule) {
  const verdict = rule.allow ? pgBadge('Always allow', 'ok') : pgBadge('Always deny', 'danger');
  const remove = pgIconButton('x', 'Ask every time', () => send({ op: 'apprRemove', tool: rule.tool, host: rule.host }));
  return approvalToolRow(rule.tool, rule.host || 'all sites', [verdict, remove], rule.allow ? 'unlock' : 'lock');
}

function pendingWriteRow(write) {
  const origin = write.background ? 'background review' : 'while running';
  const approve = pgButton('Approve', 'primary small', () => send({ op: 'apprWriteApprove', id: write.id, subsystem: write.subsystem }), 'check');
  const discard = pgIconButton('trash', 'Discard', () => {
    pgConfirm('Discard this write?', 'The proposed change will not be saved.', 'Discard', () => send({ op: 'apprWriteDiscard', id: write.id, subsystem: write.subsystem }));
  }, 'danger');
  return pgRow(write.summary, write.subsystem + ' · ' + origin, [approve, discard], 'note');
}

function approvalAgentVerdict(entry) {
  if (entry.approved) return entry.ok ? ['Approved', 'ok'] : ['Failed', 'danger'];
  return entry.ok ? ['Automatic', 'ok'] : ['Held', 'warn'];
}

function approvalParentalVerdict(entry) {
  if (!entry.ok) return ['Failed', 'danger'];
  return entry.approved ? ['Allowed', 'ok'] : ['Blocked', 'warn'];
}

function approvalAuditRow(entry) {
  const parental = String(entry.tool).startsWith(APPROVAL_PARENTAL_PREFIX);
  const [verdict, tone] = parental ? approvalParentalVerdict(entry) : approvalAgentVerdict(entry);
  const risk = APPROVAL_RISK_LABELS[entry.risk] || entry.risk;
  const parts = [pgTime(entry.at), risk];
  if (Number(entry.ms) > 0) parts.push(entry.ms + ' ms');
  return approvalToolRow(entry.tool, parts.join(' · '), [pgBadge(verdict, tone)], 'clock');
}

function approvalGroup(title, rows, emptyText) {
  const card = pgCard();
  card.append(pgSection(title, rows.length));
  if (rows.length) card.append(...rows);
  else card.append(pgEl('span', 'pg-meta', emptyText));
  return card;
}

window.apprRender = function (page) {
  const rules = Array.isArray(page?.rules) ? page.rules : [];
  const audit = Array.isArray(page?.audit) ? page.audit : [];
  const pending = Array.isArray(page?.pending) ? page.pending : [];
  APPROVALS_PAGE.forgetButton.disabled = !rules.length;
  const parts = [];
  if (page?.status) parts.push(pgEl('div', 'pg-status', page.status));
  if (pending.length) parts.push(approvalGroup('Pending approval', pending.map(pendingWriteRow)));
  parts.push(rules.length
    ? approvalGroup('Saved permissions', rules.map(approvalRuleRow))
    : pgEmpty('No saved permissions', 'The agent asks before risky actions.', 'shield'));
  parts.push(approvalGroup('Recent actions', audit.map(approvalAuditRow), 'No actions recorded yet.'));
  APPROVALS_PAGE.view.body.replaceChildren(...parts);
};

pgRegister(APPROVALS_PAGE);

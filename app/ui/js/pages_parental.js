const PARENTAL_ACCESS_LABELS = { open: 'Open', study: 'Study hours', locked: 'Locked' };
const PARENTAL_ACCESS_TONES = { open: 'ok', study: 'info', locked: 'danger' };
const PARENTAL_MIN_PIN = 4;
const PARENTAL_PIN_PATTERN = /^\d+$/;
const PARENTAL_PIN_INVALID = 'PIN must be numeric, at least ' + PARENTAL_MIN_PIN + ' digits.';

const PARENTAL_PAGE = {
  name: 'parental',
  group: 'safety',
  icon: 'child',
  title: 'Parental mode',
  description: 'Child profile with site filtering, time limits, study hours, and parental approvals.',
  status: null,
  setup(view) {
    this.view = view;
    this.summary = pgEl('div', 'pg-stats');
    this.gate = pgEl('div', 'pg-stack-list');
    this.parent = pgEl('div', 'pg-stack-list');
    view.body.append(this.summary, this.gate, this.parent);
  },
  open() {
    shellSetBadge('parental', 0);
    send({ op: 'parentalStatus' });
  },
  render(status) {
    this.status = status;
    this.renderSummary(status);
    this.gate.replaceChildren(parentalGateCard(status));
    const unlocked = status.configured && !status.locked;
    this.view.actions.replaceChildren();
    if (unlocked) this.view.actions.append(pgButton('Lock to child mode', 'danger small', () => send({ op: 'parentalLock' }), 'lock'));
    this.parent.hidden = !unlocked;
    if (unlocked && status.policy) {
      this.parent.replaceChildren(parentalPolicyCard(status.policy), parentalQueueCard(), parentalReportCard());
      send({ op: 'parentalQueue' });
    }
  },
  renderSummary(status) {
    if (!status.configured) {
      this.summary.replaceChildren();
      return;
    }
    const access = (status.access && status.access.state) || 'open';
    this.summary.replaceChildren(
      pgStat('Child', status.childName || '—'),
      pgStat('Mode', status.active ? 'Child' : 'Parent', status.active ? 'acc' : ''),
      pgStat('Akses', PARENTAL_ACCESS_LABELS[access], PARENTAL_ACCESS_TONES[access]),
      pgStat('Used today', (status.usedMinutes || 0) + ' min'),
      pgStat('Pending approvals', String(status.pending || 0), status.pending ? 'warn' : '')
    );
  }
};

function parentalPinAccepted(op, pin) {
  if (pin.length < PARENTAL_MIN_PIN) return false;
  return op !== 'parentalSetup' || PARENTAL_PIN_PATTERN.test(pin);
}

function parentalPinForm(label, op, hint) {
  const card = pgCard(label, hint);
  const input = pgInput('password', 'PIN, at least ' + PARENTAL_MIN_PIN + ' digits');
  input.inputMode = 'numeric';
  input.autocomplete = 'off';
  const form = pgEl('form', 'hb-add');
  const submit = pgButton(label, 'primary', null, op === 'parentalSetup' ? 'shield' : 'unlock');
  submit.type = 'submit';
  form.append(input, submit);
  form.onsubmit = event => {
    event.preventDefault();
    const pin = input.value.trim();
    if (!parentalPinAccepted(op, pin)) return pgToast(PARENTAL_PIN_INVALID, 'danger');
    send({ op, pin });
    input.value = '';
  };
  card.append(form);
  return card;
}

function parentalGateCard(status) {
  if (!status.configured) {
    return parentalPinForm('Create parent PIN', 'parentalSetup', 'Used to unlock settings and grant approvals. Child mode activates when locked.');
  }
  if (status.locked) {
    const message = status.access && status.access.message;
    return parentalPinForm('Unlock with PIN', 'parentalUnlock', message || 'Child mode is active. Enter PIN to manage settings.');
  }
  const expires = status.sessionExpiresAt ? 'Parent session ends at ' + pgTime(status.sessionExpiresAt) + '.' : 'Parent session active.';
  const card = pgCard('Parent session', expires + ' Returns to child mode automatically afterwards.');
  return card;
}

pgRegister(PARENTAL_PAGE);
pgListen('parentalStatus', payload => { if (payload) PARENTAL_PAGE.render(payload); });
pgListen('parentalResult', payload => {
  if (!payload) return;
  if (!payload.ok) return pgToast(payload.error || 'Failed', 'danger');
  pgToast('Saved', 'ok');
});
pgListen('parentalBlocked', payload => { if (payload && payload.message) pgToast(payload.message, 'danger'); });

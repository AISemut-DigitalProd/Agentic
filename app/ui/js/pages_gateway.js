const GATEWAY_TOKEN_SAVED = 'Token saved, type to replace';
const GATEWAY_TOKEN_EMPTY = 'Paste token from @BotFather';
const GATEWAY_CHAT_ID_PATTERN = /^-?\d+$/;
const GATEWAY_CHAT_SEPARATOR = /[\s,]+/;
const GATEWAY_BAD_CHAT_PREFIX = 'Chat ID must be numeric: ';
const GATEWAY_STATE_LABELS = { connected: 'Connected', running: 'Connecting…', off: 'Off', error: 'Error' };

const GATEWAY_PAGE = {
  name: 'gateway',
  group: 'system',
  icon: 'send',
  title: 'Telegram',
  description: 'Control the agent from Telegram: send tasks, answer questions, and approve risky actions.',
  status: null,
  setup(view) {
    this.view = view;
    this.summary = pgEl('div', 'pg-stats');
    view.body.append(this.summary, this.buildForm(), this.buildGuide());
  },
  open() { send({ op: 'gatewayStatus' }); },
  buildForm() {
    const card = pgCard('Bot', 'Tokens are stored in the keyring, never in settings.json.');
    this.enabled = pgToggle('Enable gateway', 'Start reading messages from allowed chats.');
    this.token = pgInput('password', GATEWAY_TOKEN_EMPTY);
    this.allowlist = pgInput('text', 'Example: 123456789, 987654321');
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Save', 'primary', () => this.save(), 'check'),
      pgButton('Tes token', 'secondary', () => send({ op: 'gatewayTest', token: this.token.value.trim() }), 'zap'),
      pgButton('Remove token', 'ghost', () => this.clearToken(), 'trash')
    );
    card.append(
      this.enabled.row,
      pgField('Token bot', this.token),
      pgField('Allowed chats', this.allowlist, 'Comma-separated Telegram chat IDs. Other chats are ignored.'),
      actions
    );
    return card;
  },
  buildGuide() {
    const card = pgCard('How to use');
    [
      'Create a bot in @BotFather and paste its token above.',
      'Send any message to the bot, then find your chat ID (e.g. via @userinfobot).',
      'Add the ID to the allowed chats list, enable the gateway, and save.',
      'Allow/Deny buttons appear in Telegram whenever the agent needs approval.'
    ].forEach((text, index) => card.append(pgRow(text, null, null, index === 3 ? 'shield' : 'check')));
    return card;
  },
  save() {
    const invalid = gatewayInvalidChats(this.allowlist.value);
    if (invalid.length) return pgToast(GATEWAY_BAD_CHAT_PREFIX + invalid.join(', '), 'danger');
    send({
      op: 'gatewaySave',
      enabled: this.enabled.input.checked,
      token: this.token.value.trim(),
      allowlist: this.allowlist.value
    });
  },
  clearToken() {
    pgConfirm('Remove bot token?', 'The gateway will stop until a new token is saved.', 'Remove', () => {
      send({ op: 'gatewaySave', enabled: false, clearToken: true, allowlist: this.allowlist.value });
    });
  },
  render(status) {
    this.status = status;
    this.enabled.input.checked = Boolean(status.enabled);
    this.token.placeholder = status.hasToken ? GATEWAY_TOKEN_SAVED : GATEWAY_TOKEN_EMPTY;
    if (document.activeElement !== this.allowlist) this.allowlist.value = (status.allowlist || []).join(', ');
    this.summary.replaceChildren(
      pgStat('Status', GATEWAY_STATE_LABELS[gatewayState(status)], gatewayTone(status)),
      pgStat('Bot', status.bot ? '@' + status.bot : '—'),
      pgStat('Allowed chats', String((status.allowlist || []).length))
    );
    if (status.error) this.summary.append(pgRow(status.error, 'Last message from Telegram', null, 'alert'));
  }
};

function gatewayInvalidChats(text) {
  return text.split(GATEWAY_CHAT_SEPARATOR).filter(part => part && !GATEWAY_CHAT_ID_PATTERN.test(part));
}

function gatewayState(status) {
  if (status.error) return 'error';
  if (status.connected) return 'connected';
  return status.running ? 'running' : 'off';
}

function gatewayTone(status) {
  return { connected: 'ok', running: 'warn', off: '', error: 'danger' }[gatewayState(status)];
}

pgRegister(GATEWAY_PAGE);
pgListen('gatewayStatus', payload => { if (payload && payload.ok !== false) GATEWAY_PAGE.render(payload); });
pgListen('gatewayResult', payload => {
  if (!payload) return;
  if (!payload.ok) return pgToast(payload.error || 'Failed', 'danger');
  if (payload.op === 'save') GATEWAY_PAGE.token.value = '';
  pgToast(payload.op === 'test' ? 'Valid token: @' + payload.bot : 'Telegram settings saved', 'ok');
});

const LLM_KEY_STATES = {
  ready: { label: 'Ready', tone: 'ok' },
  cooling_down: { label: 'Cooldown', tone: 'warn' },
  exhausted: { label: 'Exhausted', tone: 'danger' },
  rejected: { label: 'Rejected', tone: 'danger' }
};
const LLM_PRIMARY_REFERENCE = 'primary';
const LLM_PERCENT_ROUNDING = 100;
const LLM_SAVING_NEEDS_MODEL = 'Choose a local or low-cost model first.';
const LLM_SAVING_SAVED = 'Saver mode saved.';
const LLM_EMPTY_KEY_MESSAGE = 'Paste a backup API key first.';
const LLM_SAVING_NEEDS_SECOND_MODEL = 'Options above come from registered models. Add a local or low-cost model in Settings to select it.';

const LLM_PAGE = {
  name: 'llm',
  group: 'system',
  icon: 'cpu',
  title: 'AI models',
  description: 'Auto-rotating backup API keys, saver mode, and model catalog.',
  setup(view) {
    this.view = view;
    this.keys = pgEl('div', 'pg-stack-list');
    this.saving = pgEl('div', 'pg-stack-list');
    this.catalog = pgEl('div', 'pg-stack-list');
    view.body.append(this.keys, this.buildSaving(), this.catalog);
    llmCatalogSetup(this.catalog);
  },
  open() {
    send({ op: 'llmKeysList' });
    send({ op: 'llmSavingStatus' });
    llmCatalogRequest('', false);
  },
  buildSaving() {
    const card = pgCard('Saver mode', 'Route light tasks to local or low-cost models while keeping heavy tasks on the primary model.');
    this.savingToggle = pgToggle('Enable saver mode', 'Save cost and quota without compromising important tasks.');
    this.localModel = pgEl('select', 'pg-input');
    this.cheapModel = pgEl('select', 'pg-input');
    const grid = pgEl('div', 'pg-grid');
    grid.append(pgField('Local model', this.localModel, 'For very light tasks.'), pgField('Low-cost model', this.cheapModel, 'For medium tasks.'));
    const save = pgButton('Save saver mode', 'primary', () => this.saveSaving(), 'check');
    const actions = pgEl('div', 'pg-actions');
    actions.append(save);
    card.append(this.savingToggle.row, grid, actions, this.saving);
    return card;
  },
  saveSaving() {
    const enabled = this.savingToggle.input.checked;
    if (enabled && !this.localModel.value && !this.cheapModel.value) return pgToast(LLM_SAVING_NEEDS_MODEL, 'danger');
    this.savingPending = true;
    send({
      op: 'llmSavingSave',
      savingMode: enabled,
      savingLocalModel: this.localModel.value,
      savingCheapModel: this.cheapModel.value
    });
  },
  renderKeys(payload) {
    if (payload.error) pgToast(payload.error, payload.ok ? '' : 'danger');
    const models = payload.models || [];
    if (!models.length) {
      this.keys.replaceChildren(pgEmpty('No models yet', 'Configure your primary model in Settings first.', 'cpu'));
      return;
    }
    this.keys.replaceChildren(...models.map(llmModelCard));
  },
  renderSaving(payload) {
    this.savingToggle.input.checked = Boolean(payload.enabled);
    llmFillSelect(this.localModel, payload.models, payload.localModel);
    llmFillSelect(this.cheapModel, payload.models, payload.cheapModel);
    const report = payload.report || {};
    const stats = pgEl('div', 'pg-stats');
    stats.append(
      pgStat('Tasks this session', String(report.total_tasks || 0)),
      pgStat('Routed to local/cheap', String((report.local_tasks || 0) + (report.cheap_tasks || 0))),
      pgStat('Saved', Math.round((report.saved_percent || 0) * LLM_PERCENT_ROUNDING) / LLM_PERCENT_ROUNDING + '%', 'ok')
    );
    const children = [stats];
    if ((payload.models || []).length < 2) children.unshift(pgEl('div', 'pg-status', LLM_SAVING_NEEDS_SECOND_MODEL));
    this.saving.replaceChildren(...children);
  }
};

function llmFillSelect(select, labels, current) {
  const options = [''].concat(labels || []).map(label => {
    const option = pgEl('option', '', label || 'Unused');
    option.value = label;
    return option;
  });
  select.replaceChildren(...options);
  select.value = current || '';
}

function llmKeyRow(model, key) {
  const state = LLM_KEY_STATES[key.state] || LLM_KEY_STATES.ready;
  const meta = [key.uses + ' uses'];
  if (key.retryInSecs) meta.push('retry in ' + key.retryInSecs + 's');
  if (key.requestsRemaining != null) meta.push(key.requestsRemaining + ' requests left');
  const actions = model.hasPool ? [pgBadge(state.label, state.tone)] : [];
  if (key.reference !== LLM_PRIMARY_REFERENCE) {
    actions.push(pgIconButton('x', 'Remove key', () => send({ op: 'llmKeysRemove', label: model.label, reference: key.reference }), 'danger'));
  }
  const title = key.reference === LLM_PRIMARY_REFERENCE ? key.masked + ' (primary)' : key.masked;
  return pgRow(title, meta.join(' · '), actions, 'key');
}

function llmModelCard(model) {
  const card = pgCard(model.label, model.hasPool ? 'Keys rotate on rate limit or quota exhaustion.' : 'Using primary key only.');
  card.append(...(model.keys || []).map(key => llmKeyRow(model, key)));
  const input = pgInput('password', 'Paste backup API key');
  const form = pgEl('form', 'hb-add');
  form.append(input, pgButton('Add', 'secondary', null, 'plus'));
  form.lastChild.type = 'submit';
  form.onsubmit = event => {
    event.preventDefault();
    const key = input.value.trim();
    if (!key) return pgToast(LLM_EMPTY_KEY_MESSAGE, 'danger');
    send({ op: 'llmKeysSave', label: model.label, keys: [key] });
    input.value = '';
  };
  card.append(form);
  return card;
}

pgRegister(LLM_PAGE);
pgListen('llmKeys', payload => { if (payload) LLM_PAGE.renderKeys(payload); });
pgListen('llmSaving', payload => {
  if (!payload) return;
  const wasSaving = LLM_PAGE.savingPending;
  LLM_PAGE.savingPending = false;
  if (payload.ok === false) return pgToast(payload.error || 'Failed', 'danger');
  if (wasSaving) pgToast(LLM_SAVING_SAVED, 'ok');
  LLM_PAGE.renderSaving(payload);
});

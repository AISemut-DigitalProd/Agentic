const SM_SWITCH_LABELS = {
  priority_round_robin: 'Priority + Round-Robin',
  round_robin: 'Round-Robin (rotate every request)',
  priority: 'Priority only (best for prompt cache)'
};
const SM_GLOBAL_EFFORT_LABELS = {
  '': 'Auto (use per-model / default)',
  low: 'Low',
  medium: 'Medium',
  high: 'High',
  max: 'Max'
};
const SM_MODEL_EFFORT_OPTIONS = [
  ['', 'Effort: Auto'], ['noeffort', 'Effort: Off'], ['low', 'Effort: Low'],
  ['medium', 'Effort: Medium'], ['high', 'Effort: High'], ['max', 'Effort: Max']
];

function smOptions(entries) {
  return entries.map(([value, label]) => {
    const opt = pgEl('option', '', label);
    opt.value = value;
    return opt;
  });
}

function smBtn(text, cls, onClick, disabled) {
  const btn = pgEl('button', cls, text);
  btn.type = 'button';
  if (disabled) btn.disabled = true;
  btn.onclick = onClick;
  return btn;
}

const SETTINGS_MODELS = {
  active: [],
  loaded: [],
  loadedBaseUrl: '',
  filterText: '',
  inputs: null,
  mount(card, inputs) {
    this.inputs = inputs;
    this.loadBtn = pgButton('Load models', 'secondary', () => this.requestLoad(), 'refresh');
    this.addBtn = pgButton('Add model', 'secondary', () => this.addCurrentInput(), 'plus');
    const bar = pgEl('div', 'sm-bar');
    bar.append(this.loadBtn, this.addBtn);
    this.picker = pgEl('div', 'sm-picker');
    this.picker.hidden = true;
    this.pickerSearch = pgInput('search', 'Filter available models...');
    this.pickerSearch.oninput = () => { this.filterText = this.pickerSearch.value.trim().toLowerCase(); this.renderPicker(); };
    this.pickerCount = pgBadge('0 models', 'info');
    const pickHead = pgEl('div', 'sm-picker-head');
    pickHead.append(this.pickerSearch, this.pickerCount, pgButton('Close', 'ghost small', () => { this.picker.hidden = true; }));
    this.pickerList = pgEl('div', 'sm-picker-list');
    this.picker.append(pickHead, this.pickerList);
    this.activeCount = pgBadge('0 active', 'acc');
    const head = pgEl('div', 'sm-section-head');
    head.append(pgEl('span', 'pg-label', 'Active models'), this.activeCount);
    this.activeList = pgEl('div', 'sm-active-list');
    this.switchMode = pgEl('select', 'pg-input');
    this.globalEffort = pgEl('select', 'pg-input');
    const grid = pgEl('div', 'pg-grid');
    grid.append(
      pgField('Model switching (Round-Robin)', this.switchMode, 'Rotate across active models or stick to priority for higher cache hits.'),
      pgField('Default thinking effort', this.globalEffort, 'Applied unless a model specifies its own effort.')
    );
    card.append(bar, this.picker, head, this.activeList, grid);
  },
  fill(settings) {
    this.active = Array.isArray(settings.models) ? settings.models.map(m => ({ ...m, apiKey: '' })) : [];
    const modes = Array.isArray(settings.switchModes) ? settings.switchModes : Object.keys(SM_SWITCH_LABELS);
    this.switchMode.replaceChildren(...smOptions(modes.map(m => [m, SM_SWITCH_LABELS[m] || m])));
    this.switchMode.value = String(settings.switchMode || 'priority_round_robin');
    const levels = Array.isArray(settings.effortLevels) ? settings.effortLevels : Object.keys(SM_GLOBAL_EFFORT_LABELS);
    this.globalEffort.replaceChildren(...smOptions(levels.map(l => [l, SM_GLOBAL_EFFORT_LABELS[l] || l])));
    this.globalEffort.value = String(settings.reasoningEffort || '');
    this.renderActive();
    if (!this.picker.hidden) this.renderPicker();
  },
  requestLoad() {
    const baseUrl = this.inputs.baseUrl.value.trim();
    if (!baseUrl) return pgToast('Enter a provider Model URL first.', 'danger');
    this.loadBtn.disabled = true;
    send({ op: 'settingsFetchModels', baseUrl, apiKey: this.inputs.apiKey.value.trim() });
  },
  onModelsLoaded(payload) {
    this.loadBtn.disabled = false;
    if (!payload?.ok) return pgToast(payload?.error || 'Failed to load models from provider.', 'danger');
    this.loaded = Array.isArray(payload.models) ? payload.models : [];
    this.loadedBaseUrl = String(payload.baseUrl || this.inputs.baseUrl.value.trim()).replace(/\/+$/, '');
    this.filterText = '';
    this.pickerSearch.value = '';
    this.picker.hidden = false;
    this.renderPicker();
    pgToast('Loaded ' + this.loaded.length + ' models from provider.', 'ok');
  },
  providerPrefix(baseUrl) {
    const p = SETTINGS_PROVIDER.matching(baseUrl);
    if (p) return p.id === '9router' ? '9Router' : p.label;
    try { return new URL(baseUrl).hostname; } catch (_) { return 'Custom'; }
  },
  normUrl(url) { return String(url || '').trim().replace(/\/+$/, '').toLowerCase(); },
  findIndex(baseUrl, modelId) {
    const u = this.normUrl(baseUrl);
    return this.active.findIndex(m => this.normUrl(m.baseUrl) === u && m.model === modelId);
  },
  toggleProviderModel(item) {
    const idx = this.findIndex(this.loadedBaseUrl, item.id);
    if (idx >= 0) this.active.splice(idx, 1);
    else this.active.push({
      label: this.providerPrefix(this.loadedBaseUrl) + ': ' + item.id,
      baseUrl: this.loadedBaseUrl,
      model: item.id,
      apiKey: this.inputs.apiKey.value.trim(),
      vision: Boolean(item.vision),
      effort: this.globalEffort.value || '',
      contextTokens: Number(item.contextTokens) || 0
    });
    this.syncPrimaryInputs();
    this.renderActive();
    this.renderPicker();
  },
  addCurrentInput() {
    const baseUrl = this.inputs.baseUrl.value.trim().replace(/\/+$/, '');
    const model = this.inputs.model.value.trim();
    if (!baseUrl || !model) return pgToast('Enter both Model URL and Model ID to add.', 'danger');
    if (this.findIndex(baseUrl, model) >= 0) return pgToast('Model is already in the active list.', 'warn');
    const label = this.inputs.label.value.trim() || (this.providerPrefix(baseUrl) + ': ' + model);
    this.active.push({ label, baseUrl, model, apiKey: this.inputs.apiKey.value.trim(), vision: false, effort: this.globalEffort.value || '', contextTokens: 0 });
    this.renderActive();
    if (!this.picker.hidden) this.renderPicker();
  },
  syncPrimaryInputs() {
    const first = this.active[0];
    if (!first) return;
    this.inputs.label.value = first.label;
    this.inputs.baseUrl.value = first.baseUrl;
    this.inputs.model.value = first.model;
    SETTINGS_PROVIDER.sync();
  },
  renderPicker() {
    const filtered = this.loaded.filter(m => !this.filterText || m.id.toLowerCase().includes(this.filterText));
    this.pickerCount.textContent = filtered.length + ' / ' + this.loaded.length + ' models';
    this.pickerList.replaceChildren(...filtered.map(item => {
      const selected = this.findIndex(this.loadedBaseUrl, item.id) >= 0;
      const row = pgEl('label', 'sm-pick-row' + (selected ? ' on' : ''));
      const box = pgEl('input');
      box.type = 'checkbox';
      box.checked = selected;
      box.onchange = () => this.toggleProviderModel(item);
      row.append(box, pgEl('span', 'sm-pick-id', item.id));
      if (item.contextTokens) row.append(pgBadge(Math.round(item.contextTokens / 1000) + 'K'));
      if (item.vision) row.append(pgBadge('Vision', 'info'));
      return row;
    }));
  },
  renderActive() {
    this.activeCount.textContent = this.active.length + ' active';
    if (!this.active.length) {
      this.activeList.replaceChildren(pgEl('div', 'pg-hint', 'No active models selected yet. Click Load models or Add model above.'));
      return;
    }
    this.activeList.replaceChildren(...this.active.map((item, idx) => this.buildRow(item, idx)));
  },
  buildRow(item, idx) {
    const row = pgEl('div', 'sm-row');
    const meta = pgEl('div', 'sm-meta');
    meta.append(pgEl('span', 'sm-name', item.model), pgEl('span', 'sm-host', item.label + ' · ' + item.baseUrl));
    const effort = pgEl('select', 'pg-input sm-effort');
    effort.replaceChildren(...smOptions(SM_MODEL_EFFORT_OPTIONS));
    effort.value = item.effort || '';
    effort.onchange = () => { item.effort = effort.value; };
    const vis = smBtn('Vision', 'sm-vis' + (item.vision ? ' on' : ''), () => { item.vision = !item.vision; vis.classList.toggle('on', item.vision); });
    const up = smBtn('↑', 'sm-move', () => this.move(idx, -1), idx === 0);
    const down = smBtn('↓', 'sm-move', () => this.move(idx, 1), idx === this.active.length - 1);
    const rm = smBtn('✕', 'sm-move', () => { this.active.splice(idx, 1); this.syncPrimaryInputs(); this.renderActive(); if (!this.picker.hidden) this.renderPicker(); });
    row.append(pgEl('span', 'sm-rank', '#' + (idx + 1)), meta, effort, vis, up, down, rm);
    return row;
  },
  move(idx, delta) {
    const next = idx + delta;
    if (next < 0 || next >= this.active.length) return;
    const [entry] = this.active.splice(idx, 1);
    this.active.splice(next, 0, entry);
    this.syncPrimaryInputs();
    this.renderActive();
  },
  values() {
    return {
      switchMode: this.switchMode.value,
      reasoningEffort: this.globalEffort.value,
      models: this.active.map(m => ({
        label: m.label, baseUrl: m.baseUrl, model: m.model, apiKey: m.apiKey || '',
        vision: Boolean(m.vision), effort: m.effort || '', contextTokens: Number(m.contextTokens) || 0
      }))
    };
  }
};

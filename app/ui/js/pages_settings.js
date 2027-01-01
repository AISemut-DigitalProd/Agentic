const SETTINGS_SAVED_PLACEHOLDER = 'saved — type to replace';
const SETTINGS_EMPTY_KEY_PLACEHOLDER = 'not set';
const SETTINGS_PLAINTEXT_WARNING = 'System keyring is unavailable, so API keys are stored as plaintext in the app data folder (readable only by your account). Unlock your system keyring and save again to move keys there.';
const SETTINGS_TABS = [
  { id: 'models', label: 'Models' },
  { id: 'appearance', label: 'Appearance' },
  { id: 'agent', label: 'Agent' },
  { id: 'safety', label: 'Safety' },
  { id: 'extra', label: 'Embeddings & Voice' }
];
const SETTINGS_APPEARANCE_CARD = { tab: 'appearance', title: 'Appearance', description: 'Customize how MochiAgent looks.' };
const SETTINGS_MODEL_CARD = { tab: 'models', title: 'Models & routing', description: 'Load models from your provider, select multiple active models, set thinking effort, and enable round-robin.' };
const SETTINGS_EMBED_CARD = { tab: 'extra', title: 'Embeddings', description: 'Used for semantic memory search.' };
const SETTINGS_AGENT_CARD = { tab: 'agent', title: 'Agent & tokens', description: 'Token compression, sandbox isolation, and agent execution.' };
const SETTINGS_SAFETY_CARD = { tab: 'safety', title: 'Safety', description: 'Protection layers before the agent takes action.' };
const SETTINGS_VOICE_CARD = { tab: 'extra', title: 'Voice', description: 'Speech-to-text input and spoken action narration.' };
const SETTINGS_LOCALE_LABELS = { en: 'English', id: 'Bahasa Indonesia' };
const SETTINGS_TOGGLES = [
  { key: 'contextCompress', label: 'Compress context tokens', hint: 'Compact bulky tool outputs and summarize long history to save tokens while preserving prompt cache prefixes.', card: SETTINGS_AGENT_CARD },
  { key: 'mixtureEnabled', label: 'Mixture of Agents', hint: 'Multiple models answer together and merge results. More thorough, higher cost.', card: SETTINGS_AGENT_CARD },
  { key: 'autoAllow', label: 'Auto-allow without asking', hint: 'Let the agent act without prompting for approval. Use with care.', card: SETTINGS_AGENT_CARD },
  { key: 'smartApproval', label: 'Smart approval', hint: 'AI helps assess risky actions before asking you.', card: SETTINGS_SAFETY_CARD },
  { key: 'mcpOsvCheck', label: 'Scan MCP servers for malware', hint: 'Check MCP server packages against vulnerability databases.', card: SETTINGS_SAFETY_CARD },
  { key: 'memoryWriteApproval', label: 'Approve memory writes', hint: 'New memories wait for your approval.', card: SETTINGS_SAFETY_CARD },
  { key: 'skillWriteApproval', label: 'Approve skill writes', hint: 'New skills wait for your approval.', card: SETTINGS_SAFETY_CARD },
  { key: 'voiceNarration', label: 'Voice narration', hint: 'Announce agent actions aloud. Applies immediately without reloading the model.', card: SETTINGS_VOICE_CARD }
];
const SETTINGS_TEXT_FIELDS = [
  { key: 'label', label: 'Model name', hint: 'Name shown in the model picker.', card: SETTINGS_MODEL_CARD },
  { key: 'baseUrl', label: 'Model URL', hint: 'OpenAI-compatible API endpoint.' },
  { key: 'model', label: 'Model ID', hint: 'Example: gpt-4o or a model ID on your server.' },
  { key: 'apiKey', label: 'API key', secret: 'apiKeySaved', hint: 'Stored securely and never shown again.' },
  { key: 'embedBase', label: 'Embeddings URL', card: SETTINGS_EMBED_CARD },
  { key: 'embedModel', label: 'Embeddings model' },
  { key: 'embedApiKey', label: 'Embeddings API key', secret: 'embedApiKeySaved' },
  { key: 'whisperModel', label: 'Whisper model', hint: 'Path to a whisper.cpp ggml model file for speech-to-text. AGENTIC_WHISPER_MODEL overrides this.', card: SETTINGS_VOICE_CARD }
];

const SETTINGS_PAGE = {
  name: 'settings',
  group: 'system',
  icon: 'cog',
  description: 'Theme, AI models, token compression, embeddings, and safety.',
  title: 'Settings',
  inputs: {},
  mixture: null,
  toggles: {},
  cards: new Map(),
  activeTab: 'models',
  setup(view) {
    this.form = pgEl('div', 'pg-stack-list');
    this.vaultWarning = pgEl('div', 'pg-status sys-warn', SETTINGS_PLAINTEXT_WARNING);
    this.vaultWarning.setAttribute('role', 'status');
    this.vaultWarning.hidden = true;
    this.tabs = pgTabs(SETTINGS_TABS, tab => this.selectTab(tab));
    const headBar = pgEl('div', 'sm-tabs-bar');
    headBar.append(this.tabs.bar);
    this.form.append(this.vaultWarning, headBar);
    this.addModelFields();
    this.addThemeField();
    this.addExtraFields();
    this.addSandboxAndLocale();
    this.addToggles();
    this.addActions();
    this.tabs.select(this.activeTab);
    view.body.append(this.form);
  },
  selectTab(tab) {
    this.activeTab = tab;
    this.cards.forEach((card, def) => { card.hidden = def.tab !== tab; });
  },
  cardFor(definition) {
    if (this.cards.has(definition)) return this.cards.get(definition);
    const card = pgCard(definition.title, definition.description);
    this.cards.set(definition, card);
    this.form.append(card);
    return card;
  },
  makeField(field) {
    const input = pgEl('input', 'pg-input');
    input.type = field.secret ? 'password' : 'text';
    input.autocomplete = 'off';
    this.inputs[field.key] = input;
    return pgField(field.label, input, field.hint);
  },
  addModelFields() {
    const card = this.cardFor(SETTINGS_MODEL_CARD);
    const modelFields = SETTINGS_TEXT_FIELDS.slice(0, 4);
    const grid = pgEl('div', 'pg-grid');
    modelFields.forEach(f => grid.append(this.makeField(f)));
    card.append(grid);
    SETTINGS_PROVIDER.mount(card, this.inputs);
    SETTINGS_MODELS.mount(card, this.inputs);
  },
  addExtraFields() {
    let card = null;
    SETTINGS_TEXT_FIELDS.slice(4).forEach(field => {
      if (field.card) card = this.cardFor(field.card);
      card.append(this.makeField(field));
    });
  },
  addThemeField() {
    this.theme = pgEl('select', 'pg-input');
    this.theme.addEventListener('change', () => {
      if (typeof shellApplyTheme === 'function') shellApplyTheme(this.theme.value);
      send({ op: 'themeSet', theme: this.theme.value });
    });
    this.themeSwatches = pgEl('div', 'theme-swatches');
    this.cardFor(SETTINGS_APPEARANCE_CARD).append(
      pgField('Theme', this.theme, 'Choose the UI appearance for MochiAgent.'),
      this.themeSwatches
    );
  },
  addSandboxAndLocale() {
    this.sandbox = pgEl('select', 'pg-input');
    this.locale = pgEl('select', 'pg-input');
    const grid = pgEl('div', 'pg-grid');
    grid.append(
      pgField('Python sandbox mode', this.sandbox, 'How isolated agent-run Python code should be.'),
      pgField('Agent message language', this.locale, 'Language for backend status messages.')
    );
    this.cardFor(SETTINGS_AGENT_CARD).append(grid);
  },
  addToggles() {
    SETTINGS_TOGGLES.forEach(definition => {
      const toggle = pgToggle(definition.label, definition.hint);
      this.toggles[definition.key] = toggle.input;
      this.cardFor(definition.card).append(toggle.row);
    });
  },
  addActions() {
    const actions = pgEl('div', 'pg-actions sm-save-bar');
    actions.append(
      pgButton('Save', 'primary', () => send({ op: 'settingsSave', form: this.values() }), 'check'),
      pgButton('Test connection', 'secondary', () => send({ op: 'settingsTest', form: this.values() }), 'zap')
    );
    this.status = pgEl('div', 'pg-status');
    this.status.hidden = true;
    this.form.append(actions, this.status);
  },
  values() {
    const form = { sandboxMode: this.sandbox.value, locale: this.locale.value, theme: this.theme.value, ...SETTINGS_MODELS.values() };
    SETTINGS_TOGGLES.forEach(toggle => { form[toggle.key] = this.toggles[toggle.key].checked; });
    form.mixture = { ...this.mixture, enabled: form.mixtureEnabled };
    delete form.mixtureEnabled;
    SETTINGS_TEXT_FIELDS.forEach(field => { form[field.key] = this.inputs[field.key].value.trim(); });
    return form;
  },
  open() { send({ op: 'settingsPage' }); }
};

function settingsSelectFill(select, values, labels, current) {
  select.replaceChildren(...values.map(val => {
    const option = pgEl('option', '', (labels && labels[val]) || val);
    option.value = val;
    return option;
  }));
  select.value = String(current ?? '');
}

function settingsFill(settings) {
  SETTINGS_TEXT_FIELDS.forEach(field => {
    const input = SETTINGS_PAGE.inputs[field.key];
    if (!field.secret) { input.value = String(settings[field.key] ?? ''); return; }
    input.value = '';
    input.placeholder = settings[field.secret] ? SETTINGS_SAVED_PLACEHOLDER : SETTINGS_EMPTY_KEY_PLACEHOLDER;
  });
  SETTINGS_PROVIDER.fill(settings.providers);
  SETTINGS_MODELS.fill(settings);
  const themes = Array.isArray(settings.themes) ? settings.themes : Object.keys(SETTINGS_THEME_LABELS);
  settingsSelectFill(SETTINGS_PAGE.theme, themes, SETTINGS_THEME_LABELS, settings.theme ?? 'system');
  renderThemeSwatches(themes, SETTINGS_PAGE.theme.value);
  if (typeof shellApplyTheme === 'function') shellApplyTheme(SETTINGS_PAGE.theme.value);
  settingsSelectFill(SETTINGS_PAGE.sandbox, Array.isArray(settings.sandboxModes) ? settings.sandboxModes : [], null, settings.sandboxMode);
  settingsSelectFill(SETTINGS_PAGE.locale, Array.isArray(settings.locales) ? settings.locales : [], SETTINGS_LOCALE_LABELS, settings.locale ?? 'en');
  SETTINGS_PAGE.mixture = settings.mixture || { enabled: false, proposers: [], aggregator: '' };
  SETTINGS_TOGGLES.forEach(toggle => { SETTINGS_PAGE.toggles[toggle.key].checked = Boolean(settings[toggle.key]); });
  SETTINGS_PAGE.toggles.mixtureEnabled.checked = Boolean(SETTINGS_PAGE.mixture.enabled);
}

window.settingsRender = function (payload) {
  if (payload?.settings) settingsFill(payload.settings);
  SETTINGS_PAGE.vaultWarning.hidden = !payload?.plaintextSecrets;
  send({ op: 'agentModels' });
  window.settingsStatus({ ok: true, text: payload?.status ?? '' });
};

window.settingsStatus = function (payload) {
  const text = String(payload?.text ?? '');
  SETTINGS_PAGE.status.hidden = !text;
  SETTINGS_PAGE.status.textContent = text;
  SETTINGS_PAGE.status.classList.toggle('pg-error', payload?.ok === false);
  if (text) SETTINGS_PAGE.status.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
};

window.settingsModelsLoaded = function (payload) { SETTINGS_MODELS.onModelsLoaded(payload); };
pgRegister(SETTINGS_PAGE);

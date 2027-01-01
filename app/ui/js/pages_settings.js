const SETTINGS_TABS = [
  { id: 'models', labelKey: 'settings.tab.models', label: 'Models' },
  { id: 'appearance', labelKey: 'settings.tab.appearance', label: 'Appearance' },
  { id: 'agent', labelKey: 'settings.tab.agent', label: 'Agent' },
  { id: 'safety', labelKey: 'settings.tab.safety', label: 'Safety' },
  { id: 'extra', labelKey: 'settings.tab.extra', label: 'Embeddings & Voice' }
];
const SETTINGS_APPEARANCE_CARD = { tab: 'appearance', titleKey: 'settings.card.appearance.title', descKey: 'settings.card.appearance.desc' };
const SETTINGS_LANGUAGE_CARD = { tab: 'appearance', titleKey: 'settings.card.language.title', descKey: 'settings.card.language.desc' };
const SETTINGS_MODEL_CARD = { tab: 'models', titleKey: 'settings.card.models.title', descKey: 'settings.card.models.desc' };
const SETTINGS_EMBED_CARD = { tab: 'extra', titleKey: 'settings.card.embed.title', descKey: 'settings.card.embed.desc' };
const SETTINGS_AGENT_CARD = { tab: 'agent', titleKey: 'settings.card.agent.title', descKey: 'settings.card.agent.desc' };
const SETTINGS_SAFETY_CARD = { tab: 'safety', titleKey: 'settings.card.safety.title', descKey: 'settings.card.safety.desc' };
const SETTINGS_VOICE_CARD = { tab: 'extra', titleKey: 'settings.card.voice.title', descKey: 'settings.card.voice.desc' };
const SETTINGS_TOGGLES = [
  { key: 'contextCompress', labelKey: 'settings.toggle.contextCompress', hintKey: 'settings.toggle.contextCompress.hint', card: SETTINGS_AGENT_CARD },
  { key: 'mixtureEnabled', labelKey: 'settings.toggle.mixtureEnabled', hintKey: 'settings.toggle.mixtureEnabled.hint', card: SETTINGS_AGENT_CARD },
  { key: 'autoAllow', labelKey: 'settings.toggle.autoAllow', hintKey: 'settings.toggle.autoAllow.hint', card: SETTINGS_AGENT_CARD },
  { key: 'smartApproval', labelKey: 'settings.toggle.smartApproval', hintKey: 'settings.toggle.smartApproval.hint', card: SETTINGS_SAFETY_CARD },
  { key: 'mcpOsvCheck', labelKey: 'settings.toggle.mcpOsvCheck', hintKey: 'settings.toggle.mcpOsvCheck.hint', card: SETTINGS_SAFETY_CARD },
  { key: 'memoryWriteApproval', labelKey: 'settings.toggle.memoryWriteApproval', hintKey: 'settings.toggle.memoryWriteApproval.hint', card: SETTINGS_SAFETY_CARD },
  { key: 'skillWriteApproval', labelKey: 'settings.toggle.skillWriteApproval', hintKey: 'settings.toggle.skillWriteApproval.hint', card: SETTINGS_SAFETY_CARD },
  { key: 'voiceNarration', labelKey: 'settings.toggle.voiceNarration', hintKey: 'settings.toggle.voiceNarration.hint', card: SETTINGS_VOICE_CARD }
];
const SETTINGS_TEXT_FIELDS = [
  { key: 'label', labelKey: 'settings.field.label', hintKey: 'settings.field.label.hint', card: SETTINGS_MODEL_CARD },
  { key: 'baseUrl', labelKey: 'settings.field.baseUrl', hintKey: 'settings.field.baseUrl.hint' },
  { key: 'model', labelKey: 'settings.field.model', hintKey: 'settings.field.model.hint' },
  { key: 'apiKey', labelKey: 'settings.field.apiKey', secret: 'apiKeySaved', hintKey: 'settings.field.apiKey.hint' },
  { key: 'embedBase', labelKey: 'settings.field.embedBase', card: SETTINGS_EMBED_CARD },
  { key: 'embedModel', labelKey: 'settings.field.embedModel' },
  { key: 'embedApiKey', labelKey: 'settings.field.embedApiKey', secret: 'embedApiKeySaved' },
  { key: 'whisperModel', labelKey: 'settings.field.whisperModel', hintKey: 'settings.field.whisperModel.hint', card: SETTINGS_VOICE_CARD }
];

function settingsTr(key, fallback) {
  return typeof t === 'function' ? t(key) : (fallback || key);
}

const SETTINGS_PAGE = {
  name: 'settings',
  group: 'system',
  icon: 'cog',
  description: 'Theme, language, AI models, token compression, embeddings, and safety.',
  title: 'Settings',
  inputs: {},
  fieldNodes: {},
  toggleNodes: {},
  mixture: null,
  toggles: {},
  cards: new Map(),
  activeTab: 'models',
  secretSaved: {},
  themesList: [],
  localesList: [],
  setup(view) {
    this.form = pgEl('div', 'pg-stack-list');
    this.vaultWarning = pgEl('div', 'pg-status sys-warn', settingsTr('settings.warning.plaintext'));
    this.vaultWarning.setAttribute('role', 'status');
    this.vaultWarning.hidden = true;
    const tabItems = SETTINGS_TABS.map(item => ({ id: item.id, label: settingsTr(item.labelKey, item.label) }));
    this.tabs = pgTabs(tabItems, tab => this.selectTab(tab));
    const headBar = pgEl('div', 'sm-tabs-bar');
    headBar.append(this.tabs.bar);
    this.form.append(this.vaultWarning, headBar);
    this.addModelFields();
    this.addThemeField();
    this.addLanguageField();
    this.addExtraFields();
    this.addSandboxField();
    this.addToggles();
    this.addActions();
    this.tabs.select(this.activeTab);
    view.body.append(this.form);
    if (typeof i18nOnChange === 'function') i18nOnChange(() => this.applyLocale());
  },
  selectTab(tab) {
    this.activeTab = tab;
    this.cards.forEach((card, def) => { card.hidden = def.tab !== tab; });
  },
  cardFor(definition) {
    if (this.cards.has(definition)) return this.cards.get(definition);
    const card = pgCard(settingsTr(definition.titleKey), settingsTr(definition.descKey));
    this.cards.set(definition, card);
    this.form.append(card);
    return card;
  },
  makeField(field) {
    const input = pgEl('input', 'pg-input');
    input.type = field.secret ? 'password' : 'text';
    input.autocomplete = 'off';
    this.inputs[field.key] = input;
    const wrap = pgField(settingsTr(field.labelKey), input, field.hintKey ? settingsTr(field.hintKey) : '');
    this.fieldNodes[field.key] = { wrap, def: field };
    return wrap;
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
    this.themeFieldWrap = pgField(settingsTr('settings.theme.label'), this.theme, settingsTr('settings.theme.hint'));
    this.cardFor(SETTINGS_APPEARANCE_CARD).append(this.themeFieldWrap, this.themeSwatches);
  },
  addLanguageField() {
    this.locale = pgEl('select', 'pg-input');
    this.locale.addEventListener('change', () => this.chooseLocale(this.locale.value));
    this.localeGrid = pgEl('div', 'locale-grid');
    this.localeFieldWrap = pgField(settingsTr('settings.lang.label'), this.locale, settingsTr('settings.lang.hint'));
    this.cardFor(SETTINGS_LANGUAGE_CARD).append(this.localeFieldWrap, this.localeGrid);
    const fallback = typeof I18N_LOCALES !== 'undefined' ? I18N_LOCALES.map(l => l.code) : ['en', 'id'];
    this.fillLocales(fallback, typeof i18nGetLocale === 'function' ? i18nGetLocale() : 'en');
  },
  chooseLocale(code) {
    const norm = typeof i18nNormalize === 'function' ? i18nNormalize(code) : code;
    if (typeof i18nApplyLocale === 'function') i18nApplyLocale(norm);
    send({ op: 'localeSet', locale: norm });
    const meta = typeof i18nMeta === 'function' ? i18nMeta(norm) : { label: norm };
    window.settingsStatus({ ok: true, text: settingsTr('settings.lang.applied').replaceAll('{lang}', meta.label) });
  },
  fillLocales(codes, current) {
    this.localesList = Array.isArray(codes) && codes.length ? codes : (typeof I18N_LOCALES !== 'undefined' ? I18N_LOCALES.map(l => l.code) : ['en', 'id']);
    const labels = typeof i18nLabelsMap === 'function' ? i18nLabelsMap() : { en: 'English', id: 'Bahasa Indonesia' };
    settingsSelectFill(this.locale, this.localesList, labels, current);
    this.renderLocaleCards(this.localesList, this.locale.value);
  },
  renderLocaleCards(codes, active) {
    if (!this.localeGrid) return;
    this.localeGrid.replaceChildren(...codes.map(code => {
      const meta = (typeof i18nMeta === 'function' ? i18nMeta(code) : null) || { code, label: code, englishName: code, badge: code.toUpperCase(), dir: 'ltr' };
      const btn = pgEl('button', 'locale-card' + (code === active ? ' on' : ''));
      btn.type = 'button';
      btn.dataset.localeCode = code;
      const badge = pgEl('span', 'locale-badge', meta.badge);
      const text = pgEl('span', 'locale-meta');
      text.append(pgEl('strong', 'locale-name', meta.label), pgEl('small', 'locale-sub', meta.englishName));
      btn.append(badge, text);
      if (meta.dir === 'rtl') btn.append(pgEl('span', 'locale-rtl-tag', settingsTr('settings.lang.rtlBadge', 'RTL')));
      btn.onclick = () => this.chooseLocale(code);
      return btn;
    }));
  },
  syncLocaleCards(code) {
    if (this.locale && this.locale.value !== code) this.locale.value = code;
    if (!this.localeGrid) return;
    this.localeGrid.querySelectorAll('.locale-card').forEach(btn => {
      btn.classList.toggle('on', btn.dataset.localeCode === code);
    });
  },
  addSandboxField() {
    this.sandbox = pgEl('select', 'pg-input');
    this.sandboxFieldWrap = pgField(settingsTr('settings.sandbox.label'), this.sandbox, settingsTr('settings.sandbox.hint'));
    this.cardFor(SETTINGS_AGENT_CARD).append(this.sandboxFieldWrap);
  },
  addToggles() {
    SETTINGS_TOGGLES.forEach(definition => {
      const toggle = pgToggle(settingsTr(definition.labelKey), settingsTr(definition.hintKey));
      this.toggles[definition.key] = toggle.input;
      this.toggleNodes[definition.key] = { row: toggle.row, def: definition };
      this.cardFor(definition.card).append(toggle.row);
    });
  },
  addActions() {
    const actions = pgEl('div', 'pg-actions sm-save-bar');
    this.saveBtn = pgButton(settingsTr('settings.action.save'), 'primary', () => send({ op: 'settingsSave', form: this.values() }), 'check');
    this.testBtn = pgButton(settingsTr('settings.action.test'), 'secondary', () => send({ op: 'settingsTest', form: this.values() }), 'zap');
    actions.append(this.saveBtn, this.testBtn);
    this.status = pgEl('div', 'pg-status');
    this.status.hidden = true;
    this.form.append(actions, this.status);
  },
  setFieldText(wrap, labelText, hintText) {
    if (!wrap) return;
    const lbl = wrap.querySelector('.pg-label');
    const hint = wrap.querySelector('.pg-hint');
    if (lbl) lbl.textContent = labelText;
    if (hint && hintText !== undefined) hint.textContent = hintText;
  },
  applyLocale() {
    if (this.vaultWarning) this.vaultWarning.textContent = settingsTr('settings.warning.plaintext');
    if (this.tabs?.bar) {
      const buttons = this.tabs.bar.querySelectorAll('.pg-tab');
      SETTINGS_TABS.forEach((def, idx) => {
        if (buttons[idx]) buttons[idx].textContent = settingsTr(def.labelKey, def.label);
      });
    }
    this.cards.forEach((card, def) => {
      const title = card.querySelector('.pg-card-title');
      const desc = card.querySelector('.pg-card-desc');
      if (title) title.textContent = settingsTr(def.titleKey);
      if (desc) desc.textContent = settingsTr(def.descKey);
    });
    Object.values(this.fieldNodes).forEach(({ wrap, def }) => {
      this.setFieldText(wrap, settingsTr(def.labelKey), def.hintKey ? settingsTr(def.hintKey) : '');
      if (def.secret) {
        const input = this.inputs[def.key];
        if (input) input.placeholder = settingsTr(this.secretSaved[def.secret] ? 'settings.placeholder.saved' : 'settings.placeholder.notSet');
      }
    });
    Object.values(this.toggleNodes).forEach(({ row, def }) => {
      this.setFieldText(row, settingsTr(def.labelKey), settingsTr(def.hintKey));
    });
    this.setFieldText(this.themeFieldWrap, settingsTr('settings.theme.label'), settingsTr('settings.theme.hint'));
    this.setFieldText(this.localeFieldWrap, settingsTr('settings.lang.label'), settingsTr('settings.lang.hint'));
    this.setFieldText(this.sandboxFieldWrap, settingsTr('settings.sandbox.label'), settingsTr('settings.sandbox.hint'));
    if (this.saveBtn) {
      const span = this.saveBtn.querySelector('span:last-child') || this.saveBtn;
      span.textContent = settingsTr('settings.action.save');
    }
    if (this.testBtn) {
      const span = this.testBtn.querySelector('span:last-child') || this.testBtn;
      span.textContent = settingsTr('settings.action.test');
    }
    const themes = this.themesList.length ? this.themesList : Object.keys(SETTINGS_THEME_LABELS);
    const activeTheme = this.theme?.value || 'system';
    settingsSelectFill(this.theme, themes, settingsThemeLabels(), activeTheme);
    renderThemeSwatches(themes, activeTheme);
    this.syncLocaleCards(typeof i18nGetLocale === 'function' ? i18nGetLocale() : this.locale.value);
    this.localeGrid?.querySelectorAll('.locale-rtl-tag').forEach(tag => { tag.textContent = settingsTr('settings.lang.rtlBadge', 'RTL'); });
    if (typeof SETTINGS_PROVIDER.applyLocale === 'function') SETTINGS_PROVIDER.applyLocale();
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
    SETTINGS_PAGE.secretSaved[field.secret] = Boolean(settings[field.secret]);
    input.value = '';
    input.placeholder = settingsTr(settings[field.secret] ? 'settings.placeholder.saved' : 'settings.placeholder.notSet');
  });
  SETTINGS_PROVIDER.fill(settings.providers);
  SETTINGS_MODELS.fill(settings);
  const themes = Array.isArray(settings.themes) ? settings.themes : Object.keys(SETTINGS_THEME_LABELS);
  SETTINGS_PAGE.themesList = themes;
  settingsSelectFill(SETTINGS_PAGE.theme, themes, settingsThemeLabels(), settings.theme ?? 'system');
  renderThemeSwatches(themes, SETTINGS_PAGE.theme.value);
  if (typeof shellApplyTheme === 'function') shellApplyTheme(SETTINGS_PAGE.theme.value);
  settingsSelectFill(SETTINGS_PAGE.sandbox, Array.isArray(settings.sandboxModes) ? settings.sandboxModes : [], null, settings.sandboxMode);
  const localeCode = settings.locale ?? (typeof i18nGetLocale === 'function' ? i18nGetLocale() : 'en');
  SETTINGS_PAGE.fillLocales(settings.locales, localeCode);
  if (typeof i18nApplyLocale === 'function' && localeCode !== i18nGetLocale()) i18nApplyLocale(localeCode);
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

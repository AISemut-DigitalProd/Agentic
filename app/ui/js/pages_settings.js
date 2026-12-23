const SETTINGS_SAVED_PLACEHOLDER = 'tersimpan — ketik untuk mengganti';
const SETTINGS_EMPTY_KEY_PLACEHOLDER = 'belum ada';
const SETTINGS_AGENT_SECTION = 'Agen';
const SETTINGS_SAFETY_SECTION = 'Keamanan';
const SETTINGS_TOGGLES = [
  { key: 'autoAllow', label: 'Izinkan otomatis tanpa bertanya', section: SETTINGS_AGENT_SECTION },
  { key: 'smartApproval', label: 'Persetujuan pintar', section: SETTINGS_SAFETY_SECTION },
  { key: 'mcpOsvCheck', label: 'Cek malware server MCP', section: SETTINGS_SAFETY_SECTION },
  { key: 'memoryWriteApproval', label: 'Setujui tulisan memori', section: SETTINGS_SAFETY_SECTION },
  { key: 'skillWriteApproval', label: 'Setujui tulisan skill', section: SETTINGS_SAFETY_SECTION }
];
const SETTINGS_TEXT_FIELDS = [
  { key: 'label', label: 'Nama model', section: 'Model utama' },
  { key: 'baseUrl', label: 'URL model' },
  { key: 'model', label: 'ID model' },
  { key: 'apiKey', label: 'API key', secret: 'apiKeySaved' },
  { key: 'embedBase', label: 'URL embeddings', section: 'Embeddings' },
  { key: 'embedModel', label: 'Model embeddings' },
  { key: 'embedApiKey', label: 'API key embeddings', secret: 'embedApiKeySaved' }
];

const SETTINGS_PAGE = {
  name: 'settings',
  group: 'system',
  icon: 'cog',
  description: 'Model AI, embeddings, sandbox, dan keamanan.',
  title: 'Pengaturan',
  inputs: {},
  toggles: {},
  setup(view) {
    this.form = pgEl('div', 'pg-stack-list');
    let card = null;
    SETTINGS_TEXT_FIELDS.forEach(field => {
      if (field.section) card = this.addCard(field.section);
      this.addTextField(card, field);
    });
    this.addAgentCard();
    this.addSafetyCard();
    this.addActions();
    view.body.append(this.form);
  },
  addCard(title) {
    const card = pgCard(title);
    this.form.append(card);
    return card;
  },
  addAgentCard() {
    const card = this.addCard(SETTINGS_AGENT_SECTION);
    this.sandbox = pgEl('select', 'pg-input');
    card.append(pgField('Mode sandbox Python', this.sandbox));
    this.addToggles(card, SETTINGS_AGENT_SECTION);
  },
  addSafetyCard() {
    this.addToggles(this.addCard(SETTINGS_SAFETY_SECTION), SETTINGS_SAFETY_SECTION);
  },
  addToggles(card, section) {
    SETTINGS_TOGGLES.filter(toggle => toggle.section === section).forEach(toggle => {
      const input = pgEl('input', 'pg-switch');
      input.type = 'checkbox';
      this.toggles[toggle.key] = input;
      const row = pgEl('label', 'pg-toggle');
      row.append(pgEl('span', 'pg-label', toggle.label), input);
      card.append(row);
    });
  },
  addActions() {
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Simpan', 'primary', () => send({ op: 'settingsSave', form: this.values() })),
      pgButton('Tes koneksi', 'secondary', () => send({ op: 'settingsTest', form: this.values() }))
    );
    this.status = pgEl('div', 'pg-status');
    this.status.hidden = true;
    this.form.append(actions, this.status);
  },
  addTextField(card, field) {
    const input = pgEl('input', 'pg-input');
    input.type = field.secret ? 'password' : 'text';
    input.autocomplete = 'off';
    this.inputs[field.key] = input;
    card.append(pgField(field.label, input));
  },
  values() {
    const form = { sandboxMode: this.sandbox.value };
    SETTINGS_TOGGLES.forEach(toggle => { form[toggle.key] = this.toggles[toggle.key].checked; });
    SETTINGS_TEXT_FIELDS.forEach(field => { form[field.key] = this.inputs[field.key].value.trim(); });
    return form;
  },
  open() { send({ op: 'settingsPage' }); }
};

function settingsFill(settings) {
  SETTINGS_TEXT_FIELDS.forEach(field => {
    const input = SETTINGS_PAGE.inputs[field.key];
    if (!field.secret) {
      input.value = String(settings[field.key] ?? '');
      return;
    }
    input.value = '';
    input.placeholder = settings[field.secret] ? SETTINGS_SAVED_PLACEHOLDER : SETTINGS_EMPTY_KEY_PLACEHOLDER;
  });
  const modes = Array.isArray(settings.sandboxModes) ? settings.sandboxModes : [];
  SETTINGS_PAGE.sandbox.replaceChildren(...modes.map(mode => {
    const option = pgEl('option', '', mode);
    option.value = mode;
    return option;
  }));
  SETTINGS_PAGE.sandbox.value = String(settings.sandboxMode ?? '');
  SETTINGS_TOGGLES.forEach(toggle => { SETTINGS_PAGE.toggles[toggle.key].checked = Boolean(settings[toggle.key]); });
}

window.settingsRender = function (payload) {
  if (payload?.settings) settingsFill(payload.settings);
  send({ op: 'agentModels' });
  window.settingsStatus({ ok: true, text: payload?.status ?? '' });
};

window.settingsStatus = function (payload) {
  const text = String(payload?.text ?? '');
  SETTINGS_PAGE.status.hidden = !text;
  SETTINGS_PAGE.status.textContent = text;
  SETTINGS_PAGE.status.classList.toggle('pg-error', payload?.ok === false);
};

pgRegister(SETTINGS_PAGE);

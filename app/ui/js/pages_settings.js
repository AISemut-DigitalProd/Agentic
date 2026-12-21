const SETTINGS_SAVED_PLACEHOLDER = 'tersimpan — ketik untuk mengganti';
const SETTINGS_EMPTY_KEY_PLACEHOLDER = 'belum ada';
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
  title: 'Pengaturan',
  inputs: {},
  setup(view) {
    this.form = pgEl('div', 'pg-form');
    SETTINGS_TEXT_FIELDS.forEach(field => this.addTextField(field));
    this.form.append(pgEl('div', 'pg-section', 'Agen'));
    this.sandbox = pgEl('select', 'dl-search pg-input');
    this.form.append(settingsRow('Mode sandbox Python', this.sandbox));
    this.autoAllow = pgEl('input');
    this.autoAllow.type = 'checkbox';
    this.form.append(settingsRow('Izinkan otomatis tanpa bertanya', this.autoAllow));
    const actions = pgEl('div', 'pg-tabs');
    const save = pgEl('button', 'hbtn', 'Simpan');
    save.onclick = () => send({ op: 'settingsSave', form: this.values() });
    const test = pgEl('button', 'hbtn', 'Tes koneksi');
    test.onclick = () => send({ op: 'settingsTest', form: this.values() });
    actions.append(save, test);
    this.status = pgEl('div', 'pg-status');
    this.status.hidden = true;
    this.form.append(actions, this.status);
    view.body.append(this.form);
  },
  addTextField(field) {
    if (field.section) this.form.append(pgEl('div', 'pg-section', field.section));
    const input = pgEl('input', 'dl-search pg-input');
    input.type = field.secret ? 'password' : 'text';
    input.autocomplete = 'off';
    this.inputs[field.key] = input;
    this.form.append(settingsRow(field.label, input));
  },
  values() {
    const form = { sandboxMode: this.sandbox.value, autoAllow: this.autoAllow.checked };
    SETTINGS_TEXT_FIELDS.forEach(field => { form[field.key] = this.inputs[field.key].value.trim(); });
    return form;
  },
  open() { send({ op: 'settingsPage' }); }
};

function settingsRow(label, control) {
  const row = pgEl('label', 'pg-field');
  row.append(pgEl('span', 'pg-meta', label), control);
  return row;
}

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
  SETTINGS_PAGE.autoAllow.checked = Boolean(settings.autoAllow);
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

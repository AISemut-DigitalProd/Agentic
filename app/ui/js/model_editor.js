const MODEL_PROBE_EVENT = 'modelProbe';
const MODEL_TEST_KIND = 'test';
const MODEL_EDITOR_ADD_TITLE = 'Tambah model';
const MODEL_EDITOR_EDIT_TITLE = 'Ubah model';
const MODEL_EDITOR_DESCRIPTION = 'Pilih penyedia, tempel API key, lalu pilih model.';
const MODEL_EDITOR_KEY_SAVED = 'tersimpan — ketik untuk mengganti';
const MODEL_EDITOR_KEY_EMPTY = 'sk-…';
const MODEL_EDITOR_TESTING = 'Menguji koneksi…';
const MODEL_EDITOR_SAVING = 'Menyimpan dan memuat ulang model…';

const MODEL_EDITOR = {
  card: null,
  inputs: {},
  row: null,
  testRequest: 0,
  build(onSave) {
    this.onSave = onSave;
    this.card = pgCard(MODEL_EDITOR_ADD_TITLE, MODEL_EDITOR_DESCRIPTION);
    this.card.classList.add('model-editor');
    this.card.hidden = true;
    this.title = this.card.querySelector('.pg-card-title');
    this.inputs = {
      provider: pgEl('select', 'pg-input'),
      apiKey: this.textInput('password'),
      modelList: pgEl('select', 'pg-input'),
      model: this.textInput('text', 'contoh: glm-4.6'),
      baseUrl: this.textInput('text', 'https://…/v1'),
      label: this.textInput('text')
    };
    const providerField = pgField('Penyedia', this.inputs.provider, MODEL_PROVIDER_CUSTOM_HINT);
    const modelField = pgField('ID model', this.inputs.model, MODEL_LIST_NEEDS_KEY);
    this.card.append(
      providerField,
      pgField('URL API', this.inputs.baseUrl, 'Alamat API yang kompatibel dengan OpenAI.'),
      pgField('API key', this.inputs.apiKey, 'Disimpan aman di keyring.'),
      pgField('Model', this.inputs.modelList),
      modelField,
      pgField('Nama tampilan', this.inputs.label, 'Opsional. Kosongkan untuk memakai ID model.'),
      this.buildActions()
    );
    MODEL_PROVIDER.mount(this.inputs, providerField.querySelector('.pg-hint'));
    MODEL_LIST.mount(this.inputs, modelField.querySelector('.pg-hint'));
    this.inputs.model.addEventListener('input', () => { this.inputs.label.placeholder = this.inputs.model.value.trim(); });
    this.inputs.modelList.addEventListener('change', () => { this.inputs.label.placeholder = this.inputs.model.value.trim(); });
    pgListen(MODEL_PROBE_EVENT, payload => {
      if (payload?.kind === MODEL_TEST_KIND && payload.request === this.testRequest) this.showStatus(payload.ok !== false, payload.text || payload.error);
    });
    return this.card;
  },
  textInput(type, placeholder) {
    const input = pgInput(type, placeholder);
    input.autocomplete = 'off';
    input.spellcheck = false;
    return input;
  },
  buildActions() {
    const wrap = pgEl('div', 'pg-stack-list');
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Simpan', 'primary', () => this.save(), 'check'),
      pgButton('Tes koneksi', 'secondary', () => this.test(), 'zap'),
      pgButton('Batal', 'ghost', () => this.close())
    );
    this.status = pgEl('div', 'pg-status');
    this.status.hidden = true;
    wrap.append(actions, this.status);
    return wrap;
  },
  open(row, providers) {
    this.row = row || null;
    MODEL_PROVIDER.fill(providers);
    this.title.textContent = row ? MODEL_EDITOR_EDIT_TITLE : MODEL_EDITOR_ADD_TITLE;
    const fallback = MODEL_PROVIDER.firstHosted();
    this.inputs.baseUrl.value = row ? row.baseUrl : (fallback?.baseUrl || '');
    this.inputs.model.value = row ? row.model : '';
    this.inputs.label.value = row && row.label !== row.model ? row.label : '';
    this.inputs.label.placeholder = this.inputs.model.value;
    this.inputs.apiKey.value = '';
    this.inputs.apiKey.placeholder = row?.keySaved ? MODEL_EDITOR_KEY_SAVED : MODEL_EDITOR_KEY_EMPTY;
    this.status.hidden = true;
    this.card.hidden = false;
    MODEL_PROVIDER.sync();
    MODEL_LIST.reset(row);
    this.card.scrollIntoView({ block: 'start', behavior: 'smooth' });
    (row ? this.inputs.model : this.inputs.apiKey).focus();
  },
  close() {
    this.card.hidden = true;
    this.row = null;
  },
  isOpen() {
    return Boolean(this.card && !this.card.hidden);
  },
  entry() {
    return {
      original: this.row?.label || '',
      label: this.inputs.label.value.trim(),
      baseUrl: this.inputs.baseUrl.value.trim(),
      model: this.inputs.model.value.trim(),
      apiKey: this.inputs.apiKey.value.trim()
    };
  },
  save() {
    this.showStatus(true, MODEL_EDITOR_SAVING);
    this.onSave(this.entry());
  },
  test() {
    this.testRequest += 1;
    this.showStatus(true, MODEL_EDITOR_TESTING);
    send({ op: 'modelTest', entry: this.entry(), request: this.testRequest });
  },
  showStatus(ok, text) {
    this.status.hidden = !text;
    this.status.textContent = String(text || '');
    this.status.classList.toggle('pg-error', !ok);
  }
};

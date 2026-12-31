const SETTINGS_SAVED_PLACEHOLDER = 'tersimpan — ketik untuk mengganti';
const SETTINGS_EMPTY_KEY_PLACEHOLDER = 'belum ada';
const SETTINGS_PLAINTEXT_WARNING = 'Keyring sistem tidak tersedia, jadi API key tersimpan sebagai teks biasa di folder data aplikasi (hanya bisa dibaca akun Anda). Pasang dan buka keyring, misalnya GNOME Keyring atau KWallet, lalu simpan ulang agar key dipindah ke sana.';
const SETTINGS_MODEL_CARD = { title: 'Model AI', description: 'Model yang menjalankan agent.' };
const SETTINGS_EMBED_CARD = { title: 'Embeddings', description: 'Dipakai untuk pencarian memori yang cerdas.', advanced: true };
const SETTINGS_EXECUTION_CARD = { title: 'Eksekusi', description: 'Isolasi kode dan gabungan beberapa model.', advanced: true };
const SETTINGS_ADVANCED_LABEL = 'Lanjutan';
const SETTINGS_NO_MODEL_TEXT = 'Belum ada model. Tambahkan penyedia dan API key dulu.';
const SETTINGS_AGENT_CARD = { title: 'Agen', description: 'Cara agent bekerja di komputer Anda.' };
const SETTINGS_SAFETY_CARD = { title: 'Keamanan', description: 'Lapisan pengaman sebelum agent bertindak.' };
const SETTINGS_VOICE_CARD = { title: 'Suara', description: 'Menyalin suara menjadi teks dan narasi aksi agent.' };
const SETTINGS_LOCALE_LABELS = { id: 'Bahasa Indonesia', en: 'English' };
const SETTINGS_TOGGLES = [
  { key: 'mixtureEnabled', label: 'Mixture of Agents', hint: 'Beberapa model menjawab bersamaan lalu digabung. Lebih teliti, lebih mahal.', card: SETTINGS_EXECUTION_CARD },
  { key: 'autoAllow', label: 'Izinkan otomatis tanpa bertanya', hint: 'Agent langsung bertindak tanpa meminta persetujuan. Pakai dengan hati-hati.', card: SETTINGS_AGENT_CARD },
  { key: 'smartApproval', label: 'Persetujuan pintar', hint: 'AI membantu menilai aksi berisiko sebelum menanyakan Anda.', card: SETTINGS_SAFETY_CARD },
  { key: 'mcpOsvCheck', label: 'Cek malware server MCP', hint: 'Periksa paket server MCP terhadap database kerentanan.', card: SETTINGS_SAFETY_CARD },
  { key: 'memoryWriteApproval', label: 'Setujui tulisan memori', hint: 'Memori baru menunggu persetujuan Anda.', card: SETTINGS_SAFETY_CARD },
  { key: 'skillWriteApproval', label: 'Setujui tulisan skill', hint: 'Skill baru menunggu persetujuan Anda.', card: SETTINGS_SAFETY_CARD },
  { key: 'voiceNarration', label: 'Narasi suara', hint: 'Agent menyebutkan aksinya dengan suara. Langsung berlaku, tanpa memuat ulang model.', card: SETTINGS_VOICE_CARD }
];
const SETTINGS_TEXT_FIELDS = [
  { key: 'embedBase', label: 'URL embeddings', card: SETTINGS_EMBED_CARD },
  { key: 'embedModel', label: 'Model embeddings' },
  { key: 'embedApiKey', label: 'API key embeddings', secret: 'embedApiKeySaved' },
  { key: 'whisperModel', label: 'Model Whisper', hint: 'Lokasi berkas model ggml whisper.cpp untuk menyalin suara. Variabel AGENTIC_WHISPER_MODEL tetap menimpa isian ini.', card: SETTINGS_VOICE_CARD }
];

const SETTINGS_PAGE = {
  name: 'settings',
  group: 'system',
  icon: 'cog',
  description: 'Cara agent bekerja, keamanan, suara, dan opsi lanjutan.',
  title: 'Pengaturan',
  inputs: {},
  mixture: null,
  toggles: {},
  cards: new Map(),
  setup(view) {
    this.form = pgEl('div', 'pg-stack-list');
    this.vaultWarning = pgEl('div', 'pg-status sys-warn', SETTINGS_PLAINTEXT_WARNING);
    this.vaultWarning.setAttribute('role', 'status');
    this.vaultWarning.hidden = true;
    this.form.append(this.vaultWarning, this.buildModelSummary());
    this.advanced = pgEl('details', 'pg-advanced');
    this.advanced.append(pgEl('summary', '', SETTINGS_ADVANCED_LABEL), pgEl('div', 'pg-stack-list'));
    [SETTINGS_AGENT_CARD, SETTINGS_SAFETY_CARD, SETTINGS_VOICE_CARD].forEach(definition => this.cardFor(definition));
    let card = null;
    SETTINGS_TEXT_FIELDS.forEach(field => {
      if (field.card) card = this.cardFor(field.card);
      this.addTextField(card, field);
    });
    SETTINGS_CURATOR.setup(this.cardFor(SETTINGS_CURATOR_CARD));
    this.addSandboxField();
    this.addLocaleField();
    this.addToggles();
    this.form.append(this.advanced);
    this.addActions();
    view.body.append(this.form);
  },
  buildModelSummary() {
    const card = pgCard(SETTINGS_MODEL_CARD.title, SETTINGS_MODEL_CARD.description);
    this.modelSummary = pgEl('div', 'pg-status');
    const actions = pgEl('div', 'pg-actions');
    actions.append(pgButton('Kelola model', 'secondary', () => pgOpen(MODELS_PAGE), 'cpu'));
    card.append(this.modelSummary, actions);
    return card;
  },
  showModelSummary(settings) {
    const configured = Boolean(String(settings.baseUrl ?? '').trim());
    if (!configured) {
      this.modelSummary.textContent = SETTINGS_NO_MODEL_TEXT;
      return;
    }
    const name = String(settings.label || settings.model || '');
    this.modelSummary.textContent = 'Utama: ' + name + (settings.model && settings.model !== name ? ' (' + settings.model + ')' : '');
  },
  cardFor(definition) {
    if (this.cards.has(definition)) return this.cards.get(definition);
    const card = pgCard(definition.title, definition.description);
    this.cards.set(definition, card);
    if (definition.advanced) this.advanced.lastChild.append(card);
    else this.form.append(card);
    return card;
  },
  addSandboxField() {
    this.sandbox = pgEl('select', 'pg-input');
    this.cardFor(SETTINGS_EXECUTION_CARD).append(pgField('Mode sandbox Python', this.sandbox, 'Seberapa terisolasi kode Python yang dijalankan agent.'));
  },
  addLocaleField() {
    this.locale = pgEl('select', 'pg-input');
    this.cardFor(SETTINGS_AGENT_CARD).append(pgField('Bahasa', this.locale, 'Bahasa antarmuka dan pesan status agent. Variabel AGENTIC_LOCALE tetap menimpa pilihan ini.'));
  },
  addToggles() {
    SETTINGS_TOGGLES.forEach(definition => {
      const toggle = pgToggle(definition.label, definition.hint);
      this.toggles[definition.key] = toggle.input;
      this.cardFor(definition.card).append(toggle.row);
    });
  },
  addActions() {
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Simpan', 'primary', () => send({ op: 'settingsSave', form: this.values() }), 'check')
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
    card.append(pgField(field.label, input, field.hint));
  },
  values() {
    const form = { sandboxMode: this.sandbox.value, locale: this.locale.value };
    SETTINGS_TOGGLES.forEach(toggle => { form[toggle.key] = this.toggles[toggle.key].checked; });
    form.mixture = { ...this.mixture, enabled: form.mixtureEnabled };
    delete form.mixtureEnabled;
    SETTINGS_TEXT_FIELDS.forEach(field => { form[field.key] = this.inputs[field.key].value.trim(); });
    return form;
  },
  open() {
    send({ op: 'settingsPage' });
    send({ op: 'curatorStatus' });
  }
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
  SETTINGS_PAGE.showModelSummary(settings);
  const modes = Array.isArray(settings.sandboxModes) ? settings.sandboxModes : [];
  SETTINGS_PAGE.sandbox.replaceChildren(...modes.map(mode => {
    const option = pgEl('option', '', mode);
    option.value = mode;
    return option;
  }));
  SETTINGS_PAGE.sandbox.value = String(settings.sandboxMode ?? '');
  const locales = Array.isArray(settings.locales) ? settings.locales : [];
  SETTINGS_PAGE.locale.replaceChildren(...locales.map(code => {
    const option = pgEl('option', '', SETTINGS_LOCALE_LABELS[code] || code);
    option.value = code;
    return option;
  }));
  SETTINGS_PAGE.locale.value = String(settings.locale ?? '');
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

pgRegister(SETTINGS_PAGE);

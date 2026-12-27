const LLM_KEY_STATES = {
  ready: { label: 'Siap', tone: 'ok' },
  cooling_down: { label: 'Jeda', tone: 'warn' },
  exhausted: { label: 'Kuota habis', tone: 'danger' },
  rejected: { label: 'Ditolak', tone: 'danger' }
};
const LLM_PRIMARY_REFERENCE = 'primary';
const LLM_PERCENT_ROUNDING = 100;
const LLM_SAVING_NEEDS_MODEL = 'Pilih model lokal atau model murah dulu.';
const LLM_SAVING_SAVED = 'Mode hemat disimpan.';
const LLM_EMPTY_KEY_MESSAGE = 'Tempel kunci API cadangan dulu.';
const LLM_SAVING_NEEDS_SECOND_MODEL = 'Pilihan di atas diambil dari model terdaftar. Daftarkan model lokal atau murah di Pengaturan agar bisa dipilih.';

const LLM_PAGE = {
  name: 'llm',
  group: 'system',
  icon: 'cpu',
  title: 'Model AI',
  description: 'Kunci API cadangan yang bergilir otomatis, mode hemat, dan katalog model.',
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
    const card = pgCard('Mode hemat', 'Tugas ringan dialihkan ke model lokal atau murah, tugas berat tetap ke model utama.');
    this.savingToggle = pgToggle('Aktifkan mode hemat', 'Hemat biaya dan kuota tanpa mengorbankan tugas penting.');
    this.localModel = pgEl('select', 'pg-input');
    this.cheapModel = pgEl('select', 'pg-input');
    const grid = pgEl('div', 'pg-grid');
    grid.append(pgField('Model lokal', this.localModel, 'Untuk tugas sangat ringan.'), pgField('Model murah', this.cheapModel, 'Untuk tugas sedang.'));
    const save = pgButton('Simpan mode hemat', 'primary', () => this.saveSaving(), 'check');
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
      this.keys.replaceChildren(pgEmpty('Belum ada model', 'Atur model utama dulu di Pengaturan.', 'cpu'));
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
      pgStat('Tugas sesi ini', String(report.total_tasks || 0)),
      pgStat('Ke model lokal/murah', String((report.local_tasks || 0) + (report.cheap_tasks || 0))),
      pgStat('Hemat', Math.round((report.saved_percent || 0) * LLM_PERCENT_ROUNDING) / LLM_PERCENT_ROUNDING + '%', 'ok')
    );
    const children = [stats];
    if ((payload.models || []).length < 2) children.unshift(pgEl('div', 'pg-status', LLM_SAVING_NEEDS_SECOND_MODEL));
    this.saving.replaceChildren(...children);
  }
};

function llmFillSelect(select, labels, current) {
  const options = [''].concat(labels || []).map(label => {
    const option = pgEl('option', '', label || 'Tidak dipakai');
    option.value = label;
    return option;
  });
  select.replaceChildren(...options);
  select.value = current || '';
}

function llmKeyRow(model, key) {
  const state = LLM_KEY_STATES[key.state] || LLM_KEY_STATES.ready;
  const meta = [key.uses + ' kali dipakai'];
  if (key.retryInSecs) meta.push('coba lagi dalam ' + key.retryInSecs + ' dtk');
  if (key.requestsRemaining != null) meta.push('sisa ' + key.requestsRemaining + ' permintaan');
  const actions = model.hasPool ? [pgBadge(state.label, state.tone)] : [];
  if (key.reference !== LLM_PRIMARY_REFERENCE) {
    actions.push(pgIconButton('x', 'Hapus kunci', () => send({ op: 'llmKeysRemove', label: model.label, reference: key.reference }), 'danger'));
  }
  const title = key.reference === LLM_PRIMARY_REFERENCE ? key.masked + ' (utama)' : key.masked;
  return pgRow(title, meta.join(' · '), actions, 'key');
}

function llmModelCard(model) {
  const card = pgCard(model.label, model.hasPool ? 'Kunci bergilir saat kena batas atau kuota habis.' : 'Hanya memakai kunci utama.');
  card.append(...(model.keys || []).map(key => llmKeyRow(model, key)));
  const input = pgInput('password', 'Tempel kunci API cadangan');
  const form = pgEl('form', 'hb-add');
  form.append(input, pgButton('Tambah', 'secondary', null, 'plus'));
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
  if (payload.ok === false) return pgToast(payload.error || 'Gagal', 'danger');
  if (wasSaving) pgToast(LLM_SAVING_SAVED, 'ok');
  LLM_PAGE.renderSaving(payload);
});

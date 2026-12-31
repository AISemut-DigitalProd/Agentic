const LLM_PERCENT_ROUNDING = 100;
const LLM_SAVING_NEEDS_MODEL = 'Pilih model lokal atau model murah dulu.';
const LLM_SAVING_SAVED = 'Mode hemat disimpan.';
const LLM_SAVING_NEEDS_SECOND_MODEL = 'Pilihan di atas diambil dari model terdaftar. Tambahkan model lokal atau murah di halaman Model AI agar bisa dipilih.';

const LLM_PAGE = {
  name: 'llm',
  group: 'system',
  icon: 'layers',
  title: 'Hemat & katalog',
  description: 'Mode hemat untuk tugas ringan dan katalog model dari penyedia.',
  setup(view) {
    this.view = view;
    this.saving = pgEl('div', 'pg-stack-list');
    this.catalog = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildSaving(), this.catalog);
    llmCatalogSetup(this.catalog);
  },
  open() {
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

pgRegister(LLM_PAGE);
pgListen('llmSaving', payload => {
  if (!payload) return;
  const wasSaving = LLM_PAGE.savingPending;
  LLM_PAGE.savingPending = false;
  if (payload.ok === false) return pgToast(payload.error || 'Gagal', 'danger');
  if (wasSaving) pgToast(LLM_SAVING_SAVED, 'ok');
  LLM_PAGE.renderSaving(payload);
});

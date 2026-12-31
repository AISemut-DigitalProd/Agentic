const MODEL_LIST_PROMPT = 'Pilih model…';
const MODEL_LIST_LOADING = 'Memuat daftar model dari penyedia…';
const MODEL_LIST_LOADED = ' model tersedia. Pilih dari daftar atau ketik ID model sendiri.';
const MODEL_LIST_EMPTY = 'Penyedia tidak memberi daftar model. Ketik ID model sendiri.';
const MODEL_LIST_NEEDS_KEY = 'Tempel API key, daftar model akan dimuat otomatis.';
const MODEL_LIST_DELAY_MS = 600;
const MODEL_LIST_KIND = 'list';

const MODEL_LIST = {
  inputs: null,
  select: null,
  hint: null,
  timer: 0,
  request: 0,
  savedKey: false,
  savedUrl: '',
  mount(inputs, hint) {
    this.inputs = inputs;
    this.hint = hint;
    this.select = inputs.modelList;
    this.select.addEventListener('change', () => this.choose());
    inputs.provider.addEventListener('change', () => this.schedule());
    inputs.apiKey.addEventListener('input', () => this.schedule());
    inputs.baseUrl.addEventListener('input', () => this.schedule());
    pgListen(MODEL_PROBE_EVENT, payload => {
      if (payload?.kind === MODEL_LIST_KIND) this.show(payload);
    });
  },
  reset(row) {
    this.savedKey = Boolean(row?.keySaved);
    this.savedUrl = MODEL_PROVIDER.normalized(row?.baseUrl);
    this.showOptions([]);
    this.schedule();
  },
  canLoad() {
    const url = MODEL_PROVIDER.normalized(this.inputs.baseUrl.value);
    if (!url) return false;
    if (this.inputs.apiKey.value.trim()) return true;
    const provider = MODEL_PROVIDER.matching(url);
    if (!provider || !provider.needsKey) return true;
    return this.savedKey && url === this.savedUrl;
  },
  schedule() {
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.load(), MODEL_LIST_DELAY_MS);
  },
  load() {
    clearTimeout(this.timer);
    this.request += 1;
    this.hint.classList.remove('pg-error');
    if (!this.canLoad()) {
      this.showOptions([]);
      this.hint.textContent = MODEL_LIST_NEEDS_KEY;
      return;
    }
    this.hint.textContent = MODEL_LIST_LOADING;
    send({ op: 'modelFetch', entry: MODEL_EDITOR.entry(), request: this.request });
  },
  show(payload) {
    if (payload.request !== this.request) return;
    if (payload.ok === false) {
      this.showOptions([]);
      this.hint.textContent = String(payload.error ?? '');
      this.hint.classList.add('pg-error');
      return;
    }
    const models = Array.isArray(payload.models) ? payload.models : [];
    this.showOptions(models);
    this.hint.textContent = models.length ? models.length + MODEL_LIST_LOADED : MODEL_LIST_EMPTY;
    if (models.length && !this.inputs.model.value.trim()) this.inputs.modelList.focus();
  },
  showOptions(models) {
    const prompt = pgEl('option', '', MODEL_LIST_PROMPT);
    prompt.value = '';
    const options = models.map(id => {
      const option = pgEl('option', '', id);
      option.value = id;
      return option;
    });
    this.select.replaceChildren(prompt, ...options);
    const current = this.inputs.model.value.trim();
    this.select.value = models.includes(current) ? current : '';
    this.select.closest('.pg-field').hidden = !models.length;
  },
  choose() {
    if (this.select.value) this.inputs.model.value = this.select.value;
  }
};

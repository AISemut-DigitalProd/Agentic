const SETTINGS_PROVIDER_CUSTOM_ID = 'custom';
const SETTINGS_PROVIDER_LABEL = 'Penyedia';
const SETTINGS_PROVIDER_HOSTED_HINT = 'Pilih layanan untuk mengisi URL model otomatis, lalu isi ID model dan API key.';
const SETTINGS_PROVIDER_LOCAL_HINT = 'Server lokal di komputer Anda. API key biasanya tidak diperlukan.';
const SETTINGS_PROVIDER_CUSTOM_HINT = 'Isi sendiri URL API yang kompatibel dengan OpenAI.';

const SETTINGS_PROVIDER = {
  providers: [],
  select: null,
  hint: null,
  inputs: null,
  mount(card, inputs) {
    this.inputs = inputs;
    this.select = pgEl('select', 'pg-input');
    this.select.addEventListener('change', () => this.apply());
    const field = pgField(SETTINGS_PROVIDER_LABEL, this.select, SETTINGS_PROVIDER_CUSTOM_HINT);
    this.hint = field.querySelector('.pg-hint');
    const head = card.querySelector('.pg-card-head');
    if (head) head.after(field);
    else card.prepend(field);
    inputs.baseUrl.addEventListener('input', () => this.sync());
  },
  fill(providers) {
    this.providers = Array.isArray(providers) ? providers : [];
    this.select.replaceChildren(...this.providers.map(provider => {
      const option = pgEl('option', '', provider.label);
      option.value = provider.id;
      return option;
    }));
    this.sync();
  },
  byId(id) {
    return this.providers.find(provider => provider.id === id);
  },
  matching(baseUrl) {
    const wanted = String(baseUrl || '').trim().replace(/\/+$/, '');
    if (!wanted) return undefined;
    return this.providers.find(provider => provider.baseUrl && provider.baseUrl === wanted);
  },
  sync() {
    const provider = this.matching(this.inputs.baseUrl.value);
    this.select.value = provider ? provider.id : SETTINGS_PROVIDER_CUSTOM_ID;
    this.showHint(provider);
  },
  apply() {
    const provider = this.byId(this.select.value);
    if (provider?.baseUrl) this.inputs.baseUrl.value = provider.baseUrl;
    if (provider?.baseUrl && !this.inputs.label.value.trim()) this.inputs.label.value = provider.label;
    this.showHint(provider?.baseUrl ? provider : undefined);
    if (!provider?.baseUrl) this.inputs.baseUrl.focus();
  },
  showHint(provider) {
    if (!provider) {
      this.hint.textContent = SETTINGS_PROVIDER_CUSTOM_HINT;
      return;
    }
    this.hint.textContent = provider.needsKey ? SETTINGS_PROVIDER_HOSTED_HINT : SETTINGS_PROVIDER_LOCAL_HINT;
  }
};

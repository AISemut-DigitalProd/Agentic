const MODEL_PROVIDER_CUSTOM_ID = 'custom';
const MODEL_PROVIDER_HOSTED_HINT = 'Tempel API key dari layanan ini. URL sudah diatur otomatis dan daftar model dimuat dari key Anda.';
const MODEL_PROVIDER_LOCAL_HINT = 'Server lokal di komputer Anda. API key biasanya tidak diperlukan, model yang terpasang dimuat otomatis.';
const MODEL_PROVIDER_CUSTOM_HINT = 'Isi URL API yang kompatibel dengan OpenAI, misalnya http://127.0.0.1:8080/v1.';

const MODEL_PROVIDER = {
  providers: [],
  select: null,
  hint: null,
  inputs: null,
  mount(inputs, hint) {
    this.inputs = inputs;
    this.select = inputs.provider;
    this.hint = hint;
    this.select.addEventListener('change', () => this.apply());
    inputs.baseUrl.addEventListener('input', () => this.sync());
  },
  fill(providers) {
    this.providers = Array.isArray(providers) ? providers : [];
    this.select.replaceChildren(...this.providers.map(provider => {
      const option = pgEl('option', '', provider.label);
      option.value = provider.id;
      return option;
    }));
  },
  byId(id) {
    return this.providers.find(provider => provider.id === id);
  },
  normalized(url) {
    return String(url || '').trim().replace(/\/+$/, '');
  },
  matching(baseUrl) {
    const wanted = this.normalized(baseUrl);
    if (!wanted) return undefined;
    return this.providers.find(provider => provider.baseUrl && provider.baseUrl === wanted);
  },
  nameFor(baseUrl) {
    const provider = this.matching(baseUrl);
    if (provider) return provider.label;
    try { return new URL(baseUrl).host; } catch { return baseUrl; }
  },
  firstHosted() {
    return this.providers.find(provider => provider.baseUrl && provider.needsKey);
  },
  sync() {
    const provider = this.matching(this.inputs.baseUrl.value);
    this.select.value = provider ? provider.id : MODEL_PROVIDER_CUSTOM_ID;
    this.showHint(provider);
    this.showUrl(!provider);
  },
  apply() {
    const provider = this.byId(this.select.value);
    const previous = this.matching(this.inputs.baseUrl.value);
    if (provider !== previous) this.switchTo(provider);
    this.showHint(provider?.baseUrl ? provider : undefined);
    this.showUrl(!provider?.baseUrl);
    if (!provider?.baseUrl) this.inputs.baseUrl.focus();
    else this.inputs.apiKey.focus();
  },
  switchTo(provider) {
    this.inputs.baseUrl.value = provider?.baseUrl || '';
    this.inputs.model.value = '';
    this.inputs.apiKey.value = '';
  },
  showUrl(visible) {
    const field = this.inputs.baseUrl.closest('.pg-field');
    if (field) field.hidden = !visible;
  },
  showHint(provider) {
    if (!provider) {
      this.hint.textContent = MODEL_PROVIDER_CUSTOM_HINT;
      return;
    }
    this.hint.textContent = provider.needsKey ? MODEL_PROVIDER_HOSTED_HINT : MODEL_PROVIDER_LOCAL_HINT;
  }
};

const SETTINGS_PROVIDER_CUSTOM_ID = 'custom';
const SETTINGS_PROVIDER_LABEL = 'Provider';
const SETTINGS_PROVIDER_HOSTED_HINT = 'Pick a provider to auto-fill the model URL, then enter the model ID and API key.';
const SETTINGS_PROVIDER_LOCAL_HINT = 'Local server on your computer. An API key is usually not required.';
const SETTINGS_PROVIDER_CUSTOM_HINT = 'Enter your own OpenAI-compatible API URL.';

const SETTINGS_PROVIDER = {
  providers: [],
  select: null,
  hint: null,
  inputs: null,
  mount(card, inputs) {
    this.inputs = inputs;
    this.select = pgEl('select', 'pg-input');
    this.select.addEventListener('change', () => this.apply());
    const labelText = typeof t === 'function' ? t('settings.provider.label') : SETTINGS_PROVIDER_LABEL;
    const hintText = typeof t === 'function' ? t('settings.provider.customHint') : SETTINGS_PROVIDER_CUSTOM_HINT;
    this.field = pgField(labelText, this.select, hintText);
    this.hint = this.field.querySelector('.pg-hint');
    const head = card.querySelector('.pg-card-head');
    if (head) head.after(this.field);
    else card.prepend(this.field);
    inputs.baseUrl.addEventListener('input', () => this.sync());
  },
  applyLocale() {
    if (!this.field) return;
    const labelEl = this.field.querySelector('.pg-label');
    if (labelEl && typeof t === 'function') labelEl.textContent = t('settings.provider.label');
    this.sync();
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
    const tr = (k, fb) => typeof t === 'function' ? t(k) : fb;
    if (!provider) {
      this.hint.textContent = tr('settings.provider.customHint', SETTINGS_PROVIDER_CUSTOM_HINT);
      return;
    }
    this.hint.textContent = provider.needsKey
      ? tr('settings.provider.hostedHint', SETTINGS_PROVIDER_HOSTED_HINT)
      : tr('settings.provider.localHint', SETTINGS_PROVIDER_LOCAL_HINT);
  }
};

const MODEL_KEY_STATES = {
  ready: { label: 'Siap', tone: 'ok' },
  cooling_down: { label: 'Jeda', tone: 'warn' },
  exhausted: { label: 'Kuota habis', tone: 'danger' },
  rejected: { label: 'Ditolak', tone: 'danger' }
};
const MODEL_PRIMARY_KEY_REFERENCE = 'primary';
const MODEL_EMPTY_KEY_MESSAGE = 'Tempel API key cadangan dulu.';
const MODEL_KEYS_SUMMARY = 'Key cadangan';
const MODEL_KEYS_HINT = 'Key lain untuk penyedia yang sama. Dipakai bergiliran saat kena batas atau kuota habis.';

function modelKeyRow(label, pooled, key) {
  const state = MODEL_KEY_STATES[key.state] || MODEL_KEY_STATES.ready;
  const meta = [key.uses + ' kali dipakai'];
  if (key.retryInSecs) meta.push('coba lagi dalam ' + key.retryInSecs + ' dtk');
  if (key.requestsRemaining != null) meta.push('sisa ' + key.requestsRemaining + ' permintaan');
  const actions = pooled ? [pgBadge(state.label, state.tone)] : [];
  const primary = key.reference === MODEL_PRIMARY_KEY_REFERENCE;
  if (!primary) {
    actions.push(pgIconButton('x', 'Hapus key', () => send({ op: 'llmKeysRemove', label, reference: key.reference }), 'danger'));
  }
  return pgRow(primary ? key.masked + ' (utama)' : key.masked, meta.join(' · '), actions, 'key');
}

function modelKeyForm(label) {
  const input = pgInput('password', 'Tempel API key cadangan');
  input.autocomplete = 'off';
  const form = pgEl('form', 'hb-add');
  const add = pgButton('Tambah', 'secondary', null, 'plus');
  add.type = 'submit';
  form.append(input, add);
  form.onsubmit = event => {
    event.preventDefault();
    const key = input.value.trim();
    if (!key) return pgToast(MODEL_EMPTY_KEY_MESSAGE, 'danger');
    send({ op: 'llmKeysSave', label, keys: [key] });
    input.value = '';
  };
  return form;
}

function modelKeysSection(row, keyInfo, open) {
  const details = pgEl('details', 'model-keys');
  details.open = Boolean(open);
  details.append(pgEl('summary', '', MODEL_KEYS_SUMMARY + ' (' + row.backupKeys + ')'));
  const body = pgEl('div', 'pg-stack-list');
  body.append(pgEl('div', 'pg-hint', MODEL_KEYS_HINT));
  const keys = keyInfo?.keys || [];
  body.append(...keys.map(key => modelKeyRow(row.label, keyInfo.hasPool, key)), modelKeyForm(row.label));
  details.append(body);
  return details;
}

const PARENTAL_MANAGE_CARD = { title: 'Kelola', description: 'Ganti PIN orang tua atau beri anak tambahan waktu hari ini.' };
const PARENTAL_EXTRA_MINUTES_MAX = 240;
const PARENTAL_EXTRA_MINUTES_DEFAULT = 15;
const PARENTAL_EXTRA_INVALID = 'Tambahan waktu harus antara 1 dan ' + PARENTAL_EXTRA_MINUTES_MAX + ' menit.';

function parentalChangePinRow() {
  const input = pgInput('password', 'PIN baru, minimal ' + PARENTAL_MIN_PIN + ' angka');
  input.inputMode = 'numeric';
  input.autocomplete = 'off';
  const submit = pgButton('Ganti PIN', 'secondary', null, 'shield');
  submit.type = 'submit';
  const form = pgEl('form', 'hb-add');
  form.append(input, submit);
  form.onsubmit = event => {
    event.preventDefault();
    const pin = input.value.trim();
    if (!parentalPinAccepted('parentalSetup', pin)) return pgToast(PARENTAL_PIN_INVALID, 'danger');
    send({ op: 'parentalChangePin', pin });
    input.value = '';
  };
  return form;
}

function parentalExtraTimeRow(extraMinutes) {
  const input = pgInput('number', 'Menit tambahan', PARENTAL_EXTRA_MINUTES_DEFAULT);
  const submit = pgButton('Beri waktu', 'secondary', null, 'clock');
  submit.type = 'submit';
  const form = pgEl('form', 'hb-add');
  form.append(input, submit);
  form.onsubmit = event => {
    event.preventDefault();
    const minutes = Number(input.value);
    if (!Number.isInteger(minutes) || minutes < 1 || minutes > PARENTAL_EXTRA_MINUTES_MAX) return pgToast(PARENTAL_EXTRA_INVALID, 'danger');
    send({ op: 'parentalExtraTime', minutes });
  };
  const granted = pgEl('div', 'pg-status', 'Tambahan hari ini: ' + (extraMinutes || 0) + ' menit.');
  return [form, granted];
}

function parentalManageCard(status) {
  const card = pgCard(PARENTAL_MANAGE_CARD.title, PARENTAL_MANAGE_CARD.description);
  card.append(...parentalExtraTimeRow(status.extraMinutes), parentalChangePinRow());
  return card;
}

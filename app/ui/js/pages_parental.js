const PARENTAL_ACCESS_LABELS = { open: 'Bebas', study: 'Jam belajar', locked: 'Terkunci' };
const PARENTAL_ACCESS_TONES = { open: 'ok', study: 'info', locked: 'danger' };
const PARENTAL_MIN_PIN = 4;
const PARENTAL_PIN_PATTERN = /^\d+$/;
const PARENTAL_PIN_INVALID = 'PIN harus berupa angka, minimal ' + PARENTAL_MIN_PIN + ' digit.';

const PARENTAL_PAGE = {
  name: 'parental',
  group: 'safety',
  icon: 'child',
  title: 'Mode orang tua',
  description: 'Profil anak dengan penyaring situs, batas waktu, jam belajar, dan izin dari orang tua.',
  status: null,
  setup(view) {
    this.view = view;
    this.summary = pgEl('div', 'pg-stats');
    this.gate = pgEl('div', 'pg-stack-list');
    this.parent = pgEl('div', 'pg-stack-list');
    view.body.append(this.summary, this.gate, this.parent);
  },
  open() {
    shellSetBadge('parental', 0);
    send({ op: 'parentalStatus' });
  },
  render(status) {
    this.status = status;
    this.renderSummary(status);
    this.gate.replaceChildren(parentalGateCard(status));
    const unlocked = status.configured && !status.locked;
    this.view.actions.replaceChildren();
    if (unlocked) this.view.actions.append(pgButton('Kunci ke mode anak', 'danger small', () => send({ op: 'parentalLock' }), 'lock'));
    this.parent.hidden = !unlocked;
    if (unlocked && status.policy) {
      this.parent.replaceChildren(parentalPolicyCard(status.policy), parentalManageCard(status), parentalQueueCard(), parentalReportCard());
      send({ op: 'parentalQueue' });
    }
  },
  renderSummary(status) {
    if (!status.configured) {
      this.summary.replaceChildren();
      return;
    }
    const access = (status.access && status.access.state) || 'open';
    this.summary.replaceChildren(
      pgStat('Anak', status.childName || '—'),
      pgStat('Mode', status.active ? 'Anak' : 'Orang tua', status.active ? 'acc' : ''),
      pgStat('Akses', PARENTAL_ACCESS_LABELS[access], PARENTAL_ACCESS_TONES[access]),
      pgStat('Dipakai hari ini', (status.usedMinutes || 0) + ' mnt'),
      pgStat('Menunggu izin', String(status.pending || 0), status.pending ? 'warn' : '')
    );
  }
};

function parentalPinAccepted(op, pin) {
  if (pin.length < PARENTAL_MIN_PIN) return false;
  return op !== 'parentalSetup' || PARENTAL_PIN_PATTERN.test(pin);
}

function parentalPinForm(label, op, hint) {
  const card = pgCard(label, hint);
  const input = pgInput('password', 'PIN minimal ' + PARENTAL_MIN_PIN + ' angka');
  input.inputMode = 'numeric';
  input.autocomplete = 'off';
  const form = pgEl('form', 'hb-add');
  const submit = pgButton(label, 'primary', null, op === 'parentalSetup' ? 'shield' : 'unlock');
  submit.type = 'submit';
  form.append(input, submit);
  form.onsubmit = event => {
    event.preventDefault();
    const pin = input.value.trim();
    if (!parentalPinAccepted(op, pin)) return pgToast(PARENTAL_PIN_INVALID, 'danger');
    send({ op, pin });
    input.value = '';
  };
  card.append(form);
  return card;
}

function parentalGateCard(status) {
  if (!status.configured) {
    return parentalPinForm('Buat PIN orang tua', 'parentalSetup', 'PIN dipakai untuk membuka pengaturan dan memberi izin. Mode anak aktif setelah Anda mengunci.');
  }
  if (status.locked) {
    const message = status.access && status.access.message;
    return parentalPinForm('Buka dengan PIN', 'parentalUnlock', message || 'Mode anak sedang aktif. Masukkan PIN untuk mengatur.');
  }
  const expires = status.sessionExpiresAt ? 'Sesi orang tua berakhir ' + pgTime(status.sessionExpiresAt) + '.' : 'Sesi orang tua aktif.';
  const card = pgCard('Sesi orang tua', expires + ' Setelah itu kembali ke mode anak otomatis.');
  return card;
}

pgRegister(PARENTAL_PAGE);
pgListen('parentalStatus', payload => { if (payload) PARENTAL_PAGE.render(payload); });
pgListen('parentalResult', payload => {
  if (!payload) return;
  if (!payload.ok) return pgToast(payload.error || 'Gagal', 'danger');
  pgToast('Tersimpan', 'ok');
});
pgListen('parentalBlocked', payload => { if (payload && payload.message) pgToast(payload.message, 'danger'); });

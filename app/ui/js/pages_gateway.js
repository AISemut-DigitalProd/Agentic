const GATEWAY_TOKEN_SAVED = 'Token tersimpan, ketik untuk mengganti';
const GATEWAY_TOKEN_EMPTY = 'Tempel token dari @BotFather';
const GATEWAY_CHAT_ID_PATTERN = /^-?\d+$/;
const GATEWAY_CHAT_SEPARATOR = /[\s,]+/;
const GATEWAY_BAD_CHAT_PREFIX = 'ID chat harus berupa angka: ';
const GATEWAY_STATE_LABELS = { connected: 'Terhubung', running: 'Menyambung…', off: 'Mati', error: 'Gangguan' };

const GATEWAY_PAGE = {
  name: 'gateway',
  group: 'system',
  icon: 'send',
  title: 'Telegram',
  description: 'Kendalikan agent dari chat Telegram: kirim tugas, jawab pertanyaan, setujui aksi berisiko.',
  status: null,
  setup(view) {
    this.view = view;
    this.summary = pgEl('div', 'pg-stats');
    view.body.append(this.summary, this.buildForm(), this.buildGuide());
  },
  open() { send({ op: 'gatewayStatus' }); },
  buildForm() {
    const card = pgCard('Bot', 'Token disimpan di brankas kunci, tidak pernah di settings.json.');
    this.enabled = pgToggle('Aktifkan gateway', 'Agent mulai membaca pesan dari chat yang diizinkan.');
    this.token = pgInput('password', GATEWAY_TOKEN_EMPTY);
    this.allowlist = pgInput('text', 'Contoh: 123456789, 987654321');
    const actions = pgEl('div', 'pg-actions');
    actions.append(
      pgButton('Simpan', 'primary', () => this.save(), 'check'),
      pgButton('Tes token', 'secondary', () => send({ op: 'gatewayTest', token: this.token.value.trim() }), 'zap'),
      pgButton('Hapus token', 'ghost', () => this.clearToken(), 'trash')
    );
    card.append(
      this.enabled.row,
      pgField('Token bot', this.token),
      pgField('Chat yang diizinkan', this.allowlist, 'ID chat Telegram, pisahkan dengan koma. Pesan dari chat lain diabaikan.'),
      actions
    );
    return card;
  },
  buildGuide() {
    const card = pgCard('Cara pakai');
    [
      'Buat bot di @BotFather lalu salin tokennya ke atas.',
      'Kirim pesan apa saja ke bot, lalu cari ID chat Anda (misalnya lewat @userinfobot).',
      'Masukkan ID itu ke daftar chat yang diizinkan, nyalakan, lalu simpan.',
      'Tombol Setuju/Tolak muncul di Telegram saat agent butuh izin.'
    ].forEach((text, index) => card.append(pgRow(text, null, null, index === 3 ? 'shield' : 'check')));
    return card;
  },
  save() {
    const invalid = gatewayInvalidChats(this.allowlist.value);
    if (invalid.length) return pgToast(GATEWAY_BAD_CHAT_PREFIX + invalid.join(', '), 'danger');
    send({
      op: 'gatewaySave',
      enabled: this.enabled.input.checked,
      token: this.token.value.trim(),
      allowlist: this.allowlist.value
    });
  },
  clearToken() {
    pgConfirm('Hapus token bot?', 'Gateway akan berhenti sampai token baru disimpan.', 'Hapus', () => {
      send({ op: 'gatewaySave', enabled: false, clearToken: true, allowlist: this.allowlist.value });
    });
  },
  render(status) {
    this.status = status;
    this.enabled.input.checked = Boolean(status.enabled);
    this.token.placeholder = status.hasToken ? GATEWAY_TOKEN_SAVED : GATEWAY_TOKEN_EMPTY;
    if (document.activeElement !== this.allowlist) this.allowlist.value = (status.allowlist || []).join(', ');
    this.summary.replaceChildren(
      pgStat('Status', GATEWAY_STATE_LABELS[gatewayState(status)], gatewayTone(status)),
      pgStat('Bot', status.bot ? '@' + status.bot : '—'),
      pgStat('Chat diizinkan', String((status.allowlist || []).length))
    );
    if (status.error) this.summary.append(pgRow(status.error, 'Pesan terakhir dari Telegram', null, 'alert'));
  }
};

function gatewayInvalidChats(text) {
  return text.split(GATEWAY_CHAT_SEPARATOR).filter(part => part && !GATEWAY_CHAT_ID_PATTERN.test(part));
}

function gatewayState(status) {
  if (status.error) return 'error';
  if (status.connected) return 'connected';
  return status.running ? 'running' : 'off';
}

function gatewayTone(status) {
  return { connected: 'ok', running: 'warn', off: '', error: 'danger' }[gatewayState(status)];
}

pgRegister(GATEWAY_PAGE);
pgListen('gatewayStatus', payload => { if (payload && payload.ok !== false) GATEWAY_PAGE.render(payload); });
pgListen('gatewayResult', payload => {
  if (!payload) return;
  if (!payload.ok) return pgToast(payload.error || 'Gagal', 'danger');
  if (payload.op === 'save') GATEWAY_PAGE.token.value = '';
  pgToast(payload.op === 'test' ? 'Token valid: @' + payload.bot : 'Pengaturan Telegram disimpan', 'ok');
});

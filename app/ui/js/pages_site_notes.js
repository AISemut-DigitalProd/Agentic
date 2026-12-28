const SITE_NOTES_PAGE = {
  name: 'sitenotes',
  group: 'knowledge',
  icon: 'note',
  title: 'Catatan situs',
  description: 'Catatan per situs yang dibaca agen saat membuka halaman situs itu.',
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildForm(), this.list);
  },
  buildForm() {
    const card = pgCard('Tulis catatan', 'Berlaku juga untuk subdomain, mis. catatan example.com dipakai di app.example.com.');
    this.host = pgInput('text', 'contoh.com');
    this.text = pgEl('textarea', 'pg-input');
    this.text.placeholder = 'Mis. tombol Kirim ada di pojok kanan bawah.';
    card.append(
      pgField('Situs', this.host),
      pgField('Catatan', this.text),
      pgButton('Simpan catatan', 'primary', () => this.save(), 'check')
    );
    return card;
  },
  save() {
    const host = this.host.value.trim();
    const text = this.text.value.trim();
    if (!host || !text) return pgToast('Isi situs dan catatannya dulu.', 'danger');
    this.saving = true;
    send({ op: 'siteNotesSave', host, text });
  },
  edit(note) {
    this.host.value = note.host;
    this.text.value = note.text;
    this.text.focus();
  },
  open() { send({ op: 'siteNotesList' }); }
};

function siteNotesRow(note) {
  const actions = [
    pgIconButton('edit', 'Ubah catatan', () => SITE_NOTES_PAGE.edit(note)),
    pgIconButton('trash', 'Hapus catatan', () => pgConfirm(
      'Hapus catatan ' + note.host + '?',
      'Agen tidak lagi membaca catatan ini.',
      'Hapus',
      () => send({ op: 'siteNotesDelete', host: note.host })
    ), 'danger')
  ];
  return pgRow(note.host, note.text, actions, 'note');
}

function siteNotesSettleSave() {
  if (!SITE_NOTES_PAGE.saving) return;
  SITE_NOTES_PAGE.saving = false;
  SITE_NOTES_PAGE.host.value = '';
  SITE_NOTES_PAGE.text.value = '';
  pgToast('Catatan disimpan.', 'ok');
}

function siteNotesRender(result) {
  if (result?.ok === false) {
    SITE_NOTES_PAGE.saving = false;
    pgToast(String(result.error || 'Gagal memproses catatan.'), 'danger');
  }
  siteNotesSettleSave();
  const notes = result?.notes || [];
  if (!notes.length) {
    SITE_NOTES_PAGE.list.replaceChildren(pgEmpty('Belum ada catatan', 'Catatan membantu agen memahami situs yang sering Anda pakai.', 'note'));
    return;
  }
  const card = pgCard('Catatan tersimpan');
  card.append(...notes.map(siteNotesRow));
  SITE_NOTES_PAGE.list.replaceChildren(card);
}

pgRegister(SITE_NOTES_PAGE);
pgListen('siteNotes', siteNotesRender);

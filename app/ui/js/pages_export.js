const EXPORT_DEFAULT_PATH = 'aisemut-sesi.jsonl';
const EXPORT_PRIVACY_NOTE = 'Berkas ekspor berisi percakapan dan langkah agent. Periksa isinya sebelum dibagikan ke orang lain. Gambar tidak disertakan kecuali Anda mengaktifkannya.';

const EXPORT_PAGE = {
  name: 'export',
  group: 'system',
  icon: 'download',
  title: 'Ekspor sesi',
  description: 'Simpan riwayat sesi agent ke satu berkas.',
  setup(view) {
    this.view = view;
    this.result = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildPrivacy(), this.buildForm(), this.result);
  },
  buildPrivacy() {
    const card = pgCard('Privasi');
    card.append(pgEl('div', 'pg-status sys-warn', EXPORT_PRIVACY_NOTE));
    return card;
  },
  buildForm() {
    const card = pgCard('Pengaturan ekspor', 'Pilih tujuan berkas dan isi yang disertakan.');
    this.out = pgInput('text', EXPORT_DEFAULT_PATH, EXPORT_DEFAULT_PATH);
    this.session = pgInput('text', 'kosong = semua sesi');
    this.screenshots = pgToggle('Sertakan tangkapan layar', 'Gambar halaman yang dilihat agent.');
    this.images = pgToggle('Sertakan gambar pesan', 'Gambar yang Anda lampirkan di chat.');
    this.force = pgToggle('Timpa berkas yang sudah ada', 'Matikan agar berkas lama aman.');
    card.append(
      pgField('Lokasi berkas', this.out, 'Nama saja disimpan di folder rumah. Contoh: /home/nama/ekspor.jsonl'),
      pgField('ID sesi', this.session, 'Opsional, isi untuk mengekspor satu sesi.'),
      this.screenshots.row, this.images.row, this.force.row,
      pgButton('Ekspor', 'primary', () => this.run(), 'download')
    );
    return card;
  },
  run() {
    const out = this.out.value.trim();
    if (!out) return pgToast('Isi lokasi berkas dulu.', 'danger');
    send({
      op: 'exportTrajectory',
      out,
      session: this.session.value.trim() || null,
      screenshots: this.screenshots.input.checked,
      messageImages: this.images.input.checked,
      force: this.force.input.checked
    });
  },
  open() { this.result.replaceChildren(); }
};

function exportRender(result) {
  if (!result || result.ok === false) {
    EXPORT_PAGE.result.replaceChildren(pgEl('div', 'pg-status pg-error', String(result?.error || 'Ekspor gagal.')));
    return;
  }
  const report = result.report;
  const stats = pgEl('div', 'pg-stats');
  stats.append(pgStat('Diekspor', report.exported, 'ok'), pgStat('Dilewati', report.skipped));
  EXPORT_PAGE.result.replaceChildren(stats, pgRow('Tersimpan di', report.output, [], 'download'));
}

pgRegister(EXPORT_PAGE);
pgListen('trajectoryExport', exportRender);

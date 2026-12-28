const WATCH_CONDITIONS = [
  { value: 'berubah', label: 'Teks berubah', needsValue: false },
  { value: 'mengandung', label: 'Teks mengandung kata', needsValue: true },
  { value: 'di bawah', label: 'Angka di bawah', needsValue: true },
  { value: 'di atas', label: 'Angka di atas', needsValue: true }
];
const WATCH_INTERVALS = [
  { value: '900', label: 'Setiap 15 menit' },
  { value: '1800', label: 'Setiap 30 menit' },
  { value: '3600', label: 'Setiap 1 jam' },
  { value: '21600', label: 'Setiap 6 jam' },
  { value: '86400', label: 'Setiap hari' }
];
const WATCH_KIND_LABELS = {
  text_changed: () => 'Teks berubah',
  text_contains: value => 'Mengandung "' + value + '"',
  number_below: value => 'Angka di bawah ' + value,
  number_above: value => 'Angka di atas ' + value
};
const WATCH_SECONDS_PER_MINUTE = 60;
const WATCH_URL_REQUIRED = 'Isi alamat halaman dulu.';
const WATCH_SELECTOR_REQUIRED = 'Isi bagian halaman (selector CSS) dulu.';
const WATCH_VALUE_REQUIRED = 'Isi kata atau angka untuk kondisinya.';

const WATCH_PAGE = {
  name: 'watch',
  group: 'automation',
  icon: 'eye',
  title: 'Pantau halaman',
  description: 'Agent memeriksa halaman web secara berkala dan memberi tahu saat kondisinya terpenuhi.',
  watches: [],
  formOpen: false,
  setup(view) {
    this.view = view;
    view.actions.append(pgButton('Pantau baru', 'primary small', () => {
      this.formOpen = !this.formOpen;
      this.render();
    }, 'plus'));
  },
  open() { send({ op: 'watchList' }); },
  render() {
    const blocks = [];
    if (this.formOpen) blocks.push(watchForm());
    if (this.watches.length) blocks.push(pgSection('Dipantau', this.watches.length), ...this.watches.map(watchRow));
    else if (!this.formOpen) blocks.push(pgEmpty('Belum ada pantauan', 'Tambahkan halaman yang ingin dipantau, misalnya harga produk.', 'eye'));
    this.view.body.replaceChildren(...blocks);
  }
};

function watchConditionLabel(condition) {
  const describe = WATCH_KIND_LABELS[condition.kind];
  return describe ? describe(condition.value) : condition.kind;
}

function watchIntervalLabel(seconds) {
  const known = WATCH_INTERVALS.find(item => Number(item.value) === seconds);
  return known ? known.label : 'Setiap ' + Math.round(seconds / WATCH_SECONDS_PER_MINUTE) + ' menit';
}

function watchBuildCondition(kind, value) {
  const option = WATCH_CONDITIONS.find(item => item.value === kind);
  return option.needsValue ? kind + ' ' + value : kind;
}

function watchMissingField(url, selector, kind, value) {
  if (!url.value.trim()) return WATCH_URL_REQUIRED;
  if (!selector.value.trim()) return WATCH_SELECTOR_REQUIRED;
  const needsValue = WATCH_CONDITIONS.find(item => item.value === kind.value).needsValue;
  if (needsValue && !value.value.trim()) return WATCH_VALUE_REQUIRED;
  return '';
}

function watchForm() {
  const url = pgInput('url', 'https://contoh.com/produk');
  const selector = pgInput('text', 'Contoh: .harga atau #stok');
  const kind = autoSelect(WATCH_CONDITIONS, WATCH_CONDITIONS[0].value);
  const value = pgInput('text', 'Isi kata atau angka');
  const interval = autoSelect(WATCH_INTERVALS, WATCH_INTERVALS[0].value);
  const card = pgCard('Pantau halaman baru', 'Pilih bagian halaman dan kondisi yang ingin diawasi.');
  card.append(autoForm([
    pgField('Alamat halaman', url),
    pgField('Bagian halaman (selector CSS)', selector),
    pgField('Beri tahu saya jika', kind),
    pgField('Nilai', value),
    pgField('Seberapa sering', interval)
  ], 'Mulai pantau', () => {
    const missing = watchMissingField(url, selector, kind, value);
    if (missing) return pgToast(missing, 'danger');
    send({
      op: 'watchAdd',
      url: url.value.trim(),
      selector: selector.value.trim(),
      condition: watchBuildCondition(kind.value, value.value.trim()),
      intervalSecs: Number(interval.value)
    });
  }));
  const syncValue = () => {
    value.parentElement.hidden = !WATCH_CONDITIONS.find(item => item.value === kind.value).needsValue;
  };
  kind.onchange = syncValue;
  syncValue();
  return card;
}

function watchMeta(watch) {
  const target = watch.target.kind === 'mark' ? 'tanda #' + watch.target.value : watch.target.value;
  const parts = [target, watchConditionLabel(watch.condition), watchIntervalLabel(watch.interval_secs)];
  if (watch.last_value != null) parts.push('nilai terakhir: ' + watch.last_value);
  if (watch.nextRunAt) parts.push('berikutnya ' + pgTime(watch.nextRunAt));
  return parts.join(' · ');
}

function watchRow(watch) {
  const check = pgButton('Periksa', 'ghost small', () => {
    pgToast('Memeriksa halaman…');
    send({ op: 'watchCheck', id: watch.id });
  }, 'refresh');
  const remove = pgIconButton('trash', 'Hapus pantauan', () => {
    pgConfirm('Hapus pantauan ini?', 'Halaman tidak akan diperiksa lagi.', 'Hapus', () => send({ op: 'watchRemove', id: watch.id }));
  }, 'danger');
  const row = pgRow(watch.url, watchMeta(watch), [check, remove], 'eye');
  row.title = watch.url;
  return row;
}

function watchReportCheck(result) {
  if (!result.ok) {
    autoReport(result);
    return;
  }
  const text = result.triggered ? 'Kondisi terpenuhi. Nilai: ' : 'Belum terpenuhi. Nilai: ';
  pgToast(text + result.value, result.triggered ? AUTO_TOAST_OK : '');
}

pgRegister(WATCH_PAGE);
pgListen('watches', payload => {
  autoReport(payload);
  if (payload && Array.isArray(payload.watches)) WATCH_PAGE.watches = payload.watches;
  if (payload && payload.ok) WATCH_PAGE.formOpen = false;
  WATCH_PAGE.render();
});
pgListen('watchChecked', watchReportCheck);

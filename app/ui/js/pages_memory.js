const MEMORY_PAGE = {
  name: 'memsearch',
  group: 'knowledge',
  icon: 'search',
  description: 'Cari di memori dan run lama, atur masa simpan.',
  title: 'Cari memori',
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Cari memori dan run lama…', (q) => { this.query = q; this.open(); });
    view.head.after(search.bar);
    this.detail = pgEl('div', 'pg-detail');
    this.detail.hidden = true;
    this.results = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildRetention(), this.detail, this.results);
  },
  buildRetention() {
    const card = pgCard('Masa simpan memori');
    this.days = pgEl('input', 'pg-input pg-days');
    this.days.type = 'number';
    this.days.min = '0';
    this.days.title = 'Hapus memori yang lebih lama dari jumlah hari ini (0 = simpan selamanya)';
    const purge = pgButton('Simpan & bersihkan', 'secondary', () => send({ op: 'memPurge', days: Math.max(0, Number(this.days.value) || 0) }));
    this.status = pgEl('span', 'pg-meta');
    const row = pgEl('div', 'pg-actions');
    row.append(this.days, pgEl('span', 'pg-meta', 'hari'), purge, this.status);
    card.append(row);
    return card;
  },
  open() { send({ op: 'memSearch', q: this.query }); }
};

function memoryHitRow(entry) {
  const row = pgEl('div', 'pg-item pg-click');
  row.append(pgEl('span', 'subp-badge', entry.target), pgEl('div', 'mem-txt', entry.text));
  row.onclick = () => send({ op: 'memOpen', target: entry.target, i: entry.i });
  return row;
}

function sessionHitRow(hit) {
  const row = pgEl('div', 'pg-item');
  const text = pgEl('div', 'mem-txt');
  text.append(pgEl('div', 'pg-title', hit.task || hit.id), pgEl('div', 'pg-meta', hit.status + ' · ' + hit.snippet));
  row.append(text);
  return row;
}

window.memSearchRender = function (result) {
  const entries = Array.isArray(result?.entries) ? result.entries : [];
  const sessions = Array.isArray(result?.sessions) ? result.sessions : [];
  if (document.activeElement !== MEMORY_PAGE.days) MEMORY_PAGE.days.value = String(result?.retentionDays ?? 0);
  if (!entries.length && !sessions.length) {
    MEMORY_PAGE.results.replaceChildren(pgEmpty('Tidak ada hasil', 'Coba kata kunci lain.'));
    return;
  }
  MEMORY_PAGE.results.replaceChildren(
    pgEl('div', 'pg-section', 'Memori'), ...entries.map(memoryHitRow),
    pgEl('div', 'pg-section', 'Run sebelumnya'), ...sessions.map(sessionHitRow)
  );
};

window.memOpenRender = function (entry) {
  const detail = MEMORY_PAGE.detail;
  detail.hidden = entry?.text == null;
  detail.textContent = entry?.text == null ? '' : String(entry.text);
};

window.memPurgeRender = function (result) {
  const days = Number(result?.days) || 0;
  MEMORY_PAGE.days.value = String(days);
  MEMORY_PAGE.status.textContent = result?.error
    ? String(result.error)
    : (days ? result.removed + ' memori lama dihapus' : 'Memori disimpan selamanya');
  MEMORY_PAGE.open();
};

pgRegister(MEMORY_PAGE);

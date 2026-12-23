const MEMORY_SEARCH_DEFAULT_DAYS = 0;

const MEMORY_PAGE = {
  name: 'memsearch',
  group: 'knowledge',
  icon: 'search',
  description: 'Cari di memori dan run lama, atur masa simpan.',
  title: 'Cari memori',
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Cari memori dan run lama…', query => { this.query = query; this.open(); });
    view.head.after(search.bar);
    this.detail = pgEl('div', 'pg-detail');
    this.detail.hidden = true;
    this.results = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildRetention(), this.detail, this.results);
  },
  buildRetention() {
    const card = pgCard('Masa simpan memori', 'Hapus otomatis memori yang lebih lama dari jumlah hari ini. Isi 0 untuk menyimpan selamanya.');
    this.days = pgEl('input', 'pg-input pg-days');
    this.days.type = 'number';
    this.days.min = '0';
    const purge = pgButton('Simpan & bersihkan', 'secondary', () => {
      const days = Math.max(0, Number(this.days.value) || MEMORY_SEARCH_DEFAULT_DAYS);
      pgConfirm('Bersihkan memori lama?', days ? 'Memori lebih dari ' + days + ' hari akan dihapus permanen.' : 'Memori akan disimpan selamanya.', 'Simpan', () => send({ op: 'memPurge', days }));
    }, 'trash');
    this.status = pgEl('span', 'pg-meta');
    const row = pgEl('div', 'pg-actions');
    row.append(this.days, pgEl('span', 'pg-meta', 'hari'), purge, this.status);
    card.append(row);
    return card;
  },
  open() { send({ op: 'memSearch', q: this.query }); }
};

function memoryHitRow(entry) {
  const row = pgRow(entry.text, null, [pgBadge(entry.target, 'acc')], 'brain');
  row.classList.add('pg-click');
  row.onclick = () => send({ op: 'memOpen', target: entry.target, i: entry.i });
  return row;
}

function sessionHitRow(hit) {
  return pgRow(hit.task || hit.id, hit.status + ' · ' + hit.snippet, [], 'play');
}

function memoryResultCard(title, rows) {
  const card = pgCard();
  card.append(pgSection(title, rows.length), ...rows);
  return card;
}

window.memSearchRender = function (result) {
  const entries = Array.isArray(result?.entries) ? result.entries : [];
  const sessions = Array.isArray(result?.sessions) ? result.sessions : [];
  if (document.activeElement !== MEMORY_PAGE.days) MEMORY_PAGE.days.value = String(result?.retentionDays ?? MEMORY_SEARCH_DEFAULT_DAYS);
  if (!entries.length && !sessions.length) {
    MEMORY_PAGE.results.replaceChildren(pgEmpty('Tidak ada hasil', 'Coba kata kunci lain.', 'search'));
    return;
  }
  const cards = [];
  if (entries.length) cards.push(memoryResultCard('Memori', entries.map(memoryHitRow)));
  if (sessions.length) cards.push(memoryResultCard('Run sebelumnya', sessions.map(sessionHitRow)));
  MEMORY_PAGE.results.replaceChildren(...cards);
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

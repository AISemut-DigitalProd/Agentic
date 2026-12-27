const MEMORY_SEARCH_DEFAULT_DAYS = 0;
const MEMORY_RUN_STATUS = { done: 'Selesai', unfinished: 'Belum selesai' };
const MEMORY_SNIPPET_NOISE = /[{}\[\]"\\]+/g;
const MEMORY_SNIPPET_SPACES = /\s+/g;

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
      if (!days) {
        pgConfirm('Simpan memori selamanya?', 'Memori tidak akan dihapus otomatis.', 'Simpan', () => send({ op: 'memPurge', days }), 'primary');
        return;
      }
      pgConfirm('Bersihkan memori lama?', 'Memori lebih dari ' + days + ' hari akan dihapus permanen.', 'Bersihkan', () => send({ op: 'memPurge', days }));
    }, 'check');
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

function memorySnippetText(snippet) {
  return String(snippet || '').replace(MEMORY_SNIPPET_NOISE, ' ').replace(MEMORY_SNIPPET_SPACES, ' ').trim();
}

function sessionHitRow(hit) {
  const status = MEMORY_RUN_STATUS[hit.status] || String(hit.status || '');
  return pgRow(hit.task || hit.id, status + ' · ' + memorySnippetText(hit.snippet), [], 'clock');
}

function memoryEmptyState() {
  if (!MEMORY_PAGE.query.trim()) return pgEmpty('Mulai mencari', 'Ketik kata kunci untuk mencari di memori dan run lama.', 'search');
  return pgEmpty('Tidak ada hasil', 'Coba kata kunci lain.', 'search');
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
    MEMORY_PAGE.results.replaceChildren(memoryEmptyState());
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

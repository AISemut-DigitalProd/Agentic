const MEMORY_SEARCH_DEFAULT_DAYS = 0;
const MEMORY_RUN_STATUS = { done: 'Completed', unfinished: 'Unfinished' };
const MEMORY_SNIPPET_NOISE = /[{}\[\]"\\]+/g;
const MEMORY_SNIPPET_SPACES = /\s+/g;

const MEMORY_PAGE = {
  name: 'memsearch',
  group: 'knowledge',
  icon: 'search',
  description: 'Search memories and past runs, and configure retention.',
  title: 'Search memory',
  query: '',
  entries: [],
  sessions: [],
  entryPage: 1,
  sessionPage: 1,
  pageSize: 15,
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search memories and past runs…', query => {
      this.query = query;
      this.entryPage = 1;
      this.sessionPage = 1;
      this.open();
    });
    view.head.after(search.bar);
    this.detail = pgEl('div', 'pg-detail');
    this.detail.hidden = true;
    this.results = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildRetention(), this.detail, this.results);
  },
  buildRetention() {
    const card = pgCard('Memory retention', 'Auto-delete memories older than this many days. Enter 0 to keep forever.');
    this.days = pgEl('input', 'pg-input pg-days');
    this.days.type = 'number';
    this.days.min = '0';
    const purge = pgButton('Save & clean', 'secondary', () => {
      const days = Math.max(0, Number(this.days.value) || MEMORY_SEARCH_DEFAULT_DAYS);
      if (!days) {
        pgConfirm('Keep memories forever?', 'Memories will not be auto-deleted.', 'Save', () => send({ op: 'memPurge', days }), 'primary');
        return;
      }
      pgConfirm('Clean old memories?', 'Memories older than ' + days + ' days will be permanently deleted.', 'Clean', () => send({ op: 'memPurge', days }));
    }, 'check');
    this.status = pgEl('span', 'pg-meta');
    const row = pgEl('div', 'pg-actions');
    row.append(this.days, pgEl('span', 'pg-meta', 'days'), purge, this.status);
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
  if (!MEMORY_PAGE.query.trim()) return pgEmpty('Start searching', 'Type a keyword to search memories and past runs.', 'search');
  return pgEmpty('No results', 'Try another keyword.', 'search');
}

function memoryResultCard(title, items, pageKey, mapper) {
  const slice = pgPageSlice(items, MEMORY_PAGE[pageKey], MEMORY_PAGE.pageSize);
  MEMORY_PAGE[pageKey] = slice.page;
  const card = pgCard();
  card.append(pgSection(title, items.length), ...slice.items.map(mapper));
  card.append(pgPagerBar(
    slice,
    p => { MEMORY_PAGE[pageKey] = p; memoryDrawResults(); },
    n => { MEMORY_PAGE.pageSize = n; MEMORY_PAGE.entryPage = 1; MEMORY_PAGE.sessionPage = 1; memoryDrawResults(); },
    [10, 15, 30, 50]
  ));
  return card;
}

function memoryDrawResults() {
  const entries = MEMORY_PAGE.entries || [];
  const sessions = MEMORY_PAGE.sessions || [];
  if (!entries.length && !sessions.length) {
    MEMORY_PAGE.results.replaceChildren(memoryEmptyState());
    return;
  }
  const cards = [];
  if (entries.length) cards.push(memoryResultCard('Memori', entries, 'entryPage', memoryHitRow));
  if (sessions.length) cards.push(memoryResultCard('Previous runs', sessions, 'sessionPage', sessionHitRow));
  MEMORY_PAGE.results.replaceChildren(...cards);
}

window.memSearchRender = function (result) {
  MEMORY_PAGE.entries = Array.isArray(result?.entries) ? result.entries : [];
  MEMORY_PAGE.sessions = Array.isArray(result?.sessions) ? result.sessions : [];
  if (document.activeElement !== MEMORY_PAGE.days) MEMORY_PAGE.days.value = String(result?.retentionDays ?? MEMORY_SEARCH_DEFAULT_DAYS);
  memoryDrawResults();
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
    : (days ? result.removed + ' old memories deleted' : 'Memories kept forever');
  MEMORY_PAGE.open();
};

pgRegister(MEMORY_PAGE);

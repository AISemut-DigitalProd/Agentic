const MEMORY_PAGE = {
  name: 'memsearch',
  title: 'Memory search',
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search memories and past runs…', (q) => { this.query = q; this.open(); });
    const retention = pgEl('div', 'pg-tabs');
    this.days = pgEl('input', 'dl-search pg-days');
    this.days.type = 'number';
    this.days.min = '0';
    this.days.title = 'Delete memories older than this many days (0 keeps them forever)';
    const purge = pgEl('button', 'hbtn', 'Save & purge');
    purge.onclick = () => send({ op: 'memPurge', days: Math.max(0, Number(this.days.value) || 0) });
    this.status = pgEl('span', 'pg-meta');
    retention.append(pgEl('span', 'pg-meta', 'Keep days'), this.days, purge, this.status);
    search.bar.append(retention);
    this.detail = pgEl('div', 'pg-detail');
    this.detail.hidden = true;
    this.results = pgEl('div');
    view.body.append(this.detail, this.results);
    view.head.after(search.bar);
  },
  open() { send({ op: 'memSearch', q: this.query }); }
};

function memoryHitRow(entry) {
  const row = pgEl('div', 'mem-card pg-row pg-click');
  row.append(pgEl('span', 'subp-badge', entry.target), pgEl('div', 'mem-txt', entry.text));
  row.onclick = () => send({ op: 'memOpen', target: entry.target, i: entry.i });
  return row;
}

function sessionHitRow(hit) {
  const row = pgEl('div', 'mem-card pg-row');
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
    MEMORY_PAGE.results.replaceChildren(pgEmpty('No matches', 'Try another search keyword.'));
    return;
  }
  MEMORY_PAGE.results.replaceChildren(
    pgEl('div', 'pg-section', 'Memories'), ...entries.map(memoryHitRow),
    pgEl('div', 'pg-section', 'Past runs'), ...sessions.map(sessionHitRow)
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
    : (days ? 'Removed ' + result.removed + ' old memories' : 'Memories are kept forever');
  MEMORY_PAGE.open();
};

pgRegister(MEMORY_PAGE);

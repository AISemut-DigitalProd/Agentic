const SI_KINDS = [
  ['tool', 'Tool guidance'],
  ['guardrail', 'Domain guardrail'],
  ['worker', 'Worker profile']
];

const SI_KIND_META = {
  tool: { label: 'Tool', icon: 'zap', tone: 'acc' },
  guardrail: { label: 'Guardrail', icon: 'shield', tone: 'info' },
  worker: { label: 'Worker', icon: 'cpu', tone: 'warn' }
};

const SI_FILTERS = [
  ['all', 'All'],
  ['tool', 'Tool'],
  ['guardrail', 'Guardrail'],
  ['worker', 'Worker'],
  ['weak', 'Weak']
];

const SELF_IMPROVE_PAGE = {
  name: 'self_improve',
  group: 'knowledge',
  icon: 'zap',
  title: 'Self-Improve',
  description: 'Learned harness lessons automatically extracted from runs, with voting and pruning.',
  items: [],
  filter: 'all',
  query: '',
  sort: 'score-desc',
  page: 1,
  pageSize: 9,
  composerOpen: false,
  pendingSave: false,
  setup(view) {
    view.actions.append(
      pgButton('Record lesson', 'primary small', () => this.toggleComposer(), 'plus'),
      pgButton('Refresh', 'secondary small', () => this.open(), 'refresh')
    );
    this.stats = pgEl('div', 'pg-stats');
    this.summary = pgEl('div', 'si-summary');
    this.addCard = this.buildComposer();
    this.addCard.hidden = true;
    this.toolbar = this.buildToolbar();
    this.grid = pgEl('div', 'si-grid');
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(this.stats, this.summary, this.addCard, this.toolbar, this.grid);
    view.body.append(stack);
  },
  buildComposer() {
    const card = pgCard('Record lesson', 'Add a verified rule or workflow lesson that MochiAgent injects into future matching tasks.');
    this.kind = pgEl('select', 'pg-input');
    this.kind.replaceChildren(...SI_KINDS.map(([v, l]) => Object.assign(pgEl('option', '', l), { value: v })));
    this.scope = pgInput('text', 'general, github.com, python...');
    this.keywords = pgInput('text', 'comma-separated keywords');
    this.lesson = pgEl('textarea', 'pg-input');
    this.lesson.placeholder = 'Example: Always inspect table headers before exporting CSV.';
    const grid = pgEl('div', 'pg-grid');
    grid.append(pgField('Kind', this.kind), pgField('Scope', this.scope), pgField('Keywords', this.keywords));
    const acts = pgEl('div', 'pg-actions');
    acts.append(
      pgButton('Save lesson', 'primary small', () => this.addLesson(), 'check'),
      pgButton('Cancel', 'ghost small', () => this.toggleComposer(false))
    );
    card.append(grid, pgField('Lesson', this.lesson), acts);
    return card;
  },
  buildToolbar() {
    const bar = pgEl('div', 'si-toolbar');
    this.search = pgInput('search', 'Search lessons, scopes, or keywords...');
    this.search.classList.add('si-search');
    this.search.oninput = () => { this.query = this.search.value.trim().toLowerCase(); this.page = 1; this.renderGrid(); };
    this.chipBar = pgEl('div', 'si-chips');
    this.sortSelect = pgEl('select', 'pg-input si-sort');
    this.sortSelect.replaceChildren(
      Object.assign(pgEl('option', '', 'Highest score'), { value: 'score-desc' }),
      Object.assign(pgEl('option', '', 'Most recent'), { value: 'recent' }),
      Object.assign(pgEl('option', '', 'Lowest score'), { value: 'score-asc' })
    );
    this.sortSelect.onchange = () => { this.sort = this.sortSelect.value; this.page = 1; this.renderGrid(); };
    bar.append(this.search, this.chipBar, this.sortSelect);
    return bar;
  },
  toggleComposer(force) {
    this.composerOpen = typeof force === 'boolean' ? force : !this.composerOpen;
    this.addCard.hidden = !this.composerOpen;
    if (this.composerOpen) this.lesson.focus();
  },
  addLesson() {
    const text = this.lesson.value.trim();
    if (!text) return pgToast('Enter lesson text first.', 'danger');
    this.pendingSave = true;
    send({
      op: 'selfImproveAdd',
      kind: this.kind.value,
      scope: this.scope.value.trim() || 'general',
      keywords: this.keywords.value.trim(),
      lesson: text
    });
  },
  renderChips() {
    this.chipBar.replaceChildren(...SI_FILTERS.map(([id, label]) => {
      const btn = pgEl('button', 'ob-chip' + (this.filter === id ? ' on' : ''), label);
      btn.type = 'button';
      btn.onclick = () => { this.filter = id; this.page = 1; this.renderChips(); this.renderGrid(); };
      return btn;
    }));
  },
  filteredItems() {
    const list = this.items.filter(item => {
      const score = (item.successes || 0) - (item.failures || 0);
      if (this.filter === 'weak' && score >= 0) return false;
      if (this.filter !== 'all' && this.filter !== 'weak' && item.kind !== this.filter) return false;
      if (!this.query) return true;
      const hay = [item.lesson, item.scope, item.kind, ...(item.keywords || [])].join(' ').toLowerCase();
      return hay.includes(this.query);
    });
    list.sort((a, b) => {
      const sa = (a.successes || 0) - (a.failures || 0);
      const sb = (b.successes || 0) - (b.failures || 0);
      if (this.sort === 'recent') return (b.updatedAt || 0) - (a.updatedAt || 0);
      if (this.sort === 'score-asc') return sa - sb || (b.updatedAt || 0) - (a.updatedAt || 0);
      return sb - sa || (b.updatedAt || 0) - (a.updatedAt || 0);
    });
    return list;
  },
  buildCard(item) {
    const ok = item.successes || 0;
    const fail = item.failures || 0;
    const total = ok + fail;
    const score = ok - fail;
    const state = score > 0 ? 'ok' : (score < 0 ? 'danger' : 'warn');
    const meta = SI_KIND_META[item.kind] || { label: item.kind || 'Lesson', icon: 'zap', tone: '' };

    const card = pgEl('article', 'si-card is-' + state);
    const head = pgEl('div', 'si-card-head');
    const kindPill = pgEl('span', 'si-kind tone-' + (meta.tone || 'acc'));
    kindPill.innerHTML = uiIcon(meta.icon, 12);
    kindPill.append(pgEl('span', '', meta.label));
    const scope = pgEl('span', 'si-scope', item.scope || 'general');
    scope.title = item.scope || 'general';
    const scoreBadge = pgBadge((score >= 0 ? '+' : '') + score, state);
    head.append(kindPill, scope, scoreBadge);

    const body = pgEl('p', 'si-lesson', item.lesson || '');
    if ((item.lesson || '').length > 130) {
      body.title = 'Click to expand or collapse';
      body.onclick = () => body.classList.toggle('expanded');
    }

    const tags = pgEl('div', 'si-tags');
    const kws = Array.isArray(item.keywords) ? item.keywords : [];
    kws.slice(0, 4).forEach(kw => tags.append(pgEl('span', 'si-tag', kw)));
    if (kws.length > 4) tags.append(pgEl('span', 'si-tag more', '+' + (kws.length - 4)));

    const meter = pgEl('div', 'si-meter');
    const fill = pgEl('div', 'si-meter-fill ' + (total ? (score >= 0 ? 'ok' : 'danger') : 'idle'));
    fill.style.width = total ? Math.round((ok / total) * 100) + '%' : '0%';
    meter.append(fill);

    const foot = pgEl('div', 'si-card-foot');
    const info = pgEl('div', 'si-card-meta');
    const counts = pgEl('span', 'si-counts', '↑ ' + ok + '  ↓ ' + fail);
    info.append(counts);
    if (item.updatedAt) info.append(pgEl('span', 'si-date', pgTime(item.updatedAt)));

    const controls = pgEl('div', 'si-controls');
    const votes = pgEl('div', 'si-vote-group');
    const up = pgEl('button', 'si-vote up', '+1');
    up.type = 'button';
    up.title = 'Mark helpful (+1)';
    up.onclick = () => send({ op: 'selfImproveVote', id: item.id, positive: true });
    const down = pgEl('button', 'si-vote down', '-1');
    down.type = 'button';
    down.title = 'Mark unhelpful (-1)';
    down.onclick = () => send({ op: 'selfImproveVote', id: item.id, positive: false });
    votes.append(up, down);
    const del = pgIconButton('trash', 'Remove lesson', () => pgConfirm('Remove lesson?', 'This learned lesson will be pruned from MochiAgent.', 'Remove', () => send({ op: 'selfImprovePrune', id: item.id })), 'danger');
    controls.append(votes, del);
    foot.append(info, controls);

    card.append(head, body);
    if (kws.length) card.append(tags);
    card.append(meter, foot);
    return card;
  },
  renderGrid() {
    if (!this.items.length) {
      this.grid.replaceChildren(pgEmpty('No lessons yet', 'MochiAgent learns automatically from runs, or click Record lesson above.', 'zap'));
      return;
    }
    const list = this.filteredItems();
    if (!list.length) {
      this.grid.replaceChildren(pgEmpty('No matching lessons', 'Try another keyword or clear the active filter.', 'search'));
      return;
    }
    const slice = pgPageSlice(list, this.page, this.pageSize);
    this.page = slice.page;
    const pager = pgPagerBar(slice, p => { this.page = p; this.renderGrid(); }, n => { this.pageSize = n; this.page = 1; this.renderGrid(); }, [9, 18, 36]);
    this.grid.replaceChildren(...slice.items.map(item => this.buildCard(item)), pager);
  },
  render(payload) {
    if (payload.error) {
      this.pendingSave = false;
      pgToast(payload.error, 'danger');
    } else if (this.pendingSave) {
      this.pendingSave = false;
      this.lesson.value = '';
      this.keywords.value = '';
      this.toggleComposer(false);
      pgToast('Lesson saved.', 'ok');
    }
    this.items = Array.isArray(payload.lessons) ? payload.lessons : [];
    let trusted = 0;
    let neutral = 0;
    let weak = 0;
    this.items.forEach(item => {
      const s = (item.successes || 0) - (item.failures || 0);
      if (s > 0) trusted += 1;
      else if (s < 0) weak += 1;
      else neutral += 1;
    });
    this.stats.replaceChildren(
      pgStat('Total lessons', String(this.items.length), 'acc'),
      pgStat('Trusted (+)', String(trusted), 'ok'),
      pgStat('Neutral (0)', String(neutral), neutral ? 'warn' : ''),
      pgStat('Weak (-)', String(weak), weak ? 'danger' : '')
    );
    const sumIco = pgEl('span', 'si-summary-ico');
    sumIco.innerHTML = uiIcon('zap', 13);
    this.summary.replaceChildren(sumIco, pgEl('span', '', payload.summary || 'Self-improvement ready.'));
    this.renderChips();
    this.renderGrid();
  },
  open() { send({ op: 'selfImprovePage' }); }
};

window.selfImproveRender = payload => { if (payload) SELF_IMPROVE_PAGE.render(payload); };
pgRegister(SELF_IMPROVE_PAGE);

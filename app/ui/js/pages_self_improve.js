const SI_KINDS = [
  ['tool', 'Tool guidance'],
  ['guardrail', 'Domain guardrail'],
  ['worker', 'Worker profile']
];

const SELF_IMPROVE_PAGE = {
  name: 'self_improve',
  group: 'knowledge',
  icon: 'zap',
  title: 'Self-Improve',
  description: 'Learned harness lessons automatically extracted from runs, with voting and pruning.',
  setup(view) {
    this.summary = pgEl('div', 'pg-status');
    const addCard = pgCard('Record lesson', 'Add a verified rule or workflow lesson that MochiAgent injects into future matching tasks.');
    this.kind = pgEl('select', 'pg-input');
    this.kind.replaceChildren(...SI_KINDS.map(([v, l]) => { const o = pgEl('option', '', l); o.value = v; return o; }));
    this.scope = pgInput('text', 'general, github.com, python...');
    this.keywords = pgInput('text', 'comma-separated keywords');
    this.lesson = pgEl('textarea', 'pg-input');
    this.lesson.placeholder = 'Example: Always inspect table headers before exporting CSV.';
    const grid = pgEl('div', 'pg-grid');
    grid.append(pgField('Kind', this.kind), pgField('Scope', this.scope), pgField('Keywords', this.keywords));
    const addActions = pgEl('div', 'pg-actions');
    addActions.append(pgButton('Save lesson', 'primary', () => this.addLesson(), 'plus'));
    addCard.append(grid, pgField('Lesson', this.lesson), addActions);
    this.listCard = pgCard('Learned lessons', 'Strong lessons (+score) are automatically prioritized; weak lessons can be pruned.');
    this.list = pgEl('div', 'pg-stack-list');
    this.listCard.append(this.list);
    const stack = pgEl('div', 'pg-stack-list');
    stack.append(this.summary, addCard, this.listCard);
    view.body.append(stack);
  },
  addLesson() {
    const text = this.lesson.value.trim();
    if (!text) return pgToast('Enter lesson text first.', 'danger');
    send({
      op: 'selfImproveAdd',
      kind: this.kind.value,
      scope: this.scope.value.trim() || 'general',
      keywords: this.keywords.value.trim(),
      lesson: text
    });
    this.lesson.value = '';
  },
  render(payload) {
    if (payload.error) pgToast(payload.error, 'danger');
    this.summary.textContent = payload.summary || 'Self-improvement ready.';
    const items = Array.isArray(payload.lessons) ? payload.lessons : [];
    if (!items.length) {
      this.list.replaceChildren(pgEmpty('No lessons yet', 'MochiAgent learns automatically from runs, or add a lesson above.', 'zap'));
      return;
    }
    this.list.replaceChildren(...items.map(item => {
      const score = (item.successes || 0) - (item.failures || 0);
      const tone = score > 0 ? 'ok' : (score < 0 ? 'danger' : 'warn');
      const kw = (item.keywords || []).length ? (' · ' + item.keywords.join(', ')) : '';
      const meta = item.kind + ' · ' + item.scope + ' · +' + item.successes + ' / -' + item.failures + kw;
      const actions = [
        pgBadge((score >= 0 ? '+' : '') + score, tone),
        pgButton('+1', 'ghost small', () => send({ op: 'selfImproveVote', id: item.id, positive: true })),
        pgButton('-1', 'ghost small', () => send({ op: 'selfImproveVote', id: item.id, positive: false })),
        pgIconButton('trash', 'Remove lesson', () => send({ op: 'selfImprovePrune', id: item.id }), 'danger')
      ];
      return pgRow(item.lesson, meta, actions, 'zap');
    }));
  },
  open() { send({ op: 'selfImprovePage' }); }
};

window.selfImproveRender = payload => { if (payload) SELF_IMPROVE_PAGE.render(payload); };
pgRegister(SELF_IMPROVE_PAGE);

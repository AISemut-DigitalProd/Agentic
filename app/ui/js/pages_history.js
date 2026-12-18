const HISTORY_RANGES = [['day', 'Today'], ['week', '7 days'], ['month', '30 days'], ['all', 'All']];
const HISTORY_PAGE = {
  name: 'history',
  title: 'History',
  range: 'week',
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search threads and prompts…', (q) => { this.query = q; this.open(); });
    const ranges = pgEl('div', 'pg-tabs');
    HISTORY_RANGES.forEach(([value, label]) => ranges.append(this.rangeButton(value, label)));
    search.bar.append(ranges);
    view.head.after(search.bar);
    this.ranges = ranges;
  },
  rangeButton(value, label) {
    const button = pgEl('button', 'pg-tab', label);
    button.dataset.range = value;
    button.onclick = () => { this.range = value; this.open(); };
    return button;
  },
  open() {
    this.ranges.querySelectorAll('.pg-tab').forEach((b) => b.classList.toggle('on', b.dataset.range === this.range));
    send({ op: 'histPage', range: this.range, q: this.query });
  }
};

function historyThreadRow(thread) {
  const row = pgEl('div', 'mem-card pg-row pg-click');
  const text = pgEl('div', 'mem-txt');
  text.append(pgEl('div', 'pg-title', thread.title || 'Untitled thread'));
  text.append(pgEl('div', 'pg-meta', pgTime(thread.updatedAt) + ' · ' + thread.outputCount + ' outputs'));
  row.append(text);
  row.onclick = () => {
    send({ op: 'histOpen', id: String(thread.id) });
    window.plPane('agent');
  };
  return row;
}

function historyPromptRow(prompt) {
  const row = pgEl('div', 'mem-card pg-row pg-click');
  row.append(pgEl('div', 'mem-txt', prompt));
  row.onclick = () => send({ op: 'histOpen', text: prompt });
  return row;
}

window.histRender = function (history) {
  const threads = Array.isArray(history?.threads) ? history.threads : [];
  const prompts = Array.isArray(history?.prompts) ? history.prompts : [];
  const body = HISTORY_PAGE.view.body;
  if (!threads.length && !prompts.length) {
    body.replaceChildren(pgEmpty('Nothing found', 'Try another range or keyword.'));
    return;
  }
  body.replaceChildren(
    pgEl('div', 'pg-section', 'Threads'), ...threads.map(historyThreadRow),
    pgEl('div', 'pg-section', 'Prompts'), ...prompts.map(historyPromptRow)
  );
};

window.histFillPrompt = function (text) {
  const prompt = document.getElementById('prompt');
  window.plPane('agent');
  prompt.value = String(text || '');
  prompt.focus();
};

pgRegister(HISTORY_PAGE);

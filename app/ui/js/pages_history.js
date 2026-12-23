const HISTORY_RANGES = [['day', 'Hari ini'], ['week', '7 hari'], ['month', '30 hari'], ['all', 'Semua']];
const HISTORY_PAGE = {
  name: 'history',
  group: 'knowledge',
  icon: 'clock',
  description: 'Percakapan dan prompt lama, bisa dicari dan dipakai ulang.',
  title: 'Riwayat',
  range: 'week',
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Cari percakapan dan prompt…', (q) => { this.query = q; this.open(); });
    const ranges = pgEl('div', 'pg-tabs');
    HISTORY_RANGES.forEach(([value, label]) => ranges.append(this.rangeButton(value, label)));
    search.bar.append(ranges);
    view.head.after(search.bar);
    this.ranges = ranges;
  },
  rangeButton(value, label) {
    const button = pgEl('button', 'pg-tab', label);
    button.type = 'button';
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
  const row = pgEl('div', 'pg-item pg-click');
  const text = pgEl('div', 'mem-txt');
  text.append(pgEl('div', 'pg-title', thread.title || 'Percakapan tanpa judul'));
  text.append(pgEl('div', 'pg-meta', pgTime(thread.updatedAt) + ' · ' + thread.outputCount + ' output'));
  row.append(text);
  row.onclick = () => {
    send({ op: 'histOpen', id: String(thread.id) });
    window.plPane('agent');
  };
  return row;
}

function historyPromptRow(prompt) {
  const row = pgEl('div', 'pg-item pg-click');
  row.append(pgEl('div', 'mem-txt', prompt));
  row.onclick = () => send({ op: 'histOpen', text: prompt });
  return row;
}

window.histRender = function (history) {
  const threads = Array.isArray(history?.threads) ? history.threads : [];
  const prompts = Array.isArray(history?.prompts) ? history.prompts : [];
  const body = HISTORY_PAGE.view.body;
  if (!threads.length && !prompts.length) {
    body.replaceChildren(pgEmpty('Tidak ditemukan', 'Coba rentang waktu atau kata kunci lain.'));
    return;
  }
  body.replaceChildren(
    pgEl('div', 'pg-section', 'Percakapan'), ...threads.map(historyThreadRow),
    pgEl('div', 'pg-section', 'Prompt'), ...prompts.map(historyPromptRow)
  );
};

window.histFillPrompt = function (text) {
  const prompt = document.getElementById('prompt');
  window.plPane('agent');
  prompt.value = String(text || '');
  prompt.focus();
};

pgRegister(HISTORY_PAGE);

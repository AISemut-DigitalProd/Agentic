const HISTORY_RANGES = [
  { id: 'day', label: 'Hari ini' },
  { id: 'week', label: '7 hari' },
  { id: 'month', label: '30 hari' },
  { id: 'all', label: 'Semua' }
];
const HISTORY_DEFAULT_RANGE = 'week';
const HISTORY_PROMPT_PREVIEW_LENGTH = 120;

const HISTORY_PAGE = {
  name: 'history',
  group: 'knowledge',
  icon: 'clock',
  description: 'Percakapan dan prompt lama, bisa dicari dan dipakai ulang.',
  title: 'Riwayat',
  range: HISTORY_DEFAULT_RANGE,
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Cari percakapan dan prompt…', query => { this.query = query; this.load(); });
    this.tabs = pgTabs(HISTORY_RANGES, range => { this.range = range; this.load(); });
    search.bar.append(this.tabs.bar);
    view.head.after(search.bar);
  },
  load() { send({ op: 'histPage', range: this.range, q: this.query }); },
  open() { this.tabs.select(this.range); }
};

function historyThreadRow(thread) {
  const outputs = thread.outputCount ? ' · ' + thread.outputCount + ' output' : '';
  const meta = pgTime(thread.updatedAt) + outputs;
  const row = pgRow(thread.title || 'Percakapan tanpa judul', meta, [threadDeleteButton(thread)], 'chat');
  row.classList.add('pg-click');
  row.onclick = () => {
    send({ op: 'histOpen', id: String(thread.id) });
    window.plPane('agent');
  };
  return row;
}

function historyPromptRow(prompt) {
  const preview = prompt.length > HISTORY_PROMPT_PREVIEW_LENGTH ? prompt.slice(0, HISTORY_PROMPT_PREVIEW_LENGTH) + '…' : prompt;
  const row = pgRow(preview, null, [], 'send');
  row.classList.add('pg-click');
  row.title = prompt;
  row.onclick = () => send({ op: 'histOpen', text: prompt });
  return row;
}

function historyGroup(title, rows) {
  const card = pgCard();
  card.append(pgSection(title, rows.length), ...rows);
  return card;
}

window.histRender = function (history) {
  const threads = Array.isArray(history?.threads) ? history.threads : [];
  const prompts = Array.isArray(history?.prompts) ? history.prompts : [];
  if (!HISTORY_PAGE.view) return;
  const body = HISTORY_PAGE.view.body;
  if (!threads.length && !prompts.length) {
    body.replaceChildren(pgEmpty('Tidak ditemukan', 'Coba rentang waktu atau kata kunci lain.', 'search'));
    return;
  }
  const groups = [];
  if (threads.length) groups.push(historyGroup('Percakapan', threads.map(historyThreadRow)));
  if (prompts.length) groups.push(historyGroup('Prompt', prompts.map(historyPromptRow)));
  body.replaceChildren(...groups);
};

window.histFillPrompt = function (text) {
  const prompt = document.getElementById('prompt');
  window.plPane('agent');
  prompt.value = String(text || '');
  prompt.focus();
};

pgRegister(HISTORY_PAGE);

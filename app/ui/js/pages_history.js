const HISTORY_RANGES = [
  { id: 'day', label: 'Today' },
  { id: 'week', label: '7 days' },
  { id: 'month', label: '30 days' },
  { id: 'all', label: 'All' }
];
const HISTORY_DEFAULT_RANGE = 'all';
const HISTORY_PROMPT_PREVIEW_LENGTH = 120;

const HISTORY_PAGE = {
  name: 'history',
  group: 'knowledge',
  icon: 'clock',
  description: 'Past conversations and prompts you can search and reuse.',
  title: 'History',
  range: HISTORY_DEFAULT_RANGE,
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search conversations and prompts…', query => { this.query = query; this.load(); });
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
  const row = pgRow(thread.title || 'Untitled conversation', meta, [threadDeleteButton(thread)], 'chat');
  row.classList.add('pg-click');
  row.onclick = () => {
    if (window.agentCloseOutputPane) window.agentCloseOutputPane();
    if (typeof setSidebarOpen === 'function') setSidebarOpen(false);
    send({ op: 'histOpen', id: String(thread.id) });
    window.plPane('agent');
  };
  return row;
}

function historyPromptReuseButton(prompt) {
  return pgIconButton('send', 'Copy prompt to composer', e => {
    e.stopPropagation();
    window.histFillPrompt(prompt);
  });
}

function historyPromptRow(prompt) {
  const preview = prompt.length > HISTORY_PROMPT_PREVIEW_LENGTH ? prompt.slice(0, HISTORY_PROMPT_PREVIEW_LENGTH) + '…' : prompt;
  const row = pgRow(preview, null, [historyPromptReuseButton(prompt)], 'chat');
  row.classList.add('pg-click');
  row.title = prompt;
  row.onclick = () => {
    if (window.agentCloseOutputPane) window.agentCloseOutputPane();
    if (typeof setSidebarOpen === 'function') setSidebarOpen(false);
    send({ op: 'histOpen', text: prompt });
    window.plPane('agent');
  };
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
    body.replaceChildren(pgEmpty('No matches found', 'Try another time range or keyword.', 'search'));
    return;
  }
  const groups = [];
  if (threads.length) groups.push(historyGroup('Conversations', threads.map(historyThreadRow)));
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

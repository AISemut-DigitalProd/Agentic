const RECENT_PROMPTS_LIMIT = 5;
const RECENT_PROMPTS_COLLAPSED = 2;
const RECENT_PROMPTS_ID = 'recentPrompts';
let recentPromptsExpanded = false;
let lastRecentPromptsList = [];

function closeOutputPane() {
  if (window.agentCloseOutputPane) window.agentCloseOutputPane();
}

function fillPromptWith(text) {
  const prompt = document.getElementById('prompt');
  prompt.value = text;
  prompt.dispatchEvent(new Event('input'));
  prompt.focus();
}

function recentPromptButton(text) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'recent-prompt';
  btn.title = text;
  const label = document.createElement('span');
  label.className = 'recent-prompt-text';
  label.textContent = text;
  const arrow = document.createElement('span');
  arrow.className = 'recent-prompt-arrow';
  arrow.textContent = '›';
  btn.append(label, arrow);
  btn.onclick = () => {
    closeOutputPane();
    if (typeof setSidebarOpen === 'function') setSidebarOpen(false);
    send({ op: 'histOpen', text: text });
    if (window.plPane) window.plPane('agent');
  };
  return btn;
}

window.agentThreadsRender = function (threads, activeId) {
  const list = Array.isArray(threads) ? threads.filter(function (t) { return t && t.id; }) : [];
  window.__agentThreads = list;
  window.__agentActiveThread = activeId || null;
  renderSidebarThreads(list, activeId);
};

window.agentHistoryRender = function (list) {
  lastRecentPromptsList = Array.isArray(list) ? list : [];
  const target = document.getElementById(RECENT_PROMPTS_ID);
  if (!target) return;
  const seen = new Set();
  const items = [];
  const raw = lastRecentPromptsList.filter(Boolean).slice().reverse();
  for (const entry of raw) {
    const clean = String(entry).trim();
    const key = clean.toLowerCase();
    if (!clean || seen.has(key)) continue;
    seen.add(key);
    items.push(clean);
    if (items.length >= RECENT_PROMPTS_LIMIT) break;
  }
  target.hidden = !items.length;
  if (!items.length) return target.replaceChildren();

  const hasMore = items.length > RECENT_PROMPTS_COLLAPSED;
  const shown = recentPromptsExpanded ? items : items.slice(0, RECENT_PROMPTS_COLLAPSED);

  const head = document.createElement('div');
  head.className = 'recent-head';
  const title = document.createElement('span');
  title.textContent = typeof t === 'function' && t('nav.history') !== 'nav.history' ? t('nav.history') : 'Recent';
  head.append(title);

  if (hasMore) {
    const toggle = document.createElement('button');
    toggle.type = 'button';
    toggle.className = 'recent-toggle';
    toggle.setAttribute('aria-expanded', String(recentPromptsExpanded));
    toggle.textContent = recentPromptsExpanded ? 'Show less ▴' : 'Show all (' + items.length + ') ▾';
    toggle.onclick = e => {
      e.stopPropagation();
      recentPromptsExpanded = !recentPromptsExpanded;
      window.agentHistoryRender(lastRecentPromptsList);
    };
    head.append(toggle);
  }

  target.replaceChildren(head, ...shown.map(recentPromptButton));
};

document.getElementById('agentNew').onclick = () => {
  closeOutputPane();
  send({ op: 'agentNew' });
  resetWelcomeView();
  stepGroup = null;
  resetSessionTokens();
  hideLiveStrip();
  window.__agentRenderedCount = 0;
  send({ op: 'histList' });
};

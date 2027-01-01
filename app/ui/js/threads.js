const RECENT_PROMPTS_LIMIT = 5;
const RECENT_PROMPTS_ID = 'recentPrompts';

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
  btn.textContent = text;
  btn.title = text;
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
  const target = document.getElementById(RECENT_PROMPTS_ID);
  if (!target) return;
  const items = Array.isArray(list) ? list.filter(Boolean).slice(-RECENT_PROMPTS_LIMIT).reverse() : [];
  target.hidden = !items.length;
  target.replaceChildren(...items.map(recentPromptButton));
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

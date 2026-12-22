const RECENT_ITEMS_LIMIT = 5;

function closeOutputPane() {
  if (window.agentCloseOutputPane) window.agentCloseOutputPane();
}

function recentItemButton(title, threadId) {
  const btn = document.createElement('button');
  btn.className = 'ag-rec-item';
  btn.title = title;
  btn.innerHTML = '<span class="ri-ico">↺</span><span class="ri-txt"></span><span class="ri-go">↗</span>';
  btn.querySelector('.ri-txt').textContent = title;
  if (threadId) btn.dataset.threadId = threadId;
  return btn;
}

function threadButton(t, activeId) {
  const btn = recentItemButton(String(t.title || 'Untitled thread'), String(t.id));
  btn.title = String(t.title || '');
  if (activeId && t.id === activeId) btn.classList.add('active');
  const count = Number(t.outputCount || 0);
  if (count > 0) {
    const badge = document.createElement('b');
    badge.className = 'ri-badge';
    badge.textContent = String(count);
    btn.insertBefore(badge, btn.querySelector('.ri-go'));
  }
  btn.onclick = function () {
    closeOutputPane();
    send({ op: 'agentLoadThread', id: String(t.id) });
  };
  return btn;
}

window.agentThreadsRender = function (threads, activeId) {
  const list = Array.isArray(threads) ? threads.filter(function (t) { return t && t.id; }) : [];
  window.__agentThreads = list;
  window.__agentActiveThread = activeId || null;
  const recents = document.getElementById('recentChats');
  const recentsList = document.getElementById('recentChatsList');
  if (recentsList) {
    recentsList.innerHTML = '';
    list.slice(0, RECENT_ITEMS_LIMIT).forEach(function (t) { recentsList.appendChild(threadButton(t, activeId)); });
  }
  if (recents) recents.hidden = !list.length;
  renderSidebarThreads(list, activeId);
};

window.agentHistoryRender = function (list) {
  const wrap = document.getElementById('recentChats');
  const target = document.getElementById('recentChatsList');
  if (!wrap || !target) return;
  const items = Array.isArray(list) ? list.filter(Boolean).slice(-RECENT_ITEMS_LIMIT).reverse() : [];
  if (!items.length) { wrap.hidden = true; return; }
  target.innerHTML = '';
  items.forEach(function (p) {
    const btn = recentItemButton(p);
    btn.onclick = function () {
      const pr = document.getElementById('prompt');
      if (pr) { pr.value = p; pr.focus(); }
    };
    target.appendChild(btn);
  });
  wrap.hidden = false;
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

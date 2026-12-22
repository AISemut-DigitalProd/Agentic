const SIDEBAR_THREAD_LIMIT = 30;
const SIDEBAR_EMPTY_TEXT = 'No threads yet';

function sidebarThreadButton(thread, activeId) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'cx-thread';
  btn.textContent = String(thread.title || 'Untitled thread');
  btn.title = btn.textContent;
  btn.classList.toggle('active', Boolean(activeId) && thread.id === activeId);
  btn.onclick = function () {
    if (window.agentCloseOutputPane) window.agentCloseOutputPane();
    window.plPane('agent');
    resetSessionTokens();
    send({ op: 'agentLoadThread', id: String(thread.id) });
  };
  return btn;
}

function renderSidebarThreads(threads, activeId) {
  const target = document.getElementById('cxThreads');
  if (!target) return;
  target.innerHTML = '';
  if (!threads.length) {
    const empty = document.createElement('div');
    empty.className = 'cx-empty-th';
    empty.textContent = SIDEBAR_EMPTY_TEXT;
    target.appendChild(empty);
    return;
  }
  threads.slice(0, SIDEBAR_THREAD_LIMIT).forEach(t => target.appendChild(sidebarThreadButton(t, activeId)));
}

function forwardClick(sourceId, targetId, beforeClick) {
  const source = document.getElementById(sourceId);
  if (!source) return;
  source.onclick = function () {
    if (beforeClick) beforeClick();
    document.getElementById(targetId).click();
  };
}

forwardClick('cxNewThread', 'agentNew', () => window.plPane('agent'));
forwardClick('cxMemory', 'agentMem');
renderSidebarThreads([], null);

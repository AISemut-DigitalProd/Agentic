const SIDEBAR_THREAD_LIMIT = 200;
const SIDEBAR_EMPTY_TEXT = 'Belum ada riwayat';
const SIDEBAR_NO_MATCH_TEXT = 'Tidak ada chat yang cocok';
const SIDEBAR_UNTITLED = 'Tanpa judul';

let sidebarThreads = [];
let sidebarActiveId = null;
let sidebarQuery = '';

function sidebarThreadButton(thread) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'cx-thread';
  btn.textContent = String(thread.title || SIDEBAR_UNTITLED);
  btn.title = btn.textContent;
  btn.onclick = function () {
    if (window.agentCloseOutputPane) window.agentCloseOutputPane();
    window.plPane('agent');
    resetSessionTokens();
    send({ op: 'agentLoadThread', id: String(thread.id) });
  };
  btn.ondblclick = () => beginThreadRename(btn, thread);
  return btn;
}

function sidebarThreadRow(thread, activeId) {
  const row = document.createElement('div');
  row.className = 'cx-thread-row';
  row.classList.toggle('active', Boolean(activeId) && thread.id === activeId);
  row.append(sidebarThreadButton(thread), threadDeleteButton(thread));
  return row;
}

function sidebarMessage(text) {
  const note = document.createElement('div');
  note.className = 'cx-empty-th';
  note.textContent = text;
  return note;
}

function sidebarGroupNodes(group, activeId) {
  const buttons = group.items.map(thread => sidebarThreadRow(thread, activeId));
  if (!group.label) return buttons;
  const title = document.createElement('div');
  title.className = 'cx-group-title';
  title.textContent = group.label;
  return [title, ...buttons];
}

function filterSidebarThreads(threads, query) {
  const needle = query.trim().toLowerCase();
  if (!needle) return threads;
  return threads.filter(thread => String(thread.title || '').toLowerCase().includes(needle));
}

function renderSidebarThreads(threads, activeId) {
  const target = document.getElementById('cxThreads');
  if (!target) return;
  sidebarThreads = threads;
  sidebarActiveId = activeId;
  target.innerHTML = '';
  if (!threads.length) return target.appendChild(sidebarMessage(SIDEBAR_EMPTY_TEXT));
  const shown = filterSidebarThreads(threads, sidebarQuery).slice(0, SIDEBAR_THREAD_LIMIT);
  if (!shown.length) return target.appendChild(sidebarMessage(SIDEBAR_NO_MATCH_TEXT));
  groupThreadsByDate(shown).forEach(group => target.append(...sidebarGroupNodes(group, activeId)));
}

document.getElementById('cxSearch').addEventListener('input', function () {
  sidebarQuery = this.value;
  renderSidebarThreads(sidebarThreads, sidebarActiveId);
});

document.getElementById('cxNewThread').onclick = function () {
  window.plPane('agent');
  document.getElementById('agentNew').click();
};
renderSidebarThreads([], null);

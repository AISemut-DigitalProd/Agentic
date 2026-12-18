const MEMORY_EMPTY_ICON = '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>';
const MEMORY_ROW_ICON = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>';

let memItems = [];
let memQuery = '';

function renderMemEmpty(box) {
  const title = memItems.length ? 'No matching memories' : 'No memories yet';
  const sub = memItems.length ? 'Try another search keyword.' : 'Ask Agent to remember preferences, notes, or facts.';
  box.innerHTML = '<div class="dl-empty"><div class="dl-empty-ico">' + MEMORY_EMPTY_ICON + '</div><b>' + title + '</b><span>' + sub + '</span></div>';
}

function memoryRow(item) {
  const row = document.createElement('div');
  row.className = 'mem-card';
  row.innerHTML = '<div class="mem-ico">' + MEMORY_ROW_ICON + '</div>' +
    '<div class="mem-txt"></div>' +
    '<button class="mem-del" title="Delete memory" aria-label="Delete">✕</button>';
  row.querySelector('.mem-txt').textContent = item.m;
  row.querySelector('.mem-del').onclick = () => send({ op: 'memDel', i: item.i });
  return row;
}

function renderMemList() {
  const box = document.getElementById('memList');
  const cnt = document.getElementById('memCount');
  if (!box) return;
  if (cnt) cnt.textContent = String(memItems.length);
  box.innerHTML = '';
  const filtered = memItems
    .map((m, i) => ({ m: String(m), i }))
    .filter((x) => !memQuery || x.m.toLowerCase().includes(memQuery));
  if (!filtered.length) {
    renderMemEmpty(box);
    return;
  }
  filtered.forEach(item => box.appendChild(memoryRow(item)));
}

window.memRender = function (list) {
  memItems = Array.isArray(list) ? list : [];
  renderMemList();
};

document.getElementById('memSearch').oninput = (e) => {
  memQuery = (e.target.value || '').trim().toLowerCase();
  renderMemList();
};
document.getElementById('agentMem').onclick = () => {
  window.plPane('memory');
  send({ op: 'memList' });
};
document.getElementById('agentSaveSkill').onclick = () => send({ op: 'agentSaveSessionSkill' });
document.getElementById('memBack').onclick = () => window.plPane('agent');
document.getElementById('memClear').onclick = () => send({ op: 'memClear' });

const MEMORY_EMPTY_ICON = '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0-4 10.5V16h8v-2.5A6 6 0 0 0 12 3z"/><path d="M9 20h6"/></svg>';
const MEMORY_ROW_ICON = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 3h14v18l-7-4-7 4z"/></svg>';
const MEMORY_DELETE_ICON = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';

let memItems = [];
let memQuery = '';

function renderMemEmpty(box) {
  const title = memItems.length ? 'Tidak ada memori yang cocok' : 'Belum ada memori';
  const sub = memItems.length ? 'Coba kata kunci lain.' : 'Minta Agent mengingat preferensi, catatan, atau fakta.';
  box.innerHTML = '<div class="dl-empty"><div class="dl-empty-ico">' + MEMORY_EMPTY_ICON + '</div><b>' + title + '</b><span>' + sub + '</span></div>';
}

function memoryRow(item) {
  const row = document.createElement('div');
  row.className = 'mem-card';
  row.innerHTML = '<div class="mem-ico">' + MEMORY_ROW_ICON + '</div>' +
    '<div class="mem-txt"></div>' +
    '<button type="button" class="mem-del" title="Hapus memori" aria-label="Hapus memori">' + MEMORY_DELETE_ICON + '</button>';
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

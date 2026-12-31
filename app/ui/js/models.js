const MODEL_MENU_MAX_WIDTH = 380;
const MODEL_MENU_MIN_WIDTH = 220;
const MODEL_MENU_MAX_HEIGHT = 360;
const MODEL_MENU_MIN_HEIGHT = 140;
const MODEL_MENU_EDGE = 8;
const MODEL_MENU_GAP = 6;
const AUTO_MODEL_LABEL = 'auto';
const MODEL_AUTO_MIN_COUNT = 2;
const MODEL_MANAGE_LABEL = 'Kelola model…';

let chosenModel = '';
let modelFilter = '';

function positionModelMenu() {
  const menu = document.getElementById('modelMenu');
  const btn = document.getElementById('modelBtn');
  if (!menu || !btn) return;
  const r = btn.getBoundingClientRect();
  const width = Math.min(MODEL_MENU_MAX_WIDTH, Math.max(MODEL_MENU_MIN_WIDTH, window.innerWidth - 2 * MODEL_MENU_EDGE));
  menu.style.width = width + 'px';
  menu.style.left = Math.max(MODEL_MENU_EDGE, Math.min(r.left, window.innerWidth - width - MODEL_MENU_EDGE)) + 'px';
  menu.style.bottom = (window.innerHeight - r.top + MODEL_MENU_GAP) + 'px';
  menu.style.maxHeight = Math.min(MODEL_MENU_MAX_HEIGHT, Math.max(MODEL_MENU_MIN_HEIGHT, r.top - 2 * MODEL_MENU_EDGE)) + 'px';
}

function setModelLabel(value) {
  document.getElementById('modelNow').textContent = value || AUTO_MODEL_LABEL;
}

function modelRow(menu, list, label, value) {
  const d = document.createElement('div');
  d.className = 'mi' + (value === chosenModel ? ' on' : '');
  d.textContent = label;
  d.title = label;
  d.onclick = () => {
    chosenModel = value;
    setModelLabel(value);
    window.cliBadgeRefresh();
    menu.classList.remove('open');
    renderModels(list);
  };
  return d;
}

function rebuildModelRows(menu, rows, list) {
  rows.innerHTML = '';
  const q = modelFilter.trim().toLowerCase();
  if ((list || []).length >= MODEL_AUTO_MIN_COUNT) rows.appendChild(modelRow(menu, list, 'Otomatis (bergiliran)', ''));
  const shown = (list || []).filter(m => !q || String(m).toLowerCase().includes(q));
  shown.forEach(m => rows.appendChild(modelRow(menu, list, m, m)));
  if (!shown.length && q) {
    const empty = document.createElement('div');
    empty.className = 'mempty';
    empty.textContent = 'Tidak ada model yang cocok dengan “' + modelFilter + '”.';
    rows.appendChild(empty);
  }
  rows.appendChild(manageModelsRow(menu));
}

function manageModelsRow(menu) {
  const row = document.createElement('div');
  row.className = 'mi mmanage';
  row.textContent = MODEL_MANAGE_LABEL;
  row.onclick = () => {
    menu.classList.remove('open');
    pgOpen(MODELS_PAGE);
  };
  return row;
}

function renderModels(list) {
  const menu = document.getElementById('modelMenu');
  if (!menu) return;
  menu.innerHTML = '';
  const search = document.createElement('input');
  search.className = 'msearch';
  search.type = 'search';
  search.placeholder = 'Cari ' + ((list || []).length) + ' model…';
  search.value = modelFilter;
  const rows = document.createElement('div');
  menu.appendChild(search);
  menu.appendChild(rows);
  search.oninput = () => { modelFilter = search.value; rebuildModelRows(menu, rows, list); };
  search.onclick = e => e.stopPropagation();
  rebuildModelRows(menu, rows, list);
  window.__models = list || [];
  setupCardSync(window.__models);
  positionModelMenu();
}

window.agentModels = function (list) {
  renderModels(list);
  if (!window.__cliAgents) send({ op: 'cliAgentsPage' });
};

document.getElementById('modelBtn').onclick = function (e) {
  if (e && e.stopPropagation) e.stopPropagation();
  const menu = document.getElementById('modelMenu');
  if (!menu) return;
  const open = menu.classList.toggle('open');
  if (!open) return;
  modelFilter = '';
  positionModelMenu();
  if (window.__models) renderModels(window.__models);
  send({ op: 'agentModels' });
  requestAnimationFrame(positionModelMenu);
};
window.addEventListener('resize', positionModelMenu);
document.getElementById('modelMenu').addEventListener('wheel', function (e) { e.stopPropagation(); }, { passive: true });
document.addEventListener('click', e => {
  if (!e.target.closest || !e.target.closest('.composer')) {
    document.getElementById('modelMenu').classList.remove('open');
  }
});

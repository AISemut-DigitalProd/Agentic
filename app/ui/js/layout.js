const LAYOUT_SIDE = 'side';
const LAYOUT_SPLIT = 'split';
const LAYOUT_FULL = 'full';
const LAYOUT_BUTTON_KEYS = { [LAYOUT_SIDE]: 'topbar.fullTab', [LAYOUT_SPLIT]: 'topbar.fullTab', [LAYOUT_FULL]: 'topbar.side' };
const SPLIT_BUTTON_KEYS = { [LAYOUT_SIDE]: 'topbar.split', [LAYOUT_SPLIT]: 'topbar.side', [LAYOUT_FULL]: 'topbar.split' };
const LAYOUT_BUTTON_FALLBACK = { [LAYOUT_SIDE]: 'Full Tab', [LAYOUT_SPLIT]: 'Full Tab', [LAYOUT_FULL]: 'Side' };
const SPLIT_BUTTON_FALLBACK = { [LAYOUT_SIDE]: 'Split', [LAYOUT_SPLIT]: 'Side', [LAYOUT_FULL]: 'Split' };
const FULL_LAYOUT_BODY_CLASS = 'agent-full';

let panelLayout = LAYOUT_FULL;

function layoutTr(key, fallback) {
  return typeof t === 'function' ? t(key) : fallback;
}

function renderLayout() {
  const layoutBtn = document.getElementById('agentLayout');
  const splitBtn = document.getElementById('agentSplit');
  if (layoutBtn) {
    layoutBtn.textContent = layoutTr(LAYOUT_BUTTON_KEYS[panelLayout], LAYOUT_BUTTON_FALLBACK[panelLayout]);
    layoutBtn.classList.toggle('on', panelLayout === LAYOUT_SIDE);
    layoutBtn.setAttribute('aria-pressed', String(panelLayout === LAYOUT_SIDE));
  }
  if (splitBtn) {
    splitBtn.textContent = layoutTr(SPLIT_BUTTON_KEYS[panelLayout], SPLIT_BUTTON_FALLBACK[panelLayout]);
    splitBtn.classList.toggle('on', panelLayout === LAYOUT_SPLIT);
    splitBtn.setAttribute('aria-pressed', String(panelLayout === LAYOUT_SPLIT));
  }
  document.body.classList.toggle(FULL_LAYOUT_BODY_CLASS, panelLayout === LAYOUT_FULL);
  setSidebarOpen(false);
}

window.syncPanelLayout = function (mode) {
  if (mode !== LAYOUT_SIDE && mode !== LAYOUT_SPLIT && mode !== LAYOUT_FULL) return;
  if (panelLayout === mode) return;
  panelLayout = mode;
  renderLayout();
  if (panelLayout !== LAYOUT_FULL && window.agentCloseOutputPane) window.agentCloseOutputPane();
};

window.setPanelLayout = function (mode) {
  if (mode !== LAYOUT_SIDE && mode !== LAYOUT_SPLIT && mode !== LAYOUT_FULL) return;
  if (panelLayout === mode) return;
  panelLayout = mode;
  send({ op: 'agentLayout', mode: panelLayout });
  renderLayout();
  if (panelLayout !== LAYOUT_FULL && window.agentCloseOutputPane) window.agentCloseOutputPane();
};

window.isFullLayout = () => panelLayout === LAYOUT_FULL;

document.getElementById('agentLayout').onclick = function () {
  window.setPanelLayout(panelLayout === LAYOUT_FULL ? LAYOUT_SIDE : LAYOUT_FULL);
};

document.getElementById('agentSplit').onclick = function () {
  window.setPanelLayout(panelLayout === LAYOUT_SPLIT ? LAYOUT_SIDE : LAYOUT_SPLIT);
};

if (typeof i18nOnChange === 'function') i18nOnChange(() => renderLayout());
renderLayout();

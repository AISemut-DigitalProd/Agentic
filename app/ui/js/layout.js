const LAYOUT_SIDE = 'side';
const LAYOUT_SPLIT = 'split';
const LAYOUT_FULL = 'full';
const LAYOUT_BUTTON_LABELS = { [LAYOUT_SIDE]: 'Full Tab', [LAYOUT_SPLIT]: 'Full Tab', [LAYOUT_FULL]: 'Side' };
const SPLIT_BUTTON_LABELS = { [LAYOUT_SIDE]: 'Split', [LAYOUT_SPLIT]: 'Side', [LAYOUT_FULL]: 'Split' };
const FULL_LAYOUT_BODY_CLASS = 'agent-full';

let panelLayout = LAYOUT_FULL;

function renderLayout() {
  document.getElementById('agentLayout').textContent = LAYOUT_BUTTON_LABELS[panelLayout];
  document.getElementById('agentSplit').textContent = SPLIT_BUTTON_LABELS[panelLayout];
  document.body.classList.toggle(FULL_LAYOUT_BODY_CLASS, panelLayout === LAYOUT_FULL);
  setSidebarOpen(false);
}

window.setPanelLayout = function (mode) {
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

renderLayout();

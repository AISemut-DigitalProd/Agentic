const LAYOUT_SIDE = 'side';
const LAYOUT_FULL = 'full';
const LAYOUT_BUTTON_LABELS = { [LAYOUT_SIDE]: 'Full Tab', [LAYOUT_FULL]: 'Side' };
const FULL_LAYOUT_BODY_CLASS = 'agent-full';

let panelLayout = LAYOUT_SIDE;

function renderLayout() {
  document.getElementById('agentLayout').textContent = LAYOUT_BUTTON_LABELS[panelLayout];
  document.body.classList.toggle(FULL_LAYOUT_BODY_CLASS, panelLayout === LAYOUT_FULL);
}

window.setPanelLayout = function (mode) {
  if (panelLayout === mode) return;
  panelLayout = mode;
  send({ op: 'agentLayout', mode: panelLayout });
  renderLayout();
  if (panelLayout === LAYOUT_SIDE && window.agentCloseOutputPane) window.agentCloseOutputPane();
};

window.isFullLayout = () => panelLayout === LAYOUT_FULL;

document.getElementById('agentLayout').onclick = function () {
  window.setPanelLayout(panelLayout === LAYOUT_SIDE ? LAYOUT_FULL : LAYOUT_SIDE);
};

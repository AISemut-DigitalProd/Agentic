const LAYOUT_SIDE = 'side';
const LAYOUT_FULL = 'full';
const LAYOUT_BUTTON_LABELS = { [LAYOUT_SIDE]: 'Full Tab', [LAYOUT_FULL]: 'Side' };

let panelLayout = LAYOUT_SIDE;

function renderLayoutButton(button) {
  button.textContent = LAYOUT_BUTTON_LABELS[panelLayout];
}

window.setPanelLayout = function (mode) {
  if (panelLayout === mode) return;
  panelLayout = mode;
  send({ op: 'agentLayout', mode: panelLayout });
  renderLayoutButton(document.getElementById('agentLayout'));
  if (panelLayout === LAYOUT_SIDE && window.agentCloseOutputPane) window.agentCloseOutputPane();
};

window.isFullLayout = () => panelLayout === LAYOUT_FULL;

document.getElementById('agentLayout').onclick = function () {
  window.setPanelLayout(panelLayout === LAYOUT_SIDE ? LAYOUT_FULL : LAYOUT_SIDE);
};

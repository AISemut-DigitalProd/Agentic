const LAYOUT_SIDE = 'side';
const LAYOUT_FULL = 'full';
const LAYOUT_BUTTON_LABELS = { [LAYOUT_SIDE]: 'Full Tab', [LAYOUT_FULL]: 'Side' };

let panelLayout = LAYOUT_SIDE;

function renderLayoutButton(button) {
  button.textContent = LAYOUT_BUTTON_LABELS[panelLayout];
}

document.getElementById('agentLayout').onclick = function () {
  panelLayout = panelLayout === LAYOUT_SIDE ? LAYOUT_FULL : LAYOUT_SIDE;
  send({ op: 'agentLayout', mode: panelLayout });
  renderLayoutButton(this);
};

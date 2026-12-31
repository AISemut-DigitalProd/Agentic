const SETUP_CARD_ID = 'setupCard';

function setupCardHtml() {
  return '<div class="cx-setup" id="' + SETUP_CARD_ID + '" hidden>' +
    '<b>Hubungkan model AI</b>' +
    '<span>Pilih penyedia, tempel API key, lalu pilih model. Setelah disimpan Anda langsung kembali ke chat.</span>' +
    setupOpenButton().outerHTML +
  '</div>';
}

function setupCardSync(models) {
  const card = document.getElementById(SETUP_CARD_ID);
  if (!card) return;
  card.hidden = !Array.isArray(models) || models.length > 0;
}

function setupOpenButton() {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'hbtn setup-open';
  button.textContent = 'Hubungkan model';
  return button;
}

window.agentSetupBlocked = function (payload) {
  if (payload?.text) bubble('user', payload.text, outgoingImage);
  outgoingImage = null;
  const turn = bubble('bot', payload?.reason ?? '');
  turn.querySelector('.turn-body').appendChild(setupOpenButton());
  scrollChatToEnd();
};

document.getElementById('pane-agent').addEventListener('click', function (e) {
  if (e.target.closest('.setup-open')) MODELS_PAGE.startSetup();
});

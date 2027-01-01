const SETUP_CARD_ID = 'setupCard';

function setupCardHtml() {
  const tr = (k, fb) => typeof t === 'function' ? t(k) : fb;
  return '<div class="cx-setup" id="' + SETUP_CARD_ID + '" hidden>' +
    '<b data-i18n="setup.title">' + escHtml(tr('setup.title', 'Set up a model first')) + '</b>' +
    '<span data-i18n="setup.desc">' + escHtml(tr('setup.desc', 'Enter your provider, model, and API key in Settings.')) + '</span>' +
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
  button.dataset.i18n = 'setup.open';
  button.textContent = typeof t === 'function' ? t('setup.open') : 'Open Settings';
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
  if (e.target.closest('.setup-open')) pgOpen(SETTINGS_PAGE);
});

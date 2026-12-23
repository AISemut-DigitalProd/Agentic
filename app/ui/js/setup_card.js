const SETUP_CARD_ID = 'setupCard';

function setupCardHtml() {
  return '<div class="cx-setup" id="' + SETUP_CARD_ID + '" hidden>' +
    '<b>Atur model dulu</b>' +
    '<span>Isi provider, model, dan kunci API di Pengaturan.</span>' +
    '<button type="button" class="hbtn" id="setupCardOpen">Buka Pengaturan</button>' +
  '</div>';
}

function setupCardSync(models) {
  const card = document.getElementById(SETUP_CARD_ID);
  if (!card) return;
  card.hidden = !Array.isArray(models) || models.length > 0;
}

document.getElementById('pane-agent').addEventListener('click', function (e) {
  if (e.target.closest('#setupCardOpen')) pgOpen(SETTINGS_PAGE);
});

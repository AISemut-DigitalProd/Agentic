const SUGGESTION_PROMPTS = [
  'Ringkas halaman ini',
  'Cari info di web',
  'Isi form di tab ini',
  'Rapikan file di folder'
];
const CHIP_SELECTOR = '.cx-chip';

function suggestionChipsHtml() {
  return '<div class="cx-chips" id="cxChips">' +
    SUGGESTION_PROMPTS.map(text => '<button type="button" class="cx-chip">' + escHtml(text) + '</button>').join('') +
    '</div>';
}

function fillPromptFromChip(e) {
  const chip = e.target.closest(CHIP_SELECTOR);
  if (!chip) return;
  const prompt = document.getElementById('prompt');
  if (!prompt) return;
  prompt.value = chip.textContent;
  prompt.dispatchEvent(new Event('input'));
  prompt.focus();
}

document.getElementById('pane-agent').addEventListener('click', fillPromptFromChip);

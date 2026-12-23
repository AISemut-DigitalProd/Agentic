const SUGGESTION_PROMPTS = [
  'Ringkas halaman ini',
  'Cari info di web',
  'Isi form di tab ini',
  'Rapikan file di folder'
];

function suggestionChipsHtml() {
  return '<div class="cx-chips" id="cxChips">' +
    SUGGESTION_PROMPTS.map(text => '<button type="button" class="cx-chip">' + escHtml(text) + '</button>').join('') +
    '</div>';
}

function fillPromptFromChip(e) {
  const chip = e.target.closest('.cx-chip');
  if (!chip) return;
  const prompt = document.getElementById('prompt');
  if (!prompt) return;
  prompt.value = chip.textContent;
  prompt.focus();
}

document.getElementById('chat').addEventListener('click', fillPromptFromChip);

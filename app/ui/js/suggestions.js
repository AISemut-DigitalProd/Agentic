const SUGGESTION_PROMPTS = [
  'Summarize the active tab',
  'Extract key links and data',
  'Research this topic in depth',
  'Build a tool or extension'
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

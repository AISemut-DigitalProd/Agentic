const SUGGESTION_PROMPTS = [
  'Summarize this page',
  'Search info on the web',
  'Fill the form in this tab',
  'Organize files in a folder'
];
const CHIP_SELECTOR = '.cx-chip';

function suggestionPrompts() {
  if (typeof t === 'function') return [t('chip.1'), t('chip.2'), t('chip.3'), t('chip.4')];
  return SUGGESTION_PROMPTS;
}

function suggestionChipsHtml() {
  return '<div class="cx-chips" id="cxChips">' +
    suggestionPrompts().map(text => '<button type="button" class="cx-chip">' + escHtml(text) + '</button>').join('') +
    '</div>';
}

function refreshSuggestionChips() {
  const host = document.getElementById('cxChips');
  if (!host) return;
  const prompts = suggestionPrompts();
  host.querySelectorAll(CHIP_SELECTOR).forEach((btn, idx) => {
    if (prompts[idx]) btn.textContent = prompts[idx];
  });
}

if (typeof i18nOnChange === 'function') i18nOnChange(() => refreshSuggestionChips());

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

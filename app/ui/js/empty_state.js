const EMPTY_CLASS = 'is-empty';
const WELCOME_ID = 'agentWelcome';

function chatHasMessages(chat) {
  return Array.from(chat.children).some(node => node.id !== WELCOME_ID);
}

function syncEmptyState() {
  const chat = document.getElementById('chat');
  document.getElementById('pane-agent').classList.toggle(EMPTY_CLASS, !chatHasMessages(chat));
}

function buildEmptyState() {
  document.getElementById('emptyState').insertAdjacentHTML('beforeend', setupCardHtml());
  const chips = document.getElementById('emptyChips');
  chips.insertAdjacentHTML('beforeend', suggestionChipsHtml());
  chips.insertAdjacentHTML('beforeend', '<div class="recent-prompts" id="recentPrompts" hidden></div>');
}

buildEmptyState();
new MutationObserver(syncEmptyState).observe(document.getElementById('chat'), { childList: true });
syncEmptyState();

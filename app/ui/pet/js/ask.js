const ASK_PENDING_TEXT = 'One moment, checking…';
const ASK_PENDING_EXPRESSION = 'wink';
const ASK_PENDING_BUBBLE_MS = 9000;
const GREET_ASLEEP_TEXT = 'Shh… AISemut is asleep.';
const GREET_BUSY_TEXT = 'AISemut will say hi after the session.';
const GREET_DEFAULT_CALL = 'hello';

const aiInputEl = byId('aiInput');
const aiSendEl = byId('aiSend');

const syncSendState = () => {
  aiSendEl.disabled = !aiInputEl.value.trim();
};

const sendAsk = text => {
  const trimmed = (text || '').trim();
  if (!trimmed) return;
  setPanel(false);
  showBubble(ASK_PENDING_TEXT, ASK_PENDING_EXPRESSION, false, ASK_PENDING_BUBBLE_MS);
  petInvoke('ask', { text: trimmed }).catch(() => {});
};

const submitAsk = () => {
  if (!aiInputEl.value.trim()) return;
  sendAsk(aiInputEl.value);
  aiInputEl.value = '';
  syncSendState();
};

const greetPet = async () => {
  if (!(await canInterrupt())) {
    showToast(petUi.state?.sleeping ? GREET_ASLEEP_TEXT : GREET_BUSY_TEXT);
    return;
  }
  setPanel(false);
  makeCareCall(petUi.state.careNeed || GREET_DEFAULT_CALL);
};

const onChipClick = chip => {
  if (chip.dataset.greet) return greetPet();
  sendAsk(chip.dataset.ask);
};

aiInputEl.addEventListener('input', syncSendState);
aiInputEl.addEventListener('keydown', event => {
  if (event.key === 'Enter' && !event.isComposing) submitAsk();
});
aiSendEl.addEventListener('click', submitAsk);
document.querySelectorAll('.chip').forEach(chip => {
  chip.addEventListener('click', () => onChipClick(chip));
});

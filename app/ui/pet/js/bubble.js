const BUBBLE_MIN_MS = 5500;
const BUBBLE_MAX_MS = 14000;
const BUBBLE_MS_PER_CHAR = 55;
const TOAST_MS = 4500;
const AGENT_TITLE_SUFFIX = ' · AI Agent';
const SHOW_CLASS = 'show';

const bubbleEl = byId('bubble');
const bubbleTextEl = byId('bubbleText');
const bubbleTitleEl = byId('bubbleTitle');
const bubbleCareEl = byId('bubbleCare');
const toastEl = byId('toast');

let bubbleTimer = null;
let toastTimer = null;

const bubbleDuration = text =>
  Math.min(BUBBLE_MAX_MS, Math.max(BUBBLE_MIN_MS, text.length * BUBBLE_MS_PER_CHAR));

const hideBubble = () => {
  clearTimeout(bubbleTimer);
  bubbleTimer = null;
  petUi.bubbleOpen = false;
  bubbleEl.classList.remove(SHOW_CLASS);
  syncWindowSize();
};

const showToast = text => {
  clearTimeout(toastTimer);
  toastEl.textContent = text;
  toastEl.classList.add(SHOW_CLASS);
  toastTimer = setTimeout(() => toastEl.classList.remove(SHOW_CLASS), TOAST_MS);
};

const showBubble = (text, expression, careCall, durationMs) => {
  if (!text) return;
  if (petUi.panelOpen) return showToast(text);
  const name = petUi.state?.name || 'AISemut';
  bubbleTitleEl.textContent = careCall ? name : name + AGENT_TITLE_SUFFIX;
  bubbleTextEl.textContent = text;
  bubbleCareEl.hidden = !careCall;
  petUi.bubbleOpen = true;
  bubbleEl.classList.add(SHOW_CLASS);
  syncWindowSize();
  clearTimeout(bubbleTimer);
  bubbleTimer = setTimeout(hideBubble, durationMs || bubbleDuration(text));
  if (expression) PetAnimator.playOnce(expression);
};

const CARE_CALLS = {
  hello: { text: 'Mrrp! I’m happy to see you.', expression: 'wink', care: false },
  hungry: { text: 'Meow… could I have a bite?', expression: 'sad', care: true },
  play: { text: 'Mew! Want to play with me?', expression: 'jump', care: true }
};
const CARE_FIRST_DELAY_MS = 60000;
const CARE_INTERVAL_MS = 8 * 60000;
const CARE_CHECK_MS = 15000;
const HUNGRY_SATIETY_MAX = 30;
const BORED_HAPPINESS_MAX = 35;

let nextCareCallAt = Date.now() + CARE_FIRST_DELAY_MS;

const quietMode = state =>
  state.prefs.hidden || state.sleeping || state.focusRemaining > 0;

const careNeed = state => {
  if (state.satiety <= HUNGRY_SATIETY_MAX) return 'hungry';
  if (state.happiness <= BORED_HAPPINESS_MAX) return 'play';
  return null;
};

const makeCareCall = name => {
  const call = CARE_CALLS[name];
  showBubble(call.text, call.expression, call.care);
  if (petUi.state.prefs.sound) playMeow(name);
};

const maybeRequestCare = () => {
  const state = petUi.state;
  if (!state || !state.prefs.reminders || quietMode(state) || state.prefs.mini) return;
  if (petUi.panelOpen || petUi.bubbleOpen || petUi.dragging) return;
  if (document.hidden || Date.now() < nextCareCallAt) return;
  const need = careNeed(state);
  if (!need) return;
  nextCareCallAt = Date.now() + CARE_INTERVAL_MS;
  makeCareCall(need);
};

setInterval(maybeRequestCare, CARE_CHECK_MS);

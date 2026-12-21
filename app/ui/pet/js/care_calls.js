const CARE_CALLS = {
  hello: { text: 'Mrrp! I’m happy to see you.', expression: 'wink', care: false },
  hungry: { text: 'Meow… could I have a bite?', expression: 'sad', care: true },
  play: { text: 'Mew! Want to play with me?', expression: 'jump', care: true }
};
const CARE_FIRST_DELAY_MS = 60000;
const CARE_INTERVAL_MS = 8 * 60000;
const CARE_CHECK_MS = 15000;

let nextCareCallAt = Date.now() + CARE_FIRST_DELAY_MS;

const makeCareCall = name => {
  const call = CARE_CALLS[name];
  if (call.care) nextCareCallAt = Date.now() + CARE_INTERVAL_MS;
  showBubble(call.text, call.expression, call.care);
  if (petUi.state.prefs.sound) playMeow(name);
};

const maybeRequestCare = async () => {
  const state = petUi.state;
  if (!state || !state.prefs.reminders || state.prefs.mini) return;
  if (petUi.panelOpen || petUi.bubbleOpen || petUi.dragging) return;
  if (Date.now() < nextCareCallAt) return;
  const need = state.careNeed;
  if (!need || !(await canInterrupt())) return;
  makeCareCall(need);
};

setInterval(maybeRequestCare, CARE_CHECK_MS);

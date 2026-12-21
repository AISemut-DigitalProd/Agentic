const FOCUS_ACTIONS = { start: 'focus_start', stop: 'focus_stop' };
const UNAVAILABLE_TOAST = 'Mochi could not do that right now.';

const runAction = async name => {
  try {
    const reply = await petInvoke('action', { name });
    renderView(reply.view);
    if (reply.message) showToast(reply.message);
    if (reply.animation) MochiAnimator.playOnce(reply.animation);
  } catch {
    showToast(UNAVAILABLE_TOAST);
  }
};

const setPreference = async (key, value) => {
  try {
    renderView(await petInvoke('preference', { key, value }));
  } catch {
    showToast(UNAVAILABLE_TOAST);
  }
};

const togglePreference = key => setPreference(key, !petUi.state.prefs[key]);

document.querySelectorAll('[data-act]').forEach(button => {
  button.addEventListener('click', () => runAction(button.dataset.act));
});

byId('btnSleep').addEventListener('click', () =>
  runAction(petUi.state.sleeping ? 'wake' : 'sleep'));

byId('btnFocus').addEventListener('click', () =>
  runAction(petUi.state.focusRemaining > 0 ? FOCUS_ACTIONS.stop : FOCUS_ACTIONS.start));

byId('btnDaily').addEventListener('click', () => runAction('daily'));
byId('btnRoam').addEventListener('click', () => togglePreference('roam'));
byId('btnMini').addEventListener('click', () => togglePreference('mini'));
byId('btnSound').addEventListener('click', () => togglePreference('sound'));
byId('btnReminders').addEventListener('click', () => togglePreference('reminders'));

byId('btnHide').addEventListener('click', () => {
  setPanel(false);
  petInvoke('hide');
});

const nameInput = byId('petName');
const commitName = async () => {
  const name = nameInput.value.trim();
  if (!name || name === petUi.state?.name) return;
  renderView(await petInvoke('rename', { name }));
};

nameInput.addEventListener('change', commitName);
nameInput.addEventListener('keydown', event => {
  if (event.key === 'Enter') nameInput.blur();
});

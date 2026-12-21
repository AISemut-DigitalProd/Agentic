const PERCENT_CAP = 100;
const ACTION_NAMES = ['feed', 'play', 'pet', 'train'];
const STAT_BARS = [
  ['satiety', 'vSat', 'bSat'],
  ['energy', 'vEng', 'bEng'],
  ['happiness', 'vHap', 'bHap'],
  ['bond', 'vBnd', 'bBnd']
];
const FOCUS_IDLE_LABEL = 'Focus 25m';
const PRESSED_BUTTONS = [
  ['btnRoam', 'roam'],
  ['btnMini', 'mini'],
  ['btnSound', 'sound'],
  ['btnReminders', 'reminders']
];

const renderStats = view => {
  STAT_BARS.forEach(([key, valueId, barId]) => {
    const value = Math.max(0, Math.min(PERCENT_CAP, view[key]));
    byId(valueId).textContent = Math.round(value);
    byId(barId).style.width = value + '%';
  });
  byId('xpLabel').textContent = 'EXP ' + view.xp + '/' + PERCENT_CAP;
  byId('xpFill').style.width = Math.min(PERCENT_CAP, view.xp) + '%';
  byId('petCoins').textContent = view.coins + ' coins';
};

const renderActions = view => {
  ACTION_NAMES.forEach(name => {
    const remaining = view.cooldowns[name];
    const button = document.querySelector('[data-act="' + name + '"]');
    button.disabled = view.sleeping || remaining > 0;
    byId('cd-' + name).textContent = remaining > 0 ? remaining + 's' : '';
  });
  const focusing = view.focusRemaining > 0;
  byId('btnFocus').textContent = focusing ? formatClock(view.focusRemaining) : FOCUS_IDLE_LABEL;
  byId('btnSleep').textContent = view.sleeping ? 'Wake' : 'Sleep';
  byId('btnDaily').disabled = !view.dailyReady;
};

const renderIdentity = view => {
  const nameInput = byId('petName');
  if (document.activeElement !== nameInput) nameInput.value = view.name;
  byId('petTag').textContent = view.name;
  byId('petStage').textContent = 'Lv.' + view.level + ' · ' + view.stage;
};

const renderPreferences = view => {
  PRESSED_BUTTONS.forEach(([id, key]) => {
    byId(id).setAttribute('aria-pressed', String(view.prefs[key]));
  });
  document.body.classList.toggle('mini', view.prefs.mini);
};

const renderView = view => {
  petUi.state = view;
  renderIdentity(view);
  renderStats(view);
  renderActions(view);
  renderPreferences(view);
  MochiAnimator.setMood(view.mood, view.focusRemaining > 0);
  syncWindowSize();
};

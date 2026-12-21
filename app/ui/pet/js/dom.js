const PET_COMMAND_PREFIX = 'pet_';
const SIZE_MODES = { idle: 'idle', panel: 'panel', bubble: 'bubble', mini: 'mini' };

const petUi = {
  state: null,
  panelOpen: false,
  bubbleOpen: false,
  dragging: false
};

const byId = id => document.getElementById(id);

const petInvoke = (command, args) =>
  window.__TAURI__.core.invoke(PET_COMMAND_PREFIX + command, args);

const petListen = (name, handler) =>
  window.__TAURI__.event.listen(name, event => handler(event.payload));

const canInterrupt = () =>
  petInvoke('can_interrupt', { tabHidden: document.hidden }).catch(() => false);

const formatClock = seconds => {
  const minutes = Math.floor(seconds / 60);
  return minutes + ':' + String(seconds % 60).padStart(2, '0');
};

const requestedSizeMode = () => {
  if (petUi.panelOpen) return SIZE_MODES.panel;
  if (petUi.bubbleOpen) return SIZE_MODES.bubble;
  if (petUi.state?.prefs.mini) return SIZE_MODES.mini;
  return SIZE_MODES.idle;
};

let lastRequestedMode = null;

const syncWindowSize = () => {
  const mode = requestedSizeMode();
  if (mode === lastRequestedMode) return;
  lastRequestedMode = mode;
  petInvoke('resize', { mode }).catch(() => {
    lastRequestedMode = null;
  });
};

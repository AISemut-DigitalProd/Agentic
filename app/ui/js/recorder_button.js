const RECORDER_PHASE_IDLE = 'idle';
const RECORDER_PHASE_RECORDING = 'recording';
const RECORDER_PHASE_LEARNING = 'learning';
const RECORDER_LABELS = {
  [RECORDER_PHASE_IDLE]: 'Record demo',
  [RECORDER_PHASE_RECORDING]: 'Stop recording',
  [RECORDER_PHASE_LEARNING]: 'Mempelajari…'
};
const RECORDER_HINT = 'Demonstrate steps in the agent tab, then stop to save them as a skill.';

let recorderPhase = RECORDER_PHASE_IDLE;

function recorderButton() {
  let button = document.getElementById('recorderBtn');
  if (button) return button;
  button = pgEl('button', 'recorder-btn');
  button.id = 'recorderBtn';
  button.type = 'button';
  button.onclick = recorderToggle;
  document.getElementById('agentEstop').before(button);
  return button;
}

function recorderRender() {
  const button = recorderButton();
  const label = RECORDER_LABELS[recorderPhase] || RECORDER_LABELS[RECORDER_PHASE_IDLE];
  button.innerHTML = uiIcon('record', 14);
  button.append(pgEl('span', '', label));
  button.title = recorderPhase === RECORDER_PHASE_IDLE ? RECORDER_HINT : label;
  button.disabled = recorderPhase === RECORDER_PHASE_LEARNING;
  button.classList.toggle('on', recorderPhase === RECORDER_PHASE_RECORDING);
}

function recorderToggle() {
  send({ op: recorderPhase === RECORDER_PHASE_RECORDING ? 'recorderStop' : 'recorderStart' });
}

pgListen('recorderStatus', payload => {
  if (!payload) return;
  if (payload.ok === false) return pgToast(payload.error, 'danger');
  recorderPhase = payload.phase || RECORDER_PHASE_IDLE;
  recorderRender();
});
pgListen('recorderResult', payload => {
  if (!payload) return;
  if (payload.ok === false) return pgToast('Learning failed: ' + payload.error, 'danger');
  pgToast('New skill saved: ' + payload.name, 'ok');
});
recorderRender();
send({ op: 'recorderStatus' });
